# Gaps

What these specs do not prove, or do not say yet.

## Not proven by a test

The specs hold 4,962 scenarios. All but 91 were read from the source of 2.8.1 and checked against it, not run; the
83 came with 2.9.0. Of 1,538 critical or important rules, 1,230 have no automated test that proves them. A change
next to one of them starts with that test.

## How exact the wording is

An independent reviewer compared 40 scenarios picked at random with the source. 26 were exact and 14 needed a
correction, most of them a detail that was said too broadly. After that, all 156 critical scenarios (lost data, a
crash, privacy) were compared once more in the same strict way, and 129 of them or their requirement got a narrower
wording. Expect similar slips in the other scenarios: when a scenario and the source disagree, look at both before you change either.

## Left out until settled

For 700 more statements, reading suggested that the app may not do what a user would expect. They are not in the
specs, because a fault must not turn into a rule. Each one is being sorted into a fault to fix, a choice made
on purpose, or a misreading. Until then a missing scenario does not mean that nothing is promised.

## Not tried on a real system

- A real microphone, and one that Windows blocks.
- Remote Desktop and similar programs, from both sides.
- macOS, and Linux with X11 and with Wayland. Both are built, but hardly anybody has used them yet.
- A portable copy, a profile from an old version, and a real update from one version to the next.
- Online services with a real key.
- Video capture and pausing music on PCs in daily use: real pages, calls and players, several graphics cards, a full
  disk. Most of their tests use a stand-in for Windows; those that open a window or run FFmpeg run on the build
  server only.

## By capability

- take-lifecycle: 68 scenarios; 64 critical or important rules, 59 without a test; 8 statements open
- audio-capture: 280 scenarios; 127 critical or important rules, 100 without a test; 20 statements open
- music-playback-control: 27 scenarios; 15 critical or important rules, 0 without a test; 0 statements open
- recording-durability: 72 scenarios; 48 critical or important rules, 33 without a test; 22 statements open
- take-transcription: 67 scenarios; 51 critical or important rules, 44 without a test; 6 statements open
- live-text: 127 scenarios; 33 critical or important rules, 23 without a test; 18 statements open
- transcription-failover: 30 scenarios; 16 critical or important rules, 16 without a test; 3 statements open
- engine-selection: 97 scenarios; 38 critical or important rules, 29 without a test; 20 statements open
- model-library: 248 scenarios; 53 critical or important rules, 42 without a test; 33 statements open
- npu-engine-flm: 63 scenarios; 21 critical or important rules, 20 without a test; 4 statements open
- online-engines: 114 scenarios; 45 critical or important rules, 23 without a test; 13 statements open
- stt-server: 57 scenarios; 10 critical or important rules, 4 without a test; 3 statements open
- speaker-diarization: 140 scenarios; 51 critical or important rules, 37 without a test; 16 statements open
- language-and-translation: 41 scenarios; 11 critical or important rules, 11 without a test; 4 statements open
- transcript-shaping: 47 scenarios; 7 critical or important rules, 4 without a test; 12 statements open
- post-processing: 85 scenarios; 22 critical or important rules, 14 without a test; 25 statements open
- text-delivery: 190 scenarios; 74 critical or important rules, 63 without a test; 38 statements open
- jumper: 231 scenarios; 82 critical or important rules, 65 without a test; 16 statements open
- shortcuts: 303 scenarios; 114 critical or important rules, 100 without a test; 47 statements open
- remote-shortcut-keeper: 117 scenarios; 46 critical or important rules, 33 without a test; 6 statements open
- keyboard-typer: 48 scenarios; 10 critical or important rules, 10 without a test; 3 statements open
- recording-overlay: 194 scenarios; 39 critical or important rules, 32 without a test; 8 statements open
- tray-and-cues: 65 scenarios; 9 critical or important rules, 9 without a test; 10 statements open
- history-library: 286 scenarios; 44 critical or important rules, 43 without a test; 45 statements open
- history-retention: 29 scenarios; 24 critical or important rules, 22 without a test; 14 statements open
- video-capture: 39 scenarios; 30 critical or important rules, 3 without a test; 0 statements open
- visual-notes: 17 scenarios; 16 critical or important rules, 3 without a test; 0 statements open
- file-transcription: 269 scenarios; 81 critical or important rules, 70 without a test; 19 statements open
- watched-folders: 83 scenarios; 31 critical or important rules, 26 without a test; 11 statements open
- app-shell: 41 scenarios; 6 critical or important rules, 5 without a test; 8 statements open
- app-navigation: 163 scenarios; 5 critical or important rules, 4 without a test; 12 statements open
- first-start-setup: 80 scenarios; 19 critical or important rules, 19 without a test; 9 statements open
- guided-setups: 111 scenarios; 13 critical or important rules, 13 without a test; 23 statements open
- settings-store: 52 scenarios; 21 critical or important rules, 19 without a test; 23 statements open
- backup-restore: 24 scenarios; 15 critical or important rules, 15 without a test; 16 statements open
- install-and-startup: 61 scenarios; 37 critical or important rules, 30 without a test; 15 statements open
- app-updates: 123 scenarios; 51 critical or important rules, 51 without a test; 16 statements open
- network-proxy: 194 scenarios; 65 critical or important rules, 42 without a test; 17 statements open
- local-mcp-server: 72 scenarios; 16 critical or important rules, 16 without a test; 20 statements open
- cli-and-external-control: 56 scenarios; 14 critical or important rules, 14 without a test; 11 statements open
- llm-providers: 53 scenarios; 6 critical or important rules, 6 without a test; 9 statements open
- model-testing: 141 scenarios; 5 critical or important rules, 5 without a test; 15 statements open
- token-count: 75 scenarios; 1 critical or important rules, 1 without a test; 10 statements open
- diagnostics: 58 scenarios; 8 critical or important rules, 6 without a test; 6 statements open
- appearance-and-localization: 46 scenarios; 3 critical or important rules, 3 without a test; 7 statements open
- docs-consistency: 63 scenarios; 1 critical or important rules, 1 without a test; 29 statements open
- release-delivery: 114 scenarios; 44 critical or important rules, 44 without a test; 30 statements open

When a gap is closed, change the trace row or add the scenario, and correct this file in the same pull request.
