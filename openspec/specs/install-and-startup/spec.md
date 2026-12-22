# install-and-startup

## Purpose

How Handy Tool gets onto a computer, starts and leaves again: setup and packages for Windows, macOS and Linux, starting on PCs without a graphics driver, what the first start after setup shows, starting with the system, starting hidden, portable copies, the data folder, and clean removal. Looking for and downloading new versions belongs to app-updates; closing, a second start by hand and the About page belong to app-shell; publishing and signing belong to release-delivery.

## Requirements

### Requirement: Windows setup needs no administrator, and packages bring their own files

On Windows, setup SHALL install Handy Tool for the current user without administrator rights, together with the Visual C++ runtime files it needs, and SHALL fetch Microsoft's WebView2 runtime when the PC has none. Every package, also for macOS and Linux, SHALL carry the sounds, the tray pictures and the model that detects speech.

#### Scenario: Windows setup installs for the current user without an elevation prompt

<!-- rule: P-159 -->

- **WHEN** Setup runs on Windows
- **THEN** It installs for the current user without administrator rights.
- **NEVER** An elevation prompt.

#### Scenario: A PC without the Visual C++ runtime needs no download for that runtime

<!-- rule: P-161 -->

- **WHEN** Setup runs on a PC without the Visual C++ runtime
- **THEN** The four runtime files (msvcp140.dll, msvcp140_1.dll, vcruntime140.dll, vcruntime140_1.dll) are installed beside handy.exe and the app starts; setup asks nothing about the runtime and downloads nothing for it.
- **NEVER** "VCRUNTIME140.dll was not found", or the question of older installers whether to open a download page.

#### Scenario: A PC without WebView2 gets it during setup

<!-- rule: P-160 -->

- **WHEN** Setup runs on a PC without WebView2
- **THEN** Setup downloads the WebView2 installer and runs it; if the download fails, setup stops.
- **NEVER** The app is installed and cannot open a window.

#### Scenario: Sounds, tray pictures and the speech detection model lie beside handy.exe

<!-- rule: K6-079 -->

- **WHEN** the program is installed on Windows
- **THEN** The four sounds, the nine tray pictures and the model for speech detection lie in the folder resources beside handy.exe.
- **NEVER** One of them is missing, so that there is no sound, an empty tray place, or no take can start.

#### Scenario: macOS and Linux packages carry the same sounds, pictures and model

<!-- rule: K6-078 -->

- **WHEN** the program is installed on macOS or Linux
- **THEN** The start and stop sounds, the tray pictures and the model for speech detection are installed with it, in the same folders.
- **NEVER** No sound, an empty tray place, or no take can start because the speech detection is missing.

#### Scenario: winget installs and updates for the current user, silently when asked

<!-- rule: K6-113 -->

- **WHEN** Handy is installed or updated through winget
- **THEN** The setup runs as the kind "nullsoft" for the current user, without administrator rights and, when asked, without a window; an update installs over the old version.
- **NEVER** An update asks for administrator rights or removes the settings.

#### Scenario: The macOS app may use the microphone under the hardened runtime

<!-- rule: K6-082 -->

- **WHEN** the macOS app is signed while it is built, with an Apple certificate or without one
- **THEN** It runs under the strict rules of macOS (hardened runtime) and brings the list of rights it needs, so the microphone works all the same.
- **NEVER** macOS gives silence instead of the microphone, without an error.

#### Scenario: macOS older than 10.15 refuses the app with a clear message

<!-- rule: P-169 -->

- **WHEN** The app is opened on macOS older than 10.15
- **THEN** The system refuses it with a clear message.
- **NEVER** A crash at start.

#### Scenario: The .deb package installs gtk-layer-shell as well

<!-- rule: P-168 -->

- **WHEN** The .deb is installed
- **THEN** gtk-layer-shell is installed with it.
- **NEVER** The app does not start on a missing library.

#### Scenario: The AppImage plays recordings without extra media packages

<!-- rule: K6-085 -->

- **WHEN** the AppImage runs on a Linux system without extra media packages
- **THEN** Recordings can be played in History, because the parts for playing sound are inside the AppImage.
- **NEVER** The player stays silent.

#### Scenario: The Nix package finds its libraries and draws its windows

<!-- rule: K6-110 -->

- **WHEN** Handy from the Nix package is started
- **THEN** Its windows are drawn without the graphics path that leaves them empty on some drivers, and the libraries for Vulkan and ONNX are found.
- **NEVER** An empty window, or a program that does not start.

#### Scenario: The program and its shortcuts show the Handy Tool icon

<!-- rule: K6-081 -->

- **WHEN** the program is installed
- **THEN** handy.exe, the start menu and the taskbar show the icon of Handy Tool on Windows; the app shows the same icon on macOS and Linux.
- **NEVER** The grey default icon, or the icon of the original project.

### Requirement: Handy starts also without a usable graphics driver

On Windows, a missing Vulkan driver, or a Vulkan older than 1.2, SHALL NOT keep Handy Tool from starting and from transcribing on the CPU. A release for x86-64 PCs SHALL need no newer CPU than one with AVX2. On Windows no console window SHALL open beside the app.

#### Scenario: Without a usable Vulkan driver Handy starts and works on the CPU

<!-- rule: P-175 -->

- **WHEN** Handy starts on a Windows PC without a Vulkan driver, or with a Vulkan installation older than 1.2
- **THEN** It starts normally and transcribes with Whisper on the CPU.
- **NEVER** "vulkan-1.dll was not found" and no start, or a crash when the first model is loaded.

#### Scenario: A release needs a CPU with AVX2 and nothing newer

<!-- rule: P-180 -->

- **WHEN** A release is built for x86-64 on a machine with a newer CPU
- **THEN** The speech engine is still built for CPUs with AVX2 (first sold in 2013; some low-cost CPUs made later do not have it) and not for the special features of the build machine.
- **NEVER** "Illegal instruction" on a PC whose CPU has AVX2.

#### Scenario: On Linux the DMABUF renderer is switched off before the window opens

<!-- rule: P-004 -->

- **WHEN** The app starts on Linux
- **THEN** The WebKitGTK DMABUF renderer is switched off before the web view starts.
- **NEVER** A blank or broken window on affected GPU drivers.

#### Scenario: On Windows no console window opens beside the app

<!-- rule: P-001 -->

- **WHEN** A release build starts on Windows
- **THEN** It runs as a GUI program.
- **NEVER** A console window opens beside the app.

### Requirement: An update keeps data, names and the place of the program

Installing a new version over an earlier Handy Tool SHALL keep settings, history and models and SHALL reuse the same folder, shortcuts and program name. An update that Handy started itself SHALL wait up to about 60 seconds for the old program to close.

#### Scenario: Data stays in the pr.handy folder of the user profile

<!-- rule: P-157 -->

- **WHEN** A new version is installed over an old one
- **THEN** The same app-data folder (pr.handy) is used, so settings, history and models stay.
- **NEVER** A changed identifier makes a user's data disappear.

#### Scenario: The program file is always named handy.exe

<!-- rule: P-158 -->

- **WHEN** The app is built or a new version is installed
- **THEN** The program file is handy.exe, which the command line, the wait of the installer and the checks for a running app rely on.
- **NEVER** The exe is renamed after the product name.

#### Scenario: Shortcuts and install folder keep the name Handy Tool

<!-- rule: D-397 -->

- **WHEN** A new version is installed over an earlier Handy Tool
- **THEN** Shortcuts and the install folder keep the name Handy Tool.
- **NEVER** A second copy beside the old one.

#### Scenario: An update waits up to a minute for the old program to close

<!-- rule: P-149 -->

- **WHEN** An update that Handy started itself begins while the old handy.exe is still closing
- **THEN** The installer waits until the program file is free, up to about 60 s, then goes on with its normal check for a running app; installer.log says how long it waited or that the time ran out.
- **NEVER** The update fails at once and without a word because the old program had not closed yet.

#### Scenario: A setup started by hand asks to close the app instead of waiting

<!-- rule: P-150 -->

- **WHEN** Setup is run by hand
- **THEN** There is no waiting loop; the normal "app is running" question is used.
- **NEVER** A manual setup hangs for a minute without a word.

#### Scenario: Only a setup run by hand asks for the window at the next start

<!-- rule: P-152 -->

- **WHEN** The setup ends
- **THEN** The note that opens the window at the next start (the file show-window-once beside handy.exe) is written only after a setup run by hand, not after a silent or passive one.
- **NEVER** A silent night update opens the window although Start Hidden is on.

### Requirement: The window opens after setup and otherwise respects Start Hidden

On Windows, the first start after a setup by hand SHALL show the main window. Every other start of a Handy that is not running yet SHALL follow the setting Start Hidden and the option --start-hidden, and a second hidden start SHALL leave the running app as it is.

#### Scenario: After a setup by hand the window opens even with Start Hidden on

<!-- rule: P-005 -->

- **WHEN** Handy starts for the first time after a setup run by hand
- **THEN** The main window is shown this once, even when Start Hidden is on or --start-hidden was given.
- **NEVER** The user runs setup and sees nothing happen, or a silent update opens the window although Start Hidden is on.

#### Scenario: The note of the installer counts for one start only

<!-- rule: D-396 -->

- **WHEN** Handy starts and finds the note that the installer left
- **THEN** The note is removed and the window shown this one time.
- **NEVER** The window shown at every start.

#### Scenario: A note that cannot be deleted is ignored

<!-- rule: P-006 -->

- **WHEN** The note of the installer (show-window-once) exists but cannot be deleted
- **THEN** The start counts as a normal one, so Start Hidden is respected.
- **NEVER** The window is forced open on every later launch.

#### Scenario: With Start Hidden no main window opens

<!-- rule: P-007 -->

- **WHEN** Handy starts with Start Hidden on or with --start-hidden, and it is not the first start after a setup by hand
- **THEN** No main window is shown; the shortcuts work, and so does the tray icon if it is switched on.
- **NEVER** The window opens at login although Start Hidden is on.

#### Scenario: A new installation starts with its window shown

<!-- rule: H6-081 -->

- **WHEN** Handy is installed fresh and started without --start-hidden
- **THEN** Handy starts with its window shown.

#### Scenario: Changing Start Hidden counts from the next start

<!-- rule: K4-147 -->

- **WHEN** The switch Start Hidden is shown and changed
- **THEN** It is off when nothing is stored; a change is stored at once and counts from the next start; the open window stays.
- **NEVER** The window disappears when the switch is set.

#### Scenario: A second hidden start leaves the running app as it is

<!-- rule: P-014 -->

- **WHEN** A second start carries --start-hidden, and no option that starts, stops or cancels a take, while Handy runs
- **THEN** The running app stays as it is; no window is shown.
- **NEVER** The window pops up over the user's work.

### Requirement: Handy starts with the system only when the user wants it

Starting with the system SHALL be off until the user switches it on. At every start, an installed copy SHALL bring the login entry of the system in line with this setting, as far as the system allows it.

#### Scenario: Launch on Startup is off in a new installation

<!-- rule: D-341 -->

- **WHEN** Fresh install
- **THEN** Handy does not start with the system.

#### Scenario: The login entry follows the setting at every start

<!-- rule: D-209 -->

- **WHEN** An installed copy starts
- **THEN** Handy asks the system to add or remove its login entry, as the setting says.

#### Scenario: macOS uses a LaunchAgent

<!-- rule: P-075 -->

- **WHEN** Launch on Startup is switched on on macOS
- **THEN** A LaunchAgent is used.
- **NEVER** An AppleScript login item that asks for Automation rights.

### Requirement: A portable copy touches the login entry only with consent

A portable copy SHALL ask before it registers itself to start with the system, and without that consent SHALL leave the login entry of the computer exactly as it finds it.

#### Scenario: Switching on autostart in a portable copy asks first

<!-- rule: G-320 -->

- **WHEN** a portable copy is set to start with the system
- **THEN** A question comes first and really waits for the answer.
- **NEVER** A copy on a stick registers itself in the system without consent.

#### Scenario: The answer No is remembered and autostart stays off

<!-- rule: G-321 -->

- **WHEN** the question about autostart of a portable copy is answered with No
- **THEN** Autostart stays off and the refusal is stored.
- **NEVER** Autostart is switched on anyway.

#### Scenario: Without consent the program itself refuses to change autostart

<!-- rule: D-090 -->

- **WHEN** Autostart is to be switched on in a portable copy without stored consent, by the page or by any other way into the program
- **THEN** It is refused with an error until the user agrees, and the login entry stays as it is.
- **NEVER** The question on the page can be bypassed, or the login entry of an installed copy is changed by a portable copy.

#### Scenario: Starting a portable copy leaves the login entry of an installed copy alone

<!-- rule: P-070 -->

- **WHEN** A portable copy starts without the user's autostart consent
- **THEN** The machine's login entry is not touched.
- **NEVER** A portable copy registers or removes the installed app's login entry.

#### Scenario: The switch is locked until it is known whether the copy is portable

<!-- rule: G-322 -->

- **WHEN** the page does not know yet whether this is a portable copy
- **THEN** The switch Launch on Startup cannot be used.
- **NEVER** A quick click skips the question for portable copies.

### Requirement: A portable copy keeps its data in its own folder

A copy with the file portable.marker beside handy.exe SHALL keep settings, history, models, recordings and logs, and on Windows the data of its window, in the folder data beside the program, if that folder can be written when Handy starts. Otherwise, and without that file, it SHALL use the user profile.

#### Scenario: With portable.marker all data goes to the data folder beside the program

<!-- rule: P-077 -->

- **WHEN** Handy starts with portable.marker beside it and the folder data can be written
- **THEN** Settings, history, models, recordings and logs are kept in the folder data beside the program.
- **NEVER** A portable copy writes settings or history into the user profile although its folder data can be written.

#### Scenario: Without portable.marker the user profile is used

<!-- rule: P-076 -->

- **WHEN** No portable.marker file beside the exe
- **THEN** Handy uses the normal per-user folders.
- **NEVER** An installed copy keeps its data beside its program file.

#### Scenario: A data folder that cannot be used falls back to the user profile

<!-- rule: P-078 -->

- **WHEN** portable.marker exists but the folder data cannot be made or written, for example on a read-only drive
- **THEN** Handy starts with the normal folders in the user profile.
- **NEVER** The start fails.

#### Scenario: Window data such as the last page and the sidebar width travels with the copy

<!-- rule: P-082 -->

- **WHEN** A portable copy opens its window on Windows
- **THEN** The storage of the window (last page, widths, notes already seen) lies in data\webview beside the program.
- **NEVER** The last page and the sidebar width stay behind on the host PC.

#### Scenario: Settings, history, models and recordings lie in one data folder

<!-- rule: Z7-202 -->

- **WHEN** Handy looks for its settings, history, models or recordings
- **THEN** A portable copy uses the folder data beside the program if that folder could be written at the start. Every other copy uses the data folder pr.handy in the user profile. Logs and window data have folders of their own there, and on Linux so has the file that tells the command line how to reach the local server.
- **NEVER** The settings of one copy lie in the portable folder and its history in the user profile.

#### Scenario: The data folder stays the same until Handy is closed

<!-- rule: Z7-200 -->

- **WHEN** the marker file is added or removed while Handy runs
- **THEN** The data folder chosen at the start stays in use until the end of this run; the next start looks at the marker again.
- **NEVER** Settings are read in one folder and written in another.

#### Scenario: The marker is looked for beside the program, not in the working folder

<!-- rule: Z7-201 -->

- **WHEN** a portable copy is started from another working folder or by its command line tool
- **THEN** The marker is looked for beside the program itself.

#### Scenario: The write test harms no file

<!-- rule: P-079 -->

- **WHEN** Handy tests at the start whether the folder data can be written
- **THEN** A new file with a name of its own is made and removed at once; if that fails, the folder counts as one that cannot be used.
- **NEVER** An existing file is changed or overwritten.

#### Scenario: Two portable copies started together do not disturb each other

<!-- rule: Z7-199 -->

- **WHEN** two portable copies start at the same time in one folder
- **THEN** Each write test has its own file name (process number and time).
- **NEVER** One copy finds the other's test file and falls back to the user profile.

### Requirement: The user can see where the data is

Handy SHALL show the data folder that the running copy really uses and SHALL report an error rather than guess a folder.

#### Scenario: The shown data folder is the one in use

<!-- rule: Z8-248 -->

- **WHEN** the page shows where the data of Handy is
- **THEN** It is the folder this copy really uses, for a portable copy the one beside the program.
- **NEVER** The folder of another installation.

#### Scenario: Open does nothing until the folder is known

<!-- rule: Z8-283 -->

- **WHEN** Open is pressed before the data folder is known
- **THEN** Nothing happens.

#### Scenario: A missing profile folder is reported with the reason

<!-- rule: Z7-203 -->

- **WHEN** the system names no profile folder
- **THEN** An error with the reason comes back.
- **NEVER** Data goes to a guessed folder.

### Requirement: The command line copy starts the installed app

On Windows, the copy of handy.exe that makes the command line available SHALL hand a normal start over to the app that is installed in its usual folder, so that only the complete and current installation runs.

#### Scenario: Starting the command line copy without a command starts the installed app

<!-- rule: P-003 -->

- **WHEN** The copy of handy.exe for the command line is started without a command
- **THEN** If Handy Tool is installed in its usual folder, that app is started with the same options and the copy ends; if it is not found or does not start, the copy itself runs.
- **NEVER** The copy runs as the app itself although the installed one is in its usual folder and can be started.

#### Scenario: The Handy Tool folder is searched before the old Handy folder

<!-- rule: P-087 -->

- **WHEN** The command line copy looks for the installed app
- **THEN** The folder "Handy Tool" is tried first, then the older folder "Handy".
- **NEVER** A left-over old version is started.

### Requirement: Removal on Windows works silently, and no server outlives Handy

On Windows, management tools SHALL be able to remove Handy Tool without a window, the one-time note of the installer SHALL NOT keep the program folder alive, and an FLM server that Handy started SHALL end together with Handy.

#### Scenario: winget and management tools can remove Handy without a window

<!-- rule: P-153 -->

- **WHEN** winget or a management tool removes Handy silently
- **THEN** It finds the quiet uninstall command in the registry and the uninstaller runs without a window.
- **NEVER** A silent removal waits for a click, or "removed" is reported while nothing was removed.

#### Scenario: The one-time note of the installer does not keep the folder alive

<!-- rule: P-154 -->

- **WHEN** Handy is uninstalled before its first start
- **THEN** The note show-window-once is removed as well.
- **NEVER** The install folder stays because of one left file.

#### Scenario: The FLM server ends together with Handy

<!-- rule: P-385 -->

- **WHEN** Handy is killed or crashes on Windows while its FLM server runs
- **THEN** Windows ends that server with it.
- **NEVER** An FLM process keeps the NPU and the port.

### Requirement: Windows packages are checked while they are built

The build of the Windows installer SHALL stop with a clear message when a runtime file is missing, foreign, unsigned or mixed. The portable package SHALL be made only from a program of its own version and SHALL contain the marker file.

#### Scenario: A missing runtime file stops the build

<!-- rule: P-223 -->

- **WHEN** One of the four needed runtime DLLs is not found
- **THEN** The Windows build stops.
- **NEVER** An installer that cannot start the app.

#### Scenario: A runtime file without a valid Microsoft signature stops the build

<!-- rule: K6-117 -->

- **WHEN** a runtime file for the installer has no valid signature or one of a company other than Microsoft
- **THEN** The build stops and names the file.
- **NEVER** A changed system file is installed on the PCs of the users.

#### Scenario: A runtime file for another processor type stops the build

<!-- rule: P-224 -->

- **WHEN** A runtime DLL of another CPU type is found
- **THEN** The build stops.
- **NEVER** Mixed DLLs are shipped.

#### Scenario: Runtime files of different versions stop the build

<!-- rule: P-225 -->

- **WHEN** The runtime DLLs come from different versions
- **THEN** The build stops.
- **NEVER** Mixed runtime versions crash the app.

#### Scenario: The files in the finished installer equal the checked ones

<!-- rule: P-226 -->

- **WHEN** The finished installer is checked
- **THEN** Each runtime DLL in it equals the checked source file.
- **NEVER** A changed DLL gets into the installer.

#### Scenario: The portable package contains portable.marker

<!-- rule: P-228 -->

- **WHEN** A portable package is made
- **THEN** It holds portable.marker, so the first start is already portable.
- **NEVER** The first start writes into the user profile.

#### Scenario: A portable package is not made from a program of another version

<!-- rule: P-227 -->

- **WHEN** A portable package is made from an exe of another version
- **THEN** The script stops.
- **NEVER** A ZIP whose name lies about its version.
