# Settings reference

This shelf mirrors the Windows 2.0.2 sidebar, with its Advanced settings and More Tools entries. Open a page below when you need the exact control label, location, shipped default, or interaction with another control.

## Sidebar

- [History](history.md) — saved transcription rows, the recordings folder, and retention.
- [General](general.md) — shortcuts, model-specific choices, transcription, re-paste, sound, video capture, the app itself (appearance, the overlay's look), and updates.
- [Setups](setups.md) — the guided setups, starting with the first-start one.
- [Shortcuts](shortcuts.md) — every shortcut on one page, with duplicates flagged.
- [Models](models.md) — downloads, selection, filtering, and idle unloading.
- [Files](files.md) — transcribe a file you pick, and the watched folders.
- [Jumper](jumper.md) — Windows-only anchors, slots, cursor options, and remote matching.
- [About](about.md) — the update controls, language, version, source, and data locations.

## Advanced settings › Settings

- [Transcription, Transcription providers, LLM providers, Post-processing, MCP & CLI](advanced.md) — how text is delivered, speech and LLM providers, and the local server.
- [STT server](stt-server.md) — your own speech-to-text server, with or without speakers.
- [Speakers](speakers.md) — the speakers model on this PC, and where History tells speakers apart.
- [Combine recordings](combine.md) — how History joins several recordings copied as one text.
- [Post-processing](post-processing.md) — provider, prompt, and generation controls under the Post-processing switch.
- [Backup](backup.md) — export and selective restore.
- [Debug](debug.md) — logging and low-level timing or device controls.

## More Tools

- [Keyboard Typer](keyboard-typer.md) — the in-memory text buffer and typing timing.
- [Token Count](token-count.md) — local and provider-backed counting actions.
- [Model Testing](model-testing.md) — run, judge, prompt, image, and report controls.
- [Current Audio](current-audio.md) — the live transcript and floating window.

## Hidden controls

Set `Advanced settings › Post-processing › Post Processing = On` to reveal post-processing's hotkey, provider, and prompt controls on that tab. They carry _{requires: Post-processing enabled}_.

Press `ctrl+shift+d` to enable debug mode and reveal the `Debug` tab on Advanced settings. Its controls carry _{requires: Debug mode}_. Press the chord again to hide the tab; debug mode defaults to off.

## Controls with no working interface

Four fields in the settings file look like language options for the API and OpenRouter speech engines, but nothing reads them: those engines use the `Language` and `Translate to English` controls on [General](general.md#language). Editing the four fields changes nothing.

The watched-folder scan interval is store-only in a different way — it works, but it has no control. `translator_poll_secs` defaults to `15` seconds and is changed by editing `File › %APPDATA%\pr.handy\settings_store.json` and restarting the app.

Every other field in that file is written by a control on one of the pages above. Leave the rest alone.
