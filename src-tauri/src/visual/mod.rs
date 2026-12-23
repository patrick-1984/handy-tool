//! Pictures and video of one window during a take (General > Video capture,
//! Windows only, off by default).
//!
//! - `source` / `capture_win`: the window list and the pictures of one window
//! - `miniature_win`: the small pictures in that list
//! - `frame`, `detect`: cutting, scaling and comparing pictures
//! - `session`: what happens when, on one thread of its own
//! - `store`: the files, one folder per take
//! - `ffmpeg`, `encoder`: the video file, written by a separate program
//! - `describe`: a description by a model behind an API the user gave Handy
//!
//! While the switch is off nothing of this runs: the session only notes which
//! take is recorded, and removes the pictures of deleted History entries.

// A panic ends Handy in the middle of a take (release builds abort).
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unreachable,
        clippy::indexing_slicing
    )
)]

#[cfg(windows)]
mod capture_win;
pub mod describe;
mod detect;
mod encoder;
pub mod ffmpeg;
#[cfg(windows)]
mod miniature_win;
// Some of the pictures and errors in these two are made by capture_win only.
#[cfg_attr(not(windows), allow(dead_code))]
pub mod frame;
pub mod session;
#[cfg_attr(not(windows), allow(dead_code))]
pub mod source;
pub mod store;

use crate::managers::history::HistoryManager;
use crate::settings::{get_settings, update_settings};
use crate::take_events;
use encoder::{VideoEnd, VideoWriter};
use frame::{CropRect, Frame};
use log::{info, warn};
use session::{
    APPROVE_LIMIT, Msg, Options, Outside, PIN_LIMIT, PinResult, Session, Shared, Video,
    VisualStatus,
};
use source::{SourceError, WindowSource};
use std::io;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant};
use store::Store;
use tauri::{AppHandle, Emitter, Manager};

struct Visual {
    tell: Sender<Msg>,
    shared: Arc<Shared>,
    store: Arc<Store>,
}

/// Set once at the start, on Windows only.
static VISUAL: OnceLock<Visual> = OnceLock::new();

/// Called after the recordings of an interrupted run are recovered.
pub fn init(app: &AppHandle) {
    if !cfg!(windows) {
        return;
    }
    let Ok(dir) = crate::portable::resolve_app_data_dir(app) else {
        warn!("Video capture: no data folder");
        return;
    };
    let (tell, messages) = mpsc::channel();
    let shared = Arc::new(Shared::new(get_settings(app).video_capture_enabled));
    let store = Arc::new(Store::new(dir.join("visuals")));
    let outside = Box::new(World(app.clone()));
    let session = Session::new(
        outside,
        Arc::clone(&store),
        Arc::clone(&shared),
        tell.clone(),
        Instant::now(),
    );
    let events = take_events::subscribe();
    let to_session = tell.clone();
    let visual = Visual {
        tell,
        shared,
        store: Arc::clone(&store),
    };
    if VISUAL.set(visual).is_err() {
        return;
    }
    let world = World(app.clone());
    let started = std::thread::Builder::new()
        .name("visual-session".into())
        .spawn(move || {
            store.reconcile_at_startup(&|recording| world.has_recording(recording));
            world.tell_updated();
            session::run(session, &messages);
        })
        .and_then(|_| {
            std::thread::Builder::new()
                .name("visual-takes".into())
                .spawn(move || {
                    for event in events {
                        if to_session.send(Msg::Take(event)).is_err() {
                            return;
                        }
                    }
                })
        });
    if let Err(e) = started {
        warn!("Video capture could not start: {e}");
    }
    look_for_ffmpeg(app);
}

/// Handy ends: closes the video, for at most 2 seconds.
pub fn shutdown() {
    let Some(visual) = VISUAL.get() else {
        return;
    };
    let (done, ended) = mpsc::channel();
    if visual.tell.send(Msg::Quit(done)).is_ok() {
        let _ = ended.recv_timeout(Duration::from_secs(2));
    }
}

/// True while a video is written or closed, or a picture is described: an update
/// waits for it.
pub fn busy() -> bool {
    describe::running() > 0
        || VISUAL
            .get()
            .is_some_and(|visual| visual.shared.videos.load(Ordering::SeqCst) > 0)
}

/// A History entry was deleted. Returns at once.
pub fn recording_removed(recording: &str) {
    tell(Msg::Removed(vec![recording.to_string()]));
}

/// Whether Video capture is on. The answer does not depend on the stored
/// setting, which another writer could put back.
pub fn enabled() -> bool {
    VISUAL.get().is_some_and(|visual| visual.shared.enabled())
}

pub fn store() -> Option<&'static Store> {
    VISUAL.get().map(|visual| &*visual.store)
}

fn tell(msg: Msg) {
    if let Some(visual) = VISUAL.get() {
        let _ = visual.tell.send(msg);
    }
}

/// The switch. Off acts first and is stored afterwards.
pub fn set_enabled(app: &AppHandle, on: bool) -> Result<(), String> {
    // One change after the other, so that the flag and the setting agree.
    static CHANGING: Mutex<()> = Mutex::new(());
    let visual = VISUAL.get().ok_or("unsupported")?;
    let _changing = CHANGING.lock().unwrap_or_else(PoisonError::into_inner);
    if on {
        update_settings(app, |s| s.video_capture_enabled = true);
        visual.shared.enabled.store(true, Ordering::SeqCst);
        look_for_ffmpeg(app);
    } else {
        visual.shared.enabled.store(false, Ordering::SeqCst);
        tell(Msg::Off);
        update_settings(app, |s| s.video_capture_enabled = false);
    }
    // Only now: the pill reads the stored setting when it is told.
    tell(Msg::Switched);
    crate::shortcut::follow_video_capture_switch(app, on);
    info!("Video capture: {}", if on { "on" } else { "off" });
    Ok(())
}

/// A setting the running take goes by changed.
pub fn options_changed() {
    tell(Msg::Options);
}

/// In the background, and only when a video is wanted at all.
pub fn look_for_ffmpeg(app: &AppHandle) {
    let settings = get_settings(app);
    if !enabled() || !settings.video_capture_record_video {
        return;
    }
    let app = app.clone();
    let looking = std::thread::Builder::new()
        .name("ffmpeg-check".into())
        .spawn(move || ffmpeg::check(&app));
    if let Err(e) = looking {
        warn!("Video capture: could not look for FFmpeg: {e}");
    }
}

pub fn status() -> VisualStatus {
    VISUAL
        .get()
        .map_or_else(VisualStatus::off, |visual| visual.shared.status())
}

/// Keeps the picture of a preview until the user says yes to it. `began`: before
/// the window was looked at.
pub fn previewed(preview_id: u32, frame: Frame, app: Option<String>, began: Instant) {
    tell(Msg::Previewed {
        preview_id,
        frame,
        app,
        began,
    });
}

/// The user said yes to a window. Blocks until the capture runs, or the choice
/// waits for the next take.
pub fn approve(preview_id: u32, crop: CropRect) -> Result<VisualStatus, String> {
    let (reply, answer) = mpsc::channel();
    tell(Msg::Approve {
        preview_id,
        crop,
        asked: Instant::now(),
        reply,
    });
    answer
        .recv_timeout(APPROVE_LIMIT)
        .unwrap_or_else(|_| Err("cannot_capture".into()))
}

/// Drops a choice made before a take, or stops capturing for this take.
pub fn clear_approval() {
    tell(Msg::Clear);
}

/// One picture of the window as it is now. Blocks for at most 1.5 s. Without a
/// window the main window opens on the window list.
pub fn pin(app: &AppHandle, asked: Instant) -> PinResult {
    let (reply, answer) = mpsc::channel();
    tell(Msg::Pin { asked, reply });
    let result = answer
        .recv_timeout(PIN_LIMIT)
        .unwrap_or_else(|_| PinResult::refused("no_picture"));
    if result.outcome == "choose_window" {
        // Where to go back to when the window is chosen: `leave_window_chooser`.
        let stood = crate::overlay::main_window_stands();
        crate::overlay::note_focus_before_pill();
        crate::show_main_window(app);
        let _ = app.emit_to("main", "visual-choose-window", stood);
    }
    result
}

/// The Take a picture shortcut. Returns at once: it is called on the main thread.
pub fn pin_from_shortcut(app: &AppHandle) {
    let (app, asked) = (app.clone(), Instant::now());
    std::thread::spawn(move || pin(&app, asked));
}

impl Video for VideoWriter {
    fn tick(&mut self, canvas: &Arc<Vec<u8>>, active_ms: u64) -> Result<(), VideoEnd> {
        VideoWriter::tick(self, canvas, active_ms)
    }

    fn pictures(&self) -> u64 {
        self.frames()
    }

    fn finish(self: Box<Self>, wait: Duration) -> (VideoEnd, u64) {
        VideoWriter::finish(*self, wait)
    }
}

/// Handy itself, as the session sees it.
struct World(AppHandle);

impl Outside for World {
    fn options(&self) -> Options {
        let settings = get_settings(&self.0);
        Options {
            crash_safe: settings.crash_resilient_recording,
            auto_pictures: settings.video_capture_auto_stills,
            video_fps: settings
                .video_capture_record_video
                .then_some(settings.video_capture_fps),
        }
    }

    fn open(&self, preview_id: u32) -> Result<Box<dyn WindowSource>, SourceError> {
        source::open(preview_id)
    }

    fn video_ready(&self) -> bool {
        ffmpeg::status().state == "ready"
    }

    fn start_video(&self, w: u32, h: u32, fps: u32, out: &Path) -> io::Result<Box<dyn Video>> {
        let status = ffmpeg::status();
        let (Some(program), Some(encoder)) = (status.path, status.encoder) else {
            return Err(io::ErrorKind::NotFound.into());
        };
        let writer = VideoWriter::start(Path::new(&program), &encoder, w, h, fps, out)?;
        Ok(Box::new(writer))
    }

    fn free_bytes(&self) -> u64 {
        crate::portable::resolve_app_data_dir(&self.0)
            .ok()
            .and_then(|dir| free_bytes(&dir))
            // Not known: no reason to end the video.
            .unwrap_or(u64::MAX)
    }

    fn has_recording(&self, recording: &str) -> bool {
        // An answer that fails counts as yes: then nothing is removed.
        self.0
            .try_state::<Arc<HistoryManager>>()
            .and_then(|history| history.history_has_file(recording).ok())
            .unwrap_or(true)
    }

    fn tell_status(&self, status: &VisualStatus) {
        let _ = self.0.emit("visual-status", status);
    }

    fn tell_updated(&self) {
        let _ = self.0.emit("visual-updated", ());
    }
}

/// Free space for this user on the drive that holds `dir`.
#[cfg(windows)]
fn free_bytes(dir: &Path) -> Option<u64> {
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let mut free = 0u64;
    let dir = windows::core::HSTRING::from(dir);
    unsafe { GetDiskFreeSpaceExW(&dir, Some(&mut free), None, None) }.ok()?;
    Some(free)
}

#[cfg(not(windows))]
fn free_bytes(_dir: &Path) -> Option<u64> {
    None
}
