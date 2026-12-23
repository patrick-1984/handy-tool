# video-capture

## Purpose

On Windows, a take can keep what one window shows beside what is said: pictures, and a video without sound. This capability covers the switch, choosing a window and the area in it, pictures by hand and automatic ones, and the video file that FFmpeg writes as a separate program. Where pictures and video are kept, shown, deleted and described belongs to visual-notes; the sound and the text of the take belong to take-lifecycle and text-delivery.

## Requirements

### Requirement: Video capture is off until the user chooses a window for a take

On Windows, Handy SHALL offer a Video capture group under General that is off on every existing and new profile. With it on, Handy SHALL capture a window only after the user chose and confirmed that window, for one take only, and only while crash-safe recording is on.

#### Scenario: An existing profile gains no new access

<!-- rule: VCAP-001 -->

- **WHEN** a profile written by 2.8.1 is opened by 2.9.0 and a take is recorded
- **THEN** Video capture is off, every stored setting and shortcut keeps its value, and the take is recorded, transcribed and delivered as before.
- **NEVER** The take lists windows, starts a capture session, starts FFmpeg or writes a picture.

#### Scenario: A choice is good for one take

<!-- rule: VCAP-002 -->

- **WHEN** a take that captured a window has ended and the next take starts
- **THEN** The next take captures nothing until a window is chosen and confirmed again.
- **NEVER** A window chosen for an earlier take is captured again without a new choice.

#### Scenario: Switching off or Stop capturing takes effect at once

<!-- rule: VCAP-003 -->

- **WHEN** Video capture is switched off, or Stop capturing is chosen, while a take captures a window
- **THEN** Capture stops within 1 second, the yellow border goes, the video file is closed, pictures already saved stay and the sound recording goes on.
- **NEVER** A picture or a video frame taken after that moment is saved, also not when storing the setting fails.

#### Scenario: A window can be chosen before the take

<!-- rule: VCAP-016 -->

- **WHEN** a window is confirmed while no take runs and a take starts within 15 minutes
- **THEN** That take captures the window from its start and the choice is used up; after 15 minutes without a take, or when Handy quits, the choice is dropped.
- **NEVER** The choice is stored in the settings, or the preview picture of a choice made before the take is saved.

#### Scenario: Crash-safe recording off means no capture

<!-- rule: VCAP-017 -->

- **WHEN** crash-safe recording is off
- **THEN** The group says that Video capture needs crash-safe recording, and no window can be chosen. Switched on during a take, it counts from the next take, and Handy says so.
- **NEVER** A picture or a video is written during a take whose speech is only kept in memory.

#### Scenario: macOS and Linux do not offer it

<!-- rule: VCAP-018 -->

- **WHEN** Handy runs on macOS or Linux
- **THEN** The Video capture group and the Take a picture shortcut are not shown, and video settings stored in the profile stay as they are.
- **NEVER** The Take a picture chord is registered there.

### Requirement: Only the chosen window and the marked area are captured

Handy SHALL capture exactly one window that the user picked from a list and confirmed on a preview, limited to the area marked there, and SHALL stop when that window is gone. It SHALL leave the system's yellow capture border in place.

#### Scenario: The list offers windows only

<!-- rule: VCAP-019 -->

- **WHEN** the window list is opened
- **THEN** It shows the visible windows with their title and program name; Handy's own windows and windows that never take the focus, such as overlays, are left out, and a minimised window is marked as not capturable until it is restored.
- **NEVER** A monitor, the whole desktop or all windows together are offered.

#### Scenario: Choosing shows a preview and asks for a yes

<!-- rule: VCAP-005 -->

- **WHEN** a window is picked during a take, its preview is shown with a crop frame and Use this window is pressed
- **THEN** The previewed picture, cut to the crop, is saved as the take's first picture and capture of that window starts. Until then Cancel, or Escape also when it is the shortcut that cancels a take, closes the chooser, changes nothing, and the sound recording goes on; while the choice is being saved the chooser stays open.
- **NEVER** A picture of a window is saved or recorded before its preview was confirmed.

#### Scenario: The chooser says what a window capture includes

<!-- rule: VCAP-008 -->

- **WHEN** the preview of a window is shown
- **THEN** A note says that everything shown inside the marked area is captured for the whole take, also other tabs, chats and notifications that appear there, that the marked area keeps its share of the window when the window changes its size, and that browsers and some other programs stop drawing while their window is covered completely, so that pictures and video stand still.
- **NEVER** The chooser says that only one tab, one document or one participant is captured.

#### Scenario: Only the marked area is kept

<!-- rule: VCAP-007 -->

- **WHEN** a crop that leaves out the left third of a window is confirmed and pictures, a video and a description are made
- **THEN** Each of them holds only the area inside the crop.
- **NEVER** Pixels outside the crop are written to disk, sent to FFmpeg or sent to a model.

#### Scenario: The window is closed

<!-- rule: VCAP-006 -->

- **WHEN** the captured window is closed during a take, or its program hides it, as on closing to the tray
- **THEN** Capture stops within 2 seconds, the pill says that the window is gone, the video file is closed and the sound recording goes on; a new window needs a new confirmation.
- **NEVER** Handy captures a monitor, or another window with the same title, in its place.

#### Scenario: The window changes its size

<!-- rule: VCAP-020 -->

- **WHEN** the captured window is made larger or smaller during a take
- **THEN** Capture goes on with the same share of the window: later pictures have the new size, and the video keeps its picture size and shows the window scaled to fit.
- **NEVER** A part of the marked area is cut off in the video.

#### Scenario: Windows refuses the capture

<!-- rule: VCAP-015 -->

- **WHEN** screen capture is not supported on this PC or Windows refuses the chosen window
- **THEN** Handy says that this window cannot be captured, and takes record sound as usual.
- **NEVER** Handy falls back to a monitor, a picture of the whole screen or another way of capturing.

### Requirement: A pin saves the window as it is now

The camera button on the pill and the Take a picture shortcut SHALL save one picture of the captured area without moving the keyboard focus, SHALL show whether it was saved, and SHALL keep the time it was taken. The shortcut SHALL exist only on Windows, without a default chord, and only while a take runs.

#### Scenario: Two presses on the same slide

<!-- rule: VCAP-009 -->

- **WHEN** Pin is pressed at seconds 12 and 20 of a take while the window shows the same slide
- **THEN** Two pictures are saved, each with its own time; a held key, or a second press within 0.3 seconds, adds none.
- **NEVER** A pin is left out because the picture did not change.

#### Scenario: A minimised window gives no picture

<!-- rule: VCAP-010 -->

- **WHEN** Pin is pressed while the captured window is minimised
- **THEN** No picture is saved and the pill says that the window is minimised.
- **NEVER** The last picture from before is saved again as if it were taken now.

#### Scenario: Pin without a window opens the chooser

<!-- rule: VCAP-021 -->

- **WHEN** Pin is pressed during a take that has no window
- **THEN** The main window opens on the window list.
- **NEVER** A picture is taken before a window was confirmed.

#### Scenario: The camera button has a menu

<!-- rule: VCAP-036 -->

- **WHEN** the camera button of the pill is clicked with the right mouse button
- **THEN** A menu offers the settings of Video capture and changing the shortcut and, while a window is captured, Stop capturing.
- **NEVER** The right click takes a picture.

#### Scenario: The pill button leaves the focus where it is

<!-- rule: VCAP-022 -->

- **WHEN** the camera button on the pill is clicked while another program has the keyboard focus
- **THEN** The picture is saved and that program still has the focus, so the take's text is delivered there as usual.
- **NEVER** The click moves the focus to Handy.

#### Scenario: After the choice the user is back where they were

<!-- rule: VCAP-037 -->

- **WHEN** the camera button or the Take a picture shortcut opened the window list during a take, and it is closed with Use this window, Cancel or Escape
- **THEN** The window that was in front before is in front again and gets the take's text, and Handy's own window is hidden or minimised again if it was before.
- **NEVER** Handy's window stays in front of the chosen one, or a window is moved while the user is already in another program.

#### Scenario: A remote session swallows the shortcut

<!-- rule: VCAP-011 -->

- **WHEN** a Remote Desktop session has the keyboard and the Take a picture chord does not reach Handy
- **THEN** The camera button on the pill still takes the picture.
- **NEVER** Shortcut Keeper keeps or replays the Take a picture chord.

#### Scenario: The chord belongs to other programs outside a take

<!-- rule: VCAP-023 -->

- **WHEN** no take runs, or Video capture is off
- **THEN** The Take a picture chord is not registered and reaches the program in front.
- **NEVER** The chord is taken from other programs while Handy cannot use it.

### Requirement: Automatic pictures keep settled changes within limits

With Take pictures automatically on, Handy SHALL save a picture when the captured area has changed and then stood still, SHALL limit how many it saves, and SHALL take none while the take is paused.

#### Scenario: A page scrolls and then stops

<!-- rule: VCAP-012 -->

- **WHEN** the captured page scrolls for 4 seconds and then stands still for 2 seconds
- **THEN** One picture of the page as it came to rest is saved.
- **NEVER** A picture is saved for every step of the scrolling.

#### Scenario: Limits hold back automatic pictures, not pins

<!-- rule: VCAP-013 -->

- **WHEN** six automatic pictures were saved within one minute, or 200 in the take
- **THEN** Automatic pictures wait for the minute to pass, or stop for this take at 200, and the pill says so; a pin is still saved, up to 300 pictures in the take, and a pin beyond that says that the limit is reached.
- **NEVER** A limit holds up the sound recording, or a saved picture is deleted to make room.

#### Scenario: A paused take takes no pictures

<!-- rule: VCAP-014 -->

- **WHEN** the take is paused and resumed after 20 seconds
- **THEN** No automatic picture is taken and no video frame is written during the pause, a pin says that the take is paused, and capture goes on after Resume.
- **NEVER** A picture or a video frame from the pause is saved.

### Requirement: A video file is written by FFmpeg as a separate program

With Record a video file on, Handy SHALL write one MP4 file per take of the first window captured in it, at a fixed number of pictures per second, by sending the pictures to FFmpeg running as a separate program. No problem of that program SHALL cost the take its sound, its text or its pictures. The video SHALL hold no sound.

#### Scenario: Off by default, and nothing runs without it

<!-- rule: VCAP-024 -->

- **WHEN** Record a video file is off
- **THEN** Takes that capture a window save pictures only.
- **NEVER** FFmpeg is searched for, downloaded or started.

#### Scenario: FFmpeg is looked for first

<!-- rule: VCAP-025 -->

- **WHEN** Record a video file is switched on
- **THEN** Handy looks for ffmpeg.exe in the file the user chose, in its own data folder, and in the folders of PATH, WinGet and Scoop, tests the first one that answers within 5 seconds by encoding a few test pictures, and shows where it was found and which version it is.
- **NEVER** A program is run from the current folder, from under a relative PATH entry, or from a fixed folder that every account of the PC could create.

#### Scenario: Download only on a click, and only the checked file

<!-- rule: VCAP-026 -->

- **WHEN** no usable FFmpeg is found and Download is clicked
- **THEN** Handy fetches the one archive whose address, size and SHA-256 are fixed in this version, checks them, unpacks it into its data folder and tests it; an archive with another size or checksum is deleted and reported.
- **NEVER** FFmpeg is downloaded without that click, is part of the installer, or is run after a failed check.

#### Scenario: Without FFmpeg, pictures still work

<!-- rule: VCAP-027 -->

- **WHEN** Record a video file is on, but FFmpeg is missing, blocked by Windows or has no H.264 encoder that works
- **THEN** The group says which of these it is, and takes that capture a window save pictures without a video.
- **NEVER** A take fails to start or loses its sound because of FFmpeg.

#### Scenario: A still window gives a full-length video

<!-- rule: VCAP-028 -->

- **WHEN** a window that does not change is captured for 30 seconds at 5 pictures per second
- **THEN** The video is 30 seconds long, give or take 1 second, and shows the window the whole time.
- **NEVER** The video is shorter because the window was not redrawn.

#### Scenario: The picture size of a video is fixed at its start

<!-- rule: VCAP-029 -->

- **WHEN** a video starts for a marked area of 2560 × 1440 pixels
- **THEN** Its picture size is 1920 × 1080 for the whole take: the area scaled to fit into 1920 × 1080 with its proportions kept and even numbers.
- **NEVER** The picture size changes within one file.

#### Scenario: Paused time is left out

<!-- rule: VCAP-030 -->

- **WHEN** a take that records video for 60 seconds is paused for 20 of them
- **THEN** The video is 40 seconds long, give or take 1 second. Time the PC slept during the take is left out as well.
- **NEVER** The video shows what the window did during the pause.

#### Scenario: The video has no sound

<!-- rule: VCAP-031 -->

- **WHEN** a video was recorded
- **THEN** The MP4 file holds one video track and no sound track, and History says how far into the take it starts.
- **NEVER** Sound of the take is written into the video file.

#### Scenario: FFmpeg ends or hangs during the take

<!-- rule: VCAP-032 -->

- **WHEN** FFmpeg is ended from outside, or takes no pictures for 5 seconds (30 seconds for the first one), while a video is recorded
- **THEN** Handy ends FFmpeg, keeps the video up to that point marked as stopped early, says so on the pill, and goes on with sound and pictures.
- **NEVER** The take's sound, text or pictures are lost, or the end of the take waits for FFmpeg.

#### Scenario: Handy is ended by force

<!-- rule: VCAP-033 -->

- **WHEN** Handy is ended by force 60 seconds into a video
- **THEN** FFmpeg closes the file and ends by itself, and at the next start the video can be played, at least its first 50 seconds.
- **NEVER** FFmpeg keeps running after Handy is gone, or the unfinished file is deleted at the start.

#### Scenario: The disk runs low

<!-- rule: VCAP-034 -->

- **WHEN** less than 1 GB is free on the drive of Handy's data while a video is recorded or a picture is due
- **THEN** The video is closed and marked as stopped early, no more pictures are saved until there is room again, the pill says why, and the sound recording goes on.
- **NEVER** A video or pictures fill the drive until the sound recording cannot be written.

#### Scenario: An update waits for a video that is being closed

<!-- rule: VCAP-035 -->

- **WHEN** an update is ready to install while a video is being closed or a picture is being described
- **THEN** The install waits until that is done.
- **NEVER** The installer cuts off the closing of a video file.

### Requirement: The window list shows what each window looks like

The window list SHALL show a small picture of each listed window beside its title. These pictures SHALL be shown in the list only, and SHALL neither start a capture nor delay the list.

#### Scenario: Each line has a small picture of its window

<!-- rule: VCAP-038 -->

- **WHEN** the window list is opened
- **THEN** The titles are there at once, and beside each one a small picture of that window appears, from the top of the list down, also of a window that others cover.
- **NEVER** A small picture shows another window than the one its line names, or a yellow border appears before a window was picked.

#### Scenario: A window without a picture can still be chosen

<!-- rule: VCAP-039 -->

- **WHEN** a listed window is minimised, its program does not answer for 1.5 seconds, or its program keeps it out of pictures
- **THEN** Its line shows a symbol instead, the other lines get their pictures, and the window can be chosen as if there were none.
- **NEVER** A program that hangs keeps the list from opening or the other pictures from coming.

#### Scenario: The small pictures are gone with the list

<!-- rule: VCAP-040 -->

- **WHEN** the window list is closed, refreshed or left for a preview
- **THEN** No more pictures are made, and those of the list are dropped.
- **NEVER** A small picture is written to disk or to the log, becomes a picture of the take, or is sent to a model.
