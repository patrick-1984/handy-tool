# Small pictures in the window list, and a release for Windows alone

## Why

Titles alone do not tell two browser windows apart, so the user had to open one preview after the other. And a change that concerns Windows only still rebuilt every system.

## What changes

- The window list of Video capture shows a small picture beside the title of each window. It is made with `PrintWindow`, the picture Windows has of a window anyway: no capture session, no yellow border, nothing asked of the graphics driver by Handy.
- A window without a picture (minimised, hanging, kept out of pictures by its program) has a symbol and can be chosen as before.
- The line `<!-- build: windows -->` in the notes of a release builds, signs and offers the Windows installer alone. The macOS and Linux packages of the release before are attached again under their names without a version, so the download links of the README keep working.
- `build.cmd` and `rebuild.cmd` name the folder the program was really built into.

## Capabilities

### Modified capabilities

- `video-capture`: a new requirement for the pictures in the list.
- `release-delivery`: a new requirement for a release for Windows alone.

## Impact

New: `src-tauri/src/visual/miniature_win.rs`, `src/components/settings/video/miniatures.ts`, `useMiniatures.ts`, the command `get_capture_window_miniature`. One new feature flag of the `windows` crate, no new dependency, no new setting.
