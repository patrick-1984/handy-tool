# diagnostics

## Purpose

What Handy Tool writes down about its own work so that a problem can be explained later: the log file and its level, the archives of old logs, the folders shown on About, the hidden Debug page and the reasons in error messages. Messages shown while dictating belong to the capability they are about; how an update is made belongs to app-updates.

## Requirements

### Requirement: Dictated words stay out of the normal log

At the log level of a released version Handy SHALL write names, times and lengths, and SHALL NOT write what was dictated; that takes the level Debug or Trace. The one exception is a stock phrase such as "Thank you" that Whisper invents on near silence: it is quoted when Handy does not paste it.

#### Scenario: Fresh install of a release: level Info, no dictated text in the log

<!-- rule: K6-166 -->

- **WHEN** A released version is freshly installed
- **THEN** The log level is Info: names, times and lengths are written, no dictated text apart from a stock phrase that was not pasted; only a development build starts with Debug.
- **NEVER** Dictated words are in the log of every user.

#### Scenario: Take transcribed at the normal level: only its length is logged

<!-- rule: T-372 -->

- **WHEN** A take is transcribed at the default log level of a released version
- **THEN** The line about the finished transcription has the length of the text only, not the text.
- **NEVER** The dictated words are in the normal log.

#### Scenario: Take pasted at the normal level: only lengths are logged

<!-- rule: F-036 -->

- **WHEN** A take is pasted at the normal log level
- **THEN** The log names the paste method, the delay and the length of the text; a preview of the text needs level Debug.
- **NEVER** Dictated words in the normal log.

#### Scenario: Delivery failed: the log gives the length of the text and what was done

<!-- rule: Z5-285 -->

- **WHEN** a failed delivery is noted in the log
- **THEN** The log has only the length of the text and what was done with it.
- **NEVER** Dictated text in the log.

### Requirement: The user chooses how much is written to the log

The log file SHALL hold exactly the chosen level and the graver ones. A new level SHALL count at once and SHALL be remembered; the level of the console SHALL be independent of it.

#### Scenario: The file holds the chosen level and the graver ones only

<!-- rule: Z4-004 -->

- **WHEN** A log level is chosen on the Debug page or read at the start (Error, Warn, Info, Debug or Trace)
- **THEN** The log file gets the lines of this level and the graver ones only; Warn, for example, writes warnings and errors and no info lines.
- **NEVER** More is written than was chosen, which could put dictated text into the log.

#### Scenario: Log level changed: the file follows at once and the level is stored

<!-- rule: D-102 -->

- **WHEN** The log level is changed on the Debug page
- **THEN** The log file follows at once and the level is stored.
- **NEVER** A restart is needed.

#### Scenario: handy --debug: most detailed log for this run only

<!-- rule: P-020 -->

- **WHEN** Handy is started with --debug while no other copy of it runs
- **THEN** The file log is written at Trace for this run and the saved log level is not changed.
- **NEVER** The flag permanently raises the saved log level.

#### Scenario: Level Trace: the file gets trace lines

<!-- rule: Z4-005 -->

- **WHEN** The level is trace (also set by --debug)
- **THEN** The log file gets trace lines.
- **NEVER** Trace is treated as debug and the detail is missing.

#### Scenario: Console without RUST_LOG: Info and graver

<!-- rule: Z2-232 -->

- **WHEN** RUST_LOG is not set or blank
- **THEN** The console shows Info and graver.

#### Scenario: Console with RUST_LOG: follows it, the file does not change

<!-- rule: Z2-230 -->

- **WHEN** Handy is started from a terminal with RUST_LOG set
- **THEN** The console follows it (also per module); the log file does not change.

#### Scenario: Each stored level word means its own level

<!-- rule: Z4-002 -->

- **WHEN** The stored log level is one of the words trace, debug, info, warn, error
- **THEN** Each word gives its own level.
- **NEVER** "warn" or another word is read as a different level or refused.

#### Scenario: Level stored in capitals: it is still read

<!-- rule: Z4-001 -->

- **WHEN** The stored log level is a word in capitals or mixed case ("DEBUG", "Info")
- **THEN** It is read as that level.
- **NEVER** The settings are rejected because of capitals.

#### Scenario: Old settings with a number for the level: it is still understood

<!-- rule: D-012 -->

- **WHEN** Old settings hold the log level as a number 1-5
- **THEN** The number is read as trace, debug, info, warn, error in that order.
- **NEVER** The whole settings file rejected.

#### Scenario: Another level chosen: saved at once

<!-- rule: Z1-241 -->

- **WHEN** Another log level is chosen
- **THEN** It is saved at once; a failure is written only to the console.

#### Scenario: The same level chosen again: nothing is saved

<!-- rule: Z1-240 -->

- **WHEN** The log level that is already set is chosen again
- **THEN** Nothing is saved.

#### Scenario: Settings not loaded or level being saved: the choice is locked

<!-- rule: G-481 -->

- **WHEN** settings are not loaded or the level is being saved
- **THEN** The log level cannot be changed.

### Requirement: Logs are kept for a while without filling the disk

Handy SHALL cut its log at 10 MB, pack old logs in the background and keep at most 20 archives of the last 30 days. It SHALL touch only its own old logs, and SHALL lose no log when packing is interrupted.

#### Scenario: Live log reaches 10 MB: a new one starts and the old one is kept

<!-- rule: P-023 -->

- **WHEN** The live log handy.log reaches 10 MB
- **THEN** It is closed under a name with its date, a new handy.log starts, and the old part is kept to be packed.
- **NEVER** The log grows without limit, or the full part is thrown away.

#### Scenario: Only old logs of Handy are packed; the live log and other files stay

<!-- rule: P-025 -->

- **WHEN** Old logs are packed and cleaned up
- **THEN** Only closed logs of Handy are touched; handy.log, installer.log and every other file in the folder stay as they are.
- **NEVER** The live log, installer.log or a user's file is packed or deleted.

#### Scenario: Old archives removed: only files named handy_...log.gz are looked at

<!-- rule: Z3-270 -->

- **WHEN** Old log archives are counted and removed
- **THEN** Only files named handy_...log.gz are looked at.
- **NEVER** Another program's .gz file is deleted.

#### Scenario: More than 20 archives or older than 30 days: the oldest go

<!-- rule: P-026 -->

- **WHEN** More than 20 log archives exist, or one is older than 30 days
- **THEN** The surplus and the too old ones are deleted, the newest are kept.
- **NEVER** The newest archives are removed.

#### Scenario: Logs are packed at the start and again and again, in the background

<!-- rule: Z3-271 -->

- **WHEN** Handy starts and runs on
- **THEN** Logs are packed at once and then again five minutes after each pass, in the background.
- **NEVER** Logs pile up until the next start, or the start waits for it.

#### Scenario: An archive keeps the date of its log

<!-- rule: K6-153 -->

- **WHEN** an old log is packed into a .log.gz file
- **THEN** The packed file has the date of the log it was made from, not the date of the packing; which files are the oldest and are deleted first goes by this date.
- **NEVER** After one packing run all old logs look new, and the wrong ones are deleted.

#### Scenario: An archive of that name exists: the new one gets a number

<!-- rule: P-027 -->

- **WHEN** An archive with the same name already exists
- **THEN** The new archive gets a number at the end of its name.
- **NEVER** An older archive is overwritten.

#### Scenario: Packing fails: the log text stays on the disk

<!-- rule: D-227 -->

- **WHEN** Packing a log fails
- **THEN** The log text stays on disk.

#### Scenario: A full log is still in use: it is left alone and tried again later

<!-- rule: K5-132 -->

- **WHEN** a full log is to be packed but cannot be renamed (still open, or a packed one is under way under that name)
- **THEN** It stays as it is, the other logs are packed, and the next pass 5 minutes later tries it again.
- **NEVER** A log that is still being written is removed or cut.

#### Scenario: Handy ended while packing: the next pass finishes it

<!-- rule: D-226 -->

- **WHEN** Handy ended while it packed a log
- **THEN** The next pass finishes it.
- **NEVER** A half-packed log stays for ever.

#### Scenario: A half-written archive is deleted and made again from the original

<!-- rule: K6-154 -->

- **WHEN** Handy was closed or crashed while it packed a log, so a half-written file handy_....log.gz.tmp is left
- **THEN** The next run deletes this half file and packs the log again from the original, which is still there; only files whose name starts with handy_ are touched.
- **NEVER** Half files pile up in the log folder, or a half file is taken for a good one and the original is deleted.

### Requirement: The user finds the folders with logs and data

Handy SHALL show and open the folders that this copy really writes to, for an installed copy as well as for a portable one.

#### Scenario: Log folder shown or opened: the one this copy really writes to

<!-- rule: Z7-204 -->

- **WHEN** The log folder is shown or opened on About
- **THEN** A portable copy names data/logs beside the program, an installed one the log folder of the system.
- **NEVER** An empty folder of another copy is shown.

#### Scenario: Portable copy: logs go to data/logs beside the program

<!-- rule: D-206 -->

- **WHEN** Handy runs as a portable copy and can write to the data folder beside the program
- **THEN** Its logs are written to data/logs beside the program, the same folder that the Open button shows.
- **NEVER** The button opens an empty folder in the user profile.

#### Scenario: Data folder opened: the one this copy really uses

<!-- rule: K5-147 -->

- **WHEN** The button for the data folder on About is pressed
- **THEN** The file manager opens the folder this copy really uses; for a portable copy that is the one beside the program.
- **NEVER** A user of a portable copy edits or removes the data of the installed one.

#### Scenario: Folder paths are shown whole and can be copied

<!-- rule: K6-041 -->

- **WHEN** the data folder or the log folder is shown on About
- **THEN** The whole path is visible, broken over several lines if needed, and can be marked and copied; Open beside it opens the folder and cannot be pressed while the path is not known.
- **NEVER** A path is cut off or cannot be copied for support.

#### Scenario: Log folder not known: Open is locked and a read error is shown

<!-- rule: G-480 -->

- **WHEN** the log folder is not known
- **THEN** Open cannot be pressed; a failure to read it is shown in its place.

### Requirement: The Debug page is hidden until it is asked for

Handy SHALL keep the settings for troubleshooting on a page of their own that appears only while debug mode is on, and SHALL offer a keyboard shortcut for it.

#### Scenario: Ctrl+Shift+D or Cmd+Shift+D shows or hides the Debug page

<!-- rule: P-261 -->

- **WHEN** Ctrl+Shift+D (Cmd+Shift+D on a Mac) is pressed in the main window
- **THEN** Debug mode is switched on or off, and the Debug page appears or goes.
- **NEVER** There is no way to the log level.

#### Scenario: Fresh install: debug mode is off

<!-- rule: K6-170 -->

- **WHEN** a fresh install
- **THEN** Debug mode is off, so the Debug page and its settings are not in the sidebar.

#### Scenario: Debug mode off: the Debug page is not listed

<!-- rule: G-046 -->

- **WHEN** debug mode is off
- **THEN** The Debug page is not listed.

#### Scenario: What the Debug page holds

<!-- rule: K5-155 -->

- **WHEN** debug mode is on and the Debug page is opened
- **THEN** It holds the log level, the sound set, the threshold for custom words and the always-on microphone, and on a laptop also the microphone for a closed lid.
- **NEVER** A stored choice has no control any more and cannot be changed back.

### Requirement: Failures keep their full reason

When an update, a proxy test or a file transcription fails, Handy SHALL tell or log the reason, for an update and a proxy test with all its causes, and setup SHALL leave a trace of what it did during an update.

#### Scenario: Setup runs for an update: its steps are in installer.log

<!-- rule: P-151 -->

- **WHEN** Setup runs for an update that Handy started
- **THEN** Its steps are added to installer.log in the log folder: how long it waited for the old program and that the files were installed.
- **NEVER** A failed silent update leaves no trace.

#### Scenario: Update or proxy test fails: the message names the error and all its causes

<!-- rule: Z7-193 -->

- **WHEN** an update or a proxy test fails
- **THEN** The message gives the error and all its causes, outermost first, joined with ': '; a proxy test gives the proxy's own refusal instead when that is known.
- **NEVER** Only 'error sending request' without the reason.

#### Scenario: A cause that is already in the message is not repeated

<!-- rule: Z7-194 -->

- **WHEN** a cause repeats what the message already says
- **THEN** It is not added a second time.

#### Scenario: File transcription fails: a warning names the file and the reason

<!-- rule: K5-089 -->

- **WHEN** the transcription of a file fails
- **THEN** The log gets a warning with the path of the file and the reason; a cancel is no failure and is not logged as one.
- **NEVER** A failed file leaves no trace to look at.

### Requirement: The log explains how sound was recorded

At the normal log level Handy SHALL write which microphone it opened and in which format, how long each phase of the start took and what was kept at the stop, so that a silent, late or cut take can be explained, and SHALL NOT write what was said.

#### Scenario: Microphone opened: the log names device, sample rate, channels and format

<!-- rule: Z8-033 -->

- **WHEN** a microphone is opened
- **THEN** The log names the device, its sample rate, channels and sample format.
- **NEVER** A report of a silent take cannot be explained.

#### Scenario: First sound arrives: one line gives the time of each phase

<!-- rule: H4-014 -->

- **WHEN** A microphone opens, or system audio that is recorded on its own, and the first audio arrives
- **THEN** One line at the normal log level gives the time of each phase and the total.
- **NEVER** The start delay of a user's microphone cannot be seen in a release log.

#### Scenario: "Too quiet" hint: one line each time with the noise level of the room

<!-- rule: K5-070 -->

- **WHEN** the 'too quiet' hint is raised during a take
- **THEN** The log gets one line for each time, with the noise level of the room in dBFS and no word of what was said; without a speech detector there is neither hint nor line.
- **NEVER** A report 'my words are missing' cannot be told from a microphone that is off.

### Requirement: The log explains work done in the background

Handy SHALL note in the log when clean-up by age removed audio files and when a job for files or folders cannot use the saved graphics card, so that missing audio or a slow job can be explained.

#### Scenario: Clean-up by age removed audio files: at level Debug the log says how many

<!-- rule: K3-142 -->

- **WHEN** Clean-up by age removed audio files and the log level is Debug or Trace
- **THEN** The log says how many; when none was removed it says nothing.

#### Scenario: Saved graphics card is gone: the log names it and how many there are

<!-- rule: K3-053 -->

- **WHEN** Whisper is loaded for files or folders and the saved graphics card number does not exist
- **THEN** The log line starts with "translator:" and names the number and how many cards there are.
- **NEVER** A slow file job cannot be explained from the log.

### Requirement: The log explains why a Remote Desktop shortcut was not kept

When a shortcut that should stay on this PC goes to a Remote Desktop session instead, Handy SHALL write its name and the true reason to the log, at most one line a second, with the number of such presses when there were several.

#### Scenario: Ticked shortcut went to the session: the log names the true reason

<!-- rule: Z5-020 -->

- **WHEN** a ticked shortcut went to the session
- **THEN** The log names the true reason: hook not ready, key held before, modifier held before, Windows key, focus elsewhere, queue full.
- **NEVER** A wrong reason sends the search the wrong way.

#### Scenario: Modifier held when the session got the keyboard: the log says that

<!-- rule: Z5-080 -->

- **WHEN** a ticked shortcut was let through because a modifier was held when the session got the keyboard
- **THEN** The log says just that, so the user knows to press again.

#### Scenario: Pressed before the hook was ready: the log says so

<!-- rule: Z5-081 -->

- **WHEN** a ticked shortcut is pressed when a session was just entered, or while the hook still waits for a kept key to be released
- **THEN** The log says that the hook was not ready and names these two causes.

#### Scenario: Not kept just before the session is left: noted at once

<!-- rule: Z5-059 -->

- **WHEN** a ticked shortcut was not kept just before the session is left
- **THEN** Its note is in the log at once.
- **NEVER** It shows up in the next session.

#### Scenario: Session loses the keyboard: noted, with how often the hook was put back

<!-- rule: Z5-051 -->

- **WHEN** a session loses the keyboard
- **THEN** The log says so and how often the hook had to be put back.

#### Scenario: Several shortcuts let through within a second: one line with the number

<!-- rule: Z5-062 -->

- **WHEN** several ticked shortcuts were let through within a second
- **THEN** One line gives the last one and how many.

#### Scenario: Nothing let through: nothing is logged

<!-- rule: Z5-061 -->

- **WHEN** no ticked shortcut was let through since the last look
- **THEN** Nothing is logged.
- **NEVER** One line a second.

#### Scenario: Shortcut names read like Ctrl+Alt+P

<!-- rule: Z5-014 -->

- **WHEN** the log names a shortcut that was not kept
- **THEN** It reads like Ctrl+Alt+P or Ctrl+Page Down; an unknown key is shown by its number.

#### Scenario: Several modifiers are named in the order Ctrl, Alt, Shift

<!-- rule: Z5-078 -->

- **WHEN** a shortcut with several modifiers is named in the log
- **THEN** They stand in the order Ctrl, Alt, Shift, then the key.

#### Scenario: Function keys are named by their own number

<!-- rule: Z5-079 -->

- **WHEN** a shortcut on a function key is named in the log
- **THEN** F1 to F24 are named by their own number.
- **NEVER** F2 is written as F3.

### Requirement: Handy costs little while it waits in the background

While Handy only waits for a shortcut, it SHALL NOT work through input events that it does not need.

#### Scenario: Mouse moved while Handy waits on Windows: no work for Handy

<!-- rule: P-358 -->

- **WHEN** Handy runs in the background on Windows
- **THEN** Raw events of mouse and keyboard devices are left out before they reach it.
- **NEVER** Every mouse move costs processor time.

### Requirement: The times in the logs can be matched with a clock

Every line that Handy writes to handy.log and that setup writes to installer.log SHALL begin with its date and time to the second: UTC in handy.log, the local time of the PC in installer.log.

#### Scenario: handy.log gives UTC, not the local time

<!-- rule: M1-017 -->

- **WHEN** Handy writes a line to handy.log
- **THEN** The line begins with date and time in UTC, not in the time zone of the PC, like [2026-10-31][13:05:09]; for a PC in Germany that is 14:05:09 on this day.

#### Scenario: installer.log gives the local time and the new version

<!-- rule: M1-018 -->

- **WHEN** Setup writes a line to installer.log during an update
- **THEN** The line begins with date and time in the time zone of the PC, unlike handy.log, and with the version that is being installed, like [2026-10-31 04:02:10] 2.8.1.
