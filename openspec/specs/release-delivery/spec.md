# release-delivery

## Purpose

How Handy Tool is built from its source, checked, signed and published for Windows, macOS and Linux: the CI builds, the approval before signing, the update file, the check of the finished packages, a release made by hand, the portable package and the scripts a developer runs. How an installed copy finds and installs a release belongs to app-updates; what setup does on a PC belongs to install-and-startup.

## Requirements

### Requirement: Nothing is signed or published without a person's approval

Publishing a release SHALL start the build. As long as the release environment of the repository asks for a reviewer, only that person's approval SHALL let the finished files be signed and attached. The jobs that build Handy SHALL never get the signing key.

#### Scenario: Builds finished: signing and publishing wait for an approval

<!-- rule: P-194 -->

- **WHEN** The builds are finished, and the release environment of the repository asks for a reviewer
- **THEN** Signing and publishing wait for a person's approval.
- **NEVER** Files are signed without approval.

#### Scenario: Build jobs run project code: they get no signing key

<!-- rule: P-193 -->

- **WHEN** The build jobs run repository code and dependency scripts
- **THEN** They get no signing key.
- **NEVER** A dependency script can read the updater key.

#### Scenario: A GitHub release is published: the build starts from the commit of its tag

<!-- rule: P-187 -->

- **WHEN** A GitHub release is published
- **THEN** The release build starts from the commit of that tag.
- **NEVER** A push alone publishes files.

#### Scenario: Tag moved between publishing and approval: signing is refused

<!-- rule: P-195 -->

- **WHEN** The tag was moved between publishing and approval
- **THEN** Signing is refused.
- **NEVER** Another commit than the built one is signed.

#### Scenario: A build job is asked to upload to a release: it stops at its first step

<!-- rule: H5-005 -->

- **WHEN** a workflow asks the build job to upload to a release
- **THEN** The job stops at its first step, before the code is checked out.
- **NEVER** The job that runs dependency scripts gets write access to releases.

#### Scenario: Manual Windows build: a download for testing, never a release

<!-- rule: K6-106 -->

- **WHEN** The workflow "Windows NSIS Build" is used
- **THEN** It runs only when a person starts it, gives one unsigned setup program as a download of the run, and makes no tag, release or update file; it has reading rights only.
- **NEVER** A push builds and publishes something that nobody approved.

#### Scenario: Manual all-platforms build started again: the running one is cancelled, nothing is published

<!-- rule: P-211 -->

- **WHEN** The manual all-platforms build is started again on the same branch
- **THEN** The running one is cancelled; it never publishes anything.
- **NEVER** A manual test build changes a release.

### Requirement: A release becomes Latest only after its update files are in place

The release workflow SHALL mark a release, published as a pre-release first, as Latest only as its very last step, after the update file and the signature were found on the server. Until then the previous release SHALL go on serving updates.

#### Scenario: Every check passed: only then the release becomes Latest

<!-- rule: P-204 -->

- **WHEN** A release was published as a pre-release and every check passed
- **THEN** The release becomes Latest as the last step.
- **NEVER** Installed copies see the version before its files are there.

#### Scenario: Update file or signature missing on the server: the old release stays Latest

<!-- rule: P-203 -->

- **WHEN** A release was published as a pre-release, and latest.json or a signature is missing on the server after the upload
- **THEN** The release is not made Latest and the previous one keeps serving updates.
- **NEVER** Installed copies ask a release that has no update file.

#### Scenario: One platform fails: the others finish, but nothing is published

<!-- rule: P-190 -->

- **WHEN** One platform of the release build fails
- **THEN** The other platforms still finish, and nothing is published because publish needs every build.
- **NEVER** A release without its Windows installer.

#### Scenario: Update file is checked for version and signature before any file is attached

<!-- rule: P-200 -->

- **WHEN** latest.json was made
- **THEN** It must hold the released version and a signature before any file is attached.
- **NEVER** Clients read a manifest they must refuse.

#### Scenario: Second run for the same tag: the first is finished first

<!-- rule: P-188 -->

- **WHEN** A second run for the same tag starts during a publish
- **THEN** The first run is finished first.
- **NEVER** A release with half of its files.

#### Scenario: README download links always give the newest installer

<!-- rule: P-201 -->

- **WHEN** A release is published
- **THEN** Copies of its packages are attached under names without a version, so the download links of the README give the newest one.
- **NEVER** A README link names one version and grows old.

#### Scenario: A version-free copy cannot be made: a warning, and the release goes out

<!-- rule: P-202 -->

- **WHEN** One of the version-free copies cannot be made
- **THEN** Only a warning is written and the signed release goes out.
- **NEVER** A convenience copy stops the release.

### Requirement: Every release carries the version and the key that installed copies expect

The publish step SHALL refuse installers whose file name does not carry the released version, SHALL stop when the signing key is missing, and SHALL stop when the Windows installer was signed with another key than the one built into the released version.

#### Scenario: Signing key missing: the publish fails with a clear message

<!-- rule: P-197 -->

- **WHEN** The signing key is missing in the release environment
- **THEN** The publish fails with a clear message.
- **NEVER** An unsigned release stops updates for everybody.

#### Scenario: Signed with another key than the app knows: the publish stops

<!-- rule: P-199 -->

- **WHEN** The key that signed the installer is not the one whose public half is built into the released version
- **THEN** The publish stops before any file is attached to the release.
- **NEVER** An installer that the released version itself would not trust is attached.

#### Scenario: A file without the released version in its name: the publish stops

<!-- rule: P-196 -->

- **WHEN** A built file does not have the released version in its name
- **THEN** The publish stops.
- **NEVER** An old installer is published under a new tag.

#### Scenario: No or more than one Windows installer: the publish stops

<!-- rule: P-198 -->

- **WHEN** No or more than one Windows installer was built
- **THEN** The publish stops.
- **NEVER** The wrong installer is signed.

#### Scenario: Old installers left in the build folder: exactly the one of this version is taken

<!-- rule: K4-062 -->

- **WHEN** The Windows build left installers in the build folder
- **THEN** Exactly one installer with the version of this build must be there; it is the one that is checked; none or two stop the build.
- **NEVER** An old installer from a cached folder is checked and shipped.

#### Scenario: The version of a build comes from tauri.conf.json

<!-- rule: K4-054 -->

- **WHEN** A build job starts
- **THEN** The version of the build is the one in tauri.conf.json; the check of the installer looks for exactly this version.
- **NEVER** A build is named or checked with an old version.

#### Scenario: Windows installer is built in CI without a key: one unsigned setup program

<!-- rule: K6-087 -->

- **WHEN** CI builds the Windows installer without the signing key
- **THEN** Exactly one setup program is made and no signature; it is signed later by the approved job.
- **NEVER** The release build stops because the key is missing.

#### Scenario: macOS and Linux packages are built without a key and without update files

<!-- rule: K6-086 -->

- **WHEN** CI builds the macOS and Linux packages without the signing key
- **THEN** The build ends well and makes no update files; the update file is made later by the approved job, for Windows only.
- **NEVER** The build stops because the key is missing, or an unsigned update file is attached to a release.

#### Scenario: Tag and version of the source differ: nothing is built

<!-- rule: M3-031 -->

- **WHEN** a release is published whose tag, without the v in front, is not the version in tauri.conf.json or not the one in package.json
- **THEN** The run stops before anything is built, with a message that names all three versions.
- **NEVER** Installed copies are offered an update whose program has another version than the release.

### Requirement: A release signed by hand stops at the first problem

The script sign-and-release.ps1 SHALL stop at the first problem, SHALL publish only files that carry the wanted version in their names, and SHALL leave no key behind in the shell.

#### Scenario: Any step fails: the script stops there

<!-- rule: K3-185 -->

- **WHEN** Any step of the local signing script fails
- **THEN** The script stops there.
- **NEVER** A release is published from half a run.

#### Scenario: Script ended, well or badly: the key is gone from the shell

<!-- rule: H5-011 -->

- **WHEN** signing on the maintainer's machine ends, well or badly
- **THEN** Key, password and key path are removed from the environment of the shell.
- **NEVER** A later command in the same window can read the key.

#### Scenario: The version has no tag yet: the script stops instead of making one

<!-- rule: H5-013 -->

- **WHEN** the script publishes a version that has no tag yet
- **THEN** It stops.
- **NEVER** A tag is made at the newest commit, which need not be the commit that was built.

#### Scenario: Upload finished: the update file is looked for on the server

<!-- rule: K6-125 -->

- **WHEN** the upload of a release made by hand ended
- **THEN** The list of files is read back from the server; without the update file there the script ends with an error that says so.
- **NEVER** The release looks finished and no installed copy finds it.

#### Scenario: No update file for the Windows installer: the script refuses to publish

<!-- rule: P-230 -->

- **WHEN** A release with a Windows installer is signed on the maintainer's machine instead of by CI and no valid update file can be made
- **THEN** The script refuses to publish.
- **NEVER** A release made by hand cuts installed copies off from updates.

#### Scenario: Version cannot be read: the script stops before anything is downloaded

<!-- rule: K3-186 -->

- **WHEN** The version cannot be read from tauri.conf.json
- **THEN** The script stops before anything is downloaded or published.
- **NEVER** A release without a version number.

#### Scenario: Second run for the same version: the folder of the first run is emptied

<!-- rule: K3-188 -->

- **WHEN** The script is run a second time for the same version
- **THEN** The folder of the first run is emptied first.
- **NEVER** Files of an earlier build are signed and published with the new ones.

#### Scenario: The update file of an earlier run is deleted first

<!-- rule: H5-014 -->

- **WHEN** the update file is made for a release signed by hand
- **THEN** The one of an earlier run is deleted first.
- **NEVER** An old latest.json goes out with a new release.

#### Scenario: Download of the build files fails: nothing is signed or published

<!-- rule: K3-189 -->

- **WHEN** The download of the build files fails
- **THEN** The script stops; nothing is signed or published.

#### Scenario: Only installers and packages are taken, not the check files of the build

<!-- rule: K3-190 -->

- **WHEN** The build files are collected
- **THEN** Only .exe, .dmg, .deb, .rpm and .AppImage files are taken; check files of the build are not published; without any installer the script stops.
- **NEVER** Users find build check files among the downloads.

#### Scenario: Only the Windows setup program is signed and listed for updates

<!-- rule: K6-124 -->

- **WHEN** the files of a release are signed on the maintainer's machine
- **THEN** Only the Windows setup program gets a signature and an entry in the update file; the packages for macOS and Linux are attached as plain downloads.
- **NEVER** A Mac or Linux PC is offered an update it cannot install.

#### Scenario: Dry run: everything but the publishing

<!-- rule: H5-012 -->

- **WHEN** the script is run as a dry run
- **THEN** It downloads, checks and signs, says where the files are, and publishes nothing.
- **NEVER** A try-out makes or changes a release.

### Requirement: The finished Windows installer is opened and checked

Before a Windows installer is offered for download, the build SHALL unpack it and SHALL prove that the program, the resources and the Microsoft runtime are in it, unchanged and for the right processor. A check that cannot be done SHALL stop the build.

#### Scenario: Installer built: it is unpacked and the runtime files beside the program are checked

<!-- rule: P-208 -->

- **WHEN** The Windows installer was built
- **THEN** Its content is unpacked and the runtime DLLs beside the exe are checked.
- **NEVER** An installer without the runtime is published.

#### Scenario: Installer must unpack and hold exactly one handy.exe for the right processor

<!-- rule: K2-115 -->

- **WHEN** The finished Windows installer is unpacked for the check
- **THEN** It can be unpacked and holds exactly one handy.exe, made for the processor type of the build; else the build stops.
- **NEVER** A broken installer, one without the program, or one for the wrong processor is released.

#### Scenario: Every resource file is in the installer unchanged

<!-- rule: K2-117 -->

- **WHEN** The finished Windows installer is checked
- **THEN** Every file of src-tauri/resources (sounds, icons, speech detector, default settings) is in it with the same content, and the four runtime DLLs are beside handy.exe; else the build stops.
- **NEVER** An installed app has no sounds or no speech detector, so that no take can start.

#### Scenario: Runtime DLLs in the installer are signed by Microsoft and have the checked version

<!-- rule: K2-116 -->

- **WHEN** a runtime DLL in the finished Windows installer is checked
- **THEN** It has a valid signature of Microsoft Corporation and the file version that was checked before; else the build stops.
- **NEVER** A changed or foreign DLL is installed beside handy.exe.

#### Scenario: A runtime file is not listed or 7-Zip is missing: the build stops

<!-- rule: K2-114 -->

- **WHEN** One of msvcp140.dll, msvcp140_1.dll, vcruntime140.dll or vcruntime140_1.dll is not in the list of runtime files, or 7-Zip is not on the build PC
- **THEN** The build stops and names what is missing.
- **NEVER** The check is skipped and counts as passed, and Handy does not start on a PC without the Visual C++ runtime.

#### Scenario: Installer or list of runtime files missing: the build stops with the path

<!-- rule: K2-112 -->

- **WHEN** the installer or the list of the checked runtime files is missing when the finished Windows installer is checked
- **THEN** The build stops and names the missing path.
- **NEVER** The check passes without having looked at anything.

#### Scenario: Processor type unknown, different or list empty: the build stops

<!-- rule: K2-113 -->

- **WHEN** the finished Windows installer is checked
- **THEN** Only x86_64 and aarch64 are accepted, the list of runtime files must be for the same CPU type, and an empty list stops the build.
- **NEVER** Runtime files of another CPU type are shipped.

#### Scenario: Check ended: only its own temporary folder is deleted

<!-- rule: K6-122 -->

- **WHEN** the check of the installer ends, well or badly
- **THEN** Only its own folder in the temporary folder is deleted.
- **NEVER** Other files on the build machine are deleted.

### Requirement: The Microsoft runtime files in the installer are genuine and complete

Before a Windows build, the runtime files SHALL be collected fresh from Visual Studio, for the right processor, in one version and with a valid Microsoft signature. There SHALL be no installer without them.

#### Scenario: Windows installer built: runtime files and pages come first, else there is no installer

<!-- rule: K6-080 -->

- **WHEN** a Windows installer is built, by hand or in CI
- **THEN** Before the compile the runtime files of Microsoft are collected and the pages are built; if one of the two fails there is no installer.
- **NEVER** An installer that starts only on PCs that already have the runtime.

#### Scenario: A damaged runtime file stops the build and is named

<!-- rule: K4-067 -->

- **WHEN** A runtime file for the installer is damaged or is no Windows program file
- **THEN** The Windows build stops with the name of the file.
- **NEVER** A damaged DLL is shipped and Handy does not start on PCs without the Microsoft runtime.

#### Scenario: Processor type missing or unknown: the build stops, there is no default

<!-- rule: K4-068 -->

- **WHEN** The processor type of the build is missing or not x86_64 or aarch64
- **THEN** The build stops and names the two allowed values; there is no default.
- **NEVER** Files of the wrong processor type are packed.

#### Scenario: Several runtime versions installed: the highest one is taken, never debug files

<!-- rule: K4-072 -->

- **WHEN** Several versions of the runtime are installed
- **THEN** Only folders named with a version and with files for the wanted processor count, and the highest version of all installations is taken; debug files never.
- **NEVER** An older runtime than the one the program was built with is packed, or files that may not be passed on.

#### Scenario: Built again after a Visual Studio update: old runtime files are removed first

<!-- rule: K6-118 -->

- **WHEN** an installer is built again after Visual Studio was updated
- **THEN** The runtime files of the last build are deleted first and every copied file is compared with its source.
- **NEVER** Files of two versions are mixed in one installer.

#### Scenario: No Visual Studio folder named: all installations are searched

<!-- rule: K4-070 -->

- **WHEN** No Visual Studio folder is named
- **THEN** All installations are searched: the one of the open developer prompt, those that vswhere lists (Build Tools too) and the folders below Program Files (x86); a failing vswhere stops the build.
- **NEVER** A PC with only the Build Tools cannot make the installer.

#### Scenario: Visual Studio folder named by hand: only that one is searched

<!-- rule: K4-069 -->

- **WHEN** scripts/stage-vc-runtime.ps1 is run with a Visual Studio folder
- **THEN** Only that folder is searched, and if it does not exist the build stops. The files go to src-tauri/vc-runtime-staging unless another target folder is given.
- **NEVER** Another version than the asked one is packed without a word.

#### Scenario: No Visual Studio on the PC: the build stops and says what to install

<!-- rule: K4-071 -->

- **WHEN** There is no Visual Studio on the build PC
- **THEN** The build stops and says what to install.
- **NEVER** An installer without the runtime files is made.

### Requirement: Released programs do not depend on the processor of the build machine

Released packages SHALL NOT be tuned to the processor of the machine that built them, SHALL be built with support for the graphics card, and on Linux SHALL be built with the system libraries they need or not at all.

#### Scenario: CI does not tune the speech code to its own processor

<!-- rule: P-205 -->

- **WHEN** CI builds the native code
- **THEN** The runner's own CPU features are not used.
- **NEVER** A build that needs the runner's CPU.

#### Scenario: build.cmd does not tune the speech code to this PC unless GGML_NATIVE=ON is set

<!-- rule: K5-130 -->

- **WHEN** An installer is built on a developer's PC with build.cmd
- **THEN** The speech code is not tuned to the processor of this PC; only someone who sets GGML_NATIVE=ON first gets a tuned build.
- **NEVER** The installer works only on PCs with a processor like the one of the build PC.

#### Scenario: Whisper uses Metal on macOS and Vulkan on Windows and Linux

<!-- rule: K6-151 -->

- **WHEN** Handy is built for the three systems
- **THEN** Whisper uses Metal on macOS and Vulkan on Windows and Linux.
- **NEVER** Whisper runs only on the processor and takes many times longer.

#### Scenario: Windows build has the Vulkan SDK, so Whisper can use the graphics card

<!-- rule: K4-058 -->

- **WHEN** The Windows x64 installer is built
- **THEN** The Vulkan SDK 1.4.309.0 is installed first, so Whisper can use the graphics card.
- **NEVER** An installer without graphics support is shipped.

#### Scenario: AppImage, RPM and ARM64 packages are built with graphics support

<!-- rule: K4-059 -->

- **WHEN** The x64 AppImage and RPM (Ubuntu 24.04) and the ARM64 packages are built
- **THEN** A Vulkan SDK and the Vulkan loader are installed first, so Whisper is built with graphics support.
- **NEVER** Linux users get a package that always reads on the processor.

#### Scenario: The .deb for Ubuntu 22.04 has the same graphics support

<!-- rule: K4-060 -->

- **WHEN** The x64 .deb is built on Ubuntu 22.04
- **THEN** The Vulkan SDK made for 22.04 is installed first, so the .deb has the same graphics support as the AppImage.
- **NEVER** The .deb is slower than the other Linux packages, or the build fails.

#### Scenario: AppImage and RPM are built with one fixed web view version or not at all

<!-- rule: K4-056 -->

- **WHEN** The x64 AppImage and RPM are built on Ubuntu 24.04
- **THEN** The web view library is exactly version 2.44.0; when the system no longer has this version the build stops.
- **NEVER** The AppImage carries another web view and shows an empty window on some systems.

#### Scenario: AppImage leaves out its own Wayland library

<!-- rule: P-209 -->

- **WHEN** The AppImage is packed
- **THEN** The bundled libwayland-client is removed so the system one is used.
- **NEVER** A blank window on newer Linux desktops.

#### Scenario: Linux build machine without the layer-shell library: the build stops at once

<!-- rule: K4-057 -->

- **WHEN** The Linux build machine lacks the layer-shell library at run time
- **THEN** The build stops before anything is compiled.
- **NEVER** A package is shipped that cannot start or has no pill on Wayland.

#### Scenario: A compile switch set to an empty text counts as not set

<!-- rule: K6-135 -->

- **WHEN** A compile switch (a variable that begins with WHISPER_, GGML_ or CMAKE_) is set to an empty text, because CI means it for another system only
- **THEN** It counts as not set.
- **NEVER** Windows and macOS are built without fast processor functions, because an empty value reads as "off".

### Requirement: The released program contains every part it needs

A released program SHALL contain all pages, the speech engines Whisper, Parakeet, Moonshine and SenseVoice and the project's own copies of the libraries it changed, and SHALL be an optimised release build. Pages that cannot be built SHALL stop the build.

#### Scenario: Libraries updated: the project's own whisper.cpp is still built in

<!-- rule: K6-094 -->

- **WHEN** The libraries are updated while the project still asks for whisper-rs 0.15, the version of its own copy, and Handy is built
- **THEN** The copy of whisper.cpp in the project is still the one that is built in, for whisper-rs and for whisper-rs-sys.
- **NEVER** The changes for PCs without a Vulkan driver and for older processors are gone without an error, and Handy does not start there.

#### Scenario: Libraries updated: the project's own shortcut library is still built in

<!-- rule: K6-093 -->

- **WHEN** The libraries are updated and Handy is built
- **THEN** The copy of global-hotkey in the project is still the one that is built in; "cargo tree" shows it with a path and no message says that a patch is unused.
- **NEVER** The change against the busy wait is gone without an error, and every held shortcut uses a whole processor core.

#### Scenario: All four kinds of local engines are built in

<!-- rule: K6-095 -->

- **WHEN** Handy is built
- **THEN** The engines come from the copy in the project, with all four kinds: Whisper, Parakeet, Moonshine and SenseVoice.
- **NEVER** A model that a user downloaded cannot be loaded any more after an update.

#### Scenario: All five windows get their page in a release build

<!-- rule: K6-064 -->

- **WHEN** the program is built for release
- **THEN** Five pages are built: the main window, the pill, the floating transcription window, the live text box and the "too quiet" box; a new helper window needs its page in this list.
- **NEVER** A helper window works in development and is empty in every installed copy, without an error in the build.

#### Scenario: A type error in the pages stops the build

<!-- rule: K6-104 -->

- **WHEN** the pages are built and the type check of the project finds an error
- **THEN** The build stops and no program is made.
- **NEVER** A page that calls a command with wrong values is published.

#### Scenario: The pages cannot be built: there is no installer with old pages

<!-- rule: K6-116 -->

- **WHEN** the pages cannot be built during a Windows build
- **THEN** The whole build stops and says that the pages could not be built.
- **NEVER** An installer with the pages of an older build.

#### Scenario: Release build is optimised and has no function names inside

<!-- rule: K6-102 -->

- **WHEN** the release program is built
- **THEN** It is made as one optimised piece without names of functions inside; a build for users is never a debug build.
- **NEVER** A much larger and slower program is published.

#### Scenario: Packages come from the release folder unless a debug build is asked for

<!-- rule: K4-055 -->

- **WHEN** The caller does not ask for a debug build
- **THEN** The packages come from the release build folder; only an explicit "true" takes the debug folder.
- **NEVER** A slow debug build is shipped.

### Requirement: A macOS package fits the Mac it is made for

Each macOS package SHALL be built for one processor type. The manual macOS build SHALL hand out only an app it has checked: the wanted processor, a whole ad-hoc signature, and Apple Intelligence linked as optional so that the app also starts on a macOS without it.

#### Scenario: The Rust parts for the wanted processor are there before a build

<!-- rule: K4-061 -->

- **WHEN** A macOS package is built
- **THEN** The Rust parts for the asked processor (Apple Silicon or Intel) are installed before the build; Linux and Windows builds use those of the build machine.
- **NEVER** A package for the wrong processor, or a build that stops.

#### Scenario: The Intel app of a release is built on an Intel machine

<!-- rule: P-191 -->

- **WHEN** The Intel Mac build runs
- **THEN** It uses an Intel runner.
- **NEVER** A cross-build that fails to link.

#### Scenario: Manual macOS build: each app is built on a Mac of its own processor type

<!-- rule: K2-129 -->

- **WHEN** the manual macOS build runs
- **THEN** The Intel app is built on an Intel machine and the Apple Silicon app on a macOS 26 machine; a runner of the other CPU type stops the build.
- **NEVER** An app for the wrong CPU, or one without Apple Intelligence.

#### Scenario: App with the wrong processor type or a broken signature: the build stops

<!-- rule: K2-133 -->

- **WHEN** the app of the manual macOS build is checked
- **THEN** Its CPU type is the wanted one and its ad-hoc signature is whole; else the build stops.
- **NEVER** macOS calls the app damaged and refuses to open it.

#### Scenario: Apple Intelligence is linked as optional, so older macOS versions can start the app

<!-- rule: K2-134 -->

- **WHEN** the Apple Silicon app of the manual build is checked
- **THEN** Apple Intelligence is linked as optional, so the app also starts on a macOS that does not have it; else the build stops.
- **NEVER** The app does not start on macOS before version 26.

#### Scenario: Apple Intelligence goes into the Apple Silicon app, whatever Mac builds it

<!-- rule: K4-126 -->

- **WHEN** The Apple Silicon app or the Intel app is built, on either kind of Mac
- **THEN** The part for Apple Intelligence is built in when the app is meant for Apple Silicon and left out when it is meant for Intel; the processor of the build machine does not matter.
- **NEVER** The build stops at linking, the Apple Silicon app lacks Apple Intelligence, or the Intel app gets a part that cannot run there.

#### Scenario: No macOS SDK on the build machine: the build stops

<!-- rule: K4-127 -->

- **WHEN** The Apple Silicon app is built and the macOS SDK cannot be found
- **THEN** The build stops. With an SDK that does not have Apple Intelligence the app is built without it, and the build prints a warning.
- **NEVER** The build ends well without any macOS SDK.

#### Scenario: Manual macOS build gives exactly one DMG and no update file

<!-- rule: K2-131 -->

- **WHEN** the manual macOS build has finished
- **THEN** There is exactly one DMG and no update file (.sig, .tar.gz); anything else stops the build.
- **NEVER** An old or doubtful file is handed out, or an unsigned update file.

#### Scenario: The DMG holds exactly one app with a program that can be started

<!-- rule: K2-132 -->

- **WHEN** the DMG of the manual macOS build is opened for the check
- **THEN** It holds exactly one app and in it a program Contents/MacOS/handy that can be started; else the build stops.
- **NEVER** A DMG with an app that does not start.

#### Scenario: Without an Apple certificate the app is signed on the build machine

<!-- rule: K6-088 -->

- **WHEN** the manual macOS build runs without an Apple certificate
- **THEN** One .dmg is made whose app has a signature made on the build machine, and no update files.
- **NEVER** macOS says that the app is damaged.

#### Scenario: Manual macOS build writes to src-tauri/target of the project

<!-- rule: K2-130 -->

- **WHEN** The manual macOS build runs
- **THEN** It writes to src-tauri/target of the project, whatever build folder the settings of a Windows PC name.
- **NEVER** The finished DMG is looked for in the wrong place.

### Requirement: Builds do not depend on what a build machine happens to have

The CI builds SHALL install the tools they need themselves, the shared build SHALL use one fixed Rust version, and the bundled speech and audio libraries SHALL build with CMake 3 and CMake 4.

#### Scenario: The shared CI build uses one fixed Rust version

<!-- rule: P-207 -->

- **WHEN** CI builds a release or a manual test build with the shared build job
- **THEN** It uses the Rust version that is written in that job.
- **NEVER** A new Rust release breaks the Windows build.

#### Scenario: macOS builds install the tools for the audio library first

<!-- rule: H5-002 -->

- **WHEN** CI builds for macOS
- **THEN** Autoconf, automake and libtool are installed first, because the Opus library is built with them.
- **NEVER** The macOS build ends with "autoreconf: command not found".

#### Scenario: The bundled audio library is accepted by CMake 4

<!-- rule: H5-003 -->

- **WHEN** CI builds with CMake 4 or newer
- **THEN** The old CMake minimum of the bundled Opus library is still accepted.
- **NEVER** The build stops because the library names a CMake version older than 3.5.

#### Scenario: whisper.cpp builds with CMake 3 and CMake 4

<!-- rule: K6-139 -->

- **WHEN** whisper.cpp is built with CMake 4
- **THEN** It is accepted; the same file still works with CMake 3.
- **NEVER** The build stops with "compatibility with CMake older than 3.5 has been removed".

#### Scenario: Microsoft compiler: library files of whisper.cpp end in .lib

<!-- rule: K6-138 -->

- **WHEN** the compute library of whisper.cpp is built with the Microsoft compiler
- **THEN** Its files end in .lib, whatever assembler CMake finds.
- **NEVER** The linker does not find them and there is no Windows build.

#### Scenario: Libraries with the ending .a on Windows: a .lib copy is made and the build goes on

<!-- rule: K6-137 -->

- **WHEN** Windows is built with a newer CMake and a GNU assembler is on the PATH, so the libraries get the ending .a
- **THEN** A copy with the ending .lib is made for each one and the build goes on.
- **NEVER** The Windows release cannot be built on a new build machine.

#### Scenario: A library of whisper.cpp is missing: the build stops and names it

<!-- rule: K6-136 -->

- **WHEN** whisper.cpp was built, with any generator of CMake on Windows
- **THEN** Its libraries are taken from the one folder they are installed to; if this folder or one library is missing the build stops and names it.
- **NEVER** The build ends with an unclear message of the linker, or takes old libraries.

### Requirement: Test builds can be made for one system or for all

A person SHALL be able to build the packages of one system or of every system for testing, with the same steps as a release, and find them as downloads of that run.

#### Scenario: One system chosen: only its packages are built

<!-- rule: H5-006 -->

- **WHEN** the manual build is started for one system (Windows, macOS or Linux)
- **THEN** Only the packages of that system are built; "all" builds every one.

#### Scenario: The chosen system has nothing to build: the run stops

<!-- rule: H5-007 -->

- **WHEN** the chosen system has no package to build
- **THEN** The run stops and names the choice.
- **NEVER** A green run that built nothing.

#### Scenario: Windows ARM64 is not offered while its runtime files cannot be checked

<!-- rule: P-210 -->

- **WHEN** Someone asks for a Windows ARM64 build
- **THEN** None is offered until its runtime files can be checked.
- **NEVER** An unchecked ARM64 installer.

#### Scenario: The manual Windows build uses the same steps as a release

<!-- rule: K6-107 -->

- **WHEN** the manual Windows build is run to try a change
- **THEN** It uses the same build job, the same configuration and the same package type as the release build, so what works there works in a release.
- **NEVER** A tested build differs from the published one.

#### Scenario: Linux packages can be downloaded for 30 days and do not overwrite each other

<!-- rule: K4-066 -->

- **WHEN** A Linux build ends
- **THEN** Its .deb, AppImage and RPM (those that were built) can be downloaded for 30 days under a name with system and processor; two Linux builds of one run do not overwrite each other.
- **NEVER** The .deb of Ubuntu 22.04 is lost because the other Linux build has the same artifact name.

#### Scenario: No package type named: only the Windows setup program is made

<!-- rule: K6-077 -->

- **WHEN** someone builds the program without naming a package type
- **THEN** Only the setup program for Windows is made; the .dmg, .deb, .rpm and AppImage come only from the CI runs that ask for them by name.
- **NEVER** A second kind of installer (.msi) is published, which updates and winget do not know.

### Requirement: The portable package is checked before it is zipped

The script portable.cmd SHALL check the folder it has put together before it makes the zip, and SHALL stop with an error when a required part is missing.

#### Scenario: Before zipping, program, resources, speech detector, marker and README must be there

<!-- rule: K1-104 -->

- **WHEN** The portable package is put together
- **THEN** Before it is zipped, the exe, all 14 resource files, at least one .onnx model for speech detection, the marker and README.txt must be there; each missing one is named.
- **NEVER** A package that starts but cannot record.

#### Scenario: A required file is missing: no zip is made and an old zip stays

<!-- rule: K1-105 -->

- **WHEN** A required file is missing in the portable package
- **THEN** No zip is made and the script ends with exit code 1; an old zip of the same version is removed only after the check passed.
- **NEVER** An incomplete zip is published.

#### Scenario: A folder of the package cannot be made: the script names it and stops

<!-- rule: K1-102 -->

- **WHEN** One of the folders of the portable package cannot be made (disk full, no rights)
- **THEN** The script names the folder and stops with exit code 1.
- **NEVER** A package without its data or models folder.

#### Scenario: A handy.exe of another version is not packed

<!-- rule: M3-032 -->

- **WHEN** portable.cmd is run and the version of the built handy.exe is not the one in tauri.conf.json (2.8.1.0 counts as 2.8.1)
- **THEN** The script names both versions, says to build again and ends with exit code 1; no zip is made.
- **NEVER** An old program is packed into a zip that carries the new version in its name.

### Requirement: Build scripts say what is missing before they start

The build, check and test scripts for Windows SHALL look for the Visual Studio build tools, the Vulkan SDK and libclang first and SHALL name what is missing and where to get it before anything is built, and the quick check SHALL report each of its checks.

#### Scenario: build.cmd without build tools or Vulkan SDK: stops and names what is missing

<!-- rule: K5-129 -->

- **WHEN** build.cmd is run on a PC without the Visual Studio build tools or without the Vulkan SDK
- **THEN** It stops before it builds anything, says which one is missing and where to get it, and ends with code 1.
- **NEVER** The build breaks after minutes with a compiler error that names neither.

#### Scenario: rebuild.cmd without the Vulkan SDK: stops before old build files are deleted

<!-- rule: K3-210 -->

- **WHEN** rebuild.cmd is run on a PC without the Vulkan SDK
- **THEN** It stops at once, before old build files are deleted, names what is missing and where to get it, and ends with code 1.
- **NEVER** An unclear error after a long build.

#### Scenario: rebuild.cmd finds the Vulkan SDK by itself, a set value is kept

<!-- rule: K3-209 -->

- **WHEN** rebuild.cmd is run and VULKAN_SDK is not set
- **THEN** The folder under C:\VulkanSDK is found by itself (with several, the last one listed); a set value is kept.
- **NEVER** A build with another SDK than the one the user chose.

#### Scenario: rebuild.cmd uses the libclang folder that is set

<!-- rule: K3-211 -->

- **WHEN** rebuild.cmd is run and LIBCLANG_PATH is set
- **THEN** That folder is used; only without it the standard folder of LLVM is taken.
- **NEVER** LLVM 22 is used although 18 was set, and the build fails.

#### Scenario: testrun.cmd without a needed tool: does not start the app

<!-- rule: K1-108 -->

- **WHEN** The development start is run on a PC without the Vulkan SDK or without libclang
- **THEN** It stops with the name of the missing part and its download address and does not start the app.

#### Scenario: Port 1420 is taken: the development start fails with a message

<!-- rule: K6-103 -->

- **WHEN** Handy is started for development
- **THEN** The pages are served on port 1420, the address the window opens; if the port is taken the start fails with a message.
- **NEVER** The window shows the pages of another program or stays white.

#### Scenario: check.cmd runs both checks and reports each one

<!-- rule: K1-107 -->

- **WHEN** The quick check ended
- **THEN** Rust and page check have both run, each with its own OK or FAILED line, also when the first one failed.
- **NEVER** A failed Rust check hides mistakes in the pages.

#### Scenario: unittest.cmd runs only the library tests

<!-- rule: H4-027 -->

- **WHEN** The Rust tests are run with unittest.cmd
- **THEN** Only the library tests run, not the documentation tests.
- **NEVER** The run fails because Smart App Control in Windows refuses rustdoc, which says nothing about the code.

#### Scenario: Windows refuses freshly built parts: only those are rebuilt, at most 8 times

<!-- rule: H4-028 -->

- **WHEN** Windows refuses freshly built parts of a build and the repair script runs
- **THEN** It removes only the refused parts and tries again, at most 8 times; an error that does not come from a refused or unloadable part stops it at once.
- **NEVER** A real compile error is repeated, or the whole build folder is deleted.

### Requirement: Secrets stay out of the repository and pull requests are checked for format

Files with the usual names of keys and passwords, such as *.key, *.pem, *.password and .env, SHALL be left out when all files are added to the public repository, and the format of a pull request SHALL be checked.

#### Scenario: Key, password or .env file in the clone: it is not added to a commit

<!-- rule: H5-015 -->

- **WHEN** a file ending in .key, .password, .pem, .pfx or .p12, an .env file, .npmrc, credentials.json or the folder .keys lies in the clone when everything is added to a commit
- **THEN** It is left out unless somebody adds it by force. Of the .env files only .env.example may go in.
- **NEVER** A file with one of these names gets into a commit by accident.

#### Scenario: Pull request opened or changed: the code format is checked

<!-- rule: H5-009 -->

- **WHEN** a pull request is opened or changed
- **THEN** The format of the window code and of the Rust code is checked.

### Requirement: Package managers name the exact version

The packages for winget and Nix SHALL name the version they really install.

#### Scenario: winget: address of one fixed version with the checksum of that file

<!-- rule: K6-112 -->

- **WHEN** a version is sent to winget
- **THEN** The address names one fixed version and the checksum beside it is that of the published file at this address.
- **NEVER** Winget refuses the installation because the file behind the address changed.

#### Scenario: Nix: the version is taken from src-tauri/Cargo.toml

<!-- rule: K6-109 -->

- **WHEN** the version of Handy is raised
- **THEN** The Nix package takes the new number from src-tauri/Cargo.toml by itself.
- **NEVER** The package shows an old version.

### Requirement: Every pull request is linted and tested

Every pull request SHALL be checked with the lint rules for the window code and with the Rust unit tests, on a machine that needs neither a speech engine nor a graphics card.

#### Scenario: The window code is linted, and untranslated text is refused

<!-- rule: M4-001 -->

- **WHEN** A pull request is opened or changed
- **THEN** The window code is checked with ESLint, which also refuses text written straight into the interface instead of taken from the translation files.

#### Scenario: The Rust unit tests run without a real speech engine

<!-- rule: M4-002 -->

- **WHEN** A pull request is opened or changed
- **THEN** The Rust unit tests run with a stand-in for the speech engines, so no speech engine and no graphics driver has to be there.

### Requirement: A release can renew the Windows program alone

A release whose notes hold the line `<!-- build: windows -->` SHALL build, sign and offer the Windows installer only, and SHALL keep the download links of the other systems working.

#### Scenario: Release for Windows alone: one installer is built

<!-- rule: N-008 -->

- **WHEN** a release is published whose notes hold the line `<!-- build: windows -->`
- **THEN** Only the Windows installer is built, and it is signed, checked and approved like in every release. Without exactly that line every system is built.
- **NEVER** A release leaves out a system because its notes mention Windows in another way.

#### Scenario: Release for Windows alone: the other systems keep their packages

<!-- rule: N-009 -->

- **WHEN** a release for Windows alone is made
- **THEN** The macOS and Linux packages of the release before are attached to it unchanged, under their names without a version. Their checksums are compared when they are fetched and again on the server.
- **NEVER** The release becomes Latest while a download link of the README for macOS or Linux leads nowhere.
