# Design

## Decisions

- **One window, one take, one yes.** The list holds windows only. Only pixels inside the marked area leave the capture thread.
- **Windows.Graphics.Capture** with the `windows` crate Handy already uses. Frames come only when the window changes: they are taken in `FrameArrived`, the newest is kept, and the video repeats it on the clock. Whether the window still exists is checked on every tick, because its Closed event did not arrive in a test.
- **FFmpeg as a separate program**, fed raw pictures by pipe. Handy looks for it first and downloads one fixed archive on a click, checked by SHA-256. It is not part of the installer.
- **A video survives a crash.** `-movflags +hybrid_fragmented -frag_duration 2000000 -flush_packets 1`: killed after 20 seconds, 80 of 100 pictures were readable. When the pipe closes, FFmpeg finishes the file itself, so it is not tied to a job that kills it.
- **No sound in the video.** The saved recording leaves out pauses, so it would not stay in step with the picture.
- **Files, not a database.** `{app data}/visuals/{note}/` with one `manifest.json`. Pictures and video have the protection recordings have.
- **Take events** (`take_events.rs`) tell the session when a take starts, pauses and ends. Listening never delays the take.
- **Settings are plain values.** A value that cannot be read must not reset the profile.
- **Descriptions** use a provider from the existing list whose address is this PC. Measured with Gemma 4 12B: 23 seconds per picture without its reasoning step, so nothing waits for it.

## Measured on Windows 11 (build 26300)

- A covered window is recorded without the cover; a minimised one keeps its last picture. The same in Windows Sandbox.
- Reading a 902 x 532 frame takes 2.2 ms, writing it to the pipe 0.2 ms. 30 seconds of a mostly still window gave 71 KB.
