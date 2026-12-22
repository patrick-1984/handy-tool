# app-shell

## Purpose

The main window of Handy Tool and what every page shares: closing and reopening the window, the rights of the pages, messages, the About page, list boxes and help mode. Moving between pages belongs to app-navigation, the look and languages to appearance-and-localization, starting with the system to install-and-startup, and the tray menu to tray-and-cues.

## Requirements

### Requirement: Closing the window never leaves the user without control

Closing the main window SHALL keep Handy running while the tray icon is switched on, and SHALL quit Handy when the tray icon is switched off in the settings or Handy was started with --no-tray. These two settings decide, not whether the desktop really shows the icon.

#### Scenario: With the tray icon, closing only hides the window

<!-- rule: P-041 -->

- **WHEN** The user closes the main window while the tray icon is switched on in the settings and Handy was not started with --no-tray
- **THEN** The window is hidden and Handy keeps running.
- **NEVER** Closing the window ends dictation.

#### Scenario: Without the tray icon, closing quits Handy

<!-- rule: P-042 -->

- **WHEN** The user closes the main window with the tray icon off or --no-tray
- **THEN** The app quits.
- **NEVER** An invisible process stays behind.

#### Scenario: On macOS the Dock icon goes with the window

<!-- rule: P-065 -->

- **WHEN** The window is closed on macOS
- **THEN** Handy leaves the Dock and stays in the menu bar.
- **NEVER** A Dock icon without a window.

### Requirement: A hidden window can be brought back, and there is only one Handy

Starting Handy again without a remote-control argument and without --start-hidden SHALL show the hidden window of the copy that already runs in the same login session instead of starting a second one, and a request that reaches this copy before its window exists SHALL be kept until then.

#### Scenario: A second start shows the hidden window

<!-- rule: P-015 -->

- **WHEN** Handy is started a second time in the same login session without a remote-control argument and without --start-hidden, after the first copy has registered itself, and its window is hidden or behind other windows but not minimised
- **THEN** The window of the running copy is shown and Handy asks the system to bring it to the front; the second start ends by itself.
- **NEVER** A second copy goes on running beside the registered one in the same login session.

#### Scenario: A request during the start is kept

<!-- rule: P-009 -->

- **WHEN** A show request arrives before the main window exists (second launch during start-up)
- **THEN** The request is kept and the window is shown once it exists.
- **NEVER** The request is lost and the window never appears.

#### Scenario: A kept request shows the window once

<!-- rule: P-010 -->

- **WHEN** A queued show request is taken by the setup code and by the event loop
- **THEN** Exactly one of them shows the window.
- **NEVER** The same request is carried out twice.

#### Scenario: On macOS the Dock icon comes back with the window

<!-- rule: P-066 -->

- **WHEN** The window is shown again on macOS
- **THEN** Handy is back in the Dock and can be reached with Cmd+Tab.
- **NEVER** A window that cannot be reached with Cmd+Tab.

### Requirement: The window loads from the program and opens at a usable size

The main window SHALL be made once, SHALL load its pages only from files inside the program, and SHALL not be made so small that controls are cut off.

#### Scenario: The pages load from the program, not from the internet

<!-- rule: K6-063 -->

- **WHEN** The installed program opens its main window
- **THEN** The start page inside the program loads the app; no script, style or font comes from the internet.
- **NEVER** A white window.

#### Scenario: One window is made, hidden until it may be shown

<!-- rule: P-165 -->

- **WHEN** Handy starts
- **THEN** The app makes the main window itself, once and hidden; a portable copy on Windows keeps the browser data of the window in its own folder; the window is shown at the end of the start, except at a hidden start.
- **NEVER** Two main windows, or a window that flashes up at a hidden start.

#### Scenario: The first window is 1040 by 760

<!-- rule: K6-074 -->

- **WHEN** the main window is opened on a fresh install
- **THEN** It is 1040 wide and 760 high (logical pixels) with the title Handy Tool, and it can be made larger, smaller and maximised.
- **NEVER** The first page is cut off or needs side scrolling.

#### Scenario: The window stops shrinking at 680 by 570

<!-- rule: P-166 -->

- **WHEN** The user makes the main window small
- **THEN** It stops at 680 x 570.
- **NEVER** Controls are cut off.

#### Scenario: Downloads are watched before the first page is drawn

<!-- rule: K6-062 -->

- **WHEN** the main window starts
- **THEN** The texts are loaded and the watch over model downloads begins before the first page is drawn, so a download started by the first page is seen from its first message.
- **NEVER** A download shows no progress because its first messages were missed.

#### Scenario: Small windows on macOS have no box around them

<!-- rule: K6-076 -->

- **WHEN** the pill, the live text box or the "too quiet" box is shown on macOS
- **THEN** The part of the window around it is see-through.
- **NEVER** A grey or white box around the pill on every Mac.

### Requirement: The pages work with files, dialogs and links within limits

The dialogs of the system and links SHALL work where a page offers them. The file plugin SHALL read only the places a page needs, only safe kinds of links SHALL open, and a page SHALL NOT change autostart past the checks of the app.

#### Scenario: The file plugin reads only a few places

<!-- rule: P-174 -->

- **WHEN** The web view reads files through the file plugin
- **THEN** It can read the app-data folder, the files that belong to the program, and files or folders the user picked in a system dialog since the start.
- **NEVER** Any other file on the disk can be read through it.

#### Scenario: A page cannot switch autostart by itself

<!-- rule: P-173 -->

- **WHEN** Web view code tries to change autostart directly
- **THEN** It is refused; only the backend command with the portable check can do it.
- **NEVER** A portable copy is set to start with the system without the question about it.

#### Scenario: System dialogs open for files and questions

<!-- rule: K6-090 -->

- **WHEN** the user chooses a file or folder (backup, restore, Files, watched folders, export of a report) or is asked before something is deleted
- **THEN** The window of the system opens and its answer is used.
- **NEVER** The button does nothing, because the right for system dialogs was taken away.

#### Scenario: Links open outside Handy, and only safe kinds

<!-- rule: K6-091 -->

- **WHEN** a link (release page, source code, licence of a model) or "show in folder" is clicked
- **THEN** The browser or the file manager of the system opens; only web, mail and telephone addresses can be opened as links.
- **NEVER** The click does nothing, or a text can start a program.

### Requirement: Messages reach the user on every page

Handy SHALL show a message over the page that is open, once, in the present language and look, and SHALL not move the user to another page for it.

#### Scenario: A message appears over any page

<!-- rule: X-081 -->

- **WHEN** A notice comes (paste failed, pieces missing, backup model used) while any page with the sidebar is open
- **THEN** It is shown over that page and the page stays.
- **NEVER** A notice is seen on one page only.

#### Scenario: A message uses the present language and shortcut

<!-- rule: K4-100 -->

- **WHEN** The app language or the Paste Last shortcut is changed while the app is open, and later a delivery fails whose text is not put on the clipboard
- **THEN** One message is shown, in the new language and with the new shortcut.
- **NEVER** The same message comes twice, or names the old shortcut.

#### Scenario: Messages follow the look of the app

<!-- rule: X-082 -->

- **WHEN** the app look changes while notices are used
- **THEN** The notices follow the look of the app.

#### Scenario: A missing macOS right is explained with a button

<!-- rule: K3-195 -->

- **WHEN** Handy runs on macOS without the Accessibility right
- **THEN** One card says what the right is for and has one button; the first press asks macOS for the right, a later press checks whether it was given and then takes the card away.
- **NEVER** The card shows no button and the user cannot go on.

### Requirement: The About page tells what is running and where its data is

The About page SHALL show the version that really runs, the ways to update and to see the source, and the folders where Handy keeps data and logs.

#### Scenario: About holds version, updates, language and folders

<!-- rule: P-376 -->

- **WHEN** About is open
- **THEN** It holds the update controls, the app language, the version, the source link and the data and log folders.
- **NEVER** One of them is only in a place nobody knows.

#### Scenario: The version is that of the running program

<!-- rule: X-083 -->

- **WHEN** About is open after an update
- **THEN** It shows the version of the program that runs.
- **NEVER** A version written into the page by hand.

#### Scenario: The source code opens in the browser

<!-- rule: X-084 -->

- **WHEN** the source code button on About is pressed
- **THEN** The project page opens in the default browser.
- **NEVER** The page opens inside the Handy window.

#### Scenario: The data folder is shown and can be opened

<!-- rule: K1-121 -->

- **WHEN** About is opened
- **THEN** The full path of the data folder is shown with an Open button; without a path the button cannot be used.

#### Scenario: An unknown data folder does not block the page

<!-- rule: K1-120 -->

- **WHEN** The data folder cannot be found out when About is opened
- **THEN** The grey stand-in goes away and the reason is shown in its place; the rest of the page works.
- **NEVER** The page waits for ever.

#### Scenario: About names the projects Handy Tool is built on: Handy and Whisper.cpp

<!-- rule: M1-003 -->

- **WHEN** The About page is opened
- **THEN** Under Acknowledgments it names the two projects that Handy Tool is built on: Handy, the open-source app it is a fork of, with its web address, and Whisper.cpp, which turns speech into text on the PC.

### Requirement: The settings for start, tray icon and pill stand together

The settings for the theme, the start, the tray icon and the look of the pill SHALL stand together under General > App in a fixed order, and a setting that opens further settings SHALL say briefly under its title what it does.

#### Scenario: The App section has its settings in a fixed order

<!-- rule: K2-118 -->

- **WHEN** General is opened and the App section is read
- **THEN** It starts with the offer to set up the look, then theme, start hidden, open the last page, start with the system, tray icon, position of the pill, its size and wide sound bars, in this order.
- **NEVER** A setting is on no page.

#### Scenario: Start Hidden counts from the next start

<!-- rule: K6-010 -->

- **WHEN** the switch Start Hidden under General > App is changed
- **THEN** The setting start_hidden follows it and counts from the next start; the row is there on every system.
- **NEVER** The window opens at every login although Start Hidden is on.

#### Scenario: The bold beginning becomes the line under the title

<!-- rule: Z6-332 -->

- **WHEN** a setting that shows more settings has a description with a bold beginning
- **THEN** That bold part is its line under the title.

#### Scenario: A description without a full stop shows its first line

<!-- rule: Z6-334 -->

- **WHEN** a description has no sentence end
- **THEN** Its first line is shown.

### Requirement: List boxes and small buttons show the true state

A list box SHALL name only the stored choice, SHALL change it only when the user picks an entry, and SHALL never open as an empty frame. A locked small button SHALL do nothing when it is pressed.

#### Scenario: A missing choice is not replaced by another name

<!-- rule: K5-103 -->

- **WHEN** the stored choice is not in the list, for example a microphone that is unplugged
- **THEN** The box shows 'Select an option' (or the text its page gives for this) and not the name of another entry; nothing is stored until the user picks.
- **NEVER** The box names a device that is not the one in use.

#### Scenario: A click elsewhere closes the list unchanged

<!-- rule: K5-102 -->

- **WHEN** a list is open and the user clicks anywhere else
- **THEN** The list closes and the choice stays as it was.
- **NEVER** The open list covers the controls under it, or a click elsewhere changes the choice.

#### Scenario: A box without a choice asks for one

<!-- rule: K5-101 -->

- **WHEN** a list box has no choice yet and its page gives no text of its own
- **THEN** It reads 'Select an option' in the app language.
- **NEVER** An empty box that looks broken.

#### Scenario: An empty list says so

<!-- rule: K5-104 -->

- **WHEN** a list without entries is opened
- **THEN** It says 'No options found'.
- **NEVER** An empty frame opens.

#### Scenario: Group names stand once above their entries

<!-- rule: K5-105 -->

- **WHEN** the entries of a list belong to groups
- **THEN** The name of a group stands once above its entries, in the order given.
- **NEVER** The group name is repeated at each entry.

#### Scenario: A locked small button is grey and does nothing

<!-- rule: K2-168 -->

- **WHEN** A small picture button is locked, because a save is running or there is nothing to clear
- **THEN** It is grey and does nothing when it is pressed; without a picture of its own it shows the reset arrow.
- **NEVER** A second save starts while the first one runs.

### Requirement: Help mode explains settings without changing them

With the ? button on, pointing at a setting SHALL show its help, and a short click SHALL end help mode instead of using the control under it. The page SHALL show that help mode is on and how to leave it.

#### Scenario: The ? button starts and ends help mode

<!-- rule: K5-128 -->

- **WHEN** the ? button at the top right is pressed
- **THEN** Help mode goes on; the next press on it only ends help mode and does not switch it on again.
- **NEVER** Help mode cannot be left with the button that started it.

#### Scenario: A hint stands beside the button on every page

<!-- rule: K5-127 -->

- **WHEN** Help mode is switched on or off with the ? button
- **THEN** While it is on, a hint beside the button says so on every page with the sidebar; while it is off, no hint stands there.
- **NEVER** The user is in help mode without a sign why no control reacts.

#### Scenario: A help text is not in the way of the setting below

<!-- rule: K2-159 -->

- **WHEN** help mode is on (the ? at the top of a page) and a help text lies over a control
- **THEN** The pointer goes through the text, so the setting under it can be pointed at; a click there only ends help mode; the text is not visible before its place is known and lies above everything else.
- **NEVER** A setting cannot be pointed at because the help of another one covers it.

#### Scenario: The help text stays at its setting while scrolling

<!-- rule: K2-158 -->

- **WHEN** a help text is open and the page is scrolled or the window changes its size
- **THEN** The text stays at its item.
- **NEVER** The text hangs over another setting.
