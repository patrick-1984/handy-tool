# tray-and-cues

## Purpose

The tray icon (the menu bar icon on macOS) shows whether Handy rests, records or transcribes, and its menu gives quick access to the window, the last transcript, the model, Cancel and Quit. Short sounds mark the start and the end of a take and a press that was ignored. This capability covers the icon, its menu and these sounds with their settings. What closing the window does belongs to app-shell; how the PC is muted during a take belongs to audio-capture; the recording pill belongs to recording-overlay.

## Requirements

### Requirement: The tray icon shows what Handy is doing

The tray icon SHALL look different while Handy rests, records and transcribes, and on Windows and macOS SHALL fit the light or dark theme of the system.

#### Scenario: Recording has its own icon in every theme

<!-- rule: Z5-291 -->

- **WHEN** a take is recorded
- **THEN** The tray icon differs from the resting one, on dark, light and coloured icon sets.
- **NEVER** The user cannot see that the microphone is on.

#### Scenario: Transcribing has its own icon too

<!-- rule: Z5-292 -->

- **WHEN** a take is transcribed
- **THEN** The tray icon differs from both the resting and the recording one.

#### Scenario: The icon follows the system theme, not the look chosen for Handy

<!-- rule: P-059 -->

- **WHEN** The tray icon is drawn on Windows or macOS, or the system theme changes while Handy runs
- **THEN** The icon fits the light or dark theme of the system, not the Appearance setting of Handy; dark is assumed when the system theme is not known.
- **NEVER** The icon changes with the look chosen in Handy, or keeps the old theme until a restart.

#### Scenario: A dark system theme gets light icons

<!-- rule: Z5-289 -->

- **WHEN** The system theme is dark, on Windows or macOS
- **THEN** Light icons are used.
- **NEVER** A dark icon that cannot be seen.

#### Scenario: A light system theme gets dark icons

<!-- rule: Z5-290 -->

- **WHEN** The system theme is light, on Windows or macOS
- **THEN** Dark icons are used.
- **NEVER** A white icon on a white bar.

#### Scenario: Linux uses three coloured icons

<!-- rule: Z5-293 -->

- **WHEN** The tray icon is drawn on Linux
- **THEN** Resting, recording and transcribing use the three coloured pictures.
- **NEVER** A white icon on a white panel.

#### Scenario: On macOS the icon adapts to the menu bar

<!-- rule: P-064 -->

- **WHEN** The menu-bar icon is created on macOS
- **THEN** It is a template image, which macOS colours to fit the menu bar.
- **NEVER** An unreadable icon.

#### Scenario: After the text is delivered, icon and menu are back at rest

<!-- rule: M4-023 -->

- **WHEN** The text of a take has been delivered
- **THEN** The tray icon goes back to its idle look, and the menu offers Unload Model again instead of Cancel.
- **NEVER** The tray goes on showing work that is over.

### Requirement: The tray opens Handy and offers what fits the moment

The tray SHALL bring back the hidden main window and SHALL offer the last transcript, Settings and Quit at any time, with Unload Model at rest and Cancel during a take that began with its speech model loaded.

#### Scenario: Windows: a left click brings back the hidden window

<!-- rule: P-046 -->

- **WHEN** The left mouse button is released on the tray icon on Windows while the main window is hidden in the tray
- **THEN** The main window is shown and gets the focus.
- **NEVER** The window stays hidden.

#### Scenario: A left click opens the window on Windows and the menu on macOS

<!-- rule: P-045 -->

- **WHEN** The user clicks the tray icon with the left button
- **THEN** On Windows the click brings back the hidden main window, and the menu comes with the right button; on macOS the click opens the menu. On Linux the desktop decides, as Handy gets no clicks there; the entry Settings in the menu opens the window.
- **NEVER** A left click on Windows only opens the menu.

#### Scenario: At rest the menu has everything but Cancel

<!-- rule: P-054 -->

- **WHEN** The tray menu is opened while no take is running
- **THEN** It has the version, Copy Last Transcript, Unload Model (greyed out while no model is loaded), Settings and Quit.
- **NEVER** An entry is missing.

#### Scenario: During a take the menu has Cancel instead of Unload Model

<!-- rule: P-053 -->

- **WHEN** The tray menu is opened during a take whose speech model was already loaded when the take began
- **THEN** It has Cancel and no Unload Model.
- **NEVER** Such a take cannot be cancelled from the tray.

#### Scenario: Cancel in the tray follows the chosen Cancel behaviour

<!-- rule: P-051 -->

- **WHEN** Cancel is chosen in the tray menu during a take
- **THEN** The take ends by the Cancel behaviour set in Handy: finished silently for History, or discarded.
- **NEVER** The tray follows another rule than the shortcut.

#### Scenario: Unload Model without a loaded model does nothing

<!-- rule: P-050 -->

- **WHEN** Tray menu > Unload Model with no model loaded
- **THEN** Nothing happens.
- **NEVER** An error or a needless report that a model was unloaded.

#### Scenario: Quit ends Handy and frees its shortcuts

<!-- rule: P-052 -->

- **WHEN** Quit is chosen in the tray menu
- **THEN** Handy ends and its shortcuts are free for other programs; on Windows the FastFlowLM process it started ends with it.
- **NEVER** On Windows, a process of Handy stays in the Task Manager.

#### Scenario: The menu shows Cmd on macOS and Ctrl elsewhere

<!-- rule: P-060 -->

- **WHEN** The tray menu is built
- **THEN** Settings and Quit show Cmd shortcuts on macOS and Ctrl shortcuts on other systems.
- **NEVER** Ctrl shortcuts are shown on macOS.

#### Scenario: Unload Model frees the memory until the next take

<!-- rule: M4-022 -->

- **WHEN** Unload Model is chosen in the tray menu while the dictation model is loaded
- **THEN** The model leaves memory; the next take loads it again by itself.
- **NEVER** The user has to pick the model again before the next take.

#### Scenario: Pointing at the tray icon shows the name Handy Tool

<!-- rule: M4-024 -->

- **WHEN** The pointer rests on the tray icon on Windows or macOS
- **THEN** The name "Handy Tool" appears beside it.

### Requirement: Copy Last Transcript copies the newest take

The tray entry Copy Last Transcript SHALL put the text of the newest History entry on the clipboard, the post-processed text when there is one.

#### Scenario: The newest History row is the one that is copied

<!-- rule: P-047 -->

- **WHEN** Copy Last Transcript is chosen in the tray menu
- **THEN** The text of the newest History row is put on the clipboard; with an empty History nothing changes.
- **NEVER** The text of an older take is copied.

#### Scenario: A post-processed text is preferred

<!-- rule: P-048 -->

- **WHEN** The last take has a post-processed text
- **THEN** Copy Last Transcript uses the post-processed text.
- **NEVER** The plain text is copied although a processed one exists.

#### Scenario: Without a post-processed text the plain one is copied

<!-- rule: P-388 -->

- **WHEN** The last take has no post-processed text
- **THEN** Copy Last Transcript uses the plain transcript.
- **NEVER** Nothing is copied.

### Requirement: The tray icon can be hidden

The user SHALL be able to hide and show the tray icon while Handy runs, or hide it for one run from the command line without changing the setting.

#### Scenario: Fresh install: the icon is shown

<!-- rule: H6-076 -->

- **WHEN** Handy is freshly installed
- **THEN** The tray icon is shown.

#### Scenario: Switching Show Tray Icon takes effect at once

<!-- rule: Z5-294 -->

- **WHEN** Show Tray Icon is switched, or Handy is started with --no-tray
- **THEN** The icon appears or disappears at once; if the system refuses, this is logged and Handy goes on.
- **NEVER** A restart is needed.

#### Scenario: --no-tray hides the icon for this run only

<!-- rule: P-063 -->

- **WHEN** Handy is started with --no-tray
- **THEN** The icon is hidden for this run and the saved setting stays.
- **NEVER** The saved setting is changed.

### Requirement: The tray texts come from the translation files of the app

The entries of the tray menu SHALL come from the same translation files as the pages. A damaged file, or a text that the menu needs and English lacks, SHALL stop the build of Handy.

#### Scenario: A language without tray texts gets the English menu

<!-- rule: P-238 -->

- **WHEN** The chosen language has no tray texts
- **THEN** The English tray menu is used.
- **NEVER** The menu is empty or Handy crashes.

#### Scenario: The English file decides which entries exist

<!-- rule: K6-157 -->

- **WHEN** A text is added to or taken from the tray part of the translation files
- **THEN** The English file alone decides which tray texts exist. A text that only another language has is left out; one that the menu uses but English lacks stops the build; one that another language lacks is caught by the translation check (check:translations).
- **NEVER** The menu of one language has other entries than the menu of the others.

#### Scenario: A damaged translation file stops the build

<!-- rule: K6-156 -->

- **WHEN** the translation file of any language is damaged (a missing comma or bracket) when Handy is built
- **THEN** The build stops.
- **NEVER** The tray menu of that language is lost and nobody sees it before the release.

#### Scenario: Quotes, backslashes and line breaks in a text are kept

<!-- rule: K6-158 -->

- **WHEN** a tray text holds a quote, a backslash or a line break in some language
- **THEN** The menu shows exactly this text.
- **NEVER** The build stops at a translation, or a character is missing in the menu.

#### Scenario: A changed translation reaches the tray with the next build

<!-- rule: K6-159 -->

- **WHEN** Only a translation file was changed and Handy is built again
- **THEN** The tray menu has the new text.
- **NEVER** The pages show the new text and the tray the old one.

### Requirement: Sounds mark the start and end of a take without harming it

With Audio Feedback on, Handy SHALL play a sound when a take starts and another when it is finished. The stop sound SHALL never get into the recording, and no sound SHALL delay the text or stop a take when it fails.

#### Scenario: The stop sound plays only after the recorder has stopped

<!-- rule: T-078 -->

- **WHEN** A take is finished
- **THEN** The stop sound plays after the recorder has stopped.
- **NEVER** The stop sound is recorded into the take.

#### Scenario: The start sound is played to its end before the PC is muted

<!-- rule: Z1-162 -->

- **WHEN** A take from the microphone starts with sounds on and Mute While Recording on, whether the microphone is always on or opened for this take
- **THEN** The start sound is played to its end, then the system sound is muted.
- **NEVER** The start sound is cut off by the mute.

#### Scenario: A quick tap never leaves the PC muted

<!-- rule: T-053 -->

- **WHEN** The start sound ends after a quick tap already stopped the take
- **THEN** The system sound is not muted.
- **NEVER** The PC stays muted.

#### Scenario: With an on-demand microphone the start sound follows 100 ms after it opens

<!-- rule: T-054 -->

- **WHEN** A take starts and the microphone is opened only for it
- **THEN** The start sound follows 100 ms after the microphone was opened.

#### Scenario: The stop sound does not delay the transcription

<!-- rule: Z1-161 -->

- **WHEN** A take ends with sounds on
- **THEN** The stop sound plays while the take is already being transcribed.

#### Scenario: Audio Feedback off: a take makes no sound

<!-- rule: Z1-160 -->

- **WHEN** Audio Feedback is off and a take starts or ends
- **THEN** No sound is played.

#### Scenario: Sounds off: muting does not wait for a sound

<!-- rule: Z1-163 -->

- **WHEN** A take starts with sounds off and Mute While Recording on
- **THEN** There is no wait for a sound before the system sound is muted.

#### Scenario: Each sound plays once to its end at the chosen volume

<!-- rule: K4-142 -->

- **WHEN** A start or stop sound, or the test sound, is played
- **THEN** It plays once to its end at the volume set for the sounds; at 0 % nothing is heard.
- **NEVER** A sound plays at full volume although a lower one is set, or is cut off.

#### Scenario: A stop sound that cannot be played does not touch the take

<!-- rule: Z1-169 -->

- **WHEN** The stop sound cannot be played (file gone, no device)
- **THEN** The failure is only logged; the take is finished as usual.

#### Scenario: A start sound that cannot be played does not touch the take or the mute

<!-- rule: Z1-170 -->

- **WHEN** The start sound cannot be played
- **THEN** The failure is only logged; the take runs, and the system sound is still muted when that is set.
- **NEVER** The mute is left out or the take fails.

### Requirement: An ignored press is heard

With Audio Feedback on, a press that Handy ignores because it is still busy with the last take SHALL be answered by a sound that cannot be taken for a start or a stop.

#### Scenario: Two short low beeps say "not now"

<!-- rule: Z1-165 -->

- **WHEN** A press is ignored because Handy is busy
- **THEN** Two short low beeps are heard (320 Hz, 70 ms each, 45 ms apart), unlike the start and stop sounds.
- **NEVER** One sound that can be taken for a start.

#### Scenario: The beeps follow the chosen device and 30 percent of the volume

<!-- rule: Z1-166 -->

- **WHEN** The beeps for an ignored press are played
- **THEN** They play on the chosen output device at 30 percent of the volume set for the sounds.
- **NEVER** They play at full volume.

#### Scenario: Audio Feedback off: an ignored press is silent

<!-- rule: Z1-164 -->

- **WHEN** Audio Feedback is off and a shortcut is pressed while the last take is still being transcribed
- **THEN** There is no beep.

#### Scenario: No sound output on the PC: nothing is heard and nothing breaks

<!-- rule: Z1-167 -->

- **WHEN** An ignored press should beep and the PC has no sound output
- **THEN** Nothing is heard and nothing else happens.

### Requirement: The sounds can be Marimba, Pop or the user's own

Handy SHALL bring two sound themes with it and SHALL offer the user's own files as a third. A missing file or folder SHALL only mean silence.

#### Scenario: Marimba is the default pair of sounds

<!-- rule: Z4-034 -->

- **WHEN** The sound theme Marimba is chosen (the default)
- **THEN** The sounds marimba_start.wav and marimba_stop.wav that come with Handy are played.
- **NEVER** Another theme or no sound.

#### Scenario: Pop plays its own pair of sounds

<!-- rule: Z4-035 -->

- **WHEN** The sound theme Pop is chosen
- **THEN** The sounds pop_start.wav and pop_stop.wav that come with Handy are played.
- **NEVER** The Marimba sounds are played, or nothing is heard because the file name does not exist.

#### Scenario: Built-in sounds come with the program, also in a portable copy

<!-- rule: Z1-159 -->

- **WHEN** Marimba or Pop is chosen
- **THEN** The sound comes with the program, also in a portable copy.
- **NEVER** A built-in sound is looked for in the data folder.

#### Scenario: Custom is offered when both own files are there

<!-- rule: G-349 -->

- **WHEN** The files custom_start.wav and custom_stop.wav both lie in the data folder when Handy starts
- **THEN** Custom is offered as a sound theme on the Debug page.

#### Scenario: Custom plays custom_start.wav and custom_stop.wav from the data folder

<!-- rule: D-319 -->

- **WHEN** The theme Custom is chosen and a take starts or ends
- **THEN** custom_start.wav or custom_stop.wav is played from the data folder; a portable copy uses its own data folder.
- **NEVER** The files are looked for among the files of the program.

#### Scenario: Each own sound is reported on its own, from the data folder in use

<!-- rule: Z1-115 -->

- **WHEN** The sound settings ask which own sounds exist
- **THEN** Start and stop are answered one by one: yes only when custom_start.wav or custom_stop.wav lies in the data folder in use.
- **NEVER** The file of an installed copy counts for a portable copy.

#### Scenario: No data folder: the answer is "no own sounds"

<!-- rule: Z1-116 -->

- **WHEN** The data folder cannot be found when own sounds are looked for
- **THEN** The answer is "no own sounds".
- **NEVER** An error on the sound settings.

#### Scenario: Own sounds chosen without a data folder: silence, and the take goes on

<!-- rule: Z1-158 -->

- **WHEN** Own sounds are chosen and the data folder cannot be found
- **THEN** No sound is played and the take goes on.

#### Scenario: The preview plays even with Audio Feedback off

<!-- rule: Z1-168 -->

- **WHEN** The preview button beside the sound theme is pressed while Audio Feedback is off
- **THEN** The sounds are still played.

#### Scenario: The preview plays start, then stop

<!-- rule: Z1-133 -->

- **WHEN** The preview button beside the sound theme is pressed
- **THEN** The start sound is played, and the stop sound begins only after it has ended.
- **NEVER** Both sounds at once.

#### Scenario: A preview of an unknown sound plays nothing

<!-- rule: Z1-132 -->

- **WHEN** A preview of a sound other than "start" or "stop" is asked for
- **THEN** Nothing is played and the log says so.
- **NEVER** Handy crashes.

### Requirement: The user decides whether, where and how loud the sounds play

Under General, Sound, the user SHALL be able to switch the sounds on and to choose their output device and volume. Both choices SHALL touch only the sounds of Handy and SHALL be saved at once.

#### Scenario: Fresh install: sounds are off, set to Marimba at full volume

<!-- rule: H6-075 -->

- **WHEN** Handy is freshly installed
- **THEN** Start and stop sounds are off; when switched on they are Marimba at full volume.

#### Scenario: Audio Feedback off greys out the device and the volume

<!-- rule: K6-007 -->

- **WHEN** The switch Audio Feedback under General, Sound is changed
- **THEN** The setting audio_feedback follows it; with it off, the output device and the volume below it are greyed out and cannot be changed. The row is there on every system.
- **NEVER** Start and stop sounds play although they are switched off.

#### Scenario: The volume goes from 0% to 100% in steps of 10%

<!-- rule: K6-008 -->

- **WHEN** The volume of the start and stop sounds is moved under General, Sound
- **THEN** The setting audio_feedback_volume takes a value from 0 to 1 in steps of 0.1, shown as 0% to 100% beside the slider; it changes only the sounds of Handy and is greyed out while Audio Feedback is off.
- **NEVER** The volume of the PC changes, or the slider goes above 100%.

#### Scenario: A picked output device is saved and used for the next sound

<!-- rule: K1-122 -->

- **WHEN** A device is picked in the list Output Device
- **THEN** It is saved at once and the next sound plays there; Default follows the system.

#### Scenario: Opening the list reads the devices again

<!-- rule: K1-123 -->

- **WHEN** The list Output Device is opened
- **THEN** The devices are read again, so headphones connected a moment ago are in it; the reset button brings back Default.
- **NEVER** A restart is needed to see a new device.

#### Scenario: No device chosen: Default is shown

<!-- rule: G-516 -->

- **WHEN** no output device was chosen for the sounds
- **THEN** Default is shown.

#### Scenario: Default stores no device name, so the sounds follow the system

<!-- rule: Z1-130 -->

- **WHEN** "Default" is chosen as output device for the sounds
- **THEN** No device name is stored, so the sounds follow the system default.

#### Scenario: Asked for the device when none was chosen, Handy answers "default"

<!-- rule: Z1-131 -->

- **WHEN** The stored output device is asked for and none was ever chosen
- **THEN** The answer is "default".
- **NEVER** The answer is an empty name.

#### Scenario: A stored device named "Default" means the system default

<!-- rule: Z1-171 -->

- **WHEN** The stored output device is the word "Default" (the name the page uses for it)
- **THEN** The system default is used.
- **NEVER** A device named "Default" is looked for.

#### Scenario: A chosen device that is not plugged in: the default device plays

<!-- rule: Z1-173 -->

- **WHEN** The chosen output device is not plugged in
- **THEN** The sounds play on the system default device, the choice stays stored.
- **NEVER** There are no sounds until another device is chosen.

### Requirement: The PC is muted during a take only when the user wants it

Mute While Recording SHALL be off until the user switches it on, and SHALL be offered on every system.

#### Scenario: The switch is there on Windows, macOS and Linux

<!-- rule: K6-005 -->

- **WHEN** The switch Mute While Recording under General, Sound is changed
- **THEN** The setting mute_while_recording follows it; the row is there on Windows, macOS and Linux.
- **NEVER** The sound of the PC is muted although the switch is off.
