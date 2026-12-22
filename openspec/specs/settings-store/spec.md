# settings-store

## Purpose

How Handy keeps the user's choices: one settings file for each copy, careful upgrades from older versions, changes that touch only what the user changed, and a window that shows what is stored. What a single setting does is described in the capability it belongs to; saving and restoring a whole profile belongs to backup-restore.

## Requirements

### Requirement: A control changes its own setting and nothing else

When the user changes one of the controls named here, Handy SHALL store exactly that one setting and keep it after a restart. None of them overwrites the value of another one, least of all one that decides how long recordings are kept.

#### Scenario: Language, theme, custom words, retention and paste method are each stored alone

<!-- rule: K5-011 -->

- **WHEN** how long recordings are kept, translate to English, the spoken language, the place of the pill, the theme, debug mode, the custom words, their threshold or the paste method is changed
- **THEN** Exactly that one setting is stored; the value of no other setting changes.
- **NEVER** A change of another control sets a shorter time to keep recordings, and recordings are removed.

#### Scenario: History limit, post-processing, mute, text file and own server are each stored alone

<!-- rule: K5-018 -->

- **WHEN** the number of recordings to keep, post-processing or its prompt, 'mute while recording', the space after the text, 'keep the text', the text file beside a recording, or address, key or model of the own server is changed
- **THEN** Exactly that one setting is stored; the value of no other setting changes.
- **NEVER** Another control lowers the number of recordings to keep, and recordings are removed.

#### Scenario: Typing pieces, crash-safe recording, Cancel, graphics card and API access are each stored alone

<!-- rule: K5-025 -->

- **WHEN** the pieces for typing, crash-safe recording, the log level, the app language, what Cancel does, the graphics card, or address or key of the API engine is changed
- **THEN** Exactly that one setting is stored; the value of no other setting changes.
- **NEVER** Cancel throws recordings away although the user chose to keep them, because another control wrote it.

#### Scenario: Microphone switches are each stored alone, and 0 minutes lets go of an idle microphone

<!-- rule: K5-002 -->

- **WHEN** Always-On Microphone, the minutes to keep the microphone ready, the pause button or the wait for the microphone to warm up is changed
- **THEN** Exactly that one setting is stored and used from then on, and it is the same after a restart; with 0 minutes, a microphone that is only kept ready after a take is let go at once.
- **NEVER** One of these switches stores another one's value, or a microphone that is only kept ready stays open although the user chose 0.

#### Scenario: Replacement models keep the order the user gave them

<!-- rule: K5-022 -->

- **WHEN** the replacement models, the sound source, the loudness or delay of system audio, or the text before a dictation is changed
- **THEN** Exactly that one is stored; the replacement models keep the order the user gave them.
- **NEVER** The order is lost, so an online model gets the audio before the local one the user put first.

#### Scenario: Typing pauses, providers, prompts and post-processing do not overwrite each other

<!-- rule: K5-008 -->

- **WHEN** the pause between typed keys, the seconds before typing starts, the provider list, the saved prompts, or the provider or temperature of post-processing is changed
- **THEN** Exactly that one setting is stored.
- **NEVER** A change on one of these pages overwrites the providers or the saved prompts of another.

#### Scenario: Speaker and Combine settings are kept apart from the ones for dictation

<!-- rule: K5-021 -->

- **WHEN** where speakers are found, 'find speakers after a take', 'paste the text with speakers', or a setting of Combine recordings (what stands between, own texts of the takes, text before and after) is changed
- **THEN** Exactly that one is stored; Combine has its own text before and after, apart from the ones for dictation.
- **NEVER** A text set for combined recordings is put around every dictation.

#### Scenario: Too-quiet hint, Undo word, live text box and pill size are not mixed up

<!-- rule: K5-003 -->

- **WHEN** a control of the too-quiet hint, its own box, Undo word, the live text box, its mode, fading, text after stop, text size or lines, or the pill size is changed
- **THEN** Exactly that one setting is stored, and pill and text box follow it.
- **NEVER** Two of these controls are mixed up, for example text size and number of lines.

#### Scenario: Progress style, glow, sound bars and shortcut switches are not mixed up

<!-- rule: K5-004 -->

- **WHEN** a control of Reopen last page, the progress style, its glow, line glow or colour, wide sound bars, the width of the live text, the AltGr warning, Shortcut Keeper, its switch for Chinese/Japanese/Korean input, or start and stop sounds is changed
- **THEN** Exactly that one setting is stored; the value of no other setting changes.
- **NEVER** One control writes another one's setting, for example the glow of the light and the glow of the line.

#### Scenario: Sound volume, sound theme and Start hidden survive a restart

<!-- rule: K5-005 -->

- **WHEN** the volume of the sounds, the sound theme or Start hidden is changed
- **THEN** Exactly that one setting is stored; the next start sound uses it, or the next start of Handy.
- **NEVER** The volume or the theme falls back at the next start.

### Requirement: Each way of dictating keeps its own choices

Transcribe, push-to-talk, Paste last and Transcribe & Submit can be set up differently. Handy SHALL store a choice only for the way of dictating, the moment and the kind of window it was made for.

#### Scenario: A paste method chosen for one shortcut leaves the others as they are

<!-- rule: K5-012 -->

- **WHEN** The way to paste, or what happens to the clipboard, is changed for Transcribe, push-to-talk, Paste last or Transcribe & Submit
- **THEN** Only that one choice is stored. Each of the four has its own way to paste; push-to-talk shares the clipboard choice of Transcribe, while Paste last and Transcribe & Submit have their own. The submit key of Transcribe & Submit and the Enter after a plain dictation are also kept apart.
- **NEVER** A way to paste chosen for push-to-talk or Paste last changes how normal dictation is pasted.

#### Scenario: Push-to-talk and the normal shortcut have separate transcription modes

<!-- rule: K5-026 -->

- **WHEN** the transcription mode is changed for the toggle shortcut or for push-to-talk
- **THEN** Only the one for that shortcut is stored; the other keeps its mode.
- **NEVER** push-to-talk switches to Post-Recording because the normal shortcut was changed.

#### Scenario: Text before and after is stored separately for Transcribe and Transcribe & Submit

<!-- rule: K5-024 -->

- **WHEN** the text before or after is changed (switch, text, own line) for Transcribe or for Transcribe & Submit
- **THEN** Exactly that part of that flow is stored; the two flows keep their own texts.
- **NEVER** The text meant for Submit is added to every plain dictation.

#### Scenario: Transcripts with speakers have their own text before and after

<!-- rule: K5-019 -->

- **WHEN** 'with speakers', the speakers model, 'what to paste', or the text before or after is changed for the own server
- **THEN** It is stored under its own name; the text before and after for plain text and for text with speakers are two sets, each with switch, text and new line, and a change goes only into the set it was made for.
- **NEVER** The text meant for transcripts with speakers is put around every dictation.

#### Scenario: Jumper actions are stored for one flow and one moment

<!-- rule: K5-015 -->

- **WHEN** the Jumper action or its slot is chosen for the start or the finish of a take, for Transcribe or for Transcribe & Submit
- **THEN** The choice is stored for exactly that flow and that moment (four actions and four slots, each on its own), and 'go back to my window' is stored per flow.
- **NEVER** An action chosen for the finish runs at the start, or a rule made for Submit moves a plain dictation to another window.

#### Scenario: Tracking where text landed is stored for each flow

<!-- rule: K5-016 -->

- **WHEN** 'track where text landed' or its slot is changed for one flow, or the unload time of the model of the watched folders
- **THEN** Only that one value is stored; for tracking it is the switch or the slot of that flow, and the other flow keeps its own.
- **NEVER** Tracking switched on for Submit also overwrites the slot of plain dictation.

#### Scenario: The four Jumper waits for local and remote windows stay apart

<!-- rule: K5-014 -->

- **WHEN** one of the four waits of the Jumper (before pasting or before the submit key, each for local and for remote windows) or the list of remote apps is changed
- **THEN** Only that one is stored; the other three keep their value.
- **NEVER** The wait for remote windows is written into the local one, so the text lands before the remote window is ready.

#### Scenario: 'Same as local' removes the separate clipboard time for remote windows

<!-- rule: K5-013 -->

- **WHEN** 'same as local' is picked for the time before the old clipboard comes back in remote windows
- **THEN** An empty word is sent, no own value is stored for remote windows, and they use the local time.
- **NEVER** The remote time is stored as 'none', and a remote app gets the old clipboard instead of the dictation.

### Requirement: Settings of older versions are converted before anything is saved

After an update Handy SHALL go on with the settings of the older version. They are converted before the first save, so that no old value is dropped on the way, and every part of Handy that reads settings gets converted ones.

#### Scenario: The OpenRouter address and key move over before the first save

<!-- rule: F-403 -->

- **WHEN** Settings of a version before the own OpenRouter fields are read, at the start or later
- **THEN** Address and key are copied from the old provider before any settings are saved.
- **NEVER** A save drops the old link first and the key is lost.

#### Scenario: All conversions at the start end in one save

<!-- rule: D-005 -->

- **WHEN** App start; at least one migration or back-fill changed something
- **THEN** The result is stored once, after all migrations ran.
- **NEVER** Several partial writes, or a write when nothing changed.

#### Scenario: Settings read later are converted in the same way

<!-- rule: D-006 -->

- **WHEN** Settings are read at any time after start
- **THEN** The same four migrations run on every read and are stored only when they changed something.
- **NEVER** A caller sees settings that were not migrated.

#### Scenario: A setting the old file does not have gets its default, the rest stays

<!-- rule: M4-006 -->

- **WHEN** After an update, the settings file of the older version does not have a setting that is new in this version
- **THEN** The new setting gets its default, and every value the user had stored stays as it was.
- **NEVER** The user's own choices go back to the defaults because one new setting is missing.

### Requirement: Each copy of Handy has one settings file of its own

Each copy of Handy SHALL keep its settings in one file: in the user's profile for an installed copy, in the data folder beside the program for a portable one, as long as that folder can be written. A copy without settings starts with the defaults.

#### Scenario: An installed copy uses settings_store.json in the profile folder

<!-- rule: D-205 -->

- **WHEN** Handy runs installed
- **THEN** The settings file stays settings_store.json in the profile folder.

#### Scenario: A portable copy uses the settings file in its own data folder

<!-- rule: P-080 -->

- **WHEN** a portable copy opens its settings and its data folder can be written
- **THEN** The settings file in its own data folder is used, not the one in the profile of the user.
- **NEVER** A portable and an installed copy share one settings file.

#### Scenario: The first start stores the default settings

<!-- rule: D-003 -->

- **WHEN** App start; no settings stored yet
- **THEN** Default settings are stored and used.

### Requirement: Keys and passwords stay with the service they belong to

Keys and passwords SHALL be stored only for the service they were entered for. Loading the settings never writes them to the log, and the proxy password is handled apart from the other settings.

#### Scenario: Loading the settings writes only counts to the log

<!-- rule: F-336 -->

- **WHEN** Stored settings are loaded without an error, also with the debug log switched on
- **THEN** The log holds only counts, such as the number of shortcuts and of providers.
- **NEVER** API keys, the server token or whole settings end up in a log file.

#### Scenario: A key belongs to one online engine

<!-- rule: K5-027 -->

- **WHEN** a key, address or model is entered for NVIDIA, for the API engine or for OpenRouter
- **THEN** It is stored for that engine only.
- **NEVER** The key of one service is stored for another and sent to its server.

#### Scenario: The proxy password goes its own way and is encrypted on Windows

<!-- rule: K5-017 -->

- **WHEN** proxy mode, address, port, exceptions, sign-in or user name is changed
- **THEN** Exactly that one is stored; the password is not among them: it goes to the app by its own command, and on Windows it is stored encrypted.
- **NEVER** Port and address are mixed up, or on Windows the password is stored as plain text.

### Requirement: The window shows what is stored

The window SHALL load the stored settings by itself when it opens and show them as they are. Until they are read they count as loading, and the lists of devices cannot be used.

#### Scenario: The first part of the window that needs settings loads them

<!-- rule: Z2-259 -->

- **WHEN** the first part of the window that needs settings is drawn
- **THEN** The settings are loaded without another action; later parts use the loaded ones.
- **NEVER** A page stays empty until something else loads them.

#### Scenario: Controls wait until the settings are read

<!-- rule: K5-028 -->

- **WHEN** the window opens and the settings were not read yet
- **THEN** They count as loading: the lists of microphones and outputs cannot be used and the shortcut rows say that they load.
- **NEVER** A microphone or an output is picked from a list that does not show the stored choice yet.

#### Scenario: Opening the window reads settings and sounds, but not the devices

<!-- rule: K5-032 -->

- **WHEN** the window opens, also for the very first time
- **THEN** Settings, defaults and own sounds are read together; the lists of microphones and outputs are not read at that moment, but only when the permissions were given, the setup reaches its microphone step, or the setup is done.
- **NEVER** macOS asks for the microphone before the user has read why.

#### Scenario: Sounds count as off until the settings are loaded

<!-- rule: Z2-260 -->

- **WHEN** the settings are not loaded yet
- **THEN** Start and stop sounds count as off.

### Requirement: 'Default' means the device the system uses

For microphones and playback devices the user SHALL always be able to choose Default, also when a list cannot be read. Default follows the system; it is never stored as the name of a device.

#### Scenario: Every device list starts with one Default entry

<!-- rule: K5-001 -->

- **WHEN** a list of microphones, lid-closed microphones or sound outputs is offered
- **THEN** Its first entry is one 'Default', which follows the device the system uses; a device the system itself calls Default is not listed a second time.
- **NEVER** The user cannot go back to the system's device, or sees Default twice.

#### Scenario: Default as microphone follows the system's microphone

<!-- rule: K5-009 -->

- **WHEN** 'Default' is picked as microphone, or the stored choice is empty
- **THEN** Handy gets the word 'default' and follows the microphone of the system; any other name is stored exactly as the system gives it.
- **NEVER** 'Default' is stored as the name of a device, and Handy looks for a microphone of that name instead of following the system.

#### Scenario: Default as recorded playback device follows the system's output

<!-- rule: K5-023 -->

- **WHEN** 'Default' is picked as the device whose sound is recorded, or nothing is stored
- **THEN** Handy gets the word 'default' and records what the system plays on its current output.
- **NEVER** A device with the name Default is looked for and the take has no system audio.

#### Scenario: Default as output for the sounds plays them on the system's output

<!-- rule: K5-010 -->

- **WHEN** 'Default' is picked as the output for the sounds, or the stored choice is empty
- **THEN** Handy gets the word 'default' and plays the sounds on the output of the system.
- **NEVER** 'Default' is looked for as the name of a device and the start and stop sounds stay silent.

#### Scenario: A device that was never chosen is shown as Default

<!-- rule: K5-029 -->

- **WHEN** the stored settings hold no microphone, no lid-closed microphone or no sound output
- **THEN** The page shows 'Default' for each of them, and always-on microphone as off.
- **NEVER** An empty list box, or the microphone shown as always open.

#### Scenario: Default can still be chosen when the outputs cannot be listed

<!-- rule: K5-030 -->

- **WHEN** the list of sound outputs cannot be read
- **THEN** 'Default' is still offered and can be chosen.
- **NEVER** An empty list, so the user cannot leave an output that is gone.

### Requirement: A control goes back when its change was refused or not saved

For startup, updates and the sidebar, the window SHALL take a change back when Handy refuses or fails to save it. A switch that shows that it is being saved cannot be pressed again until the save ends.

#### Scenario: A refused change of startup or update checks is taken back

<!-- rule: K5-006 -->

- **WHEN** Launch on startup, the consent for a portable copy or 'check for updates' is changed and the app refuses it
- **THEN** The switch goes back to the value it had before.
- **NEVER** The switch shows On although Handy refused the change.

#### Scenario: A refused time or spread for silent updates is taken back

<!-- rule: K5-007 -->

- **WHEN** silent updates, their time of day or their spread is changed and the app refuses it (portable copy, checks off, a time that is no time, more than 180 minutes)
- **THEN** The control goes back to the stored value.
- **NEVER** The page shows a time or a switch that is not in force, and the user counts on updates that never come.

#### Scenario: A sidebar change that was not saved is replaced by the saved layout

<!-- rule: G-082 -->

- **WHEN** saving a sidebar change fails
- **THEN** When no other sidebar save is running the real saved layout is read back.
- **NEVER** The sidebar shows an order that was not saved.

#### Scenario: A switch is locked while its change is being saved

<!-- rule: G-073 -->

- **WHEN** a switch shows that its change is being saved
- **THEN** It cannot be pressed again until the save ends.

### Requirement: A saved change builds on the settings as they are now

Changes made through the shared, locked update path SHALL start from the settings as they are stored at that moment, so that two such changes at the same time are both kept. Values that count for one start only are not saved with them.

#### Scenario: Two locked changes at the same moment are both kept

<!-- rule: Z4-070 -->

- **WHEN** two parts of Handy change settings at the same time, both through the shared, locked update path
- **THEN** Each change is made to the settings as they are stored at that moment, read inside the lock, one after the other.
- **NEVER** One of the two changes is lost because an older copy is written back.

#### Scenario: The caller goes on with the settings that were just stored

<!-- rule: Z4-071 -->

- **WHEN** a part of Handy changed a setting through the locked update path and goes on with the settings it gets back
- **THEN** They are the ones just stored, with the change in them.
- **NEVER** The state from before the change.

#### Scenario: A start with --debug does not make the debug log permanent

<!-- rule: D-213 -->

- **WHEN** Handy starts with --debug and makes a server token
- **THEN** Only the token is stored.
- **NEVER** The --debug log level stored for ever.

### Requirement: Reset brings back the default of the program

Reset beside the spoken language, the microphone and the output of the sounds SHALL use the default that the running version of Handy defines, and save it like any other change.

#### Scenario: The default comes from the program, not from the window

<!-- rule: D-368 -->

- **WHEN** "Reset" is pressed for the spoken language, the microphone or the output of the sounds
- **THEN** The default of the program is used, not a copy in the window.

#### Scenario: The default is saved like a normal change

<!-- rule: G-084 -->

- **WHEN** the spoken language, the microphone or the output of the sounds is reset
- **THEN** The default is saved through the normal way, like any other change.

### Requirement: Sliders keep to their range and delay lists offer only values Handy knows

Sliders SHALL stay within the range of their setting, and the lists of waiting times SHALL offer only values that Handy knows. An older stored value that is no longer offered stays visible until the user changes it.

#### Scenario: A slider never leaves its range

<!-- rule: K3-182 -->

- **WHEN** A slider is moved with the mouse or the arrow keys
- **THEN** The value shown follows at once and never leaves the range of that setting.
- **NEVER** A value out of range is saved.

#### Scenario: The number beside a slider and its knob agree

<!-- rule: K3-184 -->

- **WHEN** a slider with a number beside it is shown
- **THEN** The number tells the same value as the place of the knob.
- **NEVER** The number and the knob tell different values.

#### Scenario: A slider without effect is grey and does not move

<!-- rule: K3-183 -->

- **WHEN** A slider cannot be used now (for example the volume with sounds off)
- **THEN** It is grey and does not move.
- **NEVER** A value is changed that has no effect.

#### Scenario: A slider without its own step moves by 0.01

<!-- rule: Z4-295 -->

- **WHEN** A slider setting without an own step is moved
- **THEN** It moves in steps of 0.01 and shows two decimals.
- **NEVER** Whole steps, with which a value from 0 to 1 can only be off or full.

#### Scenario: Every waiting time in the lists is one Handy knows

<!-- rule: H4-017 -->

- **WHEN** A delay list (jump, submit, clipboard restore) is opened
- **THEN** It offers Off, 100 to 1000 ms in steps of 100, 1.5 s and 2 s, and the backend knows every one of these values; an older stored value outside this row is listed too, so the choice in force stays visible.
- **NEVER** A value is offered that the backend does not know, so another delay is stored while the list looks right.
