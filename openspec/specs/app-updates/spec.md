# app-updates

## Purpose

How an installed copy of Handy Tool learns about a new version, downloads it and installs it without disturbing the person who uses it: the daily check, Check now, the silent window at night, the update status in the sidebar and on the update settings, the notice after a failed update, and the What's new page. What setup puts on a PC belongs to install-and-startup; how a release is built, signed and published belongs to release-delivery.

## Requirements

### Requirement: Updates are installed only with the user's consent

Handy SHALL announce a new version. It SHALL start an update only after the user asked for it with a button such as Update now, or by itself if silent installs are switched on when that update begins. With update checks switched off, Handy SHALL look for a new version only after a click of the user, such as Check now.

#### Scenario: Daily check finds a new version while silent installs are off: it is only announced

<!-- rule: P-109 -->

- **WHEN** The daily check finds a newer version and silent install is off (the default)
- **THEN** The version is only announced.
- **NEVER** An install nobody asked for.

#### Scenario: Fresh install: daily check on, silent installs off

<!-- rule: Z7-259 -->

- **WHEN** A fresh install, or a copy where no update setting was ever changed
- **THEN** Automatic checks are on, silent installs are off, the update time is 04:00 and the spread is 30 minutes.
- **NEVER** An update is installed without a decision of the user.

#### Scenario: Automatic checks off: no request on its own, Check now still works

<!-- rule: P-128 -->

- **WHEN** Automatic checks are off
- **THEN** No request is made by itself. Check now still works, and so does a click on the version number in the sidebar, which checks when nothing is known yet.
- **NEVER** A network call the user switched off.

#### Scenario: Check now finds a new version: the check itself only announces it

<!-- rule: K5-109 -->

- **WHEN** Check now is pressed and a newer version exists
- **THEN** The check only announces it. With silent installs off nothing is downloaded until Install is pressed; with silent installs on the update is installed in the silent window, which can be within a minute when that window is open right now.
- **NEVER** Handy restarts for a user who only wanted to look and never switched silent installs on.

#### Scenario: Automatic checks switched off: silent installs go off with them

<!-- rule: D-086 -->

- **WHEN** Automatic update checks are switched off
- **THEN** Silent installs are switched off in the same step.
- **NEVER** Silent installs stay on while no check runs, a state the settings page cannot show.

#### Scenario: Silent installs asked for while checks are off: refused with a reason

<!-- rule: D-352 -->

- **WHEN** Silent updates are switched on while checks are off
- **THEN** They stay off and an error says why.

#### Scenario: Install asked for with no known update: a clear reason instead of silence

<!-- rule: P-114 -->

- **WHEN** Install is asked for before any check has found an update
- **THEN** It fails with the reason "Check for updates before installing".
- **NEVER** A crash, or a button press that does nothing.

### Requirement: An update never cuts off dictation or a file job

Handy SHALL start the installer only while no take is recorded or transcribed, no file is transcribed on the Files page, no recording is transcribed again and no speakers are told apart, and SHALL refuse new takes in the short moment before the installer. When the install fails while Handy is still running, dictation SHALL work again.

#### Scenario: Update ready during a take, a file or speaker recognition: it waits until nothing runs

<!-- rule: F-380 -->

- **WHEN** An update is ready to install while a take is recorded or transcribed, a file is transcribed on the Files page, a recording is transcribed again or speakers are told apart
- **THEN** The install waits until none of these runs any more. A silent install whose time window closes before that is put off, and a file job that starts in the very last moment stops the install with a message.
- **NEVER** The installer cuts off a recording, a transcription or a file job whose text is only in memory.

#### Scenario: Install begins: takes are blocked from then on so none can be cut off

<!-- rule: T-393 -->

- **WHEN** an update is ready to install
- **THEN** It starts only when no take is recorded or transcribed and no file job runs. New takes and new file jobs are refused from then on, until the install fails or Handy closes.
- **NEVER** A take that is still recorded or transcribed, or a file job, is cut off.

#### Scenario: Handy got busy at the last moment: the install stops and dictation works

<!-- rule: T-394 -->

- **WHEN** A take or a file job starts between the reservation for the update and the installer
- **THEN** The install stops with the reason that Handy was no longer idle, the card shows it as failed, and takes work again.
- **NEVER** Shortcuts stay blocked after a stopped install.

#### Scenario: Slow answer to the update request: takes are not blocked for good

<!-- rule: F-324 -->

- **WHEN** The coordinator does not answer the updater in 2 s
- **THEN** The late reservation is released again.
- **NEVER** No dictation until a restart.

#### Scenario: Waiting for a free moment: looked at every 15 s at night, every second on request

<!-- rule: T-479 -->

- **WHEN** an update waits for the app to be idle
- **THEN** It looks again every 15 s when silent, every second when the user asked.

#### Scenario: Update ready during a take or a file: the card says it waits

<!-- rule: G-368 -->

- **WHEN** an update is ready while a take or a file runs
- **THEN** The card says that it waits until Handy is idle.
- **NEVER** A take is cut off by the installer.

#### Scenario: Update waits for a free moment: its button stays usable

<!-- rule: H2-105 -->

- **WHEN** an update waits until Handy is idle
- **THEN** Its button can still be pressed.
- **NEVER** A wait that ran out leaves an update that can never be installed.

### Requirement: Installed copies can trust and reach every update

As an in-app update, Handy SHALL install only a file signed with the key built into it. The published update file SHALL lie at one fixed address, and the download address in it SHALL carry the same version number as the update file itself.

#### Scenario: Approved release: the installer is signed, and in-app updates accept nothing else

<!-- rule: P-163 -->

- **WHEN** A release was approved in the release gate
- **THEN** The publish step signs the Windows installer, and as an in-app update Handy installs only a file whose signature fits the public key built into it.
- **NEVER** An unsigned or foreign installer is accepted as an in-app update.

#### Scenario: The updater finds the update file at one lasting address

<!-- rule: P-164 -->

- **WHEN** An installed copy with the built-in updater, which came with version 1.0.0, checks for updates
- **THEN** It reads latest.json of the release marked Latest. The address names no version, so it stays the same from release to release.
- **NEVER** A new release changes the address that installed copies ask.

#### Scenario: Download address uses the file name GitHub really gives

<!-- rule: P-222 -->

- **WHEN** The download address is built
- **THEN** It uses the name GitHub gives the file (space becomes a dot).
- **NEVER** Every update download answers 404.

#### Scenario: Installer of another version given: no update file is made

<!-- rule: P-219 -->

- **WHEN** The manifest is made for an installer of another version
- **THEN** The script stops.
- **NEVER** latest.json names a version its file does not have.

#### Scenario: Old and new copies both find their entry in the update file

<!-- rule: P-221 -->

- **WHEN** Old and new clients read latest.json
- **THEN** Both key names are present with the same file.
- **NEVER** One generation of clients stops updating.

#### Scenario: Empty or damaged signature: no update file is made

<!-- rule: P-220 -->

- **WHEN** The signature file is empty or damaged
- **THEN** The script stops.
- **NEVER** A manifest with an unusable signature.

#### Scenario: Libraries are updated: the updater part stays at the tried version

<!-- rule: K6-096 -->

- **WHEN** The libraries of Handy are updated
- **THEN** The part that installs updates stays at exactly version 2.9.0; it is raised only on purpose, after an update from an installed copy to a new one was tried by hand.
- **NEVER** Installed copies can no longer update themselves and only a setup by hand helps.

### Requirement: Silent installs keep to the night window

With silent installs on, Handy SHALL download and install updates without windows and only inside the chosen window, which lies around a local time of day and is spread by a random number of minutes. Outside this window Handy SHALL NOT restart by itself.

#### Scenario: Silent installs on: check and install at the chosen time plus a daily random offset

<!-- rule: T-397 -->

- **WHEN** Silent installs are on and the window has come
- **THEN** The daily check starts at the chosen time plus an offset drawn for that day, and a found update is installed only while the window is open.
- **NEVER** Every PC asks at the same second, or an update is installed outside the window.

#### Scenario: Window closes while the update still waits: put off to the next night

<!-- rule: F-398 -->

- **WHEN** The night window closes while a silent update waits for a free moment
- **THEN** The install is put off to the next window.
- **NEVER** Handy closes and restarts during the work day.

#### Scenario: PC was off during the window: a late check, no install

<!-- rule: T-401 -->

- **WHEN** the PC was off during the window
- **THEN** When the last good check is 24 hours old or more, one check is made later that day; it only looks for a new version, nothing is installed.
- **NEVER** The app restarts by day.

#### Scenario: Time and spread never changed: updates run between 03:30 and 04:30

<!-- rule: Z4-014 -->

- **WHEN** Silent installs are switched on and neither the time nor the spread was ever changed
- **THEN** The window is 04:00 local time with a spread of up to 30 minutes to each side.
- **NEVER** Every copy asks at exactly the same minute, or another default than the documented one is used.

#### Scenario: The updater starts the installer: no installer window appears

<!-- rule: P-162 -->

- **WHEN** The updater starts the installer
- **THEN** It runs without windows.
- **NEVER** An installer window during a silent update.

#### Scenario: The window reaches the spread to both sides, over midnight too

<!-- rule: T-398 -->

- **WHEN** A time and a spread are set
- **THEN** The window goes from the time minus the spread to the time plus the spread (at most 180 minutes each way), over midnight too.

#### Scenario: Time 00:10 with 30 minutes spread at 23:50: the window is open

<!-- rule: P-134 -->

- **WHEN** The update time with its spread crosses midnight (00:10 +-30 min, now 23:50)
- **THEN** The window belongs to the right day and is open.
- **NEVER** Updates near midnight never run.

#### Scenario: New day or changed schedule: a new random minute, and no identifier

<!-- rule: P-136 -->

- **WHEN** A new day begins or the schedule is changed
- **THEN** The minute of the check is drawn again within the spread, from clock noise only; the number stays on the PC.
- **NEVER** All copies call at the same minute, or an identifier is made.

#### Scenario: Checked by hand today: the update is still installed at night

<!-- rule: P-140 -->

- **WHEN** The user checked by hand today
- **THEN** The daily check is skipped, but a found update is still installed in the silent window.
- **NEVER** A manual check stops the silent install.

#### Scenario: Update time 04:30: the window is around 04:30 local time

<!-- rule: Z4-224 -->

- **WHEN** The chosen update time is 04:30
- **THEN** The window is around 04:30 local time of that day.
- **NEVER** The minutes are dropped, or UTC is used.

#### Scenario: Saved update time cannot be read: 04:00 is used

<!-- rule: P-387 -->

- **WHEN** The saved update time is not a time of day (HH:MM)
- **THEN** 04:00 is used.
- **NEVER** The scheduler stops.

#### Scenario: 23:59 is a valid update time, 24:00 is not

<!-- rule: P-133 -->

- **WHEN** The saved time is read
- **THEN** 04:00 and 23:59 are valid and 24:00 is refused.
- **NEVER** A time outside the day is used.

#### Scenario: The chosen time is skipped by summer time: the next real minute is used

<!-- rule: T-402 -->

- **WHEN** The chosen time does not exist that night because summer time begins
- **THEN** The next minute that exists is used.
- **NEVER** No check that night, or a crash.

### Requirement: Handy looks for a new version once a day

While automatic checks are on, Handy SHALL look for a new version once a day and catch up after a missed window. It SHALL NOT repeat a failed check by itself on the same day, and a state file that cannot be written SHALL NOT stop it.

#### Scenario: The daily check fails or crashes: it is not repeated that day

<!-- rule: F-382 -->

- **WHEN** The daily check fails or crashes
- **THEN** It is noted before the network is used, so it runs once a day.
- **NEVER** A loop of checks.

#### Scenario: Window missed: a late check only when the last good one is 24 hours old

<!-- rule: Z4-216 -->

- **WHEN** The window of the day has passed without a check and Handy decides whether to check late
- **THEN** A late check is made only when the last good check is 24 hours old or more.
- **NEVER** A check at every start, or none for days.

#### Scenario: No good check is known: it counts as too old and a late check is made

<!-- rule: Z4-217 -->

- **WHEN** No good check was ever stored, or its time cannot be read
- **THEN** It counts as too old, so a late check is made.
- **NEVER** Handy never checks again.

#### Scenario: A window over midnight counts for the day it belongs to

<!-- rule: Z4-215 -->

- **WHEN** The nightly check is tried in a window that goes over midnight
- **THEN** The day the window belongs to is noted as done, not the calendar day.
- **NEVER** The same window checks twice, or the next night is skipped.

#### Scenario: The schedule is looked at at the start and then every minute

<!-- rule: Z4-212 -->

- **WHEN** Handy starts
- **THEN** The update schedule is looked at once at the start, then every 60 seconds until Handy ends.
- **NEVER** A missed night is noticed only a day later.

#### Scenario: Update settings changed: the new schedule counts at once

<!-- rule: Z3-061 -->

- **WHEN** Automatic checks, silent installs, the update time or the spread are changed
- **THEN** The new schedule counts at once.
- **NEVER** The old time is used until the next check or a restart.

#### Scenario: Checks switched off and no result known: the status says disabled

<!-- rule: T-476 -->

- **WHEN** update checks are switched off and no result of a check is known
- **THEN** The status says disabled and no request is made.

#### Scenario: The last check is kept in updater_state.json in the data folder

<!-- rule: D-405 -->

- **WHEN** The updater keeps its last check time
- **THEN** It is in updater_state.json in the data folder in use.

#### Scenario: updater_state.json is damaged: the updater starts afresh

<!-- rule: D-318 -->

- **WHEN** updater_state.json is damaged
- **THEN** The updater starts with a fresh state.
- **NEVER** Start stopped.

#### Scenario: The folder for updater_state.json cannot be made: Handy goes on

<!-- rule: Z4-225 -->

- **WHEN** The folder for updater_state.json cannot be made
- **THEN** It is logged, nothing is written and Handy goes on.
- **NEVER** Handy ends.

#### Scenario: updater_state.json cannot be written: the schedule goes on from memory

<!-- rule: Z4-226 -->

- **WHEN** updater_state.json cannot be written
- **THEN** It is only logged; until the next start the schedule goes on from memory.
- **NEVER** The updater stops, or the check repeats every minute in this run.

### Requirement: Checks and downloads end in time and never overlap

Every update check and download SHALL end within a fixed time, SHALL use the same network settings as the rest of Handy, and SHALL run one after the other, so that never two installers start.

#### Scenario: Check, download and install asked for together: one after the other

<!-- rule: T-383 -->

- **WHEN** A check, a download and an install are asked for at the same time, by the user or by the scheduler
- **THEN** They run one after the other.
- **NEVER** Two downloads or two installers run.

#### Scenario: Proxy configured: updates go through it like every other request

<!-- rule: T-390 -->

- **WHEN** An update is checked for or downloaded and a proxy is configured
- **THEN** It goes through the same proxy as every other request of Handy.
- **NEVER** Updates fail behind a company proxy while everything else works.

#### Scenario: Update server does not answer: the check fails after 30 seconds

<!-- rule: T-382 -->

- **WHEN** The update server does not answer
- **THEN** The check ends after 30 seconds as failed.
- **NEVER** The status stays on checking.

#### Scenario: Slow or dead line: a download may take up to 15 minutes, then it fails

<!-- rule: P-101 -->

- **WHEN** An installer is downloaded over a slow or dead line
- **THEN** The download may take up to 15 minutes; after that it ends as failed.
- **NEVER** The 30-second limit of the check ends a download, or a dead download runs for ever.

#### Scenario: Check now within 5 seconds of a good check: the known result is given

<!-- rule: P-107 -->

- **WHEN** A check is asked for within 5 seconds of a check that ended well
- **THEN** The known result is returned without a second request.
- **NEVER** Two checks race each other.

#### Scenario: Check now right after a failed check: a new request is made

<!-- rule: K5-107 -->

- **WHEN** a check failed and Check now is pressed again at once
- **THEN** A new request is made; only a check that ended well is shared for 5 s.
- **NEVER** The user mends the network and still gets the old error.

#### Scenario: A check says there is no newer version: a prepared download is dropped

<!-- rule: P-110 -->

- **WHEN** A check says that no newer version exists
- **THEN** An earlier prepared download is dropped.
- **NEVER** A withdrawn release is still installed.

#### Scenario: Update already downloaded: the kept file is used

<!-- rule: P-115 -->

- **WHEN** The update is already downloaded and install is asked for again
- **THEN** The kept download is used.
- **NEVER** The installer is downloaded again.

#### Scenario: Download runs: bytes and percent are reported all the time

<!-- rule: P-116 -->

- **WHEN** The download runs
- **THEN** updater-status events carry bytes and percent, each time the percent grows and otherwise about every 250 ms while data arrives.
- **NEVER** A flood of events, or a frozen bar.

#### Scenario: Size of the installer not told by the server: bytes without a percent

<!-- rule: K5-108 -->

- **WHEN** The download server does not tell the size of the installer
- **THEN** From the first data on, the status carries the bytes loaded so far and no percent.
- **NEVER** A made-up percent.

### Requirement: A failed check is told only to the person who asked

A check that Handy makes by itself SHALL stay silent when it fails; a check that the user started SHALL show the full reason.

#### Scenario: Check now fails: the full reason is shown, not "up to date"

<!-- rule: P-105 -->

- **WHEN** The user presses Check now and it fails
- **THEN** The full error chain is shown (shortened).
- **NEVER** "Up to date" is shown after a failed check.

#### Scenario: Daily check fails without network: it is only logged

<!-- rule: P-104 -->

- **WHEN** A check that Handy makes by itself fails, for example without network
- **THEN** It is only logged; no error is shown.
- **NEVER** An error message appears by itself, at night or every morning on an offline PC.

### Requirement: Setup takes over cleanly from the running program

When an update is installed, Handy SHALL close its local server first, and setup SHALL wait up to about a minute for the old program to end and write down what it did.

#### Scenario: handy.exe still in use after 60 seconds: noted, and setup goes on

<!-- rule: H5-016 -->

- **WHEN** the setup of an update that Handy started waited about 60 s and handy.exe is still in use
- **THEN** That is written to installer.log and the normal "app is running" step of the installer goes on.
- **NEVER** The installer waits without end, or stops without a trace.

#### Scenario: Handy ends for the installer: the local server is stopped first

<!-- rule: T-389 -->

- **WHEN** The updater ends Handy to install
- **THEN** The local server is stopped and its discovery file is removed.
- **NEVER** A discovery file stays behind that leads scripts to a server that is gone.

#### Scenario: Setup of an update is done: Handy starts again by itself in the new version

<!-- rule: M1-004 -->

- **WHEN** The setup of an update that Handy started is done
- **THEN** Handy starts again by itself, in the new version, without a click and without an installer window.
- **NEVER** Handy stays closed after an update at night, and in the morning the shortcuts do nothing.

### Requirement: An update that did not take effect is reported

Handy SHALL try to write down the expected version before it starts the installer. When the installed program finds a valid note of that kind at its next start, it SHALL try to remove the note at once, and SHALL say so when the old version still runs. If the install fails while Handy is still running, Handy SHALL show the reason.

#### Scenario: Still the old version after an update: the user is told

<!-- rule: D-403 -->

- **WHEN** Handy starts after an update was begun and still has the old version
- **THEN** The user is told that the update did not take effect, with both version numbers and a link to the download.
- **NEVER** "Up to date", or silence.

#### Scenario: Installer about to start: the expected version is written down first

<!-- rule: T-396 -->

- **WHEN** The installer is about to start
- **THEN** The expected version is written to the data folder before that.
- **NEVER** A failed update can never be noticed.

#### Scenario: Installer cannot be unpacked: reason shown, dictation works again

<!-- rule: P-120 -->

- **WHEN** The installer cannot be unpacked or prepared, so that the install fails while Handy is still running
- **THEN** The reason is shown, the note about the pending update is removed and dictation works again.
- **NEVER** Shortcuts stay dead until a restart.

#### Scenario: Notice about a failed update stays until it is dismissed

<!-- rule: P-143 -->

- **WHEN** The last update did not take effect
- **THEN** A notice in the sidebar says so and stays until it is dismissed or Handy is closed.
- **NEVER** The notice is seen only by someone who opens the update panel.

#### Scenario: Update failed: the card gives the reason, Try again and a download link

<!-- rule: H2-104 -->

- **WHEN** an update failed
- **THEN** The card gives the reason, Try again, which looks for the update anew, and a link to the download.
- **NEVER** The card goes away and the user believes the update is in place.

#### Scenario: pending-update.json names the expected version, the old version and the time

<!-- rule: Z4-221 -->

- **WHEN** The installer is about to start
- **THEN** pending-update.json holds the expected version, the version running now and the time of the start.
- **NEVER** Without the old version a failed update cannot be told from one done by hand.

#### Scenario: Result of the last update was read: the note is removed, so it is told once

<!-- rule: P-126 -->

- **WHEN** Handy starts and finds pending-update.json from an update that was begun
- **THEN** It works out from the versions whether the update took effect and removes the file, whatever the result and also when the file is damaged.
- **NEVER** The same message at every start.

#### Scenario: Another version was installed by hand: the update counts as done

<!-- rule: P-124 -->

- **WHEN** Handy starts after an update was begun and its version is neither the old one nor the expected one
- **THEN** The update counts as done.
- **NEVER** "Did not take effect" is shown for a version the user installed by hand.

#### Scenario: The result is asked for more than once in a run: the same answer each time

<!-- rule: P-127 -->

- **WHEN** The sidebar asks for the outcome more than once (remount, reload)
- **THEN** It gets the same answer each time.
- **NEVER** The first reader uses it up and the notice disappears.

#### Scenario: Portable copy started meanwhile: it leaves the installed copy's note alone

<!-- rule: P-125 -->

- **WHEN** A portable copy starts while an update of the installed copy is pending or has failed
- **THEN** The portable copy neither reads nor removes the note.
- **NEVER** The portable copy swallows the result of the installed copy.

#### Scenario: Started as the expected version: the pending fields of the schedule file are cleared

<!-- rule: Z4-219 -->

- **WHEN** Handy starts as the version that updater_state.json names as being installed
- **THEN** The fields pending_update_from, pending_update_to and pending_update_at are cleared; with any other version they stay.
- **NEVER** Old notes are taken for a running update.

#### Scenario: Data folder missing: it is made so that the note can be written

<!-- rule: Z4-220 -->

- **WHEN** An update is installed and the data folder is missing
- **THEN** The folder is made, so the note about the update can be written.

#### Scenario: The note cannot be written: the update still goes on

<!-- rule: Z4-222 -->

- **WHEN** The note about the update cannot be written (disk full, no rights)
- **THEN** It is only logged and the update goes on.
- **NEVER** The update is refused.

### Requirement: Copies that cannot update themselves lead to the download

Handy SHALL replace itself only in a copy installed on Windows. A portable copy SHALL still announce a new version and SHALL lead to the download page instead of installing it. A copy on macOS or Linux SHALL never start an install.

#### Scenario: Portable folder is read-only: the copy still counts as portable

<!-- rule: D-207 -->

- **WHEN** The file portable.marker is beside the program but the data folder there cannot be written
- **THEN** The copy still counts as portable for updates.
- **NEVER** The installer runs over a portable copy and makes an installed one of it.

#### Scenario: Install asked for in a portable copy: refused with a pointer to the portable download

<!-- rule: P-112 -->

- **WHEN** An install is asked for in a portable copy
- **THEN** It is refused with the reason that portable copies are replaced by the portable download.
- **NEVER** The installer runs over the portable copy, or changes the installed version.

#### Scenario: New version found in a portable copy: only announced

<!-- rule: Z4-223 -->

- **WHEN** A new version is found in a portable copy, also with silent installs on
- **THEN** Nothing is installed by itself; the version is only announced. A copy on macOS or Linux installs nothing by itself either.
- **NEVER** A portable copy is replaced by an installation, or a download that can never be installed runs every night.

#### Scenario: Silent installs switched on in a portable copy: refused

<!-- rule: D-087 -->

- **WHEN** Silent installs are switched on in a portable copy
- **THEN** It is refused with a reason.
- **NEVER** A portable copy is turned into an installed one, or a switch does nothing.

#### Scenario: New version for a portable copy: the card opens the download page

<!-- rule: G-367 -->

- **WHEN** A new version exists and Handy runs as a portable copy
- **THEN** The card offers the download page instead of an install.
- **NEVER** An install button that always fails.

#### Scenario: Install asked for on macOS or Linux: refused as unsupported

<!-- rule: P-113 -->

- **WHEN** An install is asked for on macOS or Linux
- **THEN** It is refused, and the status says that in-place updates are only for Windows.
- **NEVER** A Windows installer is downloaded there.

#### Scenario: Portable copy: the silent switch says that its folder is replaced instead

<!-- rule: Z7-266 -->

- **WHEN** Handy runs as a portable copy
- **THEN** The text at the silent switch says that a portable copy is updated by replacing its folder.

#### Scenario: Status "unsupported": the page says that portable copies cannot be updated in place

<!-- rule: Z7-268 -->

- **WHEN** the update status is 'unsupported' (an install was asked for in a portable copy)
- **THEN** A line says that portable copies cannot be updated in place.

### Requirement: The version line in the sidebar claims only what was checked

The version at the bottom of the sidebar SHALL show whether an update is waiting, whether the last check found nothing newer, or that nothing is known. It SHALL say "up to date" only after a check that still counts.

#### Scenario: "Up to date" only after a check, otherwise Check now is offered

<!-- rule: G-050 -->

- **WHEN** No update is offered
- **THEN** After a good check the version line shows that Handy is up to date; with no check yet it offers Check now.
- **NEVER** Up to date is claimed without a check.

#### Scenario: A check the user started is running: the version line says so

<!-- rule: K2-110 -->

- **WHEN** A check that the user started is running
- **THEN** The version line says that Handy is checking.
- **NEVER** The line says up to date before the answer is there.

#### Scenario: Icon by the version: accent arrow, green tick or grey arrow

<!-- rule: H6-069 -->

- **WHEN** An update was found, loads or waits for the restart
- **THEN** The icon beside the version is an arrow in the accent colour; it is a tick when the last check found nothing newer, and a grey arrow in every other case (nothing checked yet, checking, check failed).

#### Scenario: Start after an update: the check that found this version still counts

<!-- rule: T-385 -->

- **WHEN** Handy starts, and the last good check is less than 24 hours old and knew no version newer than the running one
- **THEN** That check still counts: the status is up to date, with the time of that check.
- **NEVER** "Up to date" is shown because of a check that knew a newer version.

#### Scenario: Start after a check that found a newer version: status unknown, not up to date

<!-- rule: P-141 -->

- **WHEN** Handy starts and the last check (under 24 h) had found a newer version
- **THEN** The status is "unknown", not "up to date".
- **NEVER** A green check although an update is known.

#### Scenario: Version clicked while nothing is known: the panel opens and a check starts

<!-- rule: G-056 -->

- **WHEN** The version in the sidebar is clicked and there is no recent result (never checked, or the last check failed)
- **THEN** The panel opens and a check starts at once.
- **NEVER** An empty panel.

### Requirement: The update card says what is happening and what can be done

While an update is known, runs or failed, Handy SHALL show one card in the sidebar that names the state and offers only actions that work on this copy. The card for an available update SHALL go away when the user puts it off.

#### Scenario: Which states show a card and which do not

<!-- rule: Z4-290 -->

- **WHEN** No update is known, also with checks off, or an install was refused as unsupported
- **THEN** No update card is shown; the states checking, available, downloading, ready, installing and failed show one.
- **NEVER** A card without a message, or a failed update nobody sees.

#### Scenario: Update panel open: the card is not shown twice

<!-- rule: G-055 -->

- **WHEN** the update panel is open
- **THEN** The banner does not repeat the same update state.

#### Scenario: Panel open during an update: its card replaces "no new version"

<!-- rule: K3-221 -->

- **WHEN** An update is found, being downloaded or ready while the panel is open
- **THEN** Its card stands there in place of "no new version".
- **NEVER** "No new version" beside a running update.

#### Scenario: Panel open and nothing newer found: it says there is no new version

<!-- rule: H6-070 -->

- **WHEN** The update panel is open and the last check found nothing newer
- **THEN** It says that there is no new version.

#### Scenario: No update on its way: the panel offers Update now

<!-- rule: G-369 -->

- **WHEN** No update is on its way and the panel is open
- **THEN** The panel offers Update now, which looks for one; it cannot be pressed again while the check runs.

#### Scenario: Check in the panel fails: a new check can be started at once

<!-- rule: K3-220 -->

- **WHEN** A check for updates that was started in the panel fails (no network)
- **THEN** The panel shows the card with the reason and Try again, so a new check can be started at once.
- **NEVER** The button stays at "Checking" until a restart.

#### Scenario: Notice dismissed for one version: it stays away until something changes

<!-- rule: P-144 -->

- **WHEN** The user chose Remind me later for one version
- **THEN** The card of that version stays away until the user checks again, a newer version is found or Handy is restarted.
- **NEVER** Dismissing once hides all later versions.

#### Scenario: Automatic updates are offered on the card only while they are off

<!-- rule: K5-133 -->

- **WHEN** The card in the sidebar shows a new version that this copy can install
- **THEN** "Turn on automatic updates" is offered only while silent installs are off; Remind me later is there in both cases.
- **NEVER** A switch is offered that is on already.

#### Scenario: Automatic updates turned on from the card: the daily check goes on first

<!-- rule: Z4-291 -->

- **WHEN** "Turn on automatic updates" is pressed on the card while the daily check is off
- **THEN** The daily check is switched on first, then silent installs.
- **NEVER** Silent installs are refused because checks are off, or updates are "automatic" and nothing ever looks for one.

#### Scenario: Automatic updates turned on from the card: this update waits for the silent window

<!-- rule: Z4-292 -->

- **WHEN** "Turn on automatic updates" is pressed on the card
- **THEN** Silent installs are on from now on; the update on the card is installed in a silent window in which Handy is not busy, or when Install is pressed.
- **NEVER** Handy restarts outside the window because of this press.

#### Scenario: The arrow on the card turns only while a check runs

<!-- rule: K5-135 -->

- **WHEN** the update card is shown
- **THEN** Its arrow turns only while a check runs; a download has its own picture.
- **NEVER** The card looks busy although nothing runs.

#### Scenario: Escape closes the update panel

<!-- rule: G-489 -->

- **WHEN** the update panel is open and Escape is pressed
- **THEN** It closes.

### Requirement: The update status on screen follows the app

Every place that shows the update status SHALL take the current state from Handy when it opens, also in the middle of a download, and SHALL follow every change from then on.

#### Scenario: State changes: stored first, then sent, so a window opened later shows it too

<!-- rule: Z4-214 -->

- **WHEN** The update state changes
- **THEN** It is stored first and then sent to the window as "updater-status", so a window that opens later shows the same state.
- **NEVER** A download runs while the page says nothing.

#### Scenario: "Waits until idle" is worked out anew each time the status is asked for

<!-- rule: T-386 -->

- **WHEN** The status of an available update is asked for
- **THEN** "Waiting for idle" is worked out from whether a take runs at that moment.

#### Scenario: An old answer arrives after a newer event: the newer state stays

<!-- rule: G-101 -->

- **WHEN** An older answer about the update state reaches the version line or its panel after a newer event
- **THEN** The newer state stays.
- **NEVER** The version line or its panel goes back from downloading to idle.

#### Scenario: Sidebar shown while the state changes: no change is missed

<!-- rule: K5-158 -->

- **WHEN** The version line and its panel are shown while the update state changes
- **THEN** They listen first and ask for the state afterwards, so no change falls between the two; an answer that comes after they are gone is not used.
- **NEVER** The version line goes on showing an old state until Handy is restarted.

#### Scenario: Background check while the settings page is open: the page follows

<!-- rule: Z7-261 -->

- **WHEN** an update is checked for in the background while the page is open
- **THEN** The last check and the hints change as soon as the check ends, without opening the page again.

### Requirement: The update settings take only values that work

The update settings SHALL store only a real time of day and a spread of 0 to 180 minutes, SHALL show the window that results, and SHALL grey out what has no effect.

#### Scenario: Checks off or portable copy: silent installs cannot be switched on

<!-- rule: G-194 -->

- **WHEN** update checks are off, or Handy runs as a portable copy
- **THEN** Silent installation cannot be switched on.
- **NEVER** A portable copy tries to install over itself.

#### Scenario: A time that is not HH:MM is sent: refused, the old time stays

<!-- rule: D-088 -->

- **WHEN** An update time that is not HH:MM or not a time of day is sent
- **THEN** It is refused with an error and the saved time stays.
- **NEVER** An unusable time is saved.

#### Scenario: Unusable time typed: not saved, the old time is shown again

<!-- rule: G-193 -->

- **WHEN** the time for silent updates is not a time of day
- **THEN** It is not saved and the old one is shown again.

#### Scenario: Update time typed: stored when the field is left

<!-- rule: K4-137 -->

- **WHEN** The time for silent updates is changed
- **THEN** It is stored when the field is left, and the time window in the text follows then.
- **NEVER** Half-typed times are stored and an update starts at a wrong hour.

#### Scenario: Spread typed: limited to 0 to 180 minutes and stored when the field is left

<!-- rule: K4-138 -->

- **WHEN** The random spread of the update time is changed
- **THEN** It is in minutes; when the field is left it is limited to 0 to 180 and stored.
- **NEVER** A negative or huge spread is saved.

#### Scenario: A spread over 180 minutes is sent: refused

<!-- rule: D-353 -->

- **WHEN** A spread of more than 180 minutes is sent
- **THEN** An error is returned.

#### Scenario: Time or spread changed: the text shows the resulting window

<!-- rule: Z7-258 -->

- **WHEN** the update time or its spread is changed
- **THEN** The text shows the resulting window from time minus spread to time plus spread.

#### Scenario: Window over midnight is shown as 23:30-00:30

<!-- rule: Z7-257 -->

- **WHEN** the update time minus or plus its spread crosses midnight
- **THEN** The window is shown as 23:30-00:30, two digits each.
- **NEVER** -00:30 or 24:30.

#### Scenario: Stored time or spread changes elsewhere: the fields follow

<!-- rule: Z7-260 -->

- **WHEN** the stored time or spread changes elsewhere while the page is open
- **THEN** The fields show the new values.

#### Scenario: Checks switched off: silent installs no longer look on

<!-- rule: Z7-265 -->

- **WHEN** automatic checks are switched off
- **THEN** The page reads the settings again, because silent installs are switched off with them.
- **NEVER** Silent installs still look on.

#### Scenario: Silent installs off or not possible: time and spread are greyed out

<!-- rule: G-195 -->

- **WHEN** Automatic checks or silent installs are off, or the copy is portable
- **THEN** The time and the spread are greyed out and cannot be changed.
- **NEVER** Fields that do nothing look usable.

#### Scenario: Check now works with automatic checks off and shows its result

<!-- rule: Z7-262 -->

- **WHEN** 'Check now' is pressed
- **THEN** A check starts at once, also when automatic checks are off. That nothing newer exists and the time of the check are shown on the page; a new version or a failure is shown on the card in the sidebar.

#### Scenario: Check running: the button says so and cannot be pressed

<!-- rule: Z7-267 -->

- **WHEN** a check that the user started runs
- **THEN** The button says 'Checking' and cannot be pressed.
- **NEVER** Two checks at the same time.

#### Scenario: "Handy Tool is up to date" appears only after a check

<!-- rule: Z7-269 -->

- **WHEN** a check found nothing newer
- **THEN** 'Handy Tool is up to date' is shown; before the first check it is not.
- **NEVER** 'up to date' without any check.

#### Scenario: Last check: date and time, or Never

<!-- rule: Z7-264 -->

- **WHEN** The page shows the last check and no check, download or install is running
- **THEN** Date and time of the last good check are shown. "Never" is shown when there was none, and after a restart also when that check is 24 hours old or more or had found a newer version.

### Requirement: What's new shows the news of each version once

Handy SHALL list what is new and changed in the last releases and SHALL mark the page with a dot until the user has opened it in the running version.

#### Scenario: What's new not opened in this version: a dot that goes when the page is opened

<!-- rule: G-049 -->

- **WHEN** What's new was not opened since this version runs
- **THEN** Its entry in the sidebar has a dot; opening the page stores the version in the window's own storage (handy.whatsNewSeen) and removes the dot.

#### Scenario: Another version is installed: the dot comes back once

<!-- rule: D-267 -->

- **WHEN** An update to another version is installed
- **THEN** The version whose news were opened last is still known, so the dot comes back once for the new version.
- **NEVER** A dot for a version whose news were opened already.

#### Scenario: The installed version is marked in the list

<!-- rule: G-471 -->

- **WHEN** a release in the list is the installed one
- **THEN** It is marked as installed.

#### Scenario: News about a Windows-only setting on another system: no Show me

<!-- rule: G-472 -->

- **WHEN** a news item is about a Windows-only setting and the app runs elsewhere
- **THEN** The text is shown without Show me.
