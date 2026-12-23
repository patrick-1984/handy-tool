# Pause music during recording and bring it back softly

## Why

Muting the PC while recording leaves the song running, so the user misses part of it. The music should wait at its place while a take is recorded and come back gently afterwards.

## What changes

- One switch, **General > Sound > Pause Music While Recording**, off by default, Windows only.
- When a take from the microphone alone starts, Handy asks every player that Windows lists as playing and able to pause to pause. One second after the recording has ended it asks those players to continue, if they are still paused.
- A player with exactly one sound session of its own rises from silence to its former level within 1.5 seconds. Browsers and unclear players continue at once at their own volume.
- Takes that record the computer's sound pause nothing. Calling apps and Phone Link are left alone.
- Not in this change: choosing one player, a setting for the length of the rise, macOS and Linux.

## Capabilities

### New capabilities

- `music-playback-control`: the switch, what is paused, when and how it continues.

## Impact

New: `src-tauri/src/take_events.rs`, `src-tauri/src/music_pause.rs`, `src-tauri/src/music_pause/`. Four added calls in `managers/audio.rs`. No change in the recorder, the coordinator, `actions.rs`, mute or the start and stop sounds. New feature flags of the `windows` crate, no new dependency.
