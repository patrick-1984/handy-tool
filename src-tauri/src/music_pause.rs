//! Pause Music While Recording (Windows): pauses what is playing when a take from
//! the microphone alone starts, and lets it continue one second after its end.
//!
//! - Off by default, and with the switch off Windows is asked nothing.
//! - Explicit Pause and Play to the players Windows lists, never a media key. Play
//!   only for a player Handy paused itself and that is still paused.
//! - Works beside the recording: it hears of a take through `take_events` on a
//!   thread of its own, so a slow or missing media service costs no take anything.
//! - Nothing is done when Handy closes: paused music stays paused.
//!
//! This file holds the rules, `players.rs` the calls to Windows, `rise.rs` the soft
//! return.

// The rules are driven by the Windows worker; elsewhere only their tests run.
#![cfg_attr(not(windows), allow(dead_code))]

mod calls;
#[cfg(windows)]
mod players;
mod rise;
#[cfg(test)]
mod tests;

use crate::managers::audio::Legs;
use crate::settings::{self, CaptureSource};
use crate::take_events::{TakeEvent, TakeKey};
use log::{info, warn};
use rise::Levels;
use std::sync::mpsc::{Receiver, RecvTimeoutError, TryRecvError};
use std::time::{Duration, Instant};
use tauri::AppHandle;

/// From the end of a take until its music continues: the bundled stop sounds last up
/// to 0.8 seconds.
const RESUME_DELAY: Duration = Duration::from_secs(1);
/// How often a take looks whether the user has taken over a player it paused.
const CHECK_EVERY: Duration = Duration::from_secs(1);
/// From the start of a take until a level it found rising is put back: a player goes
/// quiet a moment after it has confirmed the pause.
const QUIET_AFTER: Duration = Duration::from_millis(300);
/// From the end of a take, how long a player that cannot be told to be paused is asked
/// about again.
const ASK_FOR: Duration = Duration::from_secs(5);
/// How long after Play a player can still be about to start.
const MAY_START_FOR: Duration = Duration::from_secs(3);
/// How often either of them is looked at.
const LOOK_AGAIN_EVERY: Duration = Duration::from_millis(250);

/// Calling apps and Phone Link, as parts of the ids Windows lists them under. A call
/// must never be paused, nor continued.
const CALLING_APPS: &[&str] = &[
    "teams",
    "zoom",
    "skype",
    "webex",
    "ciscocollab",
    "slack",
    "discord",
    "whatsapp",
    "telegram",
    "signal",
    "yourphone",
    "phonelink",
];

/// The players of this PC. Every call comes back within a time limit.
trait Players {
    type Id;
    fn now(&self) -> Instant;
    /// The id Windows lists the player's app under. Never for the log: that of a web
    /// page can hold its address.
    fn app(id: &Self::Id) -> &str;
    /// The players that may be paused now; None when Windows could not be reached.
    fn playing(&mut self) -> Option<Vec<Self::Id>>;
    /// True only for a confirmation in time.
    fn pause(&mut self, id: &Self::Id) -> bool;
    /// None when it cannot be told.
    fn is_paused(&mut self, id: &Self::Id) -> Option<bool>;
    /// True only for a confirmation in time.
    fn play(&mut self, id: &Self::Id) -> bool;
    /// The level of the one sound session that belongs to `app`; None when there is
    /// none, more than one, or `app` is a browser.
    fn level(&mut self, app: &str) -> Option<f32>;
    /// Sets that level if it stands at one of `from`. Some(false): it stands
    /// elsewhere and was left alone. None: no such session, or no answer.
    fn move_level(&mut self, app: &str, from: [f32; 2], to: f32) -> Option<bool>;
}

/// Whether a take pauses players: with the switch on, on Windows, and only when it
/// records the microphone alone. Otherwise the sound being recorded would be paused.
fn pause_wanted(switched_on: bool, legs: Option<Legs>) -> bool {
    cfg!(windows) && switched_on && legs == Some(Legs::opened_for(CaptureSource::Microphone))
}

/// Whether a listed session may be asked to pause. That it allows Play is not needed:
/// a browser page reports Play as not allowed while it plays.
fn may_pause(playing: bool, pause_allowed: bool, app: &str) -> bool {
    let app = app.to_lowercase();
    playing && pause_allowed && !CALLING_APPS.iter().any(|calls| app.contains(calls))
}

/// A player Handy paused.
struct Held<I> {
    id: I,
    /// Windows has shown it as paused, so if it no longer does, the user started or
    /// stopped it.
    seen_paused: bool,
    /// When Handy asked it to continue. It stays held until it is seen to do so.
    asked_at: Option<Instant>,
}

impl<I> Held<I> {
    fn new(id: I) -> Self {
        Self {
            id,
            seen_paused: false,
            asked_at: None,
        }
    }

    /// Whether the Play that Handy asked for can still take effect.
    fn may_start(&self, now: Instant) -> bool {
        self.asked_at.is_some_and(|at| now < at + MAY_START_FOR)
    }
}

/// What Handy has paused, and what is still to be done about it.
struct Hold<I> {
    take: Option<TakeKey>,
    /// The take has just started: find out what is playing.
    list: bool,
    to_pause: Vec<Held<I>>,
    held: Vec<Held<I>>,
    /// Held as well, but looked at only after all others: no answer or not started yet.
    again: Vec<Held<I>>,
    /// When the last take ended.
    ended_at: Option<Instant>,
    resume_at: Option<Instant>,
    check_at: Option<Instant>,
    levels: Levels,
    // For the log.
    found: usize,
    paused: usize,
    continued: usize,
}

impl<I> Hold<I> {
    fn new(levels: Levels) -> Self {
        Self {
            take: None,
            list: false,
            to_pause: Vec::new(),
            held: Vec::new(),
            again: Vec::new(),
            ended_at: None,
            resume_at: None,
            check_at: None,
            levels,
            found: 0,
            paused: 0,
            continued: 0,
        }
    }

    /// Nothing more is paused for this take. A player that is about to start because
    /// Handy asked for it stays held, or it would play into the next one.
    fn stop_pausing(&mut self) {
        let starting = self
            .to_pause
            .drain(..)
            .filter(|held| held.asked_at.is_some());
        self.held.extend(starting);
    }

    /// `wanted` is asked at the start of a take only, which settles it for the take.
    fn hear(&mut self, event: TakeEvent, wanted: impl Fn(Option<Legs>) -> bool) {
        match event {
            TakeEvent::Accepted { key, legs, at } => {
                self.log_paused();
                self.log_continued();
                self.take = Some(key);
                // What the last take paused stays paused until this one has ended.
                self.resume_at = None;
                self.held.append(&mut self.again);
                self.stop_pausing();
                self.list = wanted(legs);
                if self.list {
                    self.levels.end_rises(at + QUIET_AFTER);
                } else {
                    // What was asked to continue may do so in a take that pauses nothing.
                    self.held.retain(|held| held.asked_at <= self.ended_at);
                }
            }
            // An end that arrives after the next start is not the end of that take.
            TakeEvent::Ended { key, at, .. } if self.take == Some(key) => {
                self.take = None;
                self.list = false;
                self.stop_pausing();
                self.log_paused();
                self.ended_at = Some(at);
                self.resume_at = Some(at + RESUME_DELAY);
            }
            // A take that is paused is still the same take.
            _ => {}
        }
    }

    /// Does the next thing that is due, for one player only, so that what happens to
    /// the take meanwhile is heard before the next one. False when nothing is due.
    fn step<P: Players<Id = I>>(&mut self, players: &mut P) -> bool {
        let now = players.now();
        if self.list {
            self.list = false;
            // Held since the last take but started by the user: listed below again.
            self.held
                .retain(|held| players.is_paused(&held.id) != Some(false));
            // Asked to continue but not playing yet, so Windows does not list it below.
            let starting = self.held.extract_if(.., |held| held.may_start(now));
            self.to_pause = starting.collect();
            match players.playing() {
                Some(playing) => self.to_pause.extend(playing.into_iter().map(Held::new)),
                None => warn!("Music: players could not be reached"),
            }
            self.found = self.to_pause.len();
            return true;
        }
        if let Some(held) = self.to_pause.pop() {
            let paused = players.pause(&held.id);
            self.paused += usize::from(paused);
            // One that is about to start can refuse and start all the same: watched below.
            if paused || held.asked_at.is_some() {
                self.held.push(held);
            }
            if self.to_pause.is_empty() {
                self.log_paused();
            }
            return true;
        }
        if self.levels.step(players) {
            return true;
        }
        if self.take.is_some() {
            if self.held.is_empty() || self.check_at.is_some_and(|at| at > now) {
                return false;
            }
            self.held.retain_mut(|held| {
                let paused = players.is_paused(&held.id);
                if held.may_start(now) {
                    if paused != Some(false) {
                        return true;
                    }
                    // It was Handy that started it, not the user.
                    held.asked_at = None;
                    return players.pause(&held.id);
                }
                held.seen_paused |= paused == Some(true);
                paused != Some(false) || !held.seen_paused
            });
            let starting = self.held.iter().any(|held| held.may_start(now));
            let wait = if starting {
                LOOK_AGAIN_EVERY
            } else {
                CHECK_EVERY
            };
            self.check_at = Some(now + wait);
            return true;
        }
        if self.resume_at.is_none_or(|at| at > now) {
            return false;
        }
        if let Some(mut held) = self.held.pop() {
            // Since the take has ended, so not a second time.
            let asked = held.asked_at > self.ended_at;
            let in_time = if asked {
                held.may_start(now)
            } else {
                self.ended_at.is_some_and(|at| now < at + ASK_FOR)
            };
            match players.is_paused(&held.id) {
                // It plays, or the user has stopped or closed it.
                Some(false) => {}
                Some(true) if !asked => {
                    self.continued += 1;
                    self.play(&held.id, players);
                    held.asked_at = Some(players.now());
                    self.again.push(held);
                }
                _ if in_time => self.again.push(held),
                _ if asked => {}
                _ => warn!("Music: a player could not be reached"),
            }
            return true;
        }
        std::mem::swap(&mut self.held, &mut self.again);
        self.resume_at = (!self.held.is_empty()).then(|| now + LOOK_AGAIN_EVERY);
        self.log_continued();
        true
    }

    fn play<P: Players<Id = I>>(&mut self, id: &I, players: &mut P) {
        let app = P::app(id);
        let lowered = self.levels.lower(app, players);
        let plays = players.play(id);
        if lowered && plays {
            self.levels.rise(app, players.now());
        } else if lowered {
            self.levels.put_back(app, players.now());
        }
    }

    /// When `step` has something to do again, unless a take starts or ends first.
    fn next_wake(&self) -> Option<Instant> {
        let own = if self.take.is_none() {
            self.resume_at
        } else if self.held.is_empty() {
            None
        } else {
            self.check_at
        };
        own.into_iter().chain(self.levels.next_wake()).min()
    }

    fn log_paused(&mut self) {
        if self.found > 0 {
            info!("Music: paused {} of {} player(s)", self.paused, self.found);
        }
        self.found = 0;
        self.paused = 0;
    }

    fn log_continued(&mut self) {
        if self.continued > 0 {
            info!("Music: asked {} player(s) to continue", self.continued);
        }
        self.continued = 0;
    }
}

/// Follows the takes until nobody publishes them any more.
fn work<P: Players>(
    events: &Receiver<TakeEvent>,
    wanted: impl Fn(Option<Legs>) -> bool,
    mut hold: Hold<P::Id>,
    mut players: P,
) {
    loop {
        // First everything that has happened: a slow player can have cost seconds.
        loop {
            match events.try_recv() {
                Ok(event) => hold.hear(event, &wanted),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        if hold.step(&mut players) {
            continue;
        }
        let event = match hold.next_wake() {
            Some(at) => events.recv_timeout(at.saturating_duration_since(players.now())),
            None => events.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        match event {
            Ok(event) => hold.hear(event, &wanted),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}

/// Starts following the takes. Does nothing on macOS and Linux.
pub fn start(app: &AppHandle) {
    #[cfg(windows)]
    {
        let app = app.clone();
        let events = crate::take_events::subscribe();
        let worker = move || {
            let wanted = |legs| {
                let settings = settings::get_settings(&app);
                pause_wanted(settings.pause_music_while_recording, legs)
            };
            let file = crate::portable::resolve_app_data_dir(&app)
                .ok()
                .map(|dir| dir.join("music-levels.json"));
            let levels = Levels::open(file, Instant::now());
            work(
                &events,
                wanted,
                Hold::new(levels),
                players::WindowsPlayers::default(),
            );
        };
        if let Err(e) = std::thread::Builder::new()
            .name("music-pause".into())
            .spawn(worker)
        {
            warn!("Music: could not start: {e}");
        }
    }
    #[cfg(not(windows))]
    let _ = app;
}

#[tauri::command]
#[specta::specta]
pub fn change_pause_music_while_recording_setting(
    app: AppHandle,
    enabled: bool,
) -> Result<(), String> {
    settings::update_settings(&app, |settings| {
        settings.pause_music_while_recording = enabled;
    });
    Ok(())
}
