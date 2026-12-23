# Pictures and video of a window during a take

## Why

Spoken words do not hold the setting somebody pointed at, a diagram or a page shown in silence. People want to keep what was on the screen together with what was said, also as a video of the window.

## What changes

- **General > Video capture**, Windows only, off by default. For each take the user picks one window from a list, sees a preview, marks the area and confirms. The yellow border of Windows stays visible.
- Pictures by the camera button on the pill or an own shortcut, and automatically when a changed page has come to rest.
- An optional video file (MP4, without sound) of that window, written by FFmpeg as a separate program that is found on the PC or downloaded on a click.
- History shows pictures and video with their take. They stay until the user deletes them.
- A picture can be described on request, in the background, by a vision model the user has set up as a provider (address and key). Handy itself contains none.
- Not in this change: sound in the video, masks, text recognition, export packages, macOS and Linux.

## Capabilities

### New capabilities

- `video-capture`: the switch, choosing a window, pictures, automatic pictures, the video file.
- `visual-notes`: where pictures and video are kept, shown, deleted and described.

### Modified capabilities

- `app-navigation`: General has one more group (K2-177).

## Impact

New: `src-tauri/src/visual/`, `commands/visual.rs`, `src/components/settings/video/`. Calls added in `actions.rs` and `utils.rs`. No change in the recorder, the history database, backups or the MCP server.
