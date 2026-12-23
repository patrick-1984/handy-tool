# recording-overlay

## Purpose

The recording overlay, called the pill here, is the small bar that shows during a take that Handy is recording, paused or working on the text, with its percentage, sound bars, buttons, right-click menus and 'too quiet' hint. This capability covers its states, place, size and look at run time. What Cancel and Pause do to the take belongs to take-lifecycle, the words shown while speaking to live-text, the choice of microphones and sound sources to audio-capture, and the delivery of the text to text-delivery.

## Requirements

### Requirement: The pill leaves the focus with the program the user dictates into

On Windows, on macOS and on Linux desktops where Handy uses the layer shell, the pill SHALL come up without taking the keyboard focus from the window the user writes in. On Windows, when a left click or a right-click menu on the pill took the front place, Handy SHALL ask Windows to give it back to the window noted before, and SHALL not put the text of a plain dictation into one of its own small windows.

#### Scenario: Windows: the pill comes up on top, the user's window keeps the focus

<!-- rule: P-334 -->

- **WHEN** the pill appears on Windows
- **THEN** Handy puts it in front of the other windows without activating it, so the window the user works in keeps the focus.
- **NEVER** Showing the pill takes the focus from the window the text is meant for.

#### Scenario: macOS: the pill is a panel above full screen apps and takes no focus

<!-- rule: K6-101 -->

- **WHEN** the pill appears on macOS while the user writes in another app
- **THEN** It is a panel that neither takes the focus nor brings Handy to the front, and it stands above full screen apps, so the text still lands in the other app.
- **NEVER** The pill takes the focus and the text is pasted into nothing.

#### Scenario: Linux with layer shell: the pill accepts no keyboard input

<!-- rule: P-333 -->

- **WHEN** the pill appears on a Linux desktop that offers the layer shell
- **THEN** It takes no keyboard focus.
- **NEVER** The text is pasted into the pill.

#### Scenario: Windows: pointing at the pill remembers the program in front

<!-- rule: T-308 -->

- **WHEN** the pointer comes onto the pill on Windows
- **THEN** The window the user is dictating into is remembered, never one of Handy's helper windows.

#### Scenario: Windows: after a click or a menu on the pill the focus goes back

<!-- rule: T-309 -->

- **WHEN** on Windows a left click on the pill or one of its right-click menus took the foreground, and the pill is still on the screen
- **THEN** After the click, or as soon as the menu closes, Handy asks Windows to bring back the window it noted when the pointer came onto the pill, if that window still exists and one of Handy's helper windows is really in front.
- **NEVER** The text of a plain dictation is pasted or typed into the pill.

#### Scenario: A helper window in front is never used as the paste target

<!-- rule: P-368 -->

- **WHEN** on Windows one of Handy's helper windows is in front when a take is delivered to the active window
- **THEN** Handy recognises it as its own helper, types and pastes nothing into it and reports the failed delivery.
- **NEVER** The text is lost in the pill.

### Requirement: The pill comes up with the key press and catches up when it missed something

With the pill switched on and its window created when Handy started, a take SHALL show it from the key press on. While the pill's page does not confirm a show, Handy SHALL send it again for about 7 seconds and reload the page once in that time, unless it was reloaded less than 10 seconds before. The page SHALL also ask for the present state when it loads, becomes visible or has handled a show or hide.

#### Scenario: The key press shows Recording before the microphone is open

<!-- rule: T-051 -->

- **WHEN** a take shortcut is accepted
- **THEN** Pill and tray switch to Recording before the microphone is opened.
- **NEVER** The pill appears only when the device is ready.

#### Scenario: A pill page that slept or missed an event asks what to draw

<!-- rule: G-447 -->

- **WHEN** the pill's page has just loaded, becomes visible again or has handled a show or hide
- **THEN** It reports what it drew last, asks for the current state and draws that as soon as the answer comes.
- **NEVER** A pill whose page answers stays empty or keeps an old state.

#### Scenario: An unconfirmed pill is sent again for about 7 seconds

<!-- rule: T-291 -->

- **WHEN** the pill's page does not confirm within 150 ms that it drew a state
- **THEN** The state is sent again, then the window is repainted, the page is reloaded once, and the state is sent and the window repainted again, over about 7 s in all.
- **NEVER** The user records without seeing a pill.

#### Scenario: A silent pill page is reloaded at most every 10 seconds

<!-- rule: T-292 -->

- **WHEN** the pill's page keeps failing to confirm, also over several takes
- **THEN** It is reloaded at most every 10 s.
- **NEVER** Endless reloading.

#### Scenario: Slow settings do not keep the pill off the screen

<!-- rule: H1-080 -->

- **WHEN** reading the settings is slow or fails when a take starts
- **THEN** The pill is shown at once; language, size and look follow.
- **NEVER** A slow settings read keeps the pill off the screen while the microphone records.

#### Scenario: The pill has a standard look until its settings are read

<!-- rule: K3-119 -->

- **WHEN** The settings of the pill could not be read yet
- **THEN** The pill is shown with the standard look: a line for the progress, glow at 100 %, narrow bars, the standard cyan, no Pause button.
- **NEVER** The pill is empty or broken.

#### Scenario: A pill that comes up from hidden is put in place a second time

<!-- rule: K4-041 -->

- **WHEN** The pill came up from hidden and is still wanted 150 ms later
- **THEN** Its window is once more put at its place and made transparent, without waiting for a fault.
- **NEVER** After the PC woke up the pill has a grey box around it or the wrong size.

#### Scenario: The helper windows already exist before the first take

<!-- rule: P-339 -->

- **WHEN** Handy starts
- **THEN** The pill, the floating transcript, the live text box and the 'too quiet' box are made at once and kept hidden, where the system has them.
- **NEVER** The first take waits for a new window to load.

#### Scenario: The installed program draws the pill without the main window

<!-- rule: K6-053 -->

- **WHEN** a take starts in the installed program while the main window is hidden or was never opened
- **THEN** The pill is drawn; it has a page of its own in the program, src/overlay/index.html.
- **NEVER** The pill stays empty in the installed program although it works in development.

### Requirement: A newer state of the pill always wins over an older one

Every show and every hide of the pill SHALL carry a running number, and the pill's page SHALL draw only one that is newer than the last it drew, so that a delayed or repeated show or hide cannot bring back an older state. A page that was loaded anew SHALL draw the present state.

#### Scenario: A repeated or late show or hide changes nothing

<!-- rule: G-445 -->

- **WHEN** a show or hide of the pill reaches the page twice or too late
- **THEN** Each is drawn at most once, and an older one never undoes a newer one.
- **NEVER** An old hide that arrives late undoes a newer show, or a show the page has already drawn resets the sound bars or the percentage.

#### Scenario: A new take cancels the fade-out of the old pill

<!-- rule: T-297 -->

- **WHEN** a new take starts while the old pill is fading out
- **THEN** The pending hide is dropped.
- **NEVER** The new take's pill disappears after 0.3 s.

#### Scenario: Every show, change and hide has a higher number than the last

<!-- rule: T-293 -->

- **WHEN** the pill is shown, changed or hidden
- **THEN** Every one gets a new, higher revision number.

#### Scenario: Confirmations only count up, never past the current number

<!-- rule: T-294 -->

- **WHEN** the pill's page confirms a revision number
- **THEN** The confirmed number only goes up and never beyond the current one.

#### Scenario: A replaced state is not sent again

<!-- rule: T-295 -->

- **WHEN** a newer show or a hide comes while an old one is unconfirmed
- **THEN** The old one is not sent again.
- **NEVER** An old state comes back over the new one.

### Requirement: The pill says what the take is doing

The pill SHALL tell at a glance whether the microphone is starting, sound is being recorded, the take is paused, or its text is being made, and SHALL go when the take is over.

#### Scenario: The pill says 'Starting mic...' until the microphone is live

<!-- rule: G-450 -->

- **WHEN** a take started and the microphone has not delivered sound yet
- **THEN** The pill shows 'Starting mic...' with a spinner; the sound bars come once the microphone is live.
- **NEVER** Sound bars invite the user to speak before anything is recorded.

#### Scenario: A cold microphone counts as live after its own warm-up time

<!-- rule: T-215 -->

- **WHEN** a take starts with a microphone that was idle and needed 0.25 s or more to send its first audio
- **THEN** 'Starting mic...' shows until a sound was heard and the warm-up time measured for this microphone has passed, but for 3 s at most.
- **NEVER** Sound bars invite the user to speak while the microphone still sends nothing.

#### Scenario: 'Starting mic...' ends after 3 seconds of silence

<!-- rule: T-216 -->

- **WHEN** a cold-started microphone stays silent
- **THEN** 'Starting mic' ends after 3 s.
- **NEVER** The pill waits forever.

#### Scenario: A paused take shows Paused with Resume and Cancel

<!-- rule: T-324 -->

- **WHEN** the take is paused
- **THEN** The pill says 'Paused' and has Cancel and, with the Pause button switched on, Resume.

#### Scenario: A stopped take shows Transcribing

<!-- rule: T-325 -->

- **WHEN** the take is being transcribed
- **THEN** The pill says Transcribing, with a percentage once there is one, else a spinner.

#### Scenario: Without a figure the pill shows a spinner instead of a percentage

<!-- rule: G-458 -->

- **WHEN** no progress figure is known: in the first half second, or because this engine, other than Whisper, was never timed on this computer
- **THEN** The pill says 'Transcribing...' with a spinner and no percentage.

#### Scenario: Post-processing shows Processing

<!-- rule: T-326 -->

- **WHEN** the text is being post-processed
- **THEN** The pill says Processing.

#### Scenario: A take without text ends with nothing pasted

<!-- rule: T-104 -->

- **WHEN** a take gives no text
- **THEN** The pill goes, the tray icon shows idle and nothing is pasted.

### Requirement: The pill tells why a recording could not start

When the microphone keeps a take from starting and the pill is switched on, the pill SHALL name the reason for a moment instead of vanishing without a word.

#### Scenario: No microphone: the pill says so

<!-- rule: F-096 -->

- **WHEN** a take is started with the pill switched on, and there is no microphone
- **THEN** The pill says 'No microphone'; a blocked microphone and other errors have messages of their own.
- **NEVER** Nothing happens on the key press, or the pill just vanishes.

#### Scenario: Access denied by the system: 'Microphone blocked'

<!-- rule: T-058 -->

- **WHEN** recording could not start because the system denies microphone access
- **THEN** The pill says 'Microphone blocked'.
- **NEVER** A blocked microphone is reported as missing.

#### Scenario: Any other device fault: 'Microphone error'

<!-- rule: T-059 -->

- **WHEN** recording could not start for any other device reason
- **THEN** The pill says 'Microphone error'.

#### Scenario: The problem fills the pill with one message and no buttons

<!-- rule: T-327 -->

- **WHEN** a take could not start because the microphone is missing, blocked or faulty
- **THEN** The pill shows that one reason with its own icon and no buttons.

#### Scenario: The message goes after 2.5 seconds

<!-- rule: T-299 -->

- **WHEN** the pill shows a microphone problem
- **THEN** It hides after 2.5 s unless a new pill was shown meanwhile.
- **NEVER** It hides the pill of a new take.

### Requirement: The buttons on the pill work for the take they belong to

The pill SHALL offer Pause only while there is something to pause and Cancel in every phase of a take, SHALL show what each button does, and SHALL always show their real state.

#### Scenario: The X cancels in every phase of a take

<!-- rule: T-333 -->

- **WHEN** the X on the pill is clicked while the take is recorded, paused, transcribed or post-processed
- **THEN** The take is cancelled the way the cancel setting says.
- **NEVER** There is no way to cancel while transcribing.

#### Scenario: Cancel during transcription or post-processing stops the delivery

<!-- rule: G-460 -->

- **WHEN** a take is being transcribed or post-processed
- **THEN** The X is still on the pill, and a click on it keeps the text from being delivered.

#### Scenario: No Pause button while there is nothing to pause

<!-- rule: G-459 -->

- **WHEN** the microphone is still starting, or the take is being transcribed
- **THEN** There is no Pause button, also when the option is on; it shows only while the microphone is live or the take is paused.

#### Scenario: The T shows the state Handy really switched to

<!-- rule: T-335 -->

- **WHEN** the T on the pill is clicked
- **THEN** The live text box is switched on or off, and the button shows the state Handy really has.
- **NEVER** The button shows on although switching it on was refused.

#### Scenario: The T follows a change made in the settings or by shortcut

<!-- rule: K3-123 -->

- **WHEN** The live text box is switched on or off elsewhere (settings, shortcut) while the pill is up
- **THEN** The T button of the pill shows the new state at once.
- **NEVER** The T shows on although the box is off.

#### Scenario: Pointing at a button shows its name in the middle

<!-- rule: Z5-324 -->

- **WHEN** the pointer is on a button of the pill
- **THEN** Its name stands in the middle; when it leaves, bars or state come back.
- **NEVER** The name stays and hides the bars.

#### Scenario: A button name never outlives the pointer

<!-- rule: H1-086 -->

- **WHEN** the pointer leaves the pill through a menu or the window loses the focus
- **THEN** The name of the button goes and the bars come back.
- **NEVER** A button name covers the sound bars for the rest of the take.

#### Scenario: The button signs are centred at every screen scaling

<!-- rule: K6-047 -->

- **WHEN** the pill or its preview in the Appearance setup is shown at any screen scaling (100, 125, 150 percent)
- **THEN** The T, Pause and Play signs stand exactly in the middle of their round buttons and take the colour of the button; pill and preview use the same drawings.

### Requirement: Right-click menus change the pill's options during a take

A right-click on a button of the pill, or on its sound bars while a take records or is paused, SHALL open a menu with the options of that part; the web view's own menu SHALL never open.

#### Scenario: A right-click never opens the browser menu

<!-- rule: T-336 -->

- **WHEN** the pill is right-clicked
- **THEN** Only Handy's own menus open.
- **NEVER** The web view's own menu with Refresh and Print opens.

#### Scenario: The T offers last words or full text, its settings and its shortcut

<!-- rule: T-337 -->

- **WHEN** the T on the pill is right-clicked
- **THEN** A menu offers last words or full text (current one ticked), its settings and its shortcut.

#### Scenario: The Pause button can be hidden while recording

<!-- rule: T-338 -->

- **WHEN** the Pause button is right-clicked while recording
- **THEN** A menu offers to change the shortcut (not on Linux) and to hide the button.
- **NEVER** A paused take cannot be resumed.

#### Scenario: While paused the Pause button cannot be hidden

<!-- rule: G-451 -->

- **WHEN** a take is paused and the Pause button's menu is opened
- **THEN** The menu does not offer to hide the button.
- **NEVER** The user hides the only way to go on with a paused take.

#### Scenario: The X offers finish silently or discard

<!-- rule: T-339 -->

- **WHEN** the X on the pill is right-clicked
- **THEN** A menu switches between finishing silently and discarding (the current one is ticked) and opens the shortcut (not on Linux).

#### Scenario: Linux: no Change shortcut for pause and cancel

<!-- rule: T-343 -->

- **WHEN** the menu of the Pause button or of the X is opened on Linux
- **THEN** It does not offer to change the shortcut, because the pause and cancel shortcuts are never registered there.

#### Scenario: The sound bars offer the microphones

<!-- rule: T-340 -->

- **WHEN** the sound bars are right-clicked while recording or paused
- **THEN** A menu lists the microphones; the picked one is used at once where possible.

#### Scenario: Windows: the sound bars also offer the sound source

<!-- rule: T-341 -->

- **WHEN** the sound bars are right-clicked on Windows
- **THEN** The menu also offers microphone, system audio and both; on other systems these are not shown.

#### Scenario: macOS and Linux: only microphones, no other sound source

<!-- rule: G-453 -->

- **WHEN** the menu of the sound bars is opened on macOS or Linux
- **THEN** Only the microphones are offered, no other sound source.

#### Scenario: No sound menu while the take is transcribed

<!-- rule: G-456 -->

- **WHEN** the pill is right-clicked in the middle while it transcribes
- **THEN** No sound menu opens.

#### Scenario: Unreadable settings: the menu opens with the defaults ticked

<!-- rule: Z5-325 -->

- **WHEN** the settings cannot be read when a pill menu is opened
- **THEN** The menu still opens and ticks last words, finish silently, microphone and the default microphone.
- **NEVER** No menu, so nothing can be changed.

#### Scenario: The menu of the sound bars also leads to the sound settings

<!-- rule: M3-029 -->

- **WHEN** the sound bars on the pill are right-clicked while a take records or is paused
- **THEN** The menu ends with "Sound settings…", which leads to the sound source on Windows and to the microphone on macOS and Linux; on Windows "Change shortcut…" follows, for the shortcut that switches the sound source.
- **NEVER** The user has to search the settings for what the menu cannot change.

### Requirement: The pill names a new sound source or microphone

When the sound source is changed, or the microphone during a take, the pill SHALL name the new one for a moment and say from when it counts, without disturbing a running take.

#### Scenario: During a take only the middle of the pill changes

<!-- rule: G-446 -->

- **WHEN** the sound source is changed while a take is on the pill
- **THEN** The take's state and buttons stay; the notice shows in the middle only.

#### Scenario: Without a take the pill appears for 1.6 seconds to name the source

<!-- rule: T-300 -->

- **WHEN** the sound source is changed while no take is on the pill, and the pill is switched on
- **THEN** The pill appears for 1.6 s only to name it; during a take the name stands over the sound bars.
- **NEVER** The main window believes a take began.

#### Scenario: Without a take the notice fills the whole pill

<!-- rule: T-328 -->

- **WHEN** a sound source notice is shown while no take is on the pill
- **THEN** It covers the whole pill; during a take it covers only the middle, and the buttons stay usable.

#### Scenario: A notice that fills the pill hides everything under it

<!-- rule: T-346 -->

- **WHEN** a notice fills the whole pill
- **THEN** Everything else on the pill is hidden under it.

#### Scenario: The notice says whether the change counts now or from the next take

<!-- rule: H1-085 -->

- **WHEN** the sound source is changed and can only apply later
- **THEN** The notice says 'From the next recording'; otherwise it names the source in use now; after a microphone change it names the microphone.
- **NEVER** The user believes the running take already uses the new source.

#### Scenario: A new sound source is named without a new take

<!-- rule: K3-124 -->

- **WHEN** The sound source is changed while a pill is up
- **THEN** The pill names the new source without a new take.

#### Scenario: A new microphone is named, and from when it counts

<!-- rule: K3-125 -->

- **WHEN** Another microphone is picked during a take
- **THEN** The pill names it and says if it counts only from the next take.
- **NEVER** The user speaks into the wrong microphone.

#### Scenario: The notice goes after 1.5 seconds

<!-- rule: T-329 -->

- **WHEN** a sound source or microphone notice is shown during a take
- **THEN** It goes after 1.5 s.

#### Scenario: A second change restarts the 1.5 seconds

<!-- rule: K3-121 -->

- **WHEN** The sound source or microphone is changed twice within 1.5 s
- **THEN** The pill shows the second one for its full 1.5 s.
- **NEVER** The second notice goes too early.

### Requirement: What the camera button has to say fits on the pill

While Video capture is on, the pill SHALL show the messages about capturing a window, and the name of the camera button under the pointer, as whole sentences in its middle, and SHALL make room for them without moving the buttons that stop or pause the take.

#### Scenario: A message about the capture stands in up to three small lines

<!-- rule: N-006 -->

- **WHEN** the pill has something to say about the capture, for example that the window is minimised
- **THEN** The message stands in the middle in at most two lines, and in at most three lines of smaller letters when it has more than 30 letters (a Chinese, Japanese or Korean one counts as two); "Picture saved" goes after 1.2 s, any other message after 3.5 s.
- **NEVER** A message covers a notice about the sound source or the name of another button under the pointer.

#### Scenario: The T makes room while the camera button has something to say

<!-- rule: N-007 -->

- **WHEN** a message about the capture is shown, or the pointer is on the camera button
- **THEN** The T button and the sound bars are hidden for as long, and Cancel, Pause and the camera button stay where they are.
- **NEVER** The T button stays away after the message is gone and the pointer has left.

### Requirement: The percentage only goes up and reaches 100 when the text exists

While a stopped take is transcribed and its time can be estimated, the pill SHALL show how much of the work is done, as a figure that does not go back while that work goes on, never claims to be finished too early, and is 100 % before the text is delivered. A second request, for failed pieces or for the speakers, SHALL start a new count.

#### Scenario: Under half a second no percentage flashes up

<!-- rule: T-157 -->

- **WHEN** transcribing takes less than half a second
- **THEN** No percentage is shown.

#### Scenario: The figure counts up in small steps

<!-- rule: H1-081 -->

- **WHEN** a higher percentage is reported
- **THEN** The figure counts up in small steps, at the end faster; it does not go back while the same work goes on.
- **NEVER** The figure jumps, or runs behind the finished text.

#### Scenario: The pill takes over each reported figure

<!-- rule: K3-126 -->

- **WHEN** The transcription reports how far it is
- **THEN** The pill takes over that figure for this take.

#### Scenario: A changed estimate never lowers the figure

<!-- rule: T-158 -->

- **WHEN** the estimate changes while transcribing
- **THEN** The figure never goes down.

#### Scenario: A slow take waits at 99 percent

<!-- rule: T-159 -->

- **WHEN** the work takes longer than estimated
- **THEN** The figure stops at 99% until the text exists.
- **NEVER** 100% is shown while the user still waits.

#### Scenario: The ready text sets the figure to 100 before delivery

<!-- rule: T-160 -->

- **WHEN** the text is ready
- **THEN** The figure goes to 100% if one was shown, before the delivery.
- **NEVER** A figure flashes up for a take that never had one.

#### Scenario: After 100 percent no lower figure can follow

<!-- rule: Z6-272 -->

- **WHEN** the text of a take is ready
- **THEN** The figure stops first; no lower number can come after 100%.
- **NEVER** The pill jumps back from 100%.

#### Scenario: 100 percent is shown at once, not counted up to

<!-- rule: T-331 -->

- **WHEN** the text is ready
- **THEN** 100% is shown at once, not counted up to.

#### Scenario: A pill hidden below 100 percent runs up first, then fades

<!-- rule: G-448 -->

- **WHEN** the pill is told to hide while its figure is below 100%
- **THEN** The figure runs up to 100 % quickly, then the pill fades.

#### Scenario: 100 percent stays readable for a moment before the fade

<!-- rule: H1-082 -->

- **WHEN** the figure reached 100% after the pill was told to hide
- **THEN** 100% stays for 120 ms, then the pill fades.
- **NEVER** The pill goes at 97%.

#### Scenario: The window waits until the fade-out is over

<!-- rule: T-301 -->

- **WHEN** the pill is hidden
- **THEN** Its window goes after 300 ms, or 350 ms when a percentage was shown.
- **NEVER** The percentage vanishes in the middle of its run.

#### Scenario: Several unread pieces count together

<!-- rule: Z6-263 -->

- **WHEN** a take in pieces is stopped with several pieces not read yet
- **THEN** The work left is the sum over all of them, the running one counted by what is left of it.
- **NEVER** The figure follows the running piece only.

#### Scenario: One piece without an estimate: no percentage

<!-- rule: Z6-264 -->

- **WHEN** one unfinished piece has no estimate
- **THEN** No percentage is shown at all.
- **NEVER** A figure is shown that leaves a piece out.

#### Scenario: A finished engine call no longer counts

<!-- rule: Z6-007 -->

- **WHEN** an engine call ends in any way, with a text or with an error
- **THEN** Its progress is cleared at once.
- **NEVER** A finished call still feeds the percentage of the next take.

#### Scenario: The figure follows the newest engine call

<!-- rule: Z6-006 -->

- **WHEN** an engine call starts while another one is registered
- **THEN** The figure on the pill follows the newest call only.

#### Scenario: A second request after the first reading starts a new count

<!-- rule: M3-030 -->

- **WHEN** after the first reading of a stopped take, failed pieces are sent again, or the whole take is sent once more to learn who spoke
- **THEN** The pill shows Transcribing with a spinner in place of the old percentage; when the whole take is sent once more and its time can be estimated, a new percentage counts up from the start.
- **NEVER** The old figure stands still, or the pill seems to be finished, while the user still waits.

### Requirement: The percentage is estimated from earlier takes on this computer

Handy SHALL time the engine calls of each dictation engine and estimate from them how long the next one takes, so that engines without a figure of their own, the API engine and the STT server among them, can show a percentage.

#### Scenario: The API engine and the STT server get a percentage too

<!-- rule: Z6-008 -->

- **WHEN** the OpenAI-compatible API engine or the STT server works on a take, and earlier requests of the same engine were timed
- **THEN** The pill shows a percentage for it.

#### Scenario: Newer calls and calls of similar length count most

<!-- rule: Z6-003 -->

- **WHEN** a model has several earlier timings
- **THEN** Newer calls and calls of similar length count most (each older call 0.97 of the next one).
- **NEVER** All calls count the same.

#### Scenario: Longer clips are expected to need more time per second

<!-- rule: Z6-004 -->

- **WHEN** the asked clip is longer or shorter than the timed ones
- **THEN** The time per second of audio grows with the length (length to the power 0.3).
- **NEVER** A long take is estimated as if every second cost the same.

#### Scenario: Unusual lengths still get an estimate

<!-- rule: Z6-005 -->

- **WHEN** the clip length is far from every earlier timing
- **THEN** An estimate is still given.
- **NEVER** An unusual length gets no percentage.

#### Scenario: Clips under 2 seconds are not timed

<!-- rule: T-374 -->

- **WHEN** a clip under 2 s was transcribed
- **THEN** Its time is not used for later estimates.

#### Scenario: Failed requests are not timed

<!-- rule: Z6-009 -->

- **WHEN** an online or STT server request fails
- **THEN** Its time is not kept.
- **NEVER** A time-out or refusal spoils later estimates.

#### Scenario: File pieces read by FLM feed the estimates of that model

<!-- rule: Z6-028 -->

- **WHEN** a file piece was read by FLM
- **THEN** Its time feeds the estimates of that model; a failed one does not.

#### Scenario: Waiting for the graphics card does not count as work

<!-- rule: T-485 -->

- **WHEN** Whisper waits for the graphics card because a model loads
- **THEN** The clock of the percentage starts when the reading really begins.
- **NEVER** The wait counts as slow reading in later estimates.

#### Scenario: STT requests with speakers have timings of their own

<!-- rule: Z6-002 -->

- **WHEN** STT server requests with speakers were timed
- **THEN** Only those times are used; plain requests no longer count for them.

#### Scenario: The first STT request with speakers is estimated at 1.5 times a plain one

<!-- rule: Z6-001 -->

- **WHEN** the STT server gets a request with speakers and none was timed yet, but plain requests were
- **THEN** The expected time is the plain estimate times 1.5.
- **NEVER** There is no percentage although plain requests were timed.

### Requirement: The timings survive a restart and a damaged file

The timings behind the percentage SHALL be kept between runs in a small file that stays small, and a missing or damaged file SHALL cost nothing but the estimates.

#### Scenario: After a restart or update the first take has a percentage

<!-- rule: Z6-010 -->

- **WHEN** Handy starts and a timings file of an earlier run (model_timings.json) exists
- **THEN** The pill has estimates from the first take on.
- **NEVER** After each restart or update there is no percentage until the model was timed again.

#### Scenario: A missing or unreadable file is written anew

<!-- rule: Z6-011 -->

- **WHEN** the timings file is missing or unreadable at start
- **THEN** Handy starts without estimates and writes the file anew after the next timed call.
- **NEVER** The start fails, or timings are never saved again.

#### Scenario: A file that is not valid is ignored as a whole

<!-- rule: Z6-012 -->

- **WHEN** the timings file is not valid
- **THEN** It is ignored as a whole.

#### Scenario: Impossible entries are dropped, good ones kept

<!-- rule: Z6-013 -->

- **WHEN** the timings file holds entries of under 2 s of audio, with impossible numbers or with no time taken
- **THEN** Those entries are dropped, the good ones are kept.
- **NEVER** The percentage becomes infinite or negative.

#### Scenario: At most 64 timings per model are kept

<!-- rule: Z6-014 -->

- **WHEN** a model has more than 64 saved timings
- **THEN** The newest 64 are kept.
- **NEVER** The file grows with each take.

#### Scenario: Entries without a model name or without calls are left out

<!-- rule: Z6-015 -->

- **WHEN** the timings file has an entry without a model name or without calls
- **THEN** That entry is left out.

### Requirement: The progress light has the style and glow the user chose

The pill SHALL show the progress in the chosen style, with the chosen glow, and SHALL use a calm line when the system asks for less motion.

#### Scenario: Line, light around the edge or circling light can be chosen

<!-- rule: K4-081 -->

- **WHEN** The progress style of the pill is chosen
- **THEN** Line, light around the edge and circling light are offered; line is shown when nothing is stored; the choice is stored at once and the next pill uses it.

#### Scenario: Line: its length is the percentage

<!-- rule: K3-128 -->

- **WHEN** Progress Style is Line, a take is transcribed and a figure is known
- **THEN** A line at the bottom of the pill is as long as the figure (50 % = half the pill); in every other state, and without a figure, there is none.
- **NEVER** A line that stands still while recording.

#### Scenario: Without a figure the circling light shows that it works

<!-- rule: T-344 -->

- **WHEN** the progress style is the line or the light around the edge, and there is no figure yet
- **THEN** The circling light shows that the take is being worked on.

#### Scenario: Less motion: no circling light and no counting figures

<!-- rule: T-332 -->

- **WHEN** the system asks for reduced motion
- **THEN** The line is used where the circling light was chosen, and the figure changes at once instead of counting up.

#### Scenario: The line's glow switch works only with the line

<!-- rule: G-339 -->

- **WHEN** the progress style is not the line
- **THEN** The line's glow switch cannot be used.

#### Scenario: The glow goes from 0 to 200 percent in steps of 10

<!-- rule: K4-083 -->

- **WHEN** The strength of the progress glow is changed
- **THEN** It goes from 0 to 200 % in steps of 10; 100 % is shown when nothing is stored.

#### Scenario: Without anything that glows the strength cannot be changed

<!-- rule: G-340 -->

- **WHEN** nothing glows: the line without its glow, or the circling light, is chosen
- **THEN** The glow strength cannot be changed.

#### Scenario: A sent glow strength above 200 is stored as 200

<!-- rule: Z1-119 -->

- **WHEN** A progress glow above 200 percent is sent
- **THEN** 200 is stored; 0 (no glow) is allowed.

#### Scenario: The glow starts at normal strength

<!-- rule: Z4-009 -->

- **WHEN** Handy is installed fresh, or the settings hold no glow strength
- **THEN** The progress glow has its normal strength (100 percent).
- **NEVER** The glow is off after an update.

### Requirement: The user can give the pill's light a colour of their own

The user SHALL be able to pick the colour of the progress light, the glowing T and the sound bars with hue, saturation and lightness sliders, always see the true values, and get back to the exact default cyan.

#### Scenario: Moving a slider shows and saves the colour at once

<!-- rule: Z4-293 -->

- **WHEN** A slider of the progress colour is moved
- **THEN** The colour is shown on the slider and saved at once.
- **NEVER** It is lost when the page is left.

#### Scenario: The sliders open with the values of the stored colour

<!-- rule: Z4-282 -->

- **WHEN** the settings page with the progress colour opens with a stored colour
- **THEN** The sliders show its hue (0-360), saturation and lightness (0-100) as whole numbers.
- **NEVER** The sliders show another colour than the pill, and the first move jumps.

#### Scenario: The hue slider changes the hue only

<!-- rule: K4-084 -->

- **WHEN** the hue of an own progress colour is changed
- **THEN** The hue goes from 0 to 360 degrees, the slider is painted with the colours it gives at the present saturation and lightness, and these two stay as they are.
- **NEVER** Moving one slider changes another part of the colour.

#### Scenario: Lightness stays between 20 and 85 percent

<!-- rule: K4-085 -->

- **WHEN** The lightness of the progress colour is changed
- **THEN** It goes from 20 to 85 % only; saturation goes from 0 to 100 %.
- **NEVER** A light so dark is chosen that it cannot be seen on the dark pill.

#### Scenario: An own colour can be reset to the default

<!-- rule: G-341 -->

- **WHEN** an own colour is set
- **THEN** A way back to the default colour is shown.

#### Scenario: Back on the default values the default itself is stored

<!-- rule: Z4-294 -->

- **WHEN** The colour sliders are put back on the values of the default colour
- **THEN** The default itself is stored (empty), so the pill has its exact cyan look and the way back to the default is hidden.
- **NEVER** A slightly different cyan is stored and the page still says it was changed.

#### Scenario: No colour or an invalid one means the default cyan

<!-- rule: T-345 -->

- **WHEN** the stored progress colour is empty or not of the form #rrggbb
- **THEN** The pill uses the default cyan.

#### Scenario: A colour not written as #rrggbb is refused

<!-- rule: D-362 -->

- **WHEN** a colour that is not of the form #rrggbb is sent as the progress colour
- **THEN** An error is returned and nothing is stored; an empty value is accepted and means the default colour.

#### Scenario: Grey, black and white have hue and saturation 0

<!-- rule: Z4-283 -->

- **WHEN** The stored progress colour is a grey, black or white
- **THEN** Hue and saturation are 0.
- **NEVER** The values read NaN and the sliders stop working.

#### Scenario: A red with some blue has a hue just below 360

<!-- rule: Z4-284 -->

- **WHEN** The stored progress colour is a red with some blue in it (#ff0033)
- **THEN** The hue is 348.
- **NEVER** The hue is below 0, which the slider cannot show.

#### Scenario: Green and blue open with their own hue

<!-- rule: Z4-285 -->

- **WHEN** The strongest part of the stored colour is green or blue
- **THEN** The hue is counted from 120 degrees for green and from 240 degrees for blue.
- **NEVER** Green and blue colours open as red.

### Requirement: The sound bars show how loud the recorded sound is

While a take records, the bars SHALL rise and fall with the sound that is really recorded, measured against the noise of the room, so that silence looks silent and speech is clearly visible.

#### Scenario: With system audio the bars show the mix

<!-- rule: T-230 -->

- **WHEN** a take records system audio too
- **THEN** The bars show the mix, not only the microphone.

#### Scenario: System audio alone and nothing playing: flat bars

<!-- rule: T-224 -->

- **WHEN** only system audio is recorded and nothing plays on the PC
- **THEN** The bars fall flat.
- **NEVER** The bars freeze at the last sound.

#### Scenario: Room noise leaves the bars flat

<!-- rule: Z2-211 -->

- **WHEN** only room noise is heard: sound no more than 3 dB above the room
- **THEN** The bars stay flat.
- **NEVER** The bars dance in a silent room.

#### Scenario: Between room noise and the 'too quiet' limit the bars grow gently

<!-- rule: Z2-212 -->

- **WHEN** a sound lies between the room (3 dB) and the "too quiet" limit (8 dB)
- **THEN** The bars grow slowly first and then faster, up to a quarter of their way.

#### Scenario: Speech at the 'too quiet' limit fills about a quarter

<!-- rule: T-285 -->

- **WHEN** speech is just at the 'too quiet' limit, 8 dB above the room
- **THEN** The bars show about a quarter.

#### Scenario: Normal speech fills 60 to 80 percent

<!-- rule: T-283 -->

- **WHEN** someone speaks normally or loudly
- **THEN** Normal speech, 20 to 35 dB above the room, fills about 60 to 80 % of the bars' travel, and very loud speech about 90 %.
- **NEVER** Loud speech sticks at the top of the bars.

#### Scenario: Louder speech never lowers the bars or pins them at the top

<!-- rule: Z2-213 -->

- **WHEN** the voice gets louder
- **THEN** The bars never get lower, and they come near the top without touching it.
- **NEVER** Loud speech stands still at the top.

#### Scenario: The bars rise at once and fall slowly

<!-- rule: Z2-214 -->

- **WHEN** the sound level changes, for example with a syllable
- **THEN** The bars do 80 % of a rise within one 30 ms frame, but only a quarter of a fall.
- **NEVER** The bars flicker between syllables.

#### Scenario: Speech already under way at the key press moves the bars

<!-- rule: Z2-215 -->

- **WHEN** a take starts while the user is already speaking, with a microphone that was already open
- **THEN** The bars move from the first words, because the room level heard before is kept.
- **NEVER** The bars stay flat until the first pause.

#### Scenario: A new take starts with flat bars

<!-- rule: H1-079 -->

- **WHEN** a new take starts
- **THEN** The sound bars begin flat.
- **NEVER** The bars of the last take stand still in the new one.

#### Scenario: Quiet bands are drawn darker

<!-- rule: K3-118 -->

- **WHEN** A band of the sound has a level under 0.12 of the full scale
- **THEN** Its bar is drawn in the darker cyan, from 0.12 on in the bright one, so the level can also be read without motion.
- **NEVER** Quiet speech looks as strong as loud speech.

#### Scenario: Wide sound bars: the same 16 bars, wider

<!-- rule: H1-084 -->

- **WHEN** wide sound bars are switched on
- **THEN** The same 16 bars are drawn wider with wider gaps; without it they are narrow.
- **NEVER** Wide bars run into the buttons.

#### Scenario: No bars before the first full measurement

<!-- rule: Z2-222 -->

- **WHEN** a take has just begun and there is less than one full measurement (32 ms)
- **THEN** No bars are sent yet.
- **NEVER** Half a measurement gives random bars.

#### Scenario: The bars always show the newest sound

<!-- rule: Z2-221 -->

- **WHEN** more sound came in than one measurement needs (512 samples)
- **THEN** Only the newest part is measured.
- **NEVER** The bars lag behind the voice.

### Requirement: The shape of the sound bars follows the pitch of the voice

The 16 bars SHALL stand for the range of the voice from low to high pitch, all of them able to move, with the tallest bar always at the measured loudness.

#### Scenario: 16 bars from 400 to 4000 Hz, low pitch first

<!-- rule: Z2-218 -->

- **WHEN** the bars are made (16, from 400 to 4000 Hz)
- **THEN** They go from low to high pitch, the low ones narrower.

#### Scenario: No bar stands for a pitch the sound cannot contain

<!-- rule: Z2-217 -->

- **WHEN** the bars are made for a sound with a low sample rate
- **THEN** No bar stands for a pitch above half of that rate.
- **NEVER** Some bars can never move.

#### Scenario: Even the narrowest bar can move

<!-- rule: Z2-219 -->

- **WHEN** a bar is narrower than one step of the measurement
- **THEN** It still gets one step.
- **NEVER** A bar stays flat for ever.

#### Scenario: The loudest range has the tallest bar

<!-- rule: Z2-225 -->

- **WHEN** one pitch range is much weaker than the loudest one
- **THEN** Its bar gets lower with the distance, down to 60 % of the tallest one from 24 dB on; the bar of the loudest range is the tallest.

#### Scenario: Neighbouring bars are smoothed

<!-- rule: Z2-226 -->

- **WHEN** bars next to each other differ much
- **THEN** Each one is mixed a little with its neighbours.

#### Scenario: After smoothing the tallest bar still shows the loudness

<!-- rule: Z2-227 -->

- **WHEN** the neighbours were mixed
- **THEN** The tallest bar is again as high as the measured loudness.
- **NEVER** A voice at one pitch looks quieter than it is.

#### Scenario: A constant offset of the microphone is taken out

<!-- rule: Z2-223 -->

- **WHEN** the microphone has a constant offset
- **THEN** It is taken out before the bars are measured.

#### Scenario: Digital silence counts as -80 dB

<!-- rule: Z2-224 -->

- **WHEN** a pitch range holds pure digital silence
- **THEN** It counts as -80 dB.
- **NEVER** An infinite value breaks all bars.

### Requirement: The user is told when speech is too quiet to be kept

When someone speaks too softly for the words to be kept, Handy SHALL say so for a moment during the take, without being set off by noise or by speech that is kept, and only while the hint is switched on.

#### Scenario: About 0.7 seconds of too soft speech raises the hint

<!-- rule: T-220 -->

- **WHEN** someone speaks too softly to be kept
- **THEN** 'Too quiet' is raised once about 0.7 s of voice-like sound within 1.5 s stood at least 8 dB above the room noise and was not kept.
- **NEVER** Steady noise or speech that is kept raises it.

#### Scenario: The hint stays for 2 seconds

<!-- rule: T-222 -->

- **WHEN** 'too quiet' is raised
- **THEN** It stays for 2 s.

#### Scenario: The next hint comes 4.5 seconds later at the earliest

<!-- rule: T-221 -->

- **WHEN** 'too quiet' was raised
- **THEN** It is not raised again for 4.5 s.

#### Scenario: Once the hint is over the sound bars come back

<!-- rule: K3-127 -->

- **WHEN** the 2 seconds of the 'too quiet' hint in the pill are over
- **THEN** The hint goes with the next level report and the bars come back.
- **NEVER** The hint stays for the rest of the take.

#### Scenario: No hint while paused or with the microphone left out

<!-- rule: T-223 -->

- **WHEN** the take is paused, or the microphone is left out of it
- **THEN** No 'too quiet' hint is raised.

#### Scenario: Without a box of its own the hint takes the place of the bars

<!-- rule: G-457 -->

- **WHEN** speech is too quiet to be kept and the hint has no box of its own
- **THEN** The pill shows the hint instead of the sound bars; the name of a button comes first while the pointer is on it.

#### Scenario: With a box of its own the pill keeps its bars

<!-- rule: T-305 -->

- **WHEN** 'too quiet' is raised while the hint has its own box
- **THEN** The box shows it and the pill keeps its bars.

#### Scenario: Where the box cannot exist the pill shows the hint

<!-- rule: T-306 -->

- **WHEN** the 'too quiet' box does not exist (macOS, Linux with Wayland)
- **THEN** The pill itself shows the hint.
- **NEVER** The hint is lost.

#### Scenario: A fresh install has the hint on, in its own box

<!-- rule: H6-078 -->

- **WHEN** Handy is installed fresh
- **THEN** The 'too quiet' hint is on and has a box of its own.

#### Scenario: With the hint off the choice of the box is hidden

<!-- rule: G-357 -->

- **WHEN** the hint 'too quiet' is switched off in the settings
- **THEN** The choice between a box of its own and the pill is hidden.

#### Scenario: A hint switched off is not worked out

<!-- rule: Z6-354 -->

- **WHEN** the "too quiet" hint is switched off
- **THEN** No hint is worked out in the next take.

### Requirement: The 'too quiet' box sits under the pill and lets clicks through

The hint's own box SHALL stand just under the pill in the pill's look, size and language, let clicks through and take no focus.

#### Scenario: Clicks on the box reach the program below

<!-- rule: K4-049 -->

- **WHEN** The "too quiet" box is on the screen and the user clicks where it is
- **THEN** The click goes to the program below; the box never takes the focus.
- **NEVER** Dictation goes to the box instead of the user's program.

#### Scenario: The box stands 6 px below the pill and grows with it

<!-- rule: K4-050 -->

- **WHEN** The "too quiet" box appears
- **THEN** It is 6 px below the pill with the same middle, grows with the pill size and never covers the pill; with the pill at the bottom of the screen it does not cover the live text box either.

#### Scenario: A box raised again while it fades stays

<!-- rule: K4-051 -->

- **WHEN** The "too quiet" box is taken away and raised again within a quarter of a second
- **THEN** It stays; without a new alarm its window goes 250 ms after the fading began.
- **NEVER** The box vanishes although it was just raised, or stays for ever.

#### Scenario: The box is dark with white text and an amber sign

<!-- rule: K6-051 -->

- **WHEN** the "too quiet" box appears under the pill
- **THEN** It is a dark box, 22 px high at normal size, with white text and an amber sign, in light and in dark, like the pill.
- **NEVER** White text stands on a light background.

#### Scenario: The box fades, or simply appears with less motion

<!-- rule: K6-052 -->

- **WHEN** the "too quiet" box comes or goes
- **THEN** It fades within 0.2 s; with reduced motion it is simply there or gone.

#### Scenario: The box uses the current language and pill size

<!-- rule: G-464 -->

- **WHEN** the too-quiet box is shown
- **THEN** It uses the current app language and pill size.

#### Scenario: The box speaks the language of the app

<!-- rule: K6-061 -->

- **WHEN** the "too quiet" box is shown and the app is set to another language than English
- **THEN** Its text is in the language of the app.
- **NEVER** A raw key name is shown under the pill.

#### Scenario: The installed program shows the box with a see-through background

<!-- rule: K6-060 -->

- **WHEN** the user speaks too quietly in the installed program and the hint has its own box
- **THEN** The box under the pill shows the hint; its page is a separate one at src/quiethint/index.html with a see-through background.
- **NEVER** An empty or white box stands under the pill.

### Requirement: The pill stands where the user wants it

Where Handy can place its windows itself, the pill SHALL stand in the middle of the main screen at the edge the user chose, whole and clear of the taskbar; switched off, it SHALL not appear at all.

#### Scenario: Several screens: always the main screen, clear of the taskbar

<!-- rule: K4-037 -->

- **WHEN** a take starts with several screens connected, on a system where Handy places its windows itself (not Wayland)
- **THEN** The pill is in the middle of the free area of the main screen (without the taskbar), at the chosen edge, whatever screen the user works on.
- **NEVER** The pill is behind the taskbar or half on another screen.

#### Scenario: At the bottom the pill keeps its distance to the edge

<!-- rule: P-336 -->

- **WHEN** the pill stands at the bottom and Handy places it itself
- **THEN** It keeps 40 px above the lower edge of the free area on Windows and on Linux without layer shell, and 15 px on macOS.
- **NEVER** It lies under the taskbar.

#### Scenario: A changed main screen or scaling still gives a whole pill

<!-- rule: K4-040 -->

- **WHEN** Docking, sleep or another scaling changed the main screen since the last take
- **THEN** Place and size of the pill are worked out with the scaling of the main screen, first the place, then the size, so the pill is whole and at its place.
- **NEVER** The right end of the pill is cut off, or it stands in the wrong place.

#### Scenario: None, Bottom and Top can be chosen on every system

<!-- rule: K6-012 -->

- **WHEN** the user picks None, Bottom or Top in Overlay Position under General > App
- **THEN** overlay_position becomes "none", "bottom" or "top"; the row is there on every system, also on Linux where the pill starts switched off.
- **NEVER** A Linux user has no way to switch the pill on.

#### Scenario: The list shows the default while nothing was chosen

<!-- rule: K2-164 -->

- **WHEN** the place of the pill was never chosen
- **THEN** The list shows the default in use: Bottom on Windows and macOS, None on Linux; the choices are None, Bottom and Top, and a choice is saved at once.
- **NEVER** The page shows another place than the pill has.

#### Scenario: Each of the three positions is stored as it is named

<!-- rule: Z3-054 -->

- **WHEN** The pill position is chosen
- **THEN** "none", "top" and "bottom" are stored as that position and saved at once.
- **NEVER** One of the three words stores another position.

#### Scenario: A new position moves the pill at once

<!-- rule: Z3-056 -->

- **WHEN** The pill position is changed
- **THEN** The existing pill window moves at once, without being made anew.
- **NEVER** The change is seen only after a restart.

#### Scenario: None: no pill in any state

<!-- rule: T-298 -->

- **WHEN** Overlay Position is None
- **THEN** No pill is shown for any state.

#### Scenario: Switched to None during a take, the pill still goes at its end

<!-- rule: K4-042 -->

- **WHEN** The pill position is set to None while a take is on the pill, and the take ends
- **THEN** The pill goes away like after every take.
- **NEVER** The pill stays on the screen until Handy is closed.

#### Scenario: Windows and macOS start with the pill at the bottom

<!-- rule: H6-077 -->

- **WHEN** Handy is installed fresh on Windows or macOS
- **THEN** The pill is at the bottom of the screen, at normal size, with a line in the default colour as progress.

#### Scenario: Linux starts with the pill switched off

<!-- rule: P-330 -->

- **WHEN** Handy is installed fresh on Linux
- **THEN** The pill is off, because it could take the focus there and break pasting.
- **NEVER** The text is pasted into the pill.

#### Scenario: At the top the pill keeps its distance to the edge

<!-- rule: M3-028 -->

- **WHEN** Overlay Position is Top and Handy places the pill itself
- **THEN** The pill stands 4 px below the upper edge of the free area on Windows and on Linux without layer shell, and 46 px below it on macOS.
- **NEVER** The pill lies under a taskbar or a menu bar at the top of the screen.

### Requirement: The pill can be made larger

The user SHALL be able to choose a pill size between 100 and 150 percent, and a size sent from outside this range SHALL be stored as the nearest allowed one.

#### Scenario: The settings page offers three sizes

<!-- rule: K4-086 -->

- **WHEN** the size of the pill is chosen on the settings page
- **THEN** Normal (100 %), Large (125 %) and Extra large (150 %) are offered, the stored one is marked, Normal when none is stored, and a new choice is stored at once.

#### Scenario: Without a stored size the pill has its normal size

<!-- rule: Z4-008 -->

- **WHEN** Handy is installed fresh, or the settings hold no pill size
- **THEN** The pill has its normal size (100 percent).
- **NEVER** An update makes the pill bigger or smaller.

#### Scenario: A sent size outside the range is stored as the nearest allowed one

<!-- rule: D-100 -->

- **WHEN** A pill size outside 100-150 is sent
- **THEN** The nearest allowed value is stored.

#### Scenario: A stored size outside the range: the window gets the nearest allowed size

<!-- rule: D-053 -->

- **WHEN** A stored pill size is outside 100-150
- **THEN** The pill's window is made with the nearest allowed size.

### Requirement: The user sees the look before using it

Every setting of the pill's look SHALL show its effect in a moving preview beside it, and the next pill SHALL use the new look without a restart.

#### Scenario: The preview changes with every setting of the look

<!-- rule: K4-082 -->

- **WHEN** Any setting of the pill look is changed (wide bars, progress style, glow, colour, T button, pause button, size)
- **THEN** The two moving previews, recording and transcribing, change at once and are drawn with the styles of the real pill.
- **NEVER** The user chooses a look that the pill does not have.

#### Scenario: The next pill uses the new language and look

<!-- rule: K3-122 -->

- **WHEN** The language or the look of the pill was changed in the settings
- **THEN** The next pill uses it, without a restart of Handy.
- **NEVER** The pill keeps the old language until Handy is started again.

#### Scenario: General shows the look settings around the preview

<!-- rule: K2-119 -->

- **WHEN** General is opened and the App section is read
- **THEN** After the sound bars come the style of the progress, a preview of the pill, the glow of the line, the glow, the colour and, last, the keyboard engine.
- **NEVER** The look is changed without a preview, or the keyboard engine cannot be found.

### Requirement: The pill is readable on every desktop and in every language

The pill SHALL look the same dark way in light and dark themes, show nothing but its rounded shape, and keep its words in the language of the app and inside the pill.

#### Scenario: The pill stays dark in every theme

<!-- rule: H1-087 -->

- **WHEN** the app has the light, the dark or the system's look
- **THEN** The pill stays dark with light text in all of them; the live text box and the "too quiet" box look the same way.
- **NEVER** A light pill cannot be read on a light desktop.

#### Scenario: Only the rounded pill is visible, never a box around it

<!-- rule: K6-054 -->

- **WHEN** the pill is shown
- **THEN** Only the rounded pill is visible; the rest of its window is see-through and has no scroll bars.
- **NEVER** A white or black box stands around the pill.

#### Scenario: Glow and shadow are never cut off

<!-- rule: H1-089 -->

- **WHEN** the pill glows or throws a shadow
- **THEN** Both end inside the 10 px of clear room that the window keeps round the pill.
- **NEVER** The glow is cut off in a straight line.

#### Scenario: A status text that is too long ends in an ellipsis

<!-- rule: H1-088 -->

- **WHEN** a translated status text is too long for the pill
- **THEN** It ends in an ellipsis on one line.
- **NEVER** It is cut in the middle of a letter or pushes the buttons out.

#### Scenario: The words on the pill are in the language of the app

<!-- rule: K6-055 -->

- **WHEN** the pill shows words (Transcribing, Microphone blocked, percent) and the app is set to another language than English
- **THEN** The words are in the language of the app.
- **NEVER** Raw key names such as overlay.transcribing are shown.

#### Scenario: In Arabic the pill runs from right to left

<!-- rule: K3-120 -->

- **WHEN** The language of the app is Arabic
- **THEN** The pill runs from right to left.
- **NEVER** The buttons stand on the other side than in the rest of the app.

### Requirement: The main window follows a take without the pill

The main window SHALL learn every state and every percentage of a take, whether the pill is shown or not.

#### Scenario: With the pill switched off every state still arrives

<!-- rule: T-296 -->

- **WHEN** a take changes state while the pill is switched off
- **THEN** The main window still learns every state.

#### Scenario: With the pill switched off every percentage still arrives

<!-- rule: T-307 -->

- **WHEN** the percentage changes while the pill is switched off
- **THEN** The main window still gets it.

#### Scenario: The end of a take or notice sets the main window to idle

<!-- rule: K4-043 -->

- **WHEN** The pill is hidden at the end of a take, or a notice ends
- **THEN** The main window gets the take state "idle" and a "too quiet" box goes too.
- **NEVER** The main window shows a running take that is over.

### Requirement: The pill never slows down or blocks recording

Sending the sound levels to the pill SHALL never make recording or cancelling wait for the pill's window: they are sent about 30 times a second at most, only while Handy's own mark says that the pill is shown, and without asking its window anything.

#### Scenario: Sending sound levels never waits for the pill's window

<!-- rule: T-303 -->

- **WHEN** sound levels are sent to the pill while the user cancels or stops the take
- **THEN** Recording reads the pill setting and a remembered on/off mark, and never waits for an answer of the pill's window.
- **NEVER** Recording waits for the pill's window while cancelling waits for recording, and Handy hangs.

#### Scenario: The bars get about 30 updates a second at most

<!-- rule: T-304 -->

- **WHEN** a take records
- **THEN** The bars get at most about 30 updates a second.

#### Scenario: A pill the system refused to show gets no sound levels

<!-- rule: H3-047 -->

- **WHEN** Windows or Linux refuses to show the pill
- **THEN** The pill does not count as visible and gets no sound levels.
- **NEVER** Events pile up for a window that never appeared.

### Requirement: The pill adapts to Linux desktops

On Linux Handy SHALL use the layer shell only where it works, leave a way to switch it off, and leave out the extra boxes where the desktop decides about window places.

#### Scenario: KDE with Wayland: no layer shell

<!-- rule: T-311 -->

- **WHEN** Handy runs on KDE with Wayland
- **THEN** The layer shell is not used for the pill; it is a normal window that stays on top.
- **NEVER** A broken pill on KDE.

#### Scenario: HANDY_NO_GTK_LAYER_SHELL=1 switches the layer shell off

<!-- rule: P-332 -->

- **WHEN** the environment variable HANDY_NO_GTK_LAYER_SHELL is set to 1 on Linux
- **THEN** The layer shell is not used and the pill is a normal window that stays on top.
- **NEVER** There is no way out on a desktop that shows the pill wrongly.

#### Scenario: Wayland: no live text box and no 'too quiet' box

<!-- rule: Z7-196 -->

- **WHEN** Handy runs in a Wayland session
- **THEN** The live text box and the 'too quiet' box are not made; the pill shows the hint itself.
- **NEVER** A window placed anywhere by the desktop takes the keyboard.

### Requirement: The helper windows stay usable and in one place

The small windows besides the main one SHALL receive what they are to show, come back after being closed, and keep their data where the main window keeps it.

#### Scenario: A closed helper window is only hidden

<!-- rule: P-044 -->

- **WHEN** The user closes a helper window (floating transcription or live text)
- **THEN** It is hidden and can be shown again.
- **NEVER** The window is destroyed and never comes back.

#### Scenario: Every helper window is allowed to receive events

<!-- rule: P-171 -->

- **WHEN** the pill, the floating transcript, the live text box or the 'too quiet' box is to receive events
- **THEN** It may, because every window Handy makes is named in the permission list capabilities/default.json.
- **NEVER** A new window opens but stays empty.

#### Scenario: Portable mode: web data stays in the portable folder

<!-- rule: T-318 -->

- **WHEN** Handy runs in portable mode on Windows
- **THEN** The helper windows keep their web data in the webview folder of the portable data folder, the same one the main window uses.
- **NEVER** Web data is left elsewhere on the PC, or a window fails to open because two windows ask for different profiles.
