//! The soft return: a player with one sound session of its own starts silent and is
//! back at its level after 1.5 seconds.
//!
//! Windows keeps that level per program, also across restarts, so a crash halfway
//! would leave the player quiet for good. Every level is therefore noted in a small
//! file before it is set, and the next start of Handy puts the former one back, or the
//! next take that pauses music if the program was not running then.

use super::Players;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const RISE: Duration = Duration::from_millis(1500);
const TICK: Duration = Duration::from_millis(50);
/// How long a level that is due is still put back when its program cannot be found. A
/// player can open its sound anew when it continues.
const GIVE_UP: Duration = Duration::from_secs(2);

/// Programs whose one sound session can also carry a call in another tab.
const BROWSERS: &[&str] = &[
    "arc.exe",
    "brave.exe",
    "browser.exe",
    "chrome.exe",
    "chromium.exe",
    "comet.exe",
    "duckduckgo.exe",
    "firefox.exe",
    "floorp.exe",
    "iexplore.exe",
    "librewolf.exe",
    "msedge.exe",
    "msedgewebview2.exe",
    "opera.exe",
    "thorium.exe",
    "vivaldi.exe",
    "waterfox.exe",
    "whale.exe",
    "zen.exe",
];

/// The program behind a sound session.
pub(super) struct Program {
    pub exe: String,
    /// Packaged apps only.
    pub app_id: Option<String>,
    /// The session belongs to more than one process.
    pub shared: bool,
}

/// Which of `sessions` belongs to the player listed as `app`: the only one whose exe
/// name or app id is the same. None for a browser and whenever it is not clear.
pub(super) fn own_session(app: &str, sessions: &[Program]) -> Option<usize> {
    let app = app.to_lowercase();
    let mut own = sessions.iter().enumerate().filter(|(_, program)| {
        program.exe.to_lowercase() == app
            || program
                .app_id
                .as_ref()
                .is_some_and(|id| id.to_lowercase() == app)
    });
    let (at, program) = own.next()?;
    let unclear = own.next().is_some()
        || program.shared
        || BROWSERS.contains(&program.exe.to_lowercase().as_str());
    (!unclear).then_some(at)
}

/// Whether `level` is still one of `noted`. One step in the volume mixer is 0.01.
pub(super) fn stands_at(level: f32, noted: [f32; 2]) -> bool {
    noted.iter().any(|at| (level - at).abs() < 0.005)
}

/// A program Handy has lowered and not put back yet.
#[derive(Serialize, Deserialize)]
struct Lowered {
    program: String,
    /// Its level before.
    level: f32,
    /// Where Handy has set it and where it sets it next. Both, because Handy can end
    /// between the note and the call; they are equal once the call was answered.
    from: f32,
    to: f32,
    /// When it is to be back at `level`. None before it plays and once given up; the
    /// next take, rise of the program or start of Handy then puts it right.
    #[serde(skip)]
    back_at: Option<Instant>,
}

impl Lowered {
    fn is(&self, app: &str) -> bool {
        self.program.to_lowercase() == app.to_lowercase()
    }

    fn level_at(&self, back_at: Instant, now: Instant) -> f32 {
        let left = back_at.saturating_duration_since(now).as_secs_f32() / RISE.as_secs_f32();
        self.level * (1.0 - left).max(0.0)
    }
}

pub(super) struct Levels {
    file: Option<PathBuf>,
    lowered: Vec<Lowered>,
    next: Instant,
}

impl Levels {
    /// What a former run could not put back is due at once. Without a file nothing is.
    pub fn open(file: Option<PathBuf>, now: Instant) -> Self {
        let mut lowered: Vec<Lowered> = file
            .as_ref()
            .and_then(|file| std::fs::read(file).ok())
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default();
        for one in &mut lowered {
            one.back_at = Some(now);
        }
        Self {
            file,
            lowered,
            next: now,
        }
    }

    /// Sets `app` to silence and remembers its level. False when it has no level of its
    /// own to raise: it then continues as it is.
    pub fn lower<P: Players>(&mut self, app: &str, players: &mut P) -> bool {
        let Some(stands) = players.level(app) else {
            // Quiet since a rise that could not end? It gets its level once it is heard.
            self.put_back(app, players.now());
            return false;
        };
        let known = self.lowered.iter().find(|one| one.is(app));
        if known.is_some_and(|one| one.back_at.is_some()) {
            // On its way back already, for another player of the same program.
            return false;
        }
        // A level that could not be put back is not the program's own.
        let level = known
            .filter(|one| stands_at(stands, [one.from, one.to]))
            .map_or(stands, |one| one.level);
        self.lowered.retain(|one| !one.is(app));
        self.lowered.push(Lowered {
            program: app.to_string(),
            level,
            from: stands,
            to: 0.0,
            back_at: None,
        });
        // Not noted, not touched.
        let moved = if self.save() {
            players.move_level(app, [stands, stands], 0.0)
        } else {
            Some(false)
        };
        match (moved, self.lowered.last_mut()) {
            (Some(true), Some(one)) => {
                one.from = 0.0;
                true
            }
            (None, _) => {
                self.put_back(app, players.now());
                false
            }
            _ => {
                self.lowered.pop();
                self.save();
                false
            }
        }
    }

    /// `app` plays: raise it from now on.
    pub fn rise(&mut self, app: &str, now: Instant) {
        self.due(app, now + RISE, now);
    }

    /// `app` does not play: give it its level back at once.
    pub fn put_back(&mut self, app: &str, now: Instant) {
        self.due(app, now, now);
    }

    fn due(&mut self, app: &str, back_at: Instant, now: Instant) {
        for one in self.lowered.iter_mut().filter(|one| one.is(app)) {
            one.back_at = Some(back_at);
        }
        self.next = now;
    }

    /// A new take pauses the players: what is rising waits as it is until `at` and then
    /// gets its full level. What was given up is tried again: its program may run now.
    pub fn end_rises(&mut self, at: Instant) {
        for one in &mut self.lowered {
            one.back_at = Some(at);
        }
        self.next = at;
    }

    pub fn next_wake(&self) -> Option<Instant> {
        let due = self.lowered.iter().any(|one| one.back_at.is_some());
        due.then_some(self.next)
    }

    /// Raises everything that is due by one step. False when nothing is.
    pub fn step<P: Players>(&mut self, players: &mut P) -> bool {
        let now = players.now();
        if self.next_wake().is_none_or(|at| at > now) {
            return false;
        }
        self.next = now + TICK;
        for one in &mut self.lowered {
            // A step without an answer is repeated before the next one, so that the
            // two noted levels stay the only ones it can stand at.
            if let (Some(back_at), true) = (one.back_at, one.from == one.to) {
                one.to = one.level_at(back_at, now);
            }
        }
        let noted = self.save();
        let before = self.lowered.len();
        self.lowered.retain_mut(|one| {
            let Some(back_at) = one.back_at else {
                return true;
            };
            let full = now >= back_at;
            if !noted && !full {
                return true;
            }
            let to = if full { one.level } else { one.to };
            match players.move_level(&one.program, [one.from, one.to], to) {
                Some(true) => one.from = to,
                // The user has chosen another level.
                Some(false) => return false,
                None if now > back_at + GIVE_UP => {
                    one.back_at = None;
                    return true;
                }
                None => return true,
            }
            !full
        });
        if self.lowered.len() != before {
            self.save();
        }
        true
    }

    /// Notes what is lowered; without anything lowered the file goes. False when it
    /// could not be noted.
    fn save(&self) -> bool {
        let Some(file) = &self.file else {
            return false;
        };
        // Written beside and moved over it: a crash must not leave half a note.
        let new = file.with_extension("json.tmp");
        if self.lowered.is_empty() {
            let _ = std::fs::remove_file(&new);
            let _ = std::fs::remove_file(file);
            return true;
        }
        serde_json::to_string(&self.lowered).is_ok_and(|text| std::fs::write(&new, text).is_ok())
            && std::fs::rename(&new, file).is_ok()
    }
}
