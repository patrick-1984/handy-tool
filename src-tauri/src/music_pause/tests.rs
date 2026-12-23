//! The rules of openspec `music-playback-control`, one or more tests each, against a
//! PC, a clock and players that exist only here.

use super::calls::Calls;
use super::rise::{Program, own_session, stands_at};
use super::*;
use crate::audio_toolkit::EndpointRole;
use crate::take_events::TakeEnd;
use std::path::PathBuf;
use std::sync::mpsc::{Sender, channel};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Playing,
    Paused,
    Stopped,
    Closed,
}

struct FakePlayer {
    app: &'static str,
    is: Is,
    pause_allowed: bool,
    /// It does as it is told, but whether that is confirmed in time is another matter.
    confirms_pause: bool,
    confirms_play: bool,
    /// Windows still shows it as playing for a while after a pause.
    shows_pause_late: bool,
    /// Windows cannot tell whether it is paused.
    is_changing: bool,
    /// It starts this long after Play, refuses a pause until then and cannot be stopped
    /// from starting.
    starts_after: Option<Duration>,
    starts_at: Option<Instant>,
}

struct FakePc {
    now: Instant,
    players: Vec<FakePlayer>,
    /// Program and level, one entry per sound session.
    sounds: Vec<(&'static str, f32)>,
    reachable: bool,
    /// What the players were asked, in order.
    asked: Vec<String>,
    /// How often Windows was asked anything at all.
    calls: usize,
}

impl FakePc {
    fn player(&mut self, app: &str) -> &mut FakePlayer {
        self.start_what_is_due();
        self.players.iter_mut().find(|p| p.app == app).unwrap()
    }

    fn start_what_is_due(&mut self) {
        for player in &mut self.players {
            if player.starts_at.is_some_and(|at| at <= self.now) {
                player.starts_at = None;
                player.is = Is::Playing;
            }
        }
    }

    fn sound(&mut self, app: &str) -> &mut f32 {
        &mut self.sounds.iter_mut().find(|s| s.0 == app).unwrap().1
    }

    fn own(&self, app: &str) -> Option<usize> {
        let programs: Vec<Program> = self
            .sounds
            .iter()
            .map(|(exe, _)| program(exe, None))
            .collect();
        own_session(app, &programs)
    }
}

impl Players for FakePc {
    type Id = &'static str;

    fn now(&self) -> Instant {
        self.now
    }

    fn app<'a>(id: &'a &'static str) -> &'a str {
        id
    }

    fn playing(&mut self) -> Option<Vec<&'static str>> {
        self.calls += 1;
        self.start_what_is_due();
        self.reachable.then(|| {
            self.players
                .iter()
                .filter(|p| may_pause(p.is == Is::Playing, p.pause_allowed, p.app))
                .map(|p| p.app)
                .collect()
        })
    }

    fn pause(&mut self, id: &&'static str) -> bool {
        self.calls += 1;
        self.asked.push(format!("pause {id}"));
        let player = self.player(id);
        if player.is == Is::Playing && !player.shows_pause_late {
            player.is = Is::Paused;
        }
        player.confirms_pause && player.starts_at.is_none()
    }

    fn is_paused(&mut self, id: &&'static str) -> Option<bool> {
        self.calls += 1;
        let reachable = self.reachable;
        let player = self.player(id);
        (reachable && !player.is_changing).then_some(player.is == Is::Paused)
    }

    fn play(&mut self, id: &&'static str) -> bool {
        self.calls += 1;
        self.asked.push(format!("play {id}"));
        let now = self.now;
        let player = self.player(id);
        if let Some(late) = player.starts_after {
            player.starts_at = Some(now + late);
        } else if player.confirms_play {
            player.is = Is::Playing;
        }
        player.confirms_play
    }

    fn level(&mut self, app: &str) -> Option<f32> {
        self.calls += 1;
        self.own(app).map(|at| self.sounds[at].1)
    }

    fn move_level(&mut self, app: &str, from: [f32; 2], to: f32) -> Option<bool> {
        self.calls += 1;
        let at = self.own(app)?;
        let stands = stands_at(self.sounds[at].1, from);
        if stands {
            self.sounds[at].1 = to;
        }
        Some(stands)
    }
}

/// A PC with Handy on it. Times are milliseconds since the start of the test.
struct Desk {
    pc: FakePc,
    hold: Hold<&'static str>,
    start: Instant,
    file: PathBuf,
    switched_on: bool,
}

const SPOTIFY: &str = "Spotify.exe";
const EDGE: &str = "MSEdge";
const MIC: CaptureSource = CaptureSource::Microphone;

impl Desk {
    fn new(players: &[(&'static str, Is)]) -> Self {
        let start = Instant::now();
        let file = std::env::temp_dir().join(format!("handy-music-{}.json", uuid::Uuid::new_v4()));
        Self {
            pc: FakePc {
                now: start,
                players: players
                    .iter()
                    .map(|&(app, is)| FakePlayer {
                        app,
                        is,
                        pause_allowed: true,
                        confirms_pause: true,
                        confirms_play: true,
                        shows_pause_late: false,
                        is_changing: false,
                        starts_after: None,
                        starts_at: None,
                    })
                    .collect(),
                sounds: Vec::new(),
                reachable: true,
                asked: Vec::new(),
                calls: 0,
            },
            hold: Hold::new(Levels::open(Some(file.clone()), start)),
            start,
            file,
            switched_on: true,
        }
    }

    /// Everything that is due up to `ms`.
    fn until(&mut self, ms: u64) {
        let end = self.start + Duration::from_millis(ms);
        loop {
            while self.hold.step(&mut self.pc) {}
            match self.hold.next_wake() {
                Some(at) if at <= end => self.pc.now = self.pc.now.max(at),
                _ => break,
            }
        }
        self.pc.now = end;
    }

    fn hear(&mut self, event: TakeEvent) {
        let on = self.switched_on;
        // `pause_wanted` itself is false off Windows; the rules are tested everywhere.
        self.hold.hear(event, |legs| {
            on && legs == Some(Legs::opened_for(CaptureSource::Microphone))
        });
    }

    fn take_starts(&mut self, take: u64, source: CaptureSource) {
        let (key, at) = (TakeKey::of(take), self.pc.now);
        let legs = Some(Legs::opened_for(source));
        self.hear(TakeEvent::Accepted { key, legs, at });
    }

    fn take_ends(&mut self, take: u64, how: TakeEnd) {
        let (key, at) = (TakeKey::of(take), self.pc.now);
        self.hear(TakeEvent::Ended { key, how, at });
    }

    /// A take from 0 to 5000 ms, and what happens in it at 2500 ms.
    fn take(&mut self, meanwhile: impl FnOnce(&mut FakePc)) {
        self.take_starts(1, MIC);
        self.until(2500);
        meanwhile(&mut self.pc);
        self.until(5000);
        self.take_ends(1, TakeEnd::Stopped);
    }

    /// Handy ends without another word and is started again.
    fn handy_starts_again(&mut self) {
        self.hold = Hold::new(Levels::open(Some(self.file.clone()), self.pc.now));
    }

    #[track_caller]
    fn asked(&self, expected: &[&str]) {
        assert_eq!(self.pc.asked, expected);
    }

    #[track_caller]
    fn level(&mut self, app: &str, expected: f32) {
        let level = *self.pc.sound(app);
        assert!((level - expected).abs() < 0.025, "{level} not {expected}");
    }
}

impl Drop for Desk {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
    }
}

fn program(exe: &str, app_id: Option<&str>) -> Program {
    Program {
        exe: exe.to_string(),
        app_id: app_id.map(str::to_string),
        shared: false,
    }
}

// MUS-001
#[test]
fn with_the_switch_off_windows_is_asked_nothing() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.switched_on = false;
    desk.take(|_| {});
    desk.until(20_000);
    assert_eq!(desk.pc.calls, 0);
    assert_eq!(desk.pc.player(SPOTIFY).is, Is::Playing);
}

// MUS-003
#[test]
fn switching_off_during_a_take_still_brings_the_music_back() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take_starts(1, MIC);
    desk.until(1000);
    desk.switched_on = false;
    desk.until(2000);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(4000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);

    desk.take_starts(2, MIC);
    desk.until(6000);
    desk.take_ends(2, TakeEnd::Stopped);
    desk.until(8000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-003
#[test]
fn switching_on_during_a_take_pauses_nothing_in_it() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.switched_on = false;
    desk.take_starts(1, MIC);
    desk.until(1000);
    desk.switched_on = true;
    desk.until(9000);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(12_000);
    desk.asked(&[]);
}

// MUS-005
#[test]
fn every_playing_player_is_asked_once_to_pause_and_once_to_continue() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing), (EDGE, Is::Playing)]);
    desk.take_starts(1, MIC);
    desk.until(0);
    desk.pc.asked.sort();
    desk.asked(&["pause MSEdge", "pause Spotify.exe"]);
    desk.pc.asked.clear();
    desk.until(60_000);
    desk.asked(&[]);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(70_000);
    desk.pc.asked.sort();
    desk.asked(&["play MSEdge", "play Spotify.exe"]);
}

// MUS-006: the manager needs a running app, so its source has to do.
#[test]
fn only_a_start_the_recorder_accepted_is_told_and_every_take_ends() {
    // A checkout on Windows can have CRLF.
    let source = include_str!("../managers/audio.rs").replace("\r\n", "\n");
    let source = source.as_str();
    assert_eq!(source.matches("take_events::accepted(").count(), 1);
    let (before, after) = source.split_once("take_events::accepted(").unwrap();
    let accepted_branch = before
        .rsplit_once("if rec.start(target).is_ok() {")
        .unwrap()
        .1;
    assert!(!accepted_branch.contains("return") && !accepted_branch.contains("fn "));
    let rest = after.split_once("return Ok(());").unwrap().0;
    assert!(!rest.contains("fn ") && !rest.contains("Err("));

    let body = |name: &str| {
        let body = source.split_once(name).unwrap().1;
        body.split_once("\n    }\n").unwrap().0
    };
    assert!(body("pub fn stop_recording(").contains("take_events::ended(take"));
    assert!(body("pub fn cancel_recording(").contains("take_events::ended(take"));
    assert_eq!(source.matches("take_events::ended(").count(), 2);
}

// MUS-006
#[test]
fn an_end_without_an_accepted_start_does_nothing() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(5000);
    assert_eq!(desk.pc.calls, 0);
}

// MUS-007
#[test]
fn a_player_that_was_not_playing_is_never_started() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Paused), (EDGE, Is::Stopped)]);
    desk.take(|_| {});
    desk.until(10_000);
    desk.asked(&[]);

    // Windows lists it as playing, but the user stops it before Handy has asked.
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take_starts(1, MIC);
    assert!(desk.hold.step(&mut desk.pc));
    desk.pc.player(SPOTIFY).is = Is::Stopped;
    desk.until(500);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(10_000);
    desk.asked(&["pause Spotify.exe"]);
}

// MUS-008
#[test]
fn a_player_windows_cannot_pause_is_left_alone() {
    let mut desk = Desk::new(&[("vlc.exe", Is::Playing)]);
    desk.pc.player("vlc.exe").pause_allowed = false;
    desk.pc.sounds = vec![("vlc.exe", 0.8), ("game.exe", 0.4)];
    desk.take(|_| {});
    desk.until(10_000);
    desk.asked(&[]);
    assert_eq!(desk.pc.sounds, [("vlc.exe", 0.8), ("game.exe", 0.4)]);
}

// MUS-009: another sound source is not told at all, it is the same take.
#[test]
fn a_paused_take_keeps_the_music_paused() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    let key = TakeKey::of(1);
    desk.take_starts(1, MIC);
    desk.until(2000);
    let at = desk.pc.now;
    desk.hear(TakeEvent::Paused { key, at });
    desk.until(602_000);
    let at = desk.pc.now;
    desk.hear(TakeEvent::Resumed { key, at });
    desk.until(610_000);
    desk.asked(&["pause Spotify.exe"]);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(620_000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-010, MUS-011: neither the text nor the stop sound is waited for; nothing here
// could even tell about them.
#[test]
fn music_continues_one_second_after_the_recorder_has_stopped() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take(|_| {});
    desk.until(5999);
    desk.asked(&["pause Spotify.exe"]);
    desk.until(6000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-010
#[test]
fn a_player_without_an_answer_is_asked_again_and_holds_up_no_other() {
    let mut desk = Desk::new(&[(EDGE, Is::Playing), (SPOTIFY, Is::Playing)]);
    // The first one to be asked, see the order below.
    desk.take(|pc| pc.player(EDGE).is_changing = true);
    desk.until(6000);
    let mut asked = vec!["pause Spotify.exe", "pause MSEdge", "play Spotify.exe"];
    desk.asked(&asked);
    desk.until(7000);
    desk.asked(&asked);
    desk.pc.player(EDGE).is_changing = false;
    desk.until(7250);
    asked.push("play MSEdge");
    desk.asked(&asked);
    desk.until(60_000);
    desk.asked(&asked);
}

// MUS-010
#[test]
fn a_player_that_never_answers_is_given_up_five_seconds_after_the_take() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take(|pc| pc.player(SPOTIFY).is_changing = true);
    desk.until(9999);
    assert!(desk.hold.next_wake().is_some());
    desk.until(10_000);
    assert_eq!(desk.hold.next_wake(), None);
    desk.pc.player(SPOTIFY).is_changing = false;
    desk.until(60_000);
    desk.asked(&["pause Spotify.exe"]);
}

// MUS-010, MUS-019
#[test]
fn a_new_take_ends_the_asking_and_its_end_brings_the_player_back() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take(|pc| pc.player(SPOTIFY).is_changing = true);
    desk.until(7100);
    desk.take_starts(2, MIC);
    desk.pc.player(SPOTIFY).is_changing = false;
    desk.until(20_000);
    desk.asked(&["pause Spotify.exe"]);
    desk.take_ends(2, TakeEnd::Stopped);
    desk.until(21_000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-012
#[test]
fn a_discarded_take_brings_the_music_back() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take_starts(1, MIC);
    desk.until(3000);
    desk.take_ends(1, TakeEnd::Cancelled);
    desk.until(3999);
    desk.asked(&["pause Spotify.exe"]);
    desk.until(4000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-013
#[test]
fn a_second_end_of_the_same_take_plays_nothing_twice() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take(|_| {});
    desk.until(5500);
    desk.take_ends(1, TakeEnd::Cancelled);
    desk.until(6000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
    desk.pc.player(SPOTIFY).is = Is::Paused;
    desk.take_ends(1, TakeEnd::Cancelled);
    desk.until(20_000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-014
#[test]
fn a_player_the_user_has_taken_over_during_the_take_is_left_to_the_user() {
    for now_is in [Is::Playing, Is::Stopped, Is::Closed] {
        let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
        desk.take(|pc| pc.player(SPOTIFY).is = now_is);
        desk.until(10_000);
        desk.asked(&["pause Spotify.exe"]);
        assert_eq!(desk.pc.player(SPOTIFY).is, now_is);
    }
    // Started and paused again by the user: paused, but no longer by Handy.
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take_starts(1, MIC);
    desk.until(2000);
    desk.pc.player(SPOTIFY).is = Is::Playing;
    desk.until(4000);
    desk.pc.player(SPOTIFY).is = Is::Paused;
    desk.until(6000);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(10_000);
    desk.asked(&["pause Spotify.exe"]);
}

// MUS-014: it was not the user who made it look like playing.
#[test]
fn a_player_that_shows_its_pause_late_still_continues() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.player(SPOTIFY).shows_pause_late = true;
    desk.take(|pc| pc.player(SPOTIFY).is = Is::Paused);
    desk.until(6000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-014
#[test]
fn a_player_taken_over_in_the_last_second_is_not_asked_to_play() {
    for now_is in [Is::Playing, Is::Stopped, Is::Closed] {
        let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
        desk.take(|_| {});
        desk.until(5500);
        desk.pc.player(SPOTIFY).is = now_is;
        desk.until(10_000);
        desk.asked(&["pause Spotify.exe"]);
    }
}

// MUS-015
#[test]
fn a_pause_that_was_not_confirmed_in_time_is_not_handys() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.player(SPOTIFY).confirms_pause = false;
    desk.take(|_| {});
    desk.until(10_000);
    desk.asked(&["pause Spotify.exe"]);
}

// MUS-015
#[test]
fn a_call_without_an_answer_is_given_up_and_one_that_is_too_late_is_not_made() {
    let calls = Calls::start(|| ()).unwrap();
    let (tell, hanging) = channel();
    let (release, released) = channel::<()>();
    let (made, was_made) = channel();
    let long = Duration::from_secs(60);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            calls.ask(long, move |_| {
                tell.send(()).unwrap();
                released.recv().unwrap();
            })
        });
        hanging.recv().unwrap();
        // The thread hangs in the call above, so this one gets no answer in time.
        let late = calls.ask(Duration::from_millis(50), move |_| made.send(()).is_ok());
        assert_eq!(late, None);
        release.send(()).unwrap();
    });
    let answer = calls.ask(long, |until| until > Instant::now());
    assert_eq!(answer, Some(true));
    assert!(was_made.try_recv().is_err(), "the late call was made");
}

// MUS-016
#[test]
fn a_player_at_60_percent_rises_from_silence_to_60_percent_in_a_second_and_a_half() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.sounds = vec![("game.exe", 0.9), ("spotify.EXE", 0.6)];
    desk.take(|_| {});
    desk.until(5999);
    assert_eq!(*desk.pc.sound("spotify.EXE"), 0.6);
    desk.until(6000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
    desk.level("spotify.EXE", 0.0);
    desk.until(6375);
    desk.level("spotify.EXE", 0.15);
    desk.until(6750);
    desk.level("spotify.EXE", 0.3);
    assert!(desk.file.exists());
    desk.until(7500);
    assert_eq!(desk.pc.sounds, [("game.exe", 0.9), ("spotify.EXE", 0.6)]);
    // MUS-025: the note is gone with the rise, and nothing is written any more.
    assert!(!desk.file.exists());
    let calls = desk.pc.calls;
    desk.until(60_000);
    assert_eq!(desk.pc.calls, calls);
}

// MUS-016
#[test]
fn without_a_note_of_the_level_no_level_is_touched() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.hold = Hold::new(Levels::open(None, desk.start));
    desk.pc.sounds = vec![(SPOTIFY, 0.6)];
    desk.take(|_| {});
    desk.until(6000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
}

// MUS-016
#[test]
fn a_player_that_opens_its_sound_anew_still_gets_its_level_back() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.sounds = vec![(SPOTIFY, 0.6)];
    desk.take(|_| {});
    desk.until(6200);
    let gone = std::mem::take(&mut desk.pc.sounds);
    desk.until(8000);
    desk.pc.sounds = gone;
    desk.until(8100);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
}

// MUS-017
#[test]
fn a_level_the_user_chooses_during_the_rise_stays() {
    // Below and above the level the rise has reached.
    for chosen in [0.12, 0.5] {
        let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
        desk.pc.sounds = vec![(SPOTIFY, 0.6)];
        desk.take(|_| {});
        desk.until(6750);
        *desk.pc.sound(SPOTIFY) = chosen;
        desk.until(60_000);
        assert_eq!(*desk.pc.sound(SPOTIFY), chosen);
        assert!(!desk.file.exists());
    }
}

// MUS-018
#[test]
fn a_player_that_does_not_start_gets_its_level_back_at_once() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.sounds = vec![(SPOTIFY, 0.6)];
    desk.pc.player(SPOTIFY).confirms_play = false;
    desk.take(|_| {});
    desk.until(6000);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
    assert!(!desk.file.exists());
    desk.until(60_000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-019
#[test]
fn music_stays_paused_through_a_take_that_follows_at_once() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take(|_| {});
    desk.until(5500);
    desk.take_starts(2, MIC);
    // The first take's end can be told late; it is not the end of the second.
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(9000);
    desk.asked(&["pause Spotify.exe"]);
    desk.take_ends(2, TakeEnd::Stopped);
    desk.until(9999);
    desk.asked(&["pause Spotify.exe"]);
    desk.until(10_000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-019
#[test]
fn a_player_that_starts_late_does_not_play_through_the_next_take() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.player(SPOTIFY).starts_after = Some(Duration::from_millis(700));
    desk.take(|_| {});
    desk.until(6200);
    let mut asked = vec!["pause Spotify.exe", "play Spotify.exe"];
    desk.asked(&asked);
    desk.take_starts(2, MIC);
    desk.until(6200);
    // At once, but it refuses and starts at 6700.
    asked.push("pause Spotify.exe");
    desk.asked(&asked);
    desk.until(6950);
    asked.push("pause Spotify.exe");
    desk.asked(&asked);
    assert_eq!(desk.pc.player(SPOTIFY).is, Is::Paused);
    desk.until(20_000);
    desk.asked(&asked);
    desk.take_ends(2, TakeEnd::Stopped);
    desk.until(40_000);
    asked.push("play Spotify.exe");
    desk.asked(&asked);
    assert_eq!(desk.pc.player(SPOTIFY).is, Is::Playing);
}

// MUS-019: the second take ends before Handy comes to the player.
#[test]
fn a_player_that_starts_late_is_not_forgotten_by_a_take_that_ends_at_once() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.player(SPOTIFY).starts_after = Some(Duration::from_millis(700));
    desk.take(|_| {});
    desk.until(6200);
    desk.take_starts(2, MIC);
    // It lists the players and asks none yet.
    assert!(desk.hold.step(&mut desk.pc));
    desk.take_ends(2, TakeEnd::Stopped);
    desk.take_starts(3, MIC);
    desk.until(20_000);
    assert_eq!(desk.pc.player(SPOTIFY).is, Is::Paused);
    desk.take_ends(3, TakeEnd::Stopped);
    desk.until(40_000);
    assert_eq!(desk.pc.player(SPOTIFY).is, Is::Playing);
}

// MUS-021
#[test]
fn a_player_that_starts_late_may_play_in_a_take_that_pauses_nothing() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.player(SPOTIFY).starts_after = Some(Duration::from_millis(700));
    desk.take(|_| {});
    desk.until(6200);
    desk.take_starts(2, CaptureSource::SystemAudio);
    desk.until(20_000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
    assert_eq!(desk.pc.player(SPOTIFY).is, Is::Playing);
}

// MUS-007: it was asked to continue a moment ago, but has done so.
#[test]
fn a_player_the_user_pauses_right_after_it_came_back_is_not_started_again() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take(|_| {});
    desk.until(6500);
    desk.pc.player(SPOTIFY).is = Is::Paused;
    desk.take_starts(2, MIC);
    desk.until(9000);
    desk.take_ends(2, TakeEnd::Stopped);
    desk.until(20_000);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

// MUS-020
#[test]
fn a_new_start_of_handy_plays_nothing() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take_starts(1, MIC);
    desk.until(2000);
    desk.pc.calls = 0;
    desk.handy_starts_again();
    desk.until(60_000);
    desk.asked(&["pause Spotify.exe"]);
    assert_eq!(desk.pc.calls, 0);
    assert_eq!(desk.pc.player(SPOTIFY).is, Is::Paused);
}

// MUS-021, MUS-022
#[test]
fn only_a_take_from_the_microphone_alone_on_windows_pauses_music() {
    let mic = Some(Legs::opened_for(CaptureSource::Microphone));
    assert_eq!(pause_wanted(true, mic), cfg!(windows));
    assert!(!pause_wanted(false, mic));
    assert!(!pause_wanted(true, None));
    for source in [
        CaptureSource::SystemAudio,
        CaptureSource::MicrophoneAndSystemAudio,
    ] {
        assert!(!pause_wanted(true, Some(Legs::opened_for(source))));
    }
    assert_eq!(
        Legs::opened_for(CaptureSource::Microphone).master,
        EndpointRole::Capture
    );
}

// MUS-021
#[test]
fn a_take_that_records_the_computers_sound_asks_nothing() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.take_starts(1, CaptureSource::MicrophoneAndSystemAudio);
    desk.until(5000);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(10_000);
    assert_eq!(desk.pc.calls, 0);
}

// MUS-023
#[test]
fn calling_apps_and_phone_link_are_never_asked() {
    for app in [
        "MSTeams_8wekyb3d8bbwe!MSTeams",
        "com.squirrel.Teams.Teams",
        "zoom.us.Zoom Video Meetings",
        "Zoom.exe",
        "Microsoft.SkypeApp_kzf8qxf38zg5c!App",
        "CiscoCollabHost.exe",
        "Cisco.Webex",
        "com.squirrel.slack.slack",
        "com.squirrel.Discord.Discord",
        "5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App",
        "Telegram.exe",
        "org.whispersystems.signal-desktop",
        "Microsoft.YourPhone_8wekyb3d8bbwe!App",
    ] {
        assert!(!may_pause(true, true, app), "{app}");
    }
    for app in [SPOTIFY, EDGE, "Chrome", "308046B0AF4A39CB"] {
        assert!(may_pause(true, true, app), "{app}");
        assert!(!may_pause(false, true, app) && !may_pause(true, false, app));
    }
}

// MUS-024
#[test]
fn players_that_cannot_be_reached_are_asked_nothing() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.reachable = false;
    desk.take_starts(1, MIC);
    desk.until(5000);
    // Back again, but that take has had its chance.
    desk.pc.reachable = true;
    desk.until(8000);
    desk.take_ends(1, TakeEnd::Stopped);
    desk.until(20_000);
    desk.asked(&[]);
}

/// A media service that takes as long as the test wants.
struct SlowPc {
    listing: Sender<()>,
    release: Receiver<()>,
    asked: Sender<&'static str>,
}

impl Players for SlowPc {
    type Id = ();
    fn now(&self) -> Instant {
        Instant::now()
    }
    fn app(_: &()) -> &str {
        SPOTIFY
    }
    fn playing(&mut self) -> Option<Vec<()>> {
        self.listing.send(()).unwrap();
        self.release.recv().unwrap();
        Some(vec![()])
    }
    fn pause(&mut self, _: &()) -> bool {
        self.asked.send("pause").is_ok()
    }
    fn is_paused(&mut self, _: &()) -> Option<bool> {
        Some(true)
    }
    fn play(&mut self, _: &()) -> bool {
        self.asked.send("play").is_ok()
    }
    fn level(&mut self, _: &str) -> Option<f32> {
        None
    }
    fn move_level(&mut self, _: &str, _: [f32; 2], _: f32) -> Option<bool> {
        None
    }
}

// MUS-024, and MUS-010 in real time.
#[test]
fn a_slow_media_service_pauses_nothing_after_the_take_has_ended() {
    let (listing, is_listing) = channel();
    let (release, released) = channel();
    let (asked, was_asked) = channel();
    let (events, takes) = channel();
    let players = SlowPc {
        listing,
        release: released,
        asked,
    };
    let worker = std::thread::spawn(move || {
        let hold = Hold::new(Levels::open(None, Instant::now()));
        work(&takes, |_| true, hold, players);
    });
    let accepted = |seq| TakeEvent::Accepted {
        key: TakeKey::of(seq),
        legs: None,
        at: Instant::now(),
    };
    let ended = |seq| TakeEvent::Ended {
        key: TakeKey::of(seq),
        how: TakeEnd::Stopped,
        at: Instant::now(),
    };
    events.send(accepted(1)).unwrap();
    is_listing.recv().unwrap();
    events.send(ended(1)).unwrap();
    release.send(()).unwrap();
    let a_while = Duration::from_millis(300);
    assert!(was_asked.recv_timeout(a_while).is_err());

    // The next take finds the service well.
    events.send(accepted(2)).unwrap();
    release.send(()).unwrap();
    is_listing.recv().unwrap();
    assert_eq!(was_asked.recv(), Ok("pause"));
    let stopped = Instant::now();
    events.send(ended(2)).unwrap();
    assert_eq!(was_asked.recv(), Ok("play"));
    assert!(stopped.elapsed() >= RESUME_DELAY);
    drop(events);
    worker.join().unwrap();
    assert!(was_asked.recv().is_err(), "asked more than once");
}

// MUS-026
#[test]
fn a_browser_or_an_unclear_player_continues_at_its_own_level() {
    let one = |exe| program(exe, None);
    let packaged = "Microsoft.ZuneMusic_8wekyb3d8bbwe!Microsoft.ZuneMusic";
    assert_eq!(
        own_session("spotify.EXE", &[one("game.exe"), one("Spotify.exe")]),
        Some(1)
    );
    assert_eq!(
        own_session(
            &packaged.to_uppercase(),
            &[program("Microsoft.Media.Player.exe", Some(packaged))]
        ),
        Some(0)
    );
    // None, two, one that several processes share, and browsers.
    assert_eq!(own_session("Spotify.exe", &[one("game.exe")]), None);
    assert_eq!(own_session("Spotify", &[one("Spotify.exe")]), None);
    assert_eq!(own_session("", &[one("Spotify.exe")]), None);
    assert_eq!(
        own_session("Spotify.exe", &[one("Spotify.exe"), one("spotify.exe")]),
        None
    );
    let shared = Program {
        shared: true,
        ..one("Spotify.exe")
    };
    assert_eq!(own_session("Spotify.exe", &[shared]), None);
    for browser in ["firefox.exe", "msedge.exe", "Chrome.exe"] {
        assert_eq!(own_session(browser, &[one(browser)]), None);
    }
    let store = "Mozilla.Firefox_n80bbvh6b1yt2!App";
    assert_eq!(
        own_session(store, &[program("firefox.exe", Some(store))]),
        None
    );

    for sounds in [
        vec![],
        vec![("firefox.exe", 0.6)],
        vec![("firefox.exe", 0.6), ("firefox.exe", 0.7)],
    ] {
        let mut desk = Desk::new(&[("firefox.exe", Is::Playing)]);
        desk.pc.sounds = sounds.clone();
        desk.take(|_| {});
        desk.until(6000);
        desk.asked(&["pause firefox.exe", "play firefox.exe"]);
        assert_eq!(desk.pc.sounds, sounds);
        assert!(!desk.file.exists());
    }
}

// MUS-027
#[test]
fn a_level_left_by_a_crash_is_put_back_at_the_next_start() {
    let crash = |ms| {
        let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
        desk.pc.sounds = vec![(SPOTIFY, 0.6)];
        desk.take(|_| {});
        desk.until(ms);
        assert!(*desk.pc.sound(SPOTIFY) < 0.5);
        desk.pc.asked.clear();
        desk.handy_starts_again();
        desk
    };
    for ms in [6000, 6010, 6500, 7000] {
        let mut desk = crash(ms);
        desk.until(ms + 1);
        assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
        assert!(!desk.file.exists());
        desk.asked(&[]);
    }
    // Changed meanwhile: left alone.
    let mut desk = crash(7000);
    *desk.pc.sound(SPOTIFY) = 0.25;
    desk.until(60_000);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.25);
    assert!(!desk.file.exists());
    desk.asked(&[]);
}

// MUS-027
#[test]
fn a_crash_between_the_note_and_the_call_is_put_back_too() {
    for stands in [0.2, 0.22] {
        let mut desk = Desk::new(&[]);
        std::fs::write(
            &desk.file,
            r#"[{"program":"Spotify.exe","level":0.6,"from":0.2,"to":0.22}]"#,
        )
        .unwrap();
        desk.pc.sounds = vec![(SPOTIFY, stands)];
        desk.handy_starts_again();
        desk.until(0);
        assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
        assert!(!desk.file.exists());
    }
}

// MUS-027, MUS-028
#[test]
fn a_level_that_could_not_be_put_back_is_not_taken_for_the_former_one() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.sounds = vec![(SPOTIFY, 0.6)];
    desk.take(|_| {});
    desk.until(6750);
    // Handy is started again while the player is closed, and gives up looking for it.
    let closed = std::mem::take(&mut desk.pc.sounds);
    desk.handy_starts_again();
    desk.until(20_000);
    assert!(desk.file.exists());
    assert_eq!(desk.hold.next_wake(), None);

    // The next take looks for it once more; it is opened only after that.
    desk.take_starts(2, MIC);
    desk.until(24_000);
    assert!(desk.file.exists());
    desk.pc.sounds = closed;
    desk.until(25_000);
    desk.take_ends(2, TakeEnd::Stopped);
    desk.until(26_750);
    desk.level(SPOTIFY, 0.3);
    desk.until(27_500);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
    assert!(!desk.file.exists());
}

// MUS-027
#[test]
fn a_level_that_could_not_be_put_back_is_put_back_when_the_player_is_heard_again() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    std::fs::write(
        &desk.file,
        r#"[{"program":"Spotify.exe","level":0.6,"from":0.2,"to":0.22}]"#,
    )
    .unwrap();
    desk.handy_starts_again();
    // It opens its sound only once it plays.
    desk.take(|_| {});
    desk.until(6500);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
    desk.pc.sounds = vec![(SPOTIFY, 0.22)];
    desk.until(6600);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
    assert!(!desk.file.exists());
}

// MUS-027
#[test]
fn a_level_is_put_back_at_the_next_take_when_its_player_was_opened_after_handy() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Closed)]);
    std::fs::write(
        &desk.file,
        r#"[{"program":"Spotify.exe","level":0.6,"from":0.2,"to":0.22}]"#,
    )
    .unwrap();
    desk.handy_starts_again();
    desk.until(10_000);
    assert_eq!(desk.hold.next_wake(), None);
    assert!(desk.file.exists());

    desk.pc.player(SPOTIFY).is = Is::Playing;
    desk.pc.sounds = vec![(SPOTIFY, 0.22)];
    desk.take_starts(1, MIC);
    desk.until(10_299);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.22);
    desk.until(10_300);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
    assert!(!desk.file.exists());
}

// MUS-028
#[test]
fn a_take_during_the_rise_pauses_first_and_later_rises_to_the_former_level() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.sounds = vec![(SPOTIFY, 0.6)];
    desk.take(|_| {});
    desk.until(6750);
    desk.pc.asked.clear();
    desk.take_starts(2, MIC);
    desk.until(6760);
    desk.asked(&["pause Spotify.exe"]);
    desk.level(SPOTIFY, 0.3);
    desk.until(7200);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
    assert!(!desk.file.exists());

    desk.until(9000);
    desk.take_ends(2, TakeEnd::Stopped);
    desk.until(10_750);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
    desk.level(SPOTIFY, 0.3);
    desk.until(11_500);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
}

// MUS-028
#[test]
fn a_take_that_pauses_nothing_lets_the_rise_finish() {
    let mut desk = Desk::new(&[(SPOTIFY, Is::Playing)]);
    desk.pc.sounds = vec![(SPOTIFY, 0.6)];
    desk.take(|_| {});
    desk.until(6750);
    desk.take_starts(2, CaptureSource::SystemAudio);
    desk.until(7100);
    desk.level(SPOTIFY, 0.44);
    desk.until(7500);
    assert_eq!(*desk.pc.sound(SPOTIFY), 0.6);
    desk.asked(&["pause Spotify.exe", "play Spotify.exe"]);
}

/// The new files without their tests and comments.
fn sources() -> Vec<(&'static str, String)> {
    [
        ("take_events.rs", include_str!("../take_events.rs")),
        ("music_pause.rs", include_str!("../music_pause.rs")),
        ("calls.rs", include_str!("calls.rs")),
        ("players.rs", include_str!("players.rs")),
        ("rise.rs", include_str!("rise.rs")),
    ]
    .map(|(name, source)| {
        // A checkout on Windows can have CRLF.
        let source = source.replace("\r\n", "\n");
        let code = source.split("#[cfg(test)]\nmod tests {").next().unwrap();
        assert!(code.contains("impl "), "{name}: cut in the wrong place");
        let lines = code.lines().map(|l| l.split("//").next().unwrap());
        (name, lines.collect::<Vec<_>>().join("\n"))
    })
    .into()
}

// Release builds end the whole app on a panic, also in the middle of a take.
#[test]
fn the_new_files_cannot_panic() {
    let forbidden = regex::Regex::new(
        r"\.unwrap\(\)|\.expect\(|panic!|unreachable!|todo!|unimplemented!|assert\w*!|thread::spawn\(|swap_remove|\.remove\(|[\w)\]?]\[",
    )
    .unwrap();
    for (name, code) in sources() {
        let found: Vec<_> = forbidden.find_iter(&code).map(|m| m.as_str()).collect();
        assert!(found.is_empty(), "{name}: {found:?}");
    }
}

// MUS-024, MUS-025
#[test]
fn no_call_waits_without_end_and_nothing_but_counts_is_logged() {
    let log = regex::Regex::new(r"(?s)\b(?:info|warn|error|debug|trace)!\((.*?)\);").unwrap();
    for (name, code) in sources() {
        for never in ["MediaProperties", ".get()", "keybd", "SendInput", "SetMute"] {
            assert!(!code.contains(never), "{name}: {never}");
        }
        for line in log.captures_iter(&code) {
            let text = &line[1];
            let counts = text.contains("self.paused") || text.contains("self.continued");
            let fixed = ["could not be reached", "could not start: {e}"];
            assert!(
                counts || fixed.iter().any(|f| text.contains(f)),
                "{name}: {text}"
            );
            assert!(!text.contains("app") && !text.contains("program"), "{text}");
        }
    }
}
