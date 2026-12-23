//! What Video capture does during a take: which window, when a picture is taken,
//! and what becomes of all of it when the take ends.
//!
//! One thread owns a [`Session`] and works through [`Msg`]s: what happens to the
//! take (`take_events.rs`), what the user asks for, and a clock. Everything slow
//! (screen, disk, FFmpeg) happens there, so a take never waits for it. A take is
//! known by its [`TakeKey`]; an event of another one changes nothing.
//!
//! Messages and reasons are codes; the texts are in the translations.

use super::detect::{Decision, Detector};
use super::encoder::{STOPPED_UNFINISHED, VideoEnd};
use super::frame::{CropRect, Frame, video_canvas};
use super::source::{SourceError, WindowSource};
use super::store::{Store, VisualVideo};
use crate::take_events::{TakeEnd, TakeEvent, TakeKey};
use log::{info, warn};
use serde::Serialize;
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// A window chosen before a take waits this long for one.
const CHOICE_LASTS: Duration = Duration::from_secs(15 * 60);
/// How long the picture of a preview is kept for its yes.
const PREVIEW_LASTS: Duration = Duration::from_secs(10 * 60);
const TWO_PRESSES: Duration = Duration::from_millis(300);
/// Pin answers within 1.5 s, or takes no picture.
pub const PIN_LIMIT: Duration = Duration::from_millis(1_500);
/// The same for the yes to a window.
pub const APPROVE_LIMIT: Duration = Duration::from_secs(10);
/// What Pin waits for the very first picture of a window.
const FIRST_PICTURE: Duration = Duration::from_millis(1_000);
const PICTURES_PER_TAKE: u32 = 300;
/// How often a window without video or automatic pictures is checked for being
/// closed.
const WATCH_EVERY: Duration = Duration::from_secs(1);
const SAMPLE_EVERY: Duration = Duration::from_millis(500);
/// A little less, so that a look that comes a moment early still counts.
const SAMPLES_APART: Duration = Duration::from_millis(450);
const FIRST_PICTURE_EVERY: Duration = Duration::from_millis(50);
const DISK_EVERY: Duration = Duration::from_secs(5);
/// Nobody looked at the window for longer than this: the PC slept.
const SLEPT: Duration = Duration::from_secs(10);
const LEAST_FREE_BYTES: u64 = 1_000_000_000;
/// What FFmpeg gets to finish a file. Nobody waits for it, so a busy PC has time
/// to catch up; an FFmpeg that does nothing any more is ended sooner (`encoder`).
const CLOSE_LIMIT: Duration = Duration::from_secs(120);
/// The same when the disk is almost full, and for a take that is thrown away.
const DISK_LOW_LIMIT: Duration = Duration::from_secs(30);
const DROP_LIMIT: Duration = Duration::from_secs(2);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct VisualStatus {
    /// off | armed | capturing | paused | lost
    pub state: String,
    pub app: Option<String>,
    pub pictures: u32,
    /// off | recording | stopped
    pub video: String,
    /// Code of a text for the pill and the settings.
    pub message: Option<String>,
}

impl VisualStatus {
    pub fn off() -> VisualStatus {
        VisualStatus {
            state: "off".into(),
            app: None,
            pictures: 0,
            video: "off".into(),
            message: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, specta::Type)]
pub struct PinResult {
    /// saved | choose_window | refused
    pub outcome: String,
    pub reason: Option<String>,
}

impl PinResult {
    pub fn refused(reason: &str) -> PinResult {
        PinResult {
            outcome: "refused".into(),
            reason: Some(reason.into()),
        }
    }

    fn of(outcome: &str) -> PinResult {
        PinResult {
            outcome: outcome.into(),
            reason: None,
        }
    }
}

/// The settings a take goes by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub crash_safe: bool,
    pub auto_pictures: bool,
    /// Pictures per second, when a video is wanted.
    pub video_fps: Option<u32>,
}

pub enum Msg {
    Take(TakeEvent),
    /// A preview was shown. `began`: before the window was looked at.
    Previewed {
        preview_id: u32,
        frame: Frame,
        app: Option<String>,
        began: Instant,
    },
    Approve {
        preview_id: u32,
        crop: CropRect,
        asked: Instant,
        reply: Sender<Result<VisualStatus, String>>,
    },
    /// Drops a choice, and stops capturing for this take.
    Clear,
    Pin {
        asked: Instant,
        reply: Sender<PinResult>,
    },
    /// A setting of `Options` changed.
    Options,
    /// Video capture was switched off (`Shared::enabled` is false already).
    Off,
    /// Video capture was switched on or off, and that is stored.
    Switched,
    /// The History entries of these recordings are gone.
    Removed(Vec<String>),
    VideoClosed {
        note: String,
        video: VisualVideo,
        pictures: u64,
    },
    Quit(Sender<()>),
}

/// The running video of a take.
pub trait Video: Send {
    fn tick(&mut self, canvas: &Arc<Vec<u8>>, active_ms: u64) -> Result<(), VideoEnd>;
    fn pictures(&self) -> u64;
    /// Blocks for up to `wait`.
    fn finish(self: Box<Self>, wait: Duration) -> (VideoEnd, u64);
}

/// The world around a session; tests bring their own.
pub trait Outside: Send {
    fn options(&self) -> Options;
    fn open(&self, preview_id: u32) -> Result<Box<dyn WindowSource>, SourceError>;
    /// Whether FFmpeg is there. Looks at the last result only.
    fn video_ready(&self) -> bool;
    fn start_video(&self, w: u32, h: u32, fps: u32, out: &Path) -> io::Result<Box<dyn Video>>;
    fn free_bytes(&self) -> u64;
    /// Whether History has an entry for this recording.
    fn has_recording(&self, recording: &str) -> bool;
    fn tell_status(&self, status: &VisualStatus);
    /// Pictures or videos in History changed.
    fn tell_updated(&self);
}

/// What other threads may read, or change, at any time.
pub struct Shared {
    /// The switch. Obeyed from here, whatever becomes of the stored setting.
    pub enabled: AtomicBool,
    /// Videos being written or closed.
    pub videos: AtomicUsize,
    pub status: Mutex<VisualStatus>,
}

impl Shared {
    pub fn new(enabled: bool) -> Shared {
        Shared {
            enabled: AtomicBool::new(enabled),
            videos: AtomicUsize::new(0),
            status: Mutex::new(VisualStatus::off()),
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }

    pub fn status(&self) -> VisualStatus {
        let status = self.status.lock().unwrap_or_else(PoisonError::into_inner);
        status.clone()
    }
}

struct Preview {
    id: u32,
    frame: Frame,
    app: Option<String>,
    at: Instant,
    /// The running take, when all of the preview happened in its un-paused time.
    of: Option<TakeKey>,
}

/// A window with a yes that waits for a take.
struct Choice {
    preview_id: u32,
    crop: CropRect,
    app: Option<String>,
    at: Instant,
}

struct Capture {
    source: Box<dyn WindowSource>,
    crop: CropRect,
    app: Option<String>,
    /// The window as it is now: a new picture comes only when it changes.
    latest: Option<Frame>,
    /// `latest` in the size of the video, once it is needed.
    canvas: Option<Arc<Vec<u8>>>,
    next_sample: Instant,
}

struct RunningVideo {
    writer: Box<dyn Video>,
    note: String,
    /// As it is stored; `duration_ms` and the end are filled in at the end.
    info: VisualVideo,
    /// Un-paused time of the take when the video began, and at its last picture.
    from: Duration,
    ticked: Duration,
    next_disk_check: Instant,
}

enum TakeVideo {
    /// None yet; one starts with the first picture, when it is wanted.
    Waiting,
    Running(RunningVideo),
    /// A take gets one video, of its first window.
    Over {
        early: bool,
    },
}

struct WaitingPin {
    asked: Instant,
    reply: Sender<PinResult>,
}

/// The take that is being recorded.
struct Take {
    key: TakeKey,
    began: Instant,
    /// Set by `Named`; nothing is captured before.
    named: Option<(u64, bool)>,
    /// Since when it runs without a pause; None while it is paused.
    running_since: Option<Instant>,
    ran_before: Duration,
    pictures: u32,
    last_press: Option<Instant>,
    detector: Detector,
    video: TakeVideo,
}

impl Take {
    fn new(key: TakeKey, began: Instant) -> Take {
        Take {
            key,
            began,
            named: None,
            running_since: Some(began),
            ran_before: Duration::ZERO,
            pictures: 0,
            last_press: None,
            detector: Detector::new(),
            video: TakeVideo::Waiting,
        }
    }

    fn pause(&mut self, at: Instant) {
        self.ran_before = self.ran_for(at);
        self.running_since = None;
    }

    fn resume(&mut self, at: Instant) {
        self.running_since.get_or_insert(at);
    }

    /// The take's time without its pauses.
    fn ran_for(&self, now: Instant) -> Duration {
        let running = self
            .running_since
            .map_or(Duration::ZERO, |since| now.saturating_duration_since(since));
        self.ran_before.saturating_add(running)
    }

    fn ms(&self, at: Instant) -> u64 {
        millis(at.saturating_duration_since(self.began))
    }
}

/// Pictures and video of one take on the disk, until the take is dealt with.
struct Note {
    key: TakeKey,
    ts: u64,
    id: String,
    /// The user threw the take away. Pictures go once the recorder says so too:
    /// a take that was just being finished is kept, and so are its pictures.
    discard: bool,
    discarded: bool,
    video_open: bool,
    finished: bool,
    closed: bool,
    linked: bool,
}

pub struct Session {
    outside: Box<dyn Outside>,
    store: Arc<Store>,
    shared: Arc<Shared>,
    /// To itself, from the thread that closes a video.
    tell: Sender<Msg>,
    options: Options,
    last_key: Option<TakeKey>,
    take: Option<Take>,
    choice: Option<Choice>,
    preview: Option<Preview>,
    capture: Option<Capture>,
    waiting_pin: Option<WaitingPin>,
    notes: Vec<Note>,
    lost: bool,
    message: Option<&'static str>,
    next_look: Instant,
}

/// Works until `Quit`.
pub fn run(mut session: Session, messages: &Receiver<Msg>) {
    loop {
        let first = match session.next_wake(Instant::now()) {
            Some(wait) => match messages.recv_timeout(wait) {
                Ok(msg) => Some(msg),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            },
            None => match messages.recv() {
                Ok(msg) => Some(msg),
                Err(_) => return,
            },
        };
        // All of them before the next look at the window: one may say that the
        // take has ended.
        let mut waiting = first.into_iter().chain(messages.try_iter()).peekable();
        while let Some(mut msg) = waiting.next() {
            if let Msg::Quit(done) = msg {
                session.quit(messages);
                let _ = done.send(());
                return;
            }
            // Clean-up can delete a thousand entries, with a message for each.
            if let Msg::Removed(gone) = &mut msg {
                while let Some(Msg::Removed(more)) =
                    waiting.next_if(|next| matches!(next, Msg::Removed(_)))
                {
                    gone.extend(more);
                }
            }
            session.handle(msg, Instant::now());
        }
        session.tick(Instant::now());
    }
}

impl Session {
    pub fn new(
        outside: Box<dyn Outside>,
        store: Arc<Store>,
        shared: Arc<Shared>,
        tell: Sender<Msg>,
        now: Instant,
    ) -> Session {
        Session {
            outside,
            store,
            shared,
            tell,
            options: Options::default(),
            last_key: None,
            take: None,
            choice: None,
            preview: None,
            capture: None,
            waiting_pin: None,
            notes: Vec::new(),
            lost: false,
            message: None,
            next_look: now,
        }
    }

    pub fn handle(&mut self, msg: Msg, now: Instant) {
        match msg {
            Msg::Take(event) => self.take_event(event, now),
            Msg::Previewed {
                preview_id,
                frame,
                app,
                began,
            } => self.previewed(preview_id, frame, app, began, now),
            Msg::Approve {
                preview_id,
                crop,
                asked,
                reply,
            } => {
                let result = self.approve(preview_id, crop, asked, now);
                self.tell_status();
                let _ = reply.send(result.map(|()| self.status()).map_err(str::to_string));
            }
            Msg::Clear => {
                self.choice = None;
                self.stop_capture(None, CLOSE_LIMIT);
                self.lost = false;
                self.message = None;
            }
            Msg::Pin { asked, reply } => self.pin(WaitingPin { asked, reply }, now),
            Msg::Options => {
                self.options = self.outside.options();
                if self.options.video_fps.is_none() {
                    self.end_video(None, CLOSE_LIMIT);
                }
                self.next_look = now;
            }
            Msg::Off => self.switched_off(),
            // Told even when it is the same: the pill then looks at the switch, and
            // shows or hides its camera button.
            Msg::Switched => self.tell(&self.status()),
            Msg::Removed(recordings) => self.recordings_removed(&recordings),
            Msg::VideoClosed {
                note,
                video,
                pictures,
            } => self.video_closed(&note, video, pictures),
            Msg::Quit(_) => {}
        }
        self.tell_status();
    }

    /// When `tick` is needed next. None: only a message can change something.
    pub fn next_wake(&self, now: Instant) -> Option<Duration> {
        [
            self.choice.as_ref().map(|c| c.at + CHOICE_LASTS),
            self.preview.as_ref().map(|p| p.at + PREVIEW_LASTS),
            self.capture.as_ref().map(|_| self.next_look),
        ]
        .into_iter()
        .flatten()
        .min()
        .map(|at| at.saturating_duration_since(now))
    }

    pub fn tick(&mut self, now: Instant) {
        let old = |at: Instant, lasts: Duration| now.saturating_duration_since(at) >= lasts;
        self.choice.take_if(|c| old(c.at, CHOICE_LASTS));
        self.preview.take_if(|p| old(p.at, PREVIEW_LASTS));
        if self.capture.is_some() && now >= self.next_look {
            self.look(now);
            // On the beat, unless it was missed: a video should not run slow.
            let next = self.next_look + self.look_every();
            self.next_look = if next > now {
                next
            } else {
                now + self.look_every()
            };
        }
        self.tell_status();
    }

    fn look_every(&self) -> Duration {
        let Some(take) = self.take.as_ref().filter(|t| t.running_since.is_some()) else {
            return WATCH_EVERY;
        };
        if self.waiting_pin.is_some() {
            FIRST_PICTURE_EVERY
        } else if let TakeVideo::Running(video) = &take.video {
            Duration::from_secs(1) / video.info.fps.max(1)
        } else if self.options.auto_pictures || self.wants_video(take) {
            SAMPLE_EVERY
        } else {
            WATCH_EVERY
        }
    }

    fn wants_video(&self, take: &Take) -> bool {
        match take.video {
            TakeVideo::Waiting => self.options.video_fps.is_some() && self.outside.video_ready(),
            TakeVideo::Running(_) => true,
            TakeVideo::Over { .. } => false,
        }
    }

    // -----------------------------------------------------------------------
    // The take
    // -----------------------------------------------------------------------

    fn take_event(&mut self, event: TakeEvent, now: Instant) {
        match event {
            TakeEvent::Accepted { key, at, .. } => {
                let known = |last: TakeKey| last.run == key.run && last.seq >= key.seq;
                if self.last_key.is_some_and(known) {
                    return;
                }
                self.end_take(false);
                self.last_key = Some(key);
                self.forget_old_notes();
                self.message = None;
                self.take = Some(Take::new(key, at));
            }
            TakeEvent::Named {
                key,
                ts,
                crash_safe,
            } => {
                if let Some(take) = self.current(key) {
                    take.named = Some((ts, crash_safe));
                    self.use_choice(crash_safe, now);
                }
            }
            TakeEvent::Paused { key, at } => {
                if let Some(take) = self.current(key) {
                    take.pause(at);
                    self.refuse_waiting_pin("paused");
                }
            }
            TakeEvent::Resumed { key, at } => {
                if let Some(take) = self.current(key) {
                    take.resume(at);
                    self.next_look = now;
                }
            }
            TakeEvent::Stopping { key, discard } => {
                if self.current(key).is_some() {
                    self.end_take(discard);
                }
            }
            TakeEvent::Ended { key, how, .. } => {
                if self.current(key).is_some() {
                    self.end_take(how == TakeEnd::Cancelled);
                }
                self.recorder_ended(key, how);
            }
            TakeEvent::Saved { ts, recording } => self.link(ts, &recording),
            TakeEvent::Finished { ts } => {
                for index in 0..self.notes.len() {
                    if let Some(note) = self.notes.get_mut(index).filter(|n| n.ts == ts) {
                        note.finished = true;
                        self.close_when_done(index);
                    }
                }
            }
        }
    }

    /// A new take: the ones before it are over.
    fn forget_old_notes(&mut self) {
        // Thrown away, and nobody said since that the take was kept after all.
        for note in self.notes.iter_mut().filter(|note| note.discard) {
            if !std::mem::replace(&mut note.discarded, true) {
                discard(&self.store, &*self.outside, &note.id);
            }
        }
        self.notes
            .retain(|note| note.video_open || !(note.discarded || (note.closed && note.linked)));
    }

    fn current(&mut self, key: TakeKey) -> Option<&mut Take> {
        self.take.as_mut().filter(|take| take.key == key)
    }

    /// Nothing on the screen from here on belongs to the take.
    fn end_take(&mut self, discard: bool) {
        self.refuse_waiting_pin("no_take");
        self.stop_capture(None, if discard { DROP_LIMIT } else { CLOSE_LIMIT });
        let Some(take) = self.take.take() else {
            return;
        };
        self.lost = false;
        self.message = None;
        if let Some(note) = self.notes.iter_mut().find(|note| note.key == take.key) {
            note.discard = discard;
        }
    }

    fn recorder_ended(&mut self, key: TakeKey, how: TakeEnd) {
        let Some(note) = self.notes.iter_mut().find(|note| note.key == key) else {
            return;
        };
        // The recorder decides: a cancel can also come while a stop is under way,
        // after the take has ended here.
        note.discard = how == TakeEnd::Cancelled;
        if note.discard {
            note.discarded = true;
            discard(&self.store, &*self.outside, &note.id);
        }
    }

    fn link(&mut self, ts: u64, recording: &str) {
        let of_take = |note: &&mut Note| note.ts == ts && !note.discarded;
        let Some(note) = self.notes.iter_mut().rev().find(of_take) else {
            return;
        };
        match self.store.attach(ts, recording) {
            // Clean-up can delete an entry while it is being saved. `Removed` came
            // first then, when nothing had this name yet.
            Ok(true) if !self.outside.has_recording(recording) => {
                note.discarded = true;
                return discard(&self.store, &*self.outside, &note.id);
            }
            Ok(_) => note.linked = true,
            Err(e) => warn!("Video capture: could not link pictures to their take: {e}"),
        }
        if note.finished {
            self.outside.tell_updated();
        }
    }

    /// History shows a note once the take is over, and its video once that is
    /// closed. The pictures do not wait for it; without pictures there is nothing
    /// to show yet.
    fn close_when_done(&mut self, index: usize) {
        let Some(note) = self.notes.get_mut(index) else {
            return;
        };
        if !note.finished || note.closed || note.discarded {
            return;
        }
        let stored = self.store.note(&note.id);
        if note.video_open && stored.is_none_or(|stored| stored.items.is_empty()) {
            return;
        }
        note.closed = !note.video_open;
        let shown = if note.closed {
            self.store.close(&note.id)
        } else {
            self.store.show(&note.id)
        };
        if let Err(e) = shown {
            warn!("Video capture: could not finish the pictures of a take: {e}");
        }
        self.outside.tell_updated();
    }

    fn recordings_removed(&self, recordings: &[String]) {
        let gone = |name: &str| {
            // Another entry can use the same recording.
            recordings.iter().any(|r| r == name) && !self.outside.has_recording(name)
        };
        if self.store.remove_for_recordings(&gone) {
            self.outside.tell_updated();
        }
    }

    // -----------------------------------------------------------------------
    // The window
    // -----------------------------------------------------------------------

    fn previewed(
        &mut self,
        id: u32,
        frame: Frame,
        app: Option<String>,
        began: Instant,
        now: Instant,
    ) {
        if !self.shared.enabled() {
            return;
        }
        let of = self
            .take
            .as_ref()
            .filter(|take| take.running_since.is_some_and(|since| since <= began))
            .map(|take| take.key);
        self.preview = Some(Preview {
            id,
            frame,
            app,
            at: now,
            of,
        });
    }

    fn approve(
        &mut self,
        id: u32,
        crop: CropRect,
        asked: Instant,
        now: Instant,
    ) -> Result<(), &'static str> {
        if !self.shared.enabled() {
            return Err("off");
        }
        // Whoever asked has been told so already.
        if now.saturating_duration_since(asked) >= APPROVE_LIMIT {
            return Err("cannot_capture");
        }
        self.tick(now);
        let crop = crop.checked().ok_or("bad_area")?;
        let preview = self
            .preview
            .as_ref()
            .filter(|preview| preview.id == id)
            .ok_or("preview_expired")?;
        let picture = preview.frame.crop(crop).ok_or("bad_area")?;
        let (app, taken, of) = (preview.app.clone(), preview.at, preview.of);

        let running = self.take.as_ref().and_then(|t| Some((t.key, t.named?.1)));
        let Some((key, crash_safe)) = running else {
            if !self.outside.options().crash_safe {
                return Err("crash_safe_off");
            }
            self.preview = None;
            self.message = None;
            self.choice = Some(Choice {
                preview_id: id,
                crop,
                app,
                at: now,
            });
            return Ok(());
        };
        if !crash_safe {
            return Err(not_crash_safe(&*self.outside));
        }
        // Opened before the window in use is let go: when this one cannot be
        // captured, everything stays as it was.
        let source = self.outside.open(id).map_err(refusal)?;
        self.preview = None;
        self.stop_capture(None, CLOSE_LIMIT);
        self.start_capture(source, crop, app, now);
        // A picture from before the take or from a pause is not the take's.
        if of == Some(key) {
            let saved = self.save_picture("pin", &picture, taken);
            self.message = saved.err();
        }
        Ok(())
    }

    /// The take that starts now gets the window that was chosen for it. Used up
    /// either way: the next take needs a choice of its own.
    fn use_choice(&mut self, crash_safe: bool, now: Instant) {
        self.tick(now);
        let Some(choice) = self.choice.take() else {
            return;
        };
        if !self.shared.enabled() {
            return;
        }
        if !crash_safe {
            self.message = Some("crash_safe_off");
            return;
        }
        match self.outside.open(choice.preview_id) {
            Ok(source) => self.start_capture(source, choice.crop, choice.app, now),
            Err(e) => {
                self.lost = e == SourceError::WindowGone;
                self.message = Some(refusal(e));
            }
        }
    }

    fn start_capture(
        &mut self,
        source: Box<dyn WindowSource>,
        crop: CropRect,
        app: Option<String>,
        now: Instant,
    ) {
        self.options = self.outside.options();
        self.lost = false;
        self.message = None;
        self.next_look = now;
        self.capture = Some(Capture {
            source,
            crop,
            app,
            latest: None,
            canvas: None,
            next_sample: now,
        });
    }

    /// Lets go of the window (the yellow border goes) and closes the video.
    fn stop_capture(&mut self, message: Option<&'static str>, video_limit: Duration) {
        if self.capture.take().is_none() {
            return;
        }
        self.end_video(None, video_limit);
        // Else it would get a picture of the window that comes next.
        self.refuse_waiting_pin(message.unwrap_or("no_picture"));
        if message.is_some() {
            self.message = message;
        }
    }

    fn switched_off(&mut self) {
        self.choice = None;
        self.preview = None;
        self.refuse_waiting_pin("off");
        self.stop_capture(None, CLOSE_LIMIT);
        self.lost = false;
        self.message = None;
    }

    /// Fetches what the window shows now. False: there is no window any more.
    fn refresh(&mut self) -> bool {
        let Some(capture) = &mut self.capture else {
            return false;
        };
        match capture.source.latest(capture.crop) {
            Ok(Some(frame)) => {
                capture.latest = Some(frame);
                capture.canvas = None;
            }
            Ok(None) => {}
            Err(SourceError::WindowGone) => {
                self.window_gone();
                return false;
            }
            Err(e) => {
                self.stop_capture(Some(refusal(e)), CLOSE_LIMIT);
                return false;
            }
        }
        // Switched off while the picture was fetched: it is not used.
        if !self.shared.enabled() {
            self.switched_off();
        }
        self.capture.is_some()
    }

    fn window_gone(&mut self) {
        self.stop_capture(Some("window_gone"), CLOSE_LIMIT);
        self.lost = true;
    }

    /// One look at the window: is it still there, and what is due.
    fn look(&mut self, now: Instant) {
        if !self.shared.enabled() {
            return self.switched_off();
        }
        let Some(capture) = &self.capture else {
            return;
        };
        if !capture.source.alive() {
            return self.window_gone();
        }
        let Some(take) = self.take.as_ref().filter(|t| t.running_since.is_some()) else {
            return;
        };
        let video = self.wants_video(take);
        let auto = self.options.auto_pictures;
        if !(video || auto || self.waiting_pin.is_some()) || !self.refresh() {
            return;
        }
        if let Some(pin) = self.waiting_pin.take() {
            self.answer_pin(pin, now);
        }
        // The video before the pictures: writing one of those takes a moment.
        if video {
            self.video_tick(now);
        }
        if auto {
            self.auto_picture(now);
        }
    }

    // -----------------------------------------------------------------------
    // Pictures
    // -----------------------------------------------------------------------

    fn pin(&mut self, pin: WaitingPin, now: Instant) {
        match self.pin_refusal(pin.asked, now) {
            Err(result) => self.reply_pin(&pin, result),
            Ok(()) => {
                if self.refresh() {
                    self.answer_pin(pin, now);
                    if self.waiting_pin.is_some() {
                        self.next_look = now + FIRST_PICTURE_EVERY;
                    }
                } else {
                    self.reply_pin(&pin, PinResult::refused(self.message.unwrap_or("off")));
                }
            }
        }
    }

    /// Why there is no picture for this press.
    fn pin_refusal(&mut self, asked: Instant, now: Instant) -> Result<(), PinResult> {
        let refused = |reason| Err(PinResult::refused(reason));
        if !self.shared.enabled() {
            return refused("off");
        }
        let Some(take) = &mut self.take else {
            return refused("no_take");
        };
        let last = take.last_press.replace(asked);
        if last.is_some_and(|last| asked.saturating_duration_since(last) < TWO_PRESSES) {
            return refused("too_soon");
        }
        // Whoever asked has been told so already, and the window has moved on.
        if now.saturating_duration_since(asked) >= PIN_LIMIT {
            return refused("no_picture");
        }
        if take.named.is_some_and(|(_, crash_safe)| !crash_safe) {
            return refused(not_crash_safe(&*self.outside));
        }
        let Some(capture) = &self.capture else {
            return Err(PinResult::of("choose_window"));
        };
        if !capture.source.alive() {
            self.window_gone();
            return refused("window_gone");
        }
        if take.running_since.is_none() {
            return refused("paused");
        }
        if capture.source.minimized() {
            return refused("minimized");
        }
        if take.pictures >= PICTURES_PER_TAKE {
            return refused("limit");
        }
        Ok(())
    }

    /// Saves the picture, or waits a little for a window that has given none yet.
    fn answer_pin(&mut self, pin: WaitingPin, now: Instant) {
        let latest = self.capture.as_mut().and_then(|c| c.latest.take());
        let Some(frame) = latest else {
            if now.saturating_duration_since(pin.asked) >= FIRST_PICTURE {
                return self.reply_pin(&pin, PinResult::refused("no_picture"));
            }
            self.refuse_waiting_pin("too_soon");
            self.waiting_pin = Some(pin);
            return;
        };
        let saved = self.save_picture("pin", &frame, now);
        if let Some(capture) = &mut self.capture {
            capture.latest = Some(frame);
        }
        let result = match saved {
            Ok(()) => PinResult::of("saved"),
            Err(reason) => PinResult::refused(reason),
        };
        self.reply_pin(&pin, result);
    }

    fn refuse_waiting_pin(&mut self, reason: &'static str) {
        if let Some(pin) = self.waiting_pin.take() {
            let _ = pin.reply.send(PinResult::refused(reason));
        }
    }

    /// The pill shows what became of a pin, also of one by the shortcut.
    fn reply_pin(&mut self, pin: &WaitingPin, result: PinResult) {
        let reason = result.reason.as_deref();
        if reason != Some("too_soon") {
            self.message = PIN_MESSAGES
                .iter()
                .copied()
                .find(|message| Some(*message) == reason);
            // Told even when it is the same as after the last press.
            let status = self.status();
            self.tell(&status);
        }
        let _ = pin.reply.send(result);
    }

    fn auto_picture(&mut self, now: Instant) {
        let (Some(take), Some(capture)) = (&mut self.take, &mut self.capture) else {
            return;
        };
        if now < capture.next_sample || capture.source.minimized() {
            return;
        }
        capture.next_sample = now + SAMPLES_APART;
        let Some(frame) = &capture.latest else {
            return;
        };
        let (grid, at) = (frame.luma_grid(), take.ms(now));
        let decision = match take.detector.sample(&grid, at) {
            Decision::Save if take.pictures >= PICTURES_PER_TAKE => Decision::TakeFull,
            decision => decision,
        };
        match decision {
            Decision::Wait => {}
            Decision::MinuteFull => self.message = Some("auto_limit_minute"),
            Decision::TakeFull => self.message = Some("auto_limit_take"),
            Decision::Save => {
                // Counted even when it fails: a full disk is not asked again
                // before the page changes.
                take.detector.saved(&grid, at);
                let Some(frame) = capture.latest.take() else {
                    return;
                };
                match self.save_picture("auto", &frame, now) {
                    Err(message) => self.message = Some(message),
                    Ok(()) => {
                        self.message.take_if(|m| {
                            matches!(*m, "auto_limit_minute" | "save_failed" | "disk_low")
                        });
                    }
                }
                if let Some(capture) = &mut self.capture {
                    capture.latest = Some(frame);
                }
            }
        }
    }

    fn save_picture(&mut self, kind: &str, frame: &Frame, at: Instant) -> Result<(), &'static str> {
        // The sound of the take needs the rest of the drive.
        if self.outside.free_bytes() < LEAST_FREE_BYTES {
            return Err("disk_low");
        }
        let note = self.note().ok_or("save_failed")?;
        let take = self.take.as_mut().ok_or("no_take")?;
        if let Err(e) = self.store.save_picture(&note, kind, frame, take.ms(at)) {
            warn!("Video capture: a picture could not be saved: {e}");
            return Err("save_failed");
        }
        take.pictures = take.pictures.saturating_add(1);
        take.detector.shown(&frame.luma_grid());
        Ok(())
    }

    /// The folder of the running take, made for its first picture or video.
    fn note(&mut self) -> Option<String> {
        let take = self.take.as_ref()?;
        if let Some(note) = self.notes.iter().find(|note| note.key == take.key) {
            return Some(note.id.clone());
        }
        let (ts, _) = take.named?;
        let id = match self.store.begin(ts) {
            Ok(id) => id,
            Err(e) => {
                warn!("Video capture: no folder for the pictures of a take: {e}");
                return None;
            }
        };
        self.notes.push(Note {
            key: take.key,
            ts,
            id: id.clone(),
            discard: false,
            discarded: false,
            video_open: false,
            finished: false,
            closed: false,
            linked: false,
        });
        Some(id)
    }

    // -----------------------------------------------------------------------
    // The video
    // -----------------------------------------------------------------------

    fn video_tick(&mut self, now: Instant) {
        if self.capture.as_ref().is_none_or(|c| c.latest.is_none()) {
            return;
        }
        if matches!(&self.take, Some(take) if matches!(take.video, TakeVideo::Waiting)) {
            if let Err(message) = self.start_video(now) {
                self.message = Some(message);
                if let Some(take) = &mut self.take {
                    take.video = TakeVideo::Over { early: true };
                }
                return;
            }
        }
        let (Some(take), Some(capture)) = (&mut self.take, &mut self.capture) else {
            return;
        };
        let active = take.ran_for(now);
        let (TakeVideo::Running(video), Some(frame)) = (&mut take.video, &capture.latest) else {
            return;
        };
        let canvas = capture.canvas.get_or_insert_with(|| {
            let mut canvas = Vec::new();
            frame.fit_into(video.info.width, video.info.height, &mut canvas);
            Arc::new(canvas)
        });
        // Time asleep is left out like a pause.
        let missed = active.saturating_sub(video.ticked);
        if missed > SLEPT {
            video.from = video.from.saturating_add(missed);
        }
        video.ticked = active;
        let ended = video
            .writer
            .tick(canvas, millis(active.saturating_sub(video.from)));
        if ended.is_err() {
            return self.end_video(Some("video_stopped"), CLOSE_LIMIT);
        }
        if now >= video.next_disk_check {
            video.next_disk_check = now + DISK_EVERY;
            if self.outside.free_bytes() < LEAST_FREE_BYTES {
                self.end_video(Some("disk_low"), DISK_LOW_LIMIT);
            }
        }
    }

    fn start_video(&mut self, now: Instant) -> Result<(), &'static str> {
        const FAILED: &str = "video_stopped";
        if self.outside.free_bytes() < LEAST_FREE_BYTES {
            return Err("disk_low");
        }
        let fps = self.options.video_fps.ok_or(FAILED)?;
        let latest = self.capture.as_ref().and_then(|c| c.latest.as_ref());
        let (width, height) = latest
            .map(|frame| video_canvas(frame.width, frame.height))
            .ok_or(FAILED)?;
        let note = self.note().ok_or("save_failed")?;
        let failed = |e: io::Error| {
            warn!("Video capture: the video could not be started: {e}");
            FAILED
        };
        let out = self.store.video_path(&note).map_err(failed)?;
        let writer = self
            .outside
            .start_video(width, height, fps, &out)
            .map_err(failed)?;
        let take = self.take.as_mut().ok_or(FAILED)?;
        let info = VisualVideo {
            // Both filled in by the store.
            file: String::new(),
            path: String::new(),
            start_ms: take.ms(now),
            duration_ms: 0,
            width,
            height,
            fps,
            complete: false,
            stopped_reason: None,
        };
        // Known from the start, so that it is found again after a crash.
        if let Err(e) = self.store.set_video(&note, info.clone()) {
            warn!("Video capture: the video of a take is not listed yet: {e}");
        }
        take.video = TakeVideo::Running(RunningVideo {
            writer,
            note: note.clone(),
            info,
            from: take.ran_for(now),
            ticked: take.ran_for(now),
            next_disk_check: now + DISK_EVERY,
        });
        self.shared.videos.fetch_add(1, Ordering::SeqCst);
        if let Some(note) = self.notes.iter_mut().find(|n| n.id == note) {
            note.video_open = true;
        }
        Ok(())
    }

    /// Closes the video on a thread of its own; FFmpeg may need a while. `early`:
    /// why it stops before the take does.
    fn end_video(&mut self, early: Option<&'static str>, limit: Duration) {
        let Some(take) = &mut self.take else {
            return;
        };
        if !matches!(take.video, TakeVideo::Running(_)) {
            return;
        }
        let over = TakeVideo::Over {
            early: early.is_some(),
        };
        let TakeVideo::Running(running) = std::mem::replace(&mut take.video, over) else {
            return;
        };
        if early.is_some() {
            self.message = early;
        }
        let RunningVideo {
            writer, note, info, ..
        } = running;
        let unfinished = VideoEnd::StoppedEarly(STOPPED_UNFINISHED.into());
        let not_closed = Msg::VideoClosed {
            note: note.clone(),
            pictures: writer.pictures(),
            video: closed(info.clone(), &unfinished, writer.pictures(), early),
        };
        let tell = self.tell.clone();
        let closing = std::thread::Builder::new()
            .name("visual-video-end".into())
            .spawn(move || {
                let (end, pictures) = writer.finish(limit);
                let video = closed(info, &end, pictures, early);
                let _ = tell.send(Msg::VideoClosed {
                    note,
                    video,
                    pictures,
                });
            });
        if closing.is_err() {
            let _ = self.tell.send(not_closed);
        }
    }

    fn video_closed(&mut self, id: &str, video: VisualVideo, pictures: u64) {
        let listed = if pictures == 0 {
            self.store.delete_video(id)
        } else {
            self.store.set_video(id, video)
        };
        let index = self.notes.iter().position(|note| note.id == id);
        if let Some(note) = index.and_then(|index| self.notes.get_mut(index)) {
            note.video_open = false;
            // Deleted in History while FFmpeg still had the file: the rest goes now.
            note.discarded |= matches!(&listed, Err(e) if e.kind() == io::ErrorKind::NotFound);
            if note.discarded {
                discard(&self.store, &*self.outside, id);
            } else if let Err(e) = listed {
                warn!("Video capture: the video of a take could not be listed: {e}");
            }
        }
        if let Some(index) = index {
            self.close_when_done(index);
        }
        self.shared.videos.fetch_sub(1, Ordering::SeqCst);
    }

    /// Handy ends, and waits a moment for its videos. One that takes longer is
    /// finished by FFmpeg without Handy.
    fn quit(&mut self, messages: &Receiver<Msg>) {
        let until = Instant::now() + Duration::from_millis(1_500);
        self.stop_capture(None, CLOSE_LIMIT);
        while self.shared.videos.load(Ordering::SeqCst) > 0 {
            let left = until.saturating_duration_since(Instant::now());
            match messages.recv_timeout(left) {
                Ok(msg) => self.handle(msg, Instant::now()),
                Err(_) => return,
            }
        }
    }

    // -----------------------------------------------------------------------
    // What others see
    // -----------------------------------------------------------------------

    fn status(&self) -> VisualStatus {
        let paused = |take: &Take| take.running_since.is_none();
        let (state, app) = match (&self.capture, &self.choice) {
            (Some(capture), _) if self.take.as_ref().is_some_and(paused) => {
                ("paused", &capture.app)
            }
            (Some(capture), _) => ("capturing", &capture.app),
            (None, Some(choice)) => ("armed", &choice.app),
            (None, None) if self.lost => ("lost", &None),
            (None, None) => ("off", &None),
        };
        let video = match self.take.as_ref().map(|take| &take.video) {
            Some(TakeVideo::Running(_)) => "recording",
            Some(TakeVideo::Over { early: true }) => "stopped",
            _ => "off",
        };
        VisualStatus {
            state: state.into(),
            app: app.clone(),
            pictures: self.take.as_ref().map_or(0, |take| take.pictures),
            video: video.into(),
            message: self.message.map(str::to_string),
        }
    }

    fn tell_status(&self) {
        let status = self.status();
        if status != self.shared.status() {
            self.tell(&status);
        }
    }

    fn tell(&self, status: &VisualStatus) {
        *self
            .shared
            .status
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = status.clone();
        self.outside.tell_status(status);
    }
}

/// The note is marked first, so the next start goes on if this one cannot finish.
/// A video that is still open goes when it is closed (`video_closed`).
fn discard(store: &Store, outside: &dyn Outside, note: &str) {
    if let Err(e) = store.delete_note(note) {
        info!("Video capture: a discarded take is not fully removed yet ({e})");
    }
    outside.tell_updated();
}

/// Why a take that began without crash-safe recording gets no pictures: it may
/// have been switched on since, which only counts from the next take on.
fn not_crash_safe(outside: &dyn Outside) -> &'static str {
    if outside.options().crash_safe {
        "crash_safe_next_take"
    } else {
        "crash_safe_off"
    }
}

/// Reasons of a refused pin that the pill shows.
const PIN_MESSAGES: [&str; 10] = [
    "crash_safe_off",
    "crash_safe_next_take",
    "window_gone",
    "cannot_capture",
    "paused",
    "minimized",
    "limit",
    "no_picture",
    "disk_low",
    "save_failed",
];

/// The code for a window that cannot be captured. Windows' own words go to the
/// log; they name nothing of the window.
pub fn refusal(error: SourceError) -> &'static str {
    match error {
        SourceError::WindowGone => "window_gone",
        SourceError::Minimized => "minimized",
        SourceError::Unsupported => "cannot_capture",
        SourceError::Refused(why) => {
            warn!("Video capture: Windows refused the window: {why}");
            "cannot_capture"
        }
    }
}

fn closed(video: VisualVideo, end: &VideoEnd, pictures: u64, early: Option<&str>) -> VisualVideo {
    let reason = match (early, end) {
        // FFmpeg's own reason says more than that it stopped.
        (Some("disk_low"), _) => Some("disk_low".to_string()),
        (_, VideoEnd::StoppedEarly(why)) => Some(why.clone()),
        (early, VideoEnd::Complete) => early.map(str::to_string),
    };
    VisualVideo {
        duration_ms: pictures.saturating_mul(1000) / u64::from(video.fps.max(1)),
        complete: reason.is_none(),
        stopped_reason: reason,
        ..video
    }
}

fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::mpsc;

    /// What the fake screen, disk and FFmpeg do, and what they were asked.
    struct World {
        options: Options,
        page: Frame,
        /// Goes up with every change of `page`; a window sends nothing without.
        drawn: u64,
        silent: bool,
        closed: bool,
        minimized: bool,
        refuses: Option<SourceError>,
        opened: Vec<u32>,
        /// Windows captured right now: each one has a yellow border.
        borders: usize,
        ffmpeg: bool,
        ffmpeg_dies: bool,
        free: u64,
        videos: Vec<PathBuf>,
        /// Un-paused time of each picture given to a video.
        ticks: Vec<u64>,
        in_history: Vec<String>,
        updated: usize,
        statuses: Vec<VisualStatus>,
    }

    #[derive(Clone)]
    struct Fake(Arc<Mutex<World>>);

    impl Fake {
        fn with<T>(&self, f: impl FnOnce(&mut World) -> T) -> T {
            f(&mut self.0.lock().unwrap())
        }
    }

    struct FakeWindow {
        fake: Fake,
        seen: u64,
    }

    impl WindowSource for FakeWindow {
        fn latest(&mut self, crop: CropRect) -> Result<Option<Frame>, SourceError> {
            let seen = &mut self.seen;
            self.fake.with(|w| {
                if w.closed {
                    return Err(SourceError::WindowGone);
                }
                if w.silent || w.minimized || *seen == w.drawn {
                    return Ok(None);
                }
                *seen = w.drawn;
                Ok(w.page.crop(crop))
            })
        }

        fn alive(&self) -> bool {
            self.fake.with(|w| !w.closed)
        }

        fn minimized(&self) -> bool {
            self.fake.with(|w| w.minimized)
        }
    }

    impl Drop for FakeWindow {
        fn drop(&mut self) {
            self.fake.with(|w| w.borders -= 1);
        }
    }

    struct FakeVideo {
        fake: Fake,
        written: u64,
    }

    impl Video for FakeVideo {
        fn tick(&mut self, _canvas: &Arc<Vec<u8>>, active_ms: u64) -> Result<(), VideoEnd> {
            if self.fake.with(|w| w.ffmpeg_dies) {
                return Err(VideoEnd::StoppedEarly("ffmpeg_ended".into()));
            }
            self.written += 1;
            self.fake.with(|w| w.ticks.push(active_ms));
            Ok(())
        }

        fn pictures(&self) -> u64 {
            self.written
        }

        fn finish(self: Box<Self>, _wait: Duration) -> (VideoEnd, u64) {
            let end = match self.fake.with(|w| w.ffmpeg_dies) {
                true => VideoEnd::StoppedEarly("ffmpeg_ended".into()),
                false => VideoEnd::Complete,
            };
            (end, self.written)
        }
    }

    impl Outside for Fake {
        fn options(&self) -> Options {
            self.with(|w| w.options)
        }

        fn open(&self, preview_id: u32) -> Result<Box<dyn WindowSource>, SourceError> {
            self.with(|w| {
                w.opened.push(preview_id);
                if let Some(why) = &w.refuses {
                    return Err(why.clone());
                }
                w.borders += 1;
                Ok(())
            })?;
            Ok(Box::new(FakeWindow {
                fake: self.clone(),
                seen: 0,
            }))
        }

        fn video_ready(&self) -> bool {
            self.with(|w| w.ffmpeg)
        }

        fn start_video(&self, _: u32, _: u32, _: u32, out: &Path) -> io::Result<Box<dyn Video>> {
            std::fs::write(out, b"video")?;
            self.with(|w| w.videos.push(out.to_path_buf()));
            Ok(Box::new(FakeVideo {
                fake: self.clone(),
                written: 0,
            }))
        }

        fn free_bytes(&self) -> u64 {
            self.with(|w| w.free)
        }

        fn has_recording(&self, recording: &str) -> bool {
            self.with(|w| w.in_history.iter().any(|r| r == recording))
        }

        fn tell_status(&self, status: &VisualStatus) {
            self.with(|w| w.statuses.push(status.clone()));
        }

        fn tell_updated(&self) {
            self.with(|w| w.updated += 1);
        }
    }

    /// A page of 48 x 24 pixels; another `n` looks completely different.
    fn page(n: u32) -> Frame {
        let shade = |x: u32, y: u32| ((x / 2 + y / 2 * 3 + n) * 97 % 251) as u8;
        let bgra = (0..24)
            .flat_map(|y| (0..48).flat_map(move |x| [shade(x, y), shade(x, y), shade(x, y), 255]))
            .collect();
        Frame::new(48, 24, bgra).unwrap()
    }

    const TS: u64 = 1_766_480_000;

    fn key(seq: u64) -> TakeKey {
        TakeKey { run: 7, seq }
    }

    /// A session with a clock that stands still until a test moves it.
    struct Rig {
        session: Session,
        fake: Fake,
        store: Arc<Store>,
        shared: Arc<Shared>,
        messages: Receiver<Msg>,
        dir: tempfile::TempDir,
        now: Instant,
    }

    impl Rig {
        fn new() -> Rig {
            let fake = Fake(Arc::new(Mutex::new(World {
                options: Options {
                    crash_safe: true,
                    ..Default::default()
                },
                page: page(1),
                drawn: 1,
                silent: false,
                closed: false,
                minimized: false,
                refuses: None,
                opened: Vec::new(),
                borders: 0,
                ffmpeg: true,
                ffmpeg_dies: false,
                free: u64::MAX,
                videos: Vec::new(),
                ticks: Vec::new(),
                in_history: Vec::new(),
                updated: 0,
                statuses: Vec::new(),
            })));
            let dir = tempfile::tempdir().unwrap();
            let store = Arc::new(Store::new(dir.path().join("visuals")));
            let shared = Arc::new(Shared::new(true));
            let (tell, messages) = mpsc::channel();
            let now = Instant::now();
            let session = Session::new(
                Box::new(fake.clone()),
                Arc::clone(&store),
                Arc::clone(&shared),
                tell,
                now,
            );
            Rig {
                session,
                fake,
                store,
                shared,
                messages,
                dir,
                now,
            }
        }

        fn with_video() -> Rig {
            let rig = Rig::new();
            rig.fake.with(|w| w.options.video_fps = Some(5));
            rig
        }

        fn with_auto_pictures() -> Rig {
            let rig = Rig::new();
            rig.fake.with(|w| w.options.auto_pictures = true);
            rig
        }

        fn send(&mut self, msg: Msg) {
            self.session.handle(msg, self.now);
        }

        fn event(&mut self, event: TakeEvent) {
            self.send(Msg::Take(event));
        }

        /// Lets the time pass, as `run` does it.
        fn pass(&mut self, ms: u64) {
            let until = self.now + Duration::from_millis(ms);
            loop {
                let wake = self.session.next_wake(self.now).map(|wait| self.now + wait);
                match wake.filter(|wake| *wake <= until) {
                    Some(wake) => self.now = wake,
                    None => break,
                }
                self.session.tick(self.now);
            }
            self.now = until;
        }

        fn begin(&mut self, seq: u64) {
            self.begin_as(seq, true);
        }

        fn begin_as(&mut self, seq: u64, crash_safe: bool) {
            let at = self.now;
            self.event(TakeEvent::Accepted {
                key: key(seq),
                legs: None,
                at,
            });
            self.event(TakeEvent::Named {
                key: key(seq),
                ts: TS + seq,
                crash_safe,
            });
        }

        fn pause(&mut self, seq: u64) {
            let at = self.now;
            self.event(TakeEvent::Paused { key: key(seq), at });
        }

        fn resume(&mut self, seq: u64) {
            let at = self.now;
            self.event(TakeEvent::Resumed { key: key(seq), at });
        }

        fn stopping(&mut self, seq: u64, discard: bool) {
            self.event(TakeEvent::Stopping {
                key: key(seq),
                discard,
            });
        }

        fn ended(&mut self, seq: u64, how: TakeEnd) {
            let at = self.now;
            self.event(TakeEvent::Ended {
                key: key(seq),
                how,
                at,
            });
        }

        fn saved(&mut self, seq: u64, recording: &str) {
            self.fake.with(|w| w.in_history.push(recording.into()));
            self.event(TakeEvent::Saved {
                ts: TS + seq,
                recording: recording.into(),
            });
        }

        fn finished(&mut self, seq: u64) {
            self.event(TakeEvent::Finished { ts: TS + seq });
        }

        /// A take that ends the usual way.
        fn stop(&mut self, seq: u64) {
            self.stopping(seq, false);
            self.ended(seq, TakeEnd::Stopped);
            self.saved(seq, &format!("handy-{}.opus", TS + seq));
            self.finished(seq);
            self.close_videos();
        }

        /// Waits for the thread that closes a video, and passes its message on.
        fn close_videos(&mut self) {
            while self.shared.videos.load(Ordering::SeqCst) > 0 {
                let closed = self.messages.recv_timeout(Duration::from_secs(10)).unwrap();
                self.send(closed);
            }
        }

        fn preview(&mut self, id: u32) {
            let frame = self.fake.with(|w| w.page.clone());
            let began = self.now;
            self.now += Duration::from_millis(100);
            self.send(Msg::Previewed {
                preview_id: id,
                frame,
                app: Some("Slides".into()),
                began,
            });
        }

        fn approve(&mut self, id: u32, crop: CropRect) -> Result<VisualStatus, String> {
            let (reply, answer) = mpsc::channel();
            let asked = self.now;
            self.send(Msg::Approve {
                preview_id: id,
                crop,
                asked,
                reply,
            });
            answer.try_recv().unwrap()
        }

        fn choose(&mut self, id: u32) -> Result<VisualStatus, String> {
            self.preview(id);
            self.approve(id, CropRect::FULL)
        }

        fn press(&mut self) -> Receiver<PinResult> {
            let (reply, answer) = mpsc::channel();
            let asked = self.now;
            self.send(Msg::Pin { asked, reply });
            answer
        }

        /// The outcome, or the reason of a refusal.
        fn pin(&mut self) -> String {
            let result = self.press().try_recv().unwrap();
            result.reason.unwrap_or(result.outcome)
        }

        fn show(&self, frame: Frame) {
            self.fake.with(|w| {
                w.page = frame;
                w.drawn += 1;
            });
        }

        fn status(&self) -> VisualStatus {
            self.shared.status()
        }

        fn message(&self) -> Option<String> {
            self.status().message
        }

        /// The windows whose capture was started, by the id of their preview.
        fn opened(&self) -> Vec<u32> {
            self.fake.with(|w| w.opened.clone())
        }

        fn borders(&self) -> usize {
            self.fake.with(|w| w.borders)
        }

        fn note(&self, seq: u64) -> Option<super::super::store::VisualNote> {
            self.store.note(&(TS + seq).to_string())
        }

        /// (kind, time into the take) of each picture.
        fn pictures(&self, seq: u64) -> Vec<(String, u64)> {
            let items = self.note(seq).map(|note| note.items).unwrap_or_default();
            items.into_iter().map(|i| (i.kind, i.taken_ms)).collect()
        }
    }

    fn pins(at: &[u64]) -> Vec<(String, u64)> {
        at.iter().map(|ms| ("pin".to_string(), *ms)).collect()
    }

    // rule: VCAP-001
    #[test]
    fn while_the_switch_is_off_a_take_touches_neither_screen_nor_disk() {
        let mut rig = Rig::with_video();
        rig.shared.enabled.store(false, Ordering::SeqCst);

        rig.preview(1);
        assert_eq!(rig.approve(1, CropRect::FULL), Err("off".into()));
        rig.begin(1);
        assert_eq!(rig.pin(), "off");
        assert_eq!(rig.session.next_wake(rig.now), None);
        rig.stop(1);

        let used = rig.fake.with(|w| (w.opened.len(), w.videos.len()));
        assert_eq!(used, (0, 0));
        assert!(!rig.dir.path().join("visuals").exists());
        assert_eq!(rig.status(), VisualStatus::off());
    }

    // rule: VCAP-016, VCAP-002
    #[test]
    fn a_window_chosen_before_a_take_serves_that_take_and_no_other() {
        let mut rig = Rig::new();
        assert_eq!(rig.choose(4).unwrap().state, "armed");
        assert_eq!(rig.borders(), 0, "nothing is captured before the take");
        rig.pass(60_000);

        rig.begin(1);
        assert_eq!(rig.status().state, "capturing");
        assert_eq!(rig.status().app.as_deref(), Some("Slides"));
        rig.pass(1_000);
        assert_eq!(rig.pin(), "saved");
        rig.stop(1);
        assert_eq!((rig.borders(), rig.status().state.as_str()), (0, "off"));
        // Without the picture of the preview, which was made before the take.
        assert_eq!(rig.pictures(1), pins(&[1_000]));

        rig.begin(2);
        rig.pass(1_000);
        assert_eq!(rig.pin(), "choose_window");
        assert_eq!(rig.opened(), [4]);
        assert_eq!(rig.pictures(2), []);
    }

    // rule: VCAP-016
    #[test]
    fn a_choice_is_dropped_after_15_minutes_without_a_take() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.pass(15 * 60 * 1000 - 1);
        assert_eq!(rig.status().state, "armed");
        rig.pass(1);
        assert_eq!(rig.status().state, "off");

        // Also when the take comes before the clock was looked at.
        rig.choose(2).unwrap();
        rig.now += CHOICE_LASTS;
        rig.begin(1);
        assert_eq!(rig.status().state, "off");
        assert_eq!(rig.opened(), Vec::<u32>::new());
    }

    // rule: VCAP-005
    #[test]
    fn a_window_chosen_during_a_take_starts_with_the_picture_of_its_preview() {
        let mut rig = Rig::new();
        rig.begin(1);
        rig.pass(5_000);
        rig.preview(1);
        assert_eq!(rig.pictures(1), [], "not before the yes");
        rig.show(page(9));
        rig.pass(3_000);
        let crop = CropRect {
            x: 0.5,
            y: 0.0,
            w: 0.5,
            h: 1.0,
        };
        assert_eq!(rig.approve(1, crop).unwrap().state, "capturing");

        assert_eq!(rig.pictures(1), pins(&[5_100]));
        let note = rig.note(1).unwrap();
        assert_eq!((note.items[0].width, note.items[0].height), (24, 24));
        // One yes each.
        assert_eq!(rig.approve(1, crop), Err("preview_expired".into()));
    }

    // rule: VCAP-005
    #[test]
    fn a_yes_that_comes_too_late_for_its_answer_starts_nothing() {
        let mut rig = Rig::new();
        rig.begin(1);
        rig.preview(1);
        let (reply, answer) = mpsc::channel();
        let asked = rig.now;
        rig.now += APPROVE_LIMIT;
        rig.send(Msg::Approve {
            preview_id: 1,
            crop: CropRect::FULL,
            asked,
            reply,
        });
        assert_eq!(answer.try_recv().unwrap(), Err("cannot_capture".into()));
        assert_eq!(rig.opened(), Vec::<u32>::new());
        assert_eq!(rig.pictures(1), []);
        // The next click finds the preview as it was.
        assert_eq!(rig.approve(1, CropRect::FULL).unwrap().state, "capturing");
    }

    // rule: VCAP-005
    #[test]
    fn a_press_that_still_waits_never_gets_a_picture_of_the_next_window() {
        let mut rig = Rig::new();
        rig.fake.with(|w| w.silent = true);
        rig.begin(1);
        rig.choose(1).unwrap();
        let answer = rig.press();
        assert!(answer.try_recv().is_err(), "still waiting");
        rig.choose(2).unwrap();
        rig.fake.with(|w| w.silent = false);
        rig.pass(1_000);
        let result = answer.try_recv().unwrap();
        assert_eq!(result.reason.as_deref(), Some("no_picture"));
        assert_eq!(rig.pictures(1).len(), 2, "those of the two previews");
    }

    // rule: VCAP-016, VCAP-014
    #[test]
    fn a_preview_from_before_the_take_or_from_a_pause_is_never_saved() {
        let mut rig = Rig::new();
        rig.preview(1);
        rig.begin(1);
        rig.approve(1, CropRect::FULL).unwrap();
        rig.pass(1_000);
        rig.pause(1);
        rig.preview(2);
        rig.resume(1);
        rig.approve(2, CropRect::FULL).unwrap();
        // Looked at in the pause, shown after it.
        rig.pause(1);
        let (began, frame) = (rig.now, page(3));
        rig.pass(500);
        rig.resume(1);
        rig.send(Msg::Previewed {
            preview_id: 3,
            frame,
            app: None,
            began,
        });
        rig.approve(3, CropRect::FULL).unwrap();
        assert_eq!(rig.pictures(1), []);
        assert_eq!(rig.status().state, "capturing");
        assert_eq!(rig.borders(), 1);
    }

    #[test]
    fn a_window_that_cannot_be_captured_leaves_the_one_in_use_alone() {
        let mut rig = Rig::new();
        rig.begin(1);
        rig.choose(1).unwrap();
        rig.preview(2);
        rig.fake
            .with(|w| w.refuses = Some(SourceError::Refused("E_ACCESSDENIED".into())));
        assert_eq!(rig.approve(2, CropRect::FULL), Err("cannot_capture".into()));
        assert_eq!(rig.status().state, "capturing");
        assert_eq!(rig.borders(), 1);
    }

    // rule: VCAP-015
    #[test]
    fn a_take_whose_window_is_refused_says_so_and_goes_on() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.fake
            .with(|w| w.refuses = Some(SourceError::Refused("E_ACCESSDENIED".into())));
        rig.begin(1);
        assert_eq!(rig.status().state, "off");
        assert_eq!(rig.message().as_deref(), Some("cannot_capture"));
        assert_eq!(rig.pin(), "choose_window");
    }

    // rule: VCAP-017
    #[test]
    fn without_crash_safe_recording_nothing_is_captured() {
        let mut rig = Rig::new();
        rig.fake.with(|w| w.options.crash_safe = false);
        assert_eq!(rig.choose(1), Err("crash_safe_off".into()));

        // Switched off between the choice and the take.
        rig.fake.with(|w| w.options.crash_safe = true);
        rig.choose(1).unwrap();
        rig.fake.with(|w| w.options.crash_safe = false);
        rig.begin_as(1, false);
        assert_eq!(rig.message().as_deref(), Some("crash_safe_off"));
        assert_eq!(rig.pin(), "crash_safe_off");
        assert_eq!(rig.choose(2), Err("crash_safe_off".into()));
        assert_eq!(rig.opened(), Vec::<u32>::new());
        assert_eq!(rig.pictures(1), []);
    }

    // rule: VCAP-017
    #[test]
    fn crash_safe_recording_switched_on_during_a_take_counts_from_the_next_one() {
        let mut rig = Rig::new();
        rig.begin_as(1, false);
        assert_eq!(rig.choose(1), Err("crash_safe_next_take".into()));
        assert_eq!(rig.pin(), "crash_safe_next_take");
        assert_eq!(rig.message().as_deref(), Some("crash_safe_next_take"));
        assert_eq!(rig.opened(), Vec::<u32>::new());
        rig.stop(1);
        rig.begin(2);
        assert_eq!(rig.choose(2).unwrap().state, "capturing");
    }

    // rule: VCAP-009
    #[test]
    fn two_presses_on_the_same_slide_give_two_pictures_and_a_double_press_one() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(12_000);
        assert_eq!(rig.pin(), "saved");
        for _ in 0..5 {
            rig.pass(100);
            assert_eq!(rig.pin(), "too_soon", "a held key");
        }
        rig.pass(7_500);
        assert_eq!(rig.pin(), "saved");
        assert_eq!(rig.pictures(1), pins(&[12_000, 20_000]));
        assert_eq!(rig.status().pictures, 2);
        assert_eq!(rig.message(), None);
    }

    // rule: VCAP-010
    #[test]
    fn a_minimised_window_gives_no_picture() {
        let mut rig = Rig::with_auto_pictures();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.fake.with(|w| w.minimized = true);
        rig.pass(5_000);
        assert_eq!(rig.pin(), "minimized");
        assert_eq!(rig.message().as_deref(), Some("minimized"));
        assert_eq!(rig.pictures(1), []);
    }

    // rule: VCAP-021
    #[test]
    fn a_pin_without_a_window_asks_for_one_and_without_a_take_does_nothing() {
        let mut rig = Rig::new();
        assert_eq!(rig.pin(), "no_take");
        rig.begin(1);
        assert_eq!(rig.pin(), "choose_window");
        assert_eq!(rig.pictures(1), []);
    }

    // rule: VCAP-009
    #[test]
    fn a_pin_waits_a_moment_for_the_first_picture_of_a_window() {
        let mut rig = Rig::new();
        rig.fake.with(|w| w.silent = true);
        rig.choose(1).unwrap();
        rig.begin(1);
        let answer = rig.press();
        rig.pass(200);
        assert!(answer.try_recv().is_err(), "still waiting");
        rig.fake.with(|w| w.silent = false);
        rig.pass(100);
        assert_eq!(answer.try_recv().unwrap().outcome, "saved");

        // A window that never shows anything.
        rig.fake.with(|w| w.silent = true);
        rig.choose(2).unwrap();
        let answer = rig.press();
        rig.pass(PIN_LIMIT.as_millis() as u64);
        let result = answer.try_recv().unwrap();
        assert_eq!(result.reason.as_deref(), Some("no_picture"));
    }

    // rule: VCAP-012
    #[test]
    fn a_page_that_scrolls_and_stops_is_saved_once_at_rest() {
        let mut rig = Rig::with_auto_pictures();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(3_000);
        // The page it begins with is one, too.
        assert_eq!(rig.pictures(1).len(), 1);
        for step in 0..40 {
            rig.show(page(100 + step));
            rig.pass(100);
        }
        assert_eq!(rig.pictures(1).len(), 1, "none while it moves");
        rig.pass(2_000);
        let pictures = rig.pictures(1);
        assert_eq!(pictures.len(), 2);
        assert_eq!(pictures[1].0, "auto");
        rig.pass(60_000);
        assert_eq!(rig.pictures(1).len(), 2, "none of a page that stands still");
    }

    // rule: VCAP-013
    #[test]
    fn the_limits_hold_back_automatic_pictures_but_not_pins_below_300() {
        let mut rig = Rig::with_auto_pictures();
        rig.choose(1).unwrap();
        rig.begin(1);
        for n in 0..10 {
            rig.show(page(50 + n));
            rig.pass(3_000);
        }
        assert_eq!(rig.pictures(1).len(), 6);
        assert_eq!(rig.message().as_deref(), Some("auto_limit_minute"));
        assert_eq!(rig.pin(), "saved");
        assert_eq!(rig.pictures(1).len(), 7);

        rig.session.take.as_mut().unwrap().pictures = 299;
        rig.pass(1_000);
        assert_eq!(rig.pin(), "saved");
        rig.pass(1_000);
        assert_eq!(rig.pin(), "limit");
        assert_eq!(rig.message().as_deref(), Some("limit"));
        // Nor automatic ones, in the next minute.
        rig.show(page(80));
        rig.pass(60_000);
        assert_eq!(rig.pictures(1).len(), 8);
        assert_eq!(rig.message().as_deref(), Some("auto_limit_take"));
    }

    // rule: VCAP-014, VCAP-030
    #[test]
    fn a_pause_gives_neither_pictures_nor_video() {
        let mut rig = Rig::with_video();
        rig.fake.with(|w| w.options.auto_pictures = true);
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(10_000);
        let (pictures, ticks) = (rig.pictures(1), rig.fake.with(|w| w.ticks.len()));
        rig.pause(1);
        assert_eq!(rig.status().state, "paused");
        for n in 0..20 {
            rig.show(page(20 + n));
            rig.pass(1_000);
        }
        assert_eq!(rig.pin(), "paused");
        assert_eq!(rig.pictures(1), pictures);
        assert_eq!(rig.fake.with(|w| w.ticks.len()), ticks);

        rig.resume(1);
        assert_eq!(rig.status().state, "capturing");
        rig.pass(10_000);
        let last = rig.fake.with(|w| w.ticks.last().copied().unwrap());
        assert!((19_000..=20_000).contains(&last), "{last} ms of video");
        assert_eq!(rig.pin(), "saved");
        // Times of pictures count the pause: they are times of the take.
        assert_eq!(rig.pictures(1).last().unwrap().1, 40_000);
    }

    // rule: VCAP-003
    #[test]
    fn switching_off_during_a_take_keeps_what_is_there_and_adds_nothing() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(2_000);
        assert_eq!(rig.pin(), "saved");
        // Only the flag: nothing else may be needed.
        rig.shared.enabled.store(false, Ordering::SeqCst);
        rig.pass(1_000);
        assert_eq!(rig.borders(), 0);
        let ticks = rig.fake.with(|w| w.ticks.len());
        rig.show(page(5));
        rig.pass(5_000);
        assert_eq!(rig.pin(), "off");
        rig.stop(1);

        assert_eq!(rig.fake.with(|w| w.ticks.len()), ticks);
        assert_eq!(rig.pictures(1), pins(&[2_000]));
        assert!(rig.note(1).unwrap().video.unwrap().complete);
    }

    // rule: VCAP-003
    #[test]
    fn a_choice_and_a_preview_go_when_video_capture_is_switched_off() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.preview(2);
        rig.shared.enabled.store(false, Ordering::SeqCst);
        rig.send(Msg::Off);
        rig.shared.enabled.store(true, Ordering::SeqCst);
        let answer = rig.approve(2, CropRect::FULL);
        assert_eq!(answer, Err("preview_expired".into()));
        rig.begin(1);
        assert_eq!(rig.opened(), Vec::<u32>::new());
    }

    #[test]
    fn the_pill_is_told_about_the_switch_even_if_nothing_else_changes() {
        let mut rig = Rig::new();
        rig.begin(1);
        for on in [false, true] {
            rig.shared.enabled.store(on, Ordering::SeqCst);
            let before = rig.fake.with(|w| w.statuses.len());
            rig.send(Msg::Switched);
            let told = rig.fake.with(|w| w.statuses.split_off(before));
            assert_eq!(told, [VisualStatus::off()]);
        }
    }

    // rule: VCAP-003
    #[test]
    fn stop_capturing_ends_the_capture_but_not_the_take() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(2_000);
        rig.send(Msg::Clear);
        assert_eq!((rig.borders(), rig.status().state.as_str()), (0, "off"));
        rig.pass(1_000);
        assert_eq!(rig.pin(), "choose_window");
        // Another window gives pictures; the one video of the take is over.
        rig.choose(2).unwrap();
        rig.pass(2_000);
        assert_eq!(rig.pin(), "saved");
        rig.stop(1);
        assert_eq!(rig.fake.with(|w| w.videos.len()), 1);
        assert!(rig.note(1).unwrap().video.unwrap().complete);
    }

    // rule: VCAP-006
    #[test]
    fn a_closed_window_ends_the_capture_and_is_not_replaced() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(3_000);
        // Also in a pause.
        rig.pause(1);
        rig.fake.with(|w| w.closed = true);
        rig.pass(2_000);
        assert_eq!((rig.borders(), rig.status().state.as_str()), (0, "lost"));
        assert_eq!(rig.message().as_deref(), Some("window_gone"));
        rig.resume(1);
        rig.fake.with(|w| w.closed = false);
        rig.pass(5_000);
        assert_eq!(rig.opened(), [1]);

        assert_eq!(rig.choose(2).unwrap().state, "capturing");
        assert_eq!(rig.message(), None);
    }

    // rule: VCAP-003
    #[test]
    fn stopping_lets_go_of_the_window_before_the_recorder_has_stopped() {
        let mut rig = Rig::with_auto_pictures();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.stopping(1, false);
        assert_eq!((rig.borders(), rig.status().state.as_str()), (0, "off"));
        assert_eq!(rig.session.next_wake(rig.now), None);
        assert_eq!(rig.pin(), "no_take");
        assert_eq!(rig.pictures(1), []);
    }

    // rule: VCAP-002
    #[test]
    fn an_event_of_an_earlier_take_never_touches_a_later_one() {
        let mut rig = Rig::new();
        rig.begin(1);
        rig.stopping(1, false);
        rig.choose(1).unwrap();
        rig.begin(2);
        rig.pass(1_000);
        assert_eq!(rig.pin(), "saved");

        rig.pause(1);
        rig.stopping(1, true);
        rig.ended(1, TakeEnd::Cancelled);
        rig.begin(1);
        rig.finished(1);
        assert_eq!(rig.status().state, "capturing");
        assert_eq!(rig.borders(), 1);
        rig.pass(1_000);
        assert_eq!(rig.pin(), "saved");
        rig.stop(2);
        assert_eq!(rig.pictures(2), pins(&[1_000, 2_000]));
        assert_eq!(rig.store.index().len(), 1);
    }

    // rule: VN-002, VN-006
    #[test]
    fn history_shows_a_take_once_it_is_over_with_or_without_a_recording() {
        let mut rig = Rig::with_video();
        for seq in [1, 2] {
            rig.choose(1).unwrap();
            rig.begin(seq);
            rig.pass(2_000);
            assert_eq!(rig.pin(), "saved");
            // Not while it runs.
            assert_eq!(rig.store.index().len(), seq as usize - 1);
            rig.stopping(seq, false);
            rig.ended(seq, TakeEnd::Stopped);
            if seq == 1 {
                rig.saved(1, "handy-1.opus");
            }
            rig.finished(seq);
            rig.close_videos();
        }
        let index = rig.store.index();
        let recordings: Vec<_> = index.iter().map(|n| n.recording.as_deref()).collect();
        assert_eq!(recordings, [None, Some("handy-1.opus")]);
        assert!(index.iter().all(|n| n.has_video && n.pictures == 1));
    }

    // rule: VN-002
    #[test]
    fn neither_the_pictures_nor_the_next_take_wait_for_a_video_being_closed() {
        let mut rig = Rig::with_video();
        for seq in [1, 2] {
            rig.choose(1).unwrap();
            rig.begin(seq);
            rig.pass(2_000);
            assert_eq!(rig.status().video, "recording");
            // The second take has a video only.
            if seq == 1 {
                assert_eq!(rig.pin(), "saved");
            }
            rig.stopping(seq, false);
            rig.ended(seq, TakeEnd::Stopped);
            rig.saved(seq, &format!("handy-{seq}.opus"));
            rig.finished(seq);
            let index = rig.store.index();
            assert_eq!((index.len(), index[0].pictures), (1, 1));
            // Not as interrupted either: it is still being closed.
            assert!(!index[0].has_video);
            assert_eq!(rig.note(seq).unwrap().video, None);
        }
        assert_eq!(rig.shared.videos.load(Ordering::SeqCst), 2);
        let updated = rig.fake.with(|w| w.updated);
        rig.close_videos();
        assert_eq!(rig.fake.with(|w| w.updated), updated + 2);
        assert_eq!(rig.store.index().len(), 2);
        for seq in [1, 2] {
            assert!(rig.note(seq).unwrap().video.unwrap().complete);
        }
    }

    // rule: VN-002
    #[test]
    fn a_history_entry_that_comes_late_still_gets_its_pictures() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(1_000);
        rig.pin();
        rig.stopping(1, false);
        rig.ended(1, TakeEnd::Stopped);
        rig.finished(1);
        rig.begin(2);
        let updated = rig.fake.with(|w| w.updated);
        rig.saved(1, "handy-late.opus");
        assert_eq!(
            rig.note(1).unwrap().recording.as_deref(),
            Some("handy-late.opus")
        );
        assert!(rig.fake.with(|w| w.updated) > updated);
    }

    // rule: VN-007
    #[test]
    fn a_discarded_take_leaves_nothing_behind() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(2_000);
        assert_eq!(rig.pin(), "saved");
        rig.stopping(1, true);
        rig.ended(1, TakeEnd::Cancelled);
        assert_eq!(rig.note(1), None);
        rig.close_videos();
        assert_eq!(rig.store.index(), []);
        let folder = rig.dir.path().join("visuals").join((TS + 1).to_string());
        assert!(!folder.exists());
    }

    // rule: VN-007
    #[test]
    fn a_take_that_was_just_being_finished_keeps_its_pictures_on_discard() {
        // Finish silently is a stop like any other; with Discard the stop came
        // first here, and the recorder keeps the take whatever Cancel says.
        for (seq, discard) in [(1, false), (2, true)] {
            let mut rig = Rig::new();
            rig.choose(1).unwrap();
            rig.begin(seq);
            rig.pass(1_000);
            assert_eq!(rig.pin(), "saved");
            rig.stopping(seq, discard);
            rig.ended(seq, TakeEnd::Stopped);
            rig.finished(seq);
            rig.begin(seq + 1);
            assert_eq!(rig.pictures(seq), pins(&[1_000]));
            assert_eq!(rig.store.index().len(), 1);
        }
    }

    // rule: VN-007
    #[test]
    fn a_discard_while_a_stop_is_under_way_removes_the_pictures() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(1_000);
        assert_eq!(rig.pin(), "saved");
        rig.stopping(1, false);
        rig.stopping(1, true);
        rig.ended(1, TakeEnd::Cancelled);
        rig.finished(1);
        assert_eq!(rig.note(1), None);
        assert_eq!(rig.store.index(), []);
    }

    // rule: VN-007
    #[test]
    fn a_discard_the_recorder_never_confirmed_is_done_at_the_next_take() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(1_000);
        rig.pin();
        rig.stopping(1, true);
        assert_eq!(rig.pictures(1).len(), 1);
        rig.begin(2);
        assert_eq!(rig.note(1), None);
    }

    // rule: VN-016
    #[test]
    fn deleting_the_last_entry_of_a_recording_deletes_its_pictures() {
        let mut rig = Rig::new();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(1_000);
        rig.pin();
        rig.stop(1);
        let recording = format!("handy-{}.opus", TS + 1);
        let updated = rig.fake.with(|w| w.updated);

        rig.send(Msg::Removed(vec![recording.clone()]));
        assert_eq!(rig.store.index().len(), 1, "another entry uses it");
        rig.fake.with(|w| w.in_history.clear());
        rig.send(Msg::Removed(vec!["handy-other.opus".into()]));
        assert_eq!(rig.store.index().len(), 1);
        assert_eq!(rig.fake.with(|w| w.updated), updated, "nothing changed");
        rig.send(Msg::Removed(vec![recording]));
        assert_eq!(rig.store.index(), []);
    }

    // rule: VN-016
    #[test]
    fn entries_deleted_one_after_the_other_are_one_change() {
        let mut rig = Rig::new();
        for seq in 1..=3 {
            rig.choose(1).unwrap();
            rig.begin(seq);
            rig.pass(1_000);
            assert_eq!(rig.pin(), "saved");
            rig.stop(seq);
        }
        let gone: Vec<String> = rig.fake.with(|w| w.in_history.drain(..2).collect());
        let updated = rig.fake.with(|w| w.updated);

        let (tell, messages) = mpsc::channel();
        for recording in gone {
            tell.send(Msg::Removed(vec![recording])).unwrap();
        }
        let (done, _ended) = mpsc::channel();
        tell.send(Msg::Quit(done)).unwrap();
        run(rig.session, &messages);
        assert_eq!(rig.fake.with(|w| w.updated), updated + 1);
        let left = rig.store.index();
        assert_eq!((left.len(), left[0].started_unix), (1, TS as i64 + 3));
    }

    // rule: VN-016
    #[test]
    fn an_entry_deleted_while_it_was_being_saved_leaves_no_pictures() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(1_000);
        assert_eq!(rig.pin(), "saved");
        rig.stopping(1, false);
        rig.ended(1, TakeEnd::Stopped);
        // History limit 0: the clean-up is a part of the save.
        rig.send(Msg::Removed(vec!["handy-1.opus".into()]));
        assert_eq!(rig.pictures(1).len(), 1);
        rig.event(TakeEvent::Saved {
            ts: TS + 1,
            recording: "handy-1.opus".into(),
        });
        rig.finished(1);
        rig.close_videos();
        assert_eq!(rig.store.index(), []);
        let folder = rig.dir.path().join("visuals").join((TS + 1).to_string());
        assert!(!folder.exists());
    }

    // rule: VCAP-028, VCAP-031
    #[test]
    fn a_still_window_is_filmed_all_the_time() {
        let mut rig = Rig::with_video();
        rig.begin(1);
        rig.pass(4_000);
        rig.choose(1).unwrap();
        rig.pass(30_000);
        assert_eq!(rig.status().video, "recording");
        assert!(rig.shared.videos.load(Ordering::SeqCst) == 1);
        rig.stop(1);
        assert_eq!(rig.shared.videos.load(Ordering::SeqCst), 0);
        let video = rig.note(1).unwrap().video.unwrap();
        assert!((29_000..=31_000).contains(&video.duration_ms), "{video:?}");
        assert!((4_000..=5_000).contains(&video.start_ms), "{video:?}");
        assert!(video.complete && video.stopped_reason.is_none());
    }

    // rule: VCAP-028, VCAP-030
    #[test]
    fn the_time_the_pc_sleeps_during_a_take_is_not_in_the_video() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(10_000);
        rig.now += Duration::from_secs(2 * 60 * 60);
        rig.pass(10_000);
        assert_eq!(rig.status().video, "recording");
        let last = rig.fake.with(|w| w.ticks.last().copied().unwrap());
        assert!((19_000..=21_000).contains(&last), "{last} ms of video");
    }

    // rule: VCAP-024, VCAP-027
    #[test]
    fn without_video_or_without_ffmpeg_a_take_has_pictures_only() {
        for (fps, ffmpeg) in [(None, true), (Some(5), false)] {
            let mut rig = Rig::new();
            rig.fake.with(|w| {
                w.options.video_fps = fps;
                w.ffmpeg = ffmpeg;
            });
            rig.choose(1).unwrap();
            rig.begin(1);
            rig.pass(3_000);
            assert_eq!(rig.pin(), "saved");
            assert_eq!(rig.status().video, "off");
            rig.stop(1);
            assert!(rig.fake.with(|w| w.videos.is_empty()));
            assert_eq!(rig.note(1).unwrap().video, None);
        }
    }

    // rule: VCAP-032
    #[test]
    fn when_ffmpeg_ends_the_pictures_go_on() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(3_000);
        rig.fake.with(|w| w.ffmpeg_dies = true);
        rig.pass(1_000);
        assert_eq!(rig.status().video, "stopped");
        assert_eq!(rig.message().as_deref(), Some("video_stopped"));
        assert_eq!(rig.pin(), "saved");
        rig.stop(1);
        let video = rig.note(1).unwrap().video.unwrap();
        assert!(!video.complete);
        assert_eq!(video.stopped_reason.as_deref(), Some("ffmpeg_ended"));
        assert_eq!(rig.pictures(1).len(), 1);
    }

    // rule: VCAP-034
    #[test]
    fn less_than_1_gb_free_ends_video_and_pictures_and_not_the_take() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(3_000);
        rig.fake.with(|w| w.free = LEAST_FREE_BYTES - 1);
        rig.pass(DISK_EVERY.as_millis() as u64 + 1_000);
        assert_eq!(rig.message().as_deref(), Some("disk_low"));
        assert_eq!(rig.pin(), "disk_low");
        assert_eq!(rig.message().as_deref(), Some("disk_low"));
        rig.stop(1);
        assert!(rig.pictures(1).is_empty());
        let video = rig.note(1).unwrap().video.unwrap();
        assert_eq!(video.stopped_reason.as_deref(), Some("disk_low"));

        // Nor does one start. Pictures go on when there is room again.
        rig.choose(1).unwrap();
        rig.begin(2);
        rig.pass(3_000);
        assert_eq!(rig.message().as_deref(), Some("disk_low"));
        assert_eq!(rig.pin(), "disk_low");
        rig.fake.with(|w| w.free = LEAST_FREE_BYTES);
        rig.pass(3_000);
        assert_eq!(rig.pin(), "saved");
        rig.stop(2);
        assert_eq!(rig.pictures(2).len(), 1);
        assert_eq!(rig.fake.with(|w| w.videos.len()), 1);
        assert_eq!(rig.note(2).unwrap().video, None);
    }

    #[test]
    fn switching_the_video_off_during_a_take_closes_it() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(2_000);
        rig.fake.with(|w| w.options.video_fps = None);
        rig.send(Msg::Options);
        assert_eq!(rig.status().video, "off");
        rig.pass(1_000);
        assert_eq!(rig.pin(), "saved");
        rig.stop(1);
        assert!(rig.note(1).unwrap().video.unwrap().complete);
    }

    // rule: VCAP-033
    #[test]
    fn quitting_during_a_take_closes_window_and_video() {
        let mut rig = Rig::with_video();
        rig.choose(1).unwrap();
        rig.begin(1);
        rig.pass(2_000);
        let (tell, messages) = mpsc::channel();
        rig.session.tell = tell.clone();
        let session = rig.session;
        let worker = std::thread::spawn(move || run(session, &messages));
        let (done, ended) = mpsc::channel();
        tell.send(Msg::Quit(done)).unwrap();
        ended.recv_timeout(Duration::from_secs(2)).unwrap();
        worker.join().unwrap();
        assert_eq!(rig.fake.with(|w| w.borders), 0);
        assert_eq!(rig.shared.videos.load(Ordering::SeqCst), 0);
        let video = rig.store.note(&(TS + 1).to_string()).unwrap().video;
        assert!(video.unwrap().complete);
    }
}
