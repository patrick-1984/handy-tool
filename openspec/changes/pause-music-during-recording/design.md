# Design

## Decisions

- **What is playing now instead of a chosen player.** Windows lists media sessions with their state. Handy pauses those that are Playing and allow Pause and that are not calling apps, and continues only those it paused and that are still Paused. Explicit Pause and Play only, never a toggle or a media key.
- **Microphone alone.** The rule Mute While Recording already follows. Otherwise Handy would pause the sound the user wants to record.
- **One second after the end.** The bundled stop sounds last up to 0.8 seconds. A fixed time needs no change in the sound code.
- **Beside the recording.** `take_events.rs` publishes accepted, paused, resumed and ended from `managers/audio.rs` over unbounded channels. A send never waits. One worker thread in `music_pause.rs` talks to Windows. Every call to Windows has a time limit; a call without a limit is not used.
- **The rise.** Windows keeps a volume per program, also across restarts. The player's app id must equal the exe name or the app id of the process behind exactly one sound session. Before the level is lowered, program and level are written to a small file; it is deleted at the end of the rise and used for repair at the next start.
- **No panic.** Release builds abort on a panic, so the new files contain no unwrap, expect, panic or unchecked index outside their tests.

## Measured on Windows 11 (build 26300)

- The media service answers in 26 ms. An Edge page playing audio confirmed Pause in 11 ms, was Paused after 36 ms and confirmed Play in 10 ms. While playing it reports Play as not allowed, so only Pause is required at the start.
- A WebRTC call in Edge is not listed as a media session.

## Known limits

- Players Windows does not list (for example VLC 3) keep playing.
- With two tabs playing in one browser Windows lists one of them.
- If the user presses Pause on a player Handy already paused, Handy still continues it.
