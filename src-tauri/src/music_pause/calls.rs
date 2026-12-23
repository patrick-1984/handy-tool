//! Calls that can hang, made with a time limit.
//!
//! Many calls to Windows answer only when they are done. They are made on a thread of
//! their own, and whoever asks waits no longer than the limit.

use std::sync::mpsc;
use std::time::{Duration, Instant};

type Call = Box<dyn FnOnce() + Send>;

pub(super) struct Calls(mpsc::Sender<Call>);

impl Calls {
    /// `prepare` runs on the new thread; what it returns lives as long as the thread.
    pub fn start<G: 'static>(prepare: fn() -> G) -> Option<Self> {
        let (tx, rx) = mpsc::channel::<Call>();
        std::thread::Builder::new()
            .name("music-calls".into())
            .spawn(move || {
                let _prepared = prepare();
                for call in rx {
                    call();
                }
            })
            .ok()?;
        Some(Self(tx))
    }

    /// The answer to `call`, or None when it does not come within `limit`. `call` is
    /// told when its time is up. One whose turn comes too late, because the call
    /// before it hangs, is not made at all.
    pub fn ask<T: Send + 'static>(
        &self,
        limit: Duration,
        call: impl FnOnce(Instant) -> T + Send + 'static,
    ) -> Option<T> {
        let (tx, rx) = mpsc::channel();
        let until = Instant::now() + limit;
        let call = move || {
            if Instant::now() < until {
                let _ = tx.send(call(until));
            }
        };
        self.0.send(Box::new(call)).ok()?;
        rx.recv_timeout(limit).ok()
    }
}
