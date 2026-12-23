//! What happens to a take, told to the parts of Handy that go along with it
//! (pausing music, pictures and video of a window).
//!
//! Telling must never cost the take anything: a send on an unbounded channel
//! does not wait, and whoever listens works on a thread of its own.

use crate::managers::audio::Legs;
use std::sync::{Mutex, OnceLock, mpsc};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// One accepted take. `seq` is the number `AudioRecordingManager::take_id()` has
/// during it; `run` tells one start of Handy from the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TakeKey {
    pub run: u64,
    pub seq: u64,
}

impl TakeKey {
    pub fn of(seq: u64) -> Self {
        static RUN: OnceLock<u64> = OnceLock::new();
        let run = *RUN.get_or_init(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64)
        });
        Self { run, seq }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakeEnd {
    Stopped,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TakeEvent {
    /// The recorder accepted the start. `legs`: what it records from.
    Accepted {
        key: TakeKey,
        legs: Option<Legs>,
        at: Instant,
    },
    Paused {
        key: TakeKey,
        at: Instant,
    },
    Resumed {
        key: TakeKey,
        at: Instant,
    },
    /// The recorder has stopped, or was told to throw the take away.
    Ended {
        key: TakeKey,
        how: TakeEnd,
        at: Instant,
    },
    /// The time in the take's file name; follows `Accepted`.
    Named {
        key: TakeKey,
        ts: u64,
        crash_safe: bool,
    },
    /// The user ended the take. Comes before the recorder stops, so nothing seen
    /// after this moment belongs to the take.
    Stopping {
        key: TakeKey,
        discard: bool,
    },
    /// History has the take under this file name.
    Saved {
        ts: u64,
        recording: String,
    },
    /// Everything about the take is done, with or without a History entry.
    Finished {
        ts: u64,
    },
}

static LISTENERS: Mutex<Vec<mpsc::Sender<TakeEvent>>> = Mutex::new(Vec::new());

/// Every event from now on, in order. Read it on a thread of your own.
pub fn subscribe() -> mpsc::Receiver<TakeEvent> {
    let (tx, rx) = mpsc::channel();
    listeners().push(tx);
    rx
}

pub fn publish(event: TakeEvent) {
    // A listener that is gone fails to receive and is forgotten.
    listeners().retain(|tx| tx.send(event.clone()).is_ok());
}

pub fn accepted(seq: u64, legs: Option<Legs>) {
    publish(TakeEvent::Accepted {
        key: TakeKey::of(seq),
        legs,
        at: Instant::now(),
    });
}

pub fn paused(seq: u64, paused: bool) {
    let (key, at) = (TakeKey::of(seq), Instant::now());
    publish(if paused {
        TakeEvent::Paused { key, at }
    } else {
        TakeEvent::Resumed { key, at }
    });
}

pub fn ended(seq: u64, how: TakeEnd) {
    publish(TakeEvent::Ended {
        key: TakeKey::of(seq),
        how,
        at: Instant::now(),
    });
}

fn listeners() -> std::sync::MutexGuard<'static, Vec<mpsc::Sender<TakeEvent>>> {
    LISTENERS.lock().unwrap_or_else(|e| e.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    // The list of listeners is shared by all tests, so each test uses file names
    // of its own and looks only at those.
    fn saved(ts: u64) -> TakeEvent {
        TakeEvent::Saved {
            ts,
            recording: format!("handy-{ts}.opus"),
        }
    }

    fn seen(rx: &mpsc::Receiver<TakeEvent>, range: std::ops::Range<u64>) -> Vec<u64> {
        rx.try_iter()
            .filter_map(|e| match e {
                TakeEvent::Saved { ts, .. } if range.contains(&ts) => Some(ts),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn events_reach_every_listener_in_the_order_they_were_published() {
        let (a, b) = (subscribe(), subscribe());
        for ts in 100..120 {
            publish(saved(ts));
        }
        let expected: Vec<u64> = (100..120).collect();
        assert_eq!(seen(&a, 100..120), expected);
        assert_eq!(seen(&b, 100..120), expected);
    }

    #[test]
    fn publishing_never_waits_for_a_reader() {
        let _never_read = subscribe();
        let started = Instant::now();
        for _ in 0..100_000 {
            publish(saved(1));
        }
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn a_listener_that_is_gone_is_forgotten_and_the_others_still_hear() {
        drop(subscribe());
        let still_here = subscribe();
        publish(saved(200));
        assert_eq!(seen(&still_here, 200..201), vec![200]);
    }

    #[test]
    fn two_takes_never_share_a_key() {
        assert_eq!(TakeKey::of(7), TakeKey::of(7));
        assert_ne!(TakeKey::of(7), TakeKey::of(8));
    }
}
