# take-lifecycle

## Purpose

How one dictation take begins, runs and ends: which shortcut starts it and which finish it, push-to-talk, pause, what Cancel does, what happens when a take cannot start, and how one take is kept apart from the next. What is recorded belongs to audio-capture, turning it into text to take-transcription, and putting the text into another app to text-delivery.

## Requirements

### Requirement: Any take shortcut finishes the running take

Four shortcuts control takes. When nothing is running and no update is being installed, Handy SHALL try to start a take with each of them (with Transcribe & Submit only when it is set so). While a take is recording, a press of Transcribe, Transcribe with post-processing or Transcribe & Submit SHALL finish it, whichever of the four started it. A repeat of the same press within 30 ms does not count.

#### Scenario: Exactly four shortcuts start and finish takes

<!-- rule: T-006 -->

- **WHEN** Handy checks whether a shortcut is one that starts or finishes takes
- **THEN** Exactly four do: Transcribe, Transcribe with post-processing, Push to talk and Transcribe & Submit (transcribe, transcribe_with_post_process, transcribe_ptt and transcribe_and_submit).

#### Scenario: Transcribe finishes a take started with another shortcut

<!-- rule: T-017 -->

- **WHEN** A take is recording and Transcribe or Transcribe with post-processing is pressed
- **THEN** The take stops, whichever shortcut started it; the paste method and key of Transcribe & Submit are not used, only the general auto-submit setting applies.
- **NEVER** The press is refused with a busy sound.

#### Scenario: The recorder is stopped under the shortcut that started the take

<!-- rule: T-013 -->

- **WHEN** A take is finished with another shortcut than the one that started it
- **THEN** The recorder is stopped under the shortcut that started the take, and that shortcut also decides whether post-processing is tried.
- **NEVER** The recorder does not recognise the finishing shortcut and goes on recording.

### Requirement: Transcribe & Submit sends the text and starts a take only as chosen

Finishing a take with Transcribe & Submit SHALL use the paste method and submit key set for this shortcut. The key follows once the text went out; it is not pressed when the paste method is None, the take gave no text or was cancelled, or, on Windows, another window came to the front meanwhile. What the shortcut does while no take runs SHALL follow the user's choice.

#### Scenario: Finishing with Transcribe & Submit uses its own delivery settings

<!-- rule: T-014 -->

- **WHEN** A take is recording, whichever shortcut started it, and Transcribe & Submit is pressed
- **THEN** The take stops, and text that is delivered goes out with the paste method, submit key, clipboard handling and restore delay set for Transcribe & Submit; a separate restore delay set for remote-desktop windows wins there.
- **NEVER** The submit key is left out although the text was pasted and its window is still in front.

#### Scenario: By default the first press starts a normal take

<!-- rule: K6-164 -->

- **WHEN** Settings were never changed and Transcribe & Submit is pressed while no take runs
- **THEN** A normal take starts; its text is sent with Enter only when Transcribe & Submit is also the key that finishes it.
- **NEVER** The first press does nothing, or a take that was finished with Transcribe is sent.

#### Scenario: With "Do nothing" the shortcut only finishes takes

<!-- rule: T-018 -->

- **WHEN** No take runs, Transcribe & Submit is pressed and its setting for that case is "Do nothing"
- **THEN** No take starts; a Jumper action set for this press still runs.

#### Scenario: Each choice for the idle press is stored as chosen

<!-- rule: Z3-107 -->

- **WHEN** The user chooses what Transcribe & Submit does while no take runs
- **THEN** "start_normal", "do_nothing" and "start_and_submit" are each stored as that behaviour.
- **NEVER** A take submits text the user only wanted pasted.

#### Scenario: An unknown choice falls back to a normal take

<!-- rule: Z3-108 -->

- **WHEN** An unknown value is sent for what Transcribe & Submit does while no take runs
- **THEN** A warning is logged and "start_normal" is stored, which never sends a submit key by itself.
- **NEVER** Text is submitted unasked.

#### Scenario: The old "start and submit" is shown as "Start a recording"

<!-- rule: G-358 -->

- **WHEN** The settings still hold the older value "start_and_submit"
- **THEN** The settings page shows "Start a recording" as the choice.

### Requirement: Push-to-talk records exactly while the key is held

When no take runs and the microphone can be opened, holding the push-to-talk key SHALL record, and letting it go SHALL end that take unless another shortcut has already ended it. On Linux, where a held key can report releases of its own, a release counts when no new press follows within about 40 ms.

#### Scenario: Pressing the key starts a take

<!-- rule: T-010 -->

- **WHEN** No take runs, no update is being installed and the push-to-talk key goes down
- **THEN** Handy carries out the Jumper action set for the start of a dictation and then starts a take that belongs to push-to-talk; if the microphone cannot be opened, no take starts.

#### Scenario: Letting go stops only a take that push-to-talk started

<!-- rule: T-011 -->

- **WHEN** The push-to-talk key is released
- **THEN** The take stops only when push-to-talk itself started it.
- **NEVER** Releasing push-to-talk stops a take that another shortcut started.

#### Scenario: Key repeat on Linux does not cut a held take into pieces

<!-- rule: T-003 -->

- **WHEN** On Linux the held push-to-talk key reports a release, as key repeat under X11 does
- **THEN** The release waits 40 ms before it stops the take.
- **NEVER** Key repeat cuts one held take into many.

#### Scenario: A repeated press within the wait keeps the take going

<!-- rule: T-004 -->

- **WHEN** On Linux a push-to-talk press arrives while its release is still waiting
- **THEN** The waiting release is dropped, the press starts nothing new, and the take goes on.

#### Scenario: An outdated release stops nothing

<!-- rule: T-005 -->

- **WHEN** On Linux a delayed release comes due after a newer press or release has replaced it
- **THEN** It is ignored.
- **NEVER** An old release stops a newer take.

### Requirement: Only one take runs at a time

Handy SHALL record and transcribe one take at a time: the next one can start when the text of the last has been handed over for delivery. A take shortcut that is pressed meanwhile and cannot finish the take SHALL be answered with a busy sound (when sounds are on) and forgotten.

#### Scenario: A second start leaves the running take alone

<!-- rule: Z6-136 -->

- **WHEN** A take is to be started while another one is recording
- **THEN** The start is refused and the running take is not touched.
- **NEVER** The running take changes to another shortcut, so that its own key no longer stops it.

#### Scenario: Push-to-talk during another take gives the busy sound

<!-- rule: T-012 -->

- **WHEN** Push-to-talk is pressed while another take is recording or the last take is still processed
- **THEN** The busy sound says that nothing is recorded; nothing else changes.
- **NEVER** A second take starts, or the user talks into nothing without a sign.

#### Scenario: A press during processing is not remembered

<!-- rule: T-021 -->

- **WHEN** A take is being processed and a transcribe shortcut is pressed
- **THEN** The busy sound plays and the press is dropped.
- **NEVER** A take starts by itself once the processing is done.

#### Scenario: Transcribe & Submit cannot change a take that is being processed

<!-- rule: T-020 -->

- **WHEN** A take is being processed and Transcribe & Submit is pressed
- **THEN** The busy sound plays and the take in work is not changed.
- **NEVER** A submit key is added to a take that was finished without one.

#### Scenario: Cancel during processing does not free the way too early

<!-- rule: T-022 -->

- **WHEN** Cancel is used while a take is being processed
- **THEN** Handy still counts as busy until the processing of that take has ended; only a piece still unread after 15 minutes, or an online retry past its time limit, is no longer waited for.
- **NEVER** The cancel makes Handy idle while the take is still being processed.

#### Scenario: After every take the shortcuts work again

<!-- rule: T-029 -->

- **WHEN** The work on a take ends, in any way: delivered, empty, failed or cancelled
- **THEN** Handy is told so once, is idle again, and the next take can start.
- **NEVER** Every press gives only the busy sound until a restart.

#### Scenario: A report to a take queue that is gone is only logged

<!-- rule: Z3-146 -->

- **WHEN** The part of Handy that keeps the takes in order has stopped, and a cancel or the end of a take is reported to it
- **THEN** A warning is logged, and the cancel or report itself does no harm.

### Requirement: A key press counts once and only where it was meant

Handy SHALL ignore the second signal of a bouncing key and a kept press whose Remote Desktop session is no longer in front.

#### Scenario: Two presses within 30 ms count as one

<!-- rule: T-001 -->

- **WHEN** The same shortcut is pressed twice within 30 ms
- **THEN** The second press is ignored.
- **NEVER** One bounce of a key starts a take and stops it again.

#### Scenario: The bounce filter is per shortcut and never drops a release

<!-- rule: T-002 -->

- **WHEN** Handy filters bouncing keys
- **THEN** The 30 ms count for each shortcut by itself and for presses only; a release is always handled.
- **NEVER** The release of push-to-talk is dropped as a bounce.

#### Scenario: A kept press is dropped when the remote session lost the keyboard

<!-- rule: T-007 -->

- **WHEN** A press that Shortcut Keeper took from a Remote Desktop session has its turn only after that session lost the keyboard
- **THEN** The press is dropped.
- **NEVER** The kept key starts a take in another window.

### Requirement: A take is finished the way it was started

Handy SHALL settle at the start of a recording whether the take is live, is transcribed in pieces and is written to disk while the user speaks, and a later change of these settings SHALL NOT change the running take. Only switching on the live text box during a take can still make it live, and only a disk that takes no more data ends the writing early.

#### Scenario: The way of working is fixed at the start

<!-- rule: T-064 -->

- **WHEN** A recording has started
- **THEN** Live transcription, transcription in pieces and crash-safe recording are fixed for this take; only the live text box, switched on during the take, can still make it live.

#### Scenario: Changing the mode during a take does not change the take

<!-- rule: T-071 -->

- **WHEN** The transcription mode, crash-safe recording or the model is changed during a recording and the take is stopped
- **THEN** The take is still finished as fixed at its start: live, in pieces or as a whole. When the text of a live take cannot be completed, the whole recording is transcribed instead.
- **NEVER** The take is thrown away because the mode was changed.

#### Scenario: Without a stored plan the settings of now apply

<!-- rule: K2-011 -->

- **WHEN** A take stops and nothing is stored about how it was started
- **THEN** It is finished by the settings of now: live when live text applies to its shortcut and the model runs on this PC, otherwise in pieces when crash-safe recording is on.
- **NEVER** The take is dropped.

### Requirement: Every way to cancel obeys the one Cancel setting

The Cancel shortcut, the pill, the tray and the command line SHALL all do what the Cancel setting says. Unless the user chose otherwise, Cancel SHALL keep the words.

#### Scenario: Shortcut, pill, tray and command line cancel alike

<!-- rule: T-043 -->

- **WHEN** A take is cancelled with the Cancel shortcut, the pill, the tray menu or handy --cancel
- **THEN** All of them follow the one setting "Cancel behavior".

#### Scenario: By default Cancel keeps the words in History

<!-- rule: D-029 -->

- **WHEN** No Cancel behaviour was ever stored
- **THEN** Cancel finishes the take silently: it is transcribed and saved to History, and nothing is pasted.
- **NEVER** Cancel throws the recording away by default.

#### Scenario: The settings page shows the default

<!-- rule: G-323 -->

- **WHEN** The user never chose what Cancel does
- **THEN** The settings page shows "Finish, save to history only".

#### Scenario: The two Cancel choices are not mixed up

<!-- rule: Z3-113 -->

- **WHEN** The user chooses what Cancel does
- **THEN** "discard_recording" (throw the take away) and "finish_silently" (transcribe and save, paste nothing) are each stored as that choice.
- **NEVER** The two are swapped and a take is lost.

#### Scenario: An unknown Cancel value keeps the words

<!-- rule: Z3-114 -->

- **WHEN** An unknown value is sent for what Cancel does
- **THEN** A warning is logged and "finish_silently" is stored.
- **NEVER** Cancel throws a take away although the user never chose that.

#### Scenario: Cancel gives its keys back to other apps

<!-- rule: T-038 -->

- **WHEN** Cancel is used
- **THEN** The keys for Cancel (Escape by default), Pause and Undo last word are given back to other apps at once.
- **NEVER** Escape stays taken after the take.

### Requirement: "Finish silently" keeps the text and touches nothing else

With the Cancel setting on "Finish silently", Handy SHALL transcribe the cancelled take and save it to History, and SHALL NOT paste, copy, submit or jump for it unless its delivery had already begun. A take without any text is saved only when it holds about 1 second of sound or more, or when its transcription failed. The next take is delivered as usual.

#### Scenario: Cancelling a recording saves it and delivers nothing

<!-- rule: T-025 -->

- **WHEN** A take is recording and Cancel is used with "Finish silently"
- **THEN** The take stops, is transcribed (and post-processed when it was started that way) and saved to History, unless it holds under about 1 second of sound and no text; nothing is pasted, copied, submitted or jumped to.
- **NEVER** A cancelled take is pasted.

#### Scenario: The recorder really stops, whichever shortcut started it

<!-- rule: F-396 -->

- **WHEN** Cancel with "Finish silently" is used during a recording
- **THEN** The take is finished under the shortcut that started it and saved in History.
- **NEVER** The recorder keeps running.

#### Scenario: Cancelling during processing keeps the History entry

<!-- rule: T-026 -->

- **WHEN** A take is being processed and Cancel is used with "Finish silently"
- **THEN** Transcription is completed and the take is saved to History as usual, but it is not delivered. Post-processing, speaker recognition and the second try for failed online pieces are skipped if they have not begun.
- **NEVER** The History entry is left out because of the cancel.

#### Scenario: One cancel silences exactly one take

<!-- rule: F-077 -->

- **WHEN** A take that was cancelled with "Finish silently" stops
- **THEN** The mark "deliver nothing" is read and cleared in one step, so exactly this take ends without paste, submit or jump.
- **NEVER** A later take is swallowed, or one cancel silences two takes.

#### Scenario: Cancel wins over a stop that is already on its way

<!-- rule: T-040 -->

- **WHEN** "Finish silently" is asked for while a take is recording and a normal stop is waiting in line that Handy has not begun to carry out
- **THEN** The mark "deliver nothing" is set before the request is queued; a stop that begins after that already obeys it.
- **NEVER** The cancelled take is pasted because a normal stop that began after the mark was set came first.

#### Scenario: The mark cannot be left over when the stop does not happen

<!-- rule: T-034 -->

- **WHEN** Handy itself stops a take silently
- **THEN** The mark is set only when the stop that uses it up is sure to follow.
- **NEVER** A mark stays behind and swallows a later take.

#### Scenario: Cancel with no take running does nothing

<!-- rule: T-027 -->

- **WHEN** Nothing is recording or being processed and Cancel is used with "Finish silently"
- **THEN** Nothing happens; a mark this leaves is cleared when the next take starts.
- **NEVER** The next take is silently not delivered.

#### Scenario: If the take cannot be finished, it is discarded and the microphone goes off

<!-- rule: F-320 -->

- **WHEN** "Finish silently" is asked for but the part of Handy that would finish the take cannot be reached
- **THEN** The request is reported as not queued, the mark "deliver nothing" is cleared, and the recording is thrown away.
- **NEVER** The microphone stays on, or the next take is silently not delivered.

### Requirement: "Discard" throws the recording away completely

With the Cancel setting on "Discard recording", Handy SHALL throw a running recording and its text away without pasting or saving anything, and nothing of it SHALL reach the next take.

#### Scenario: A discarded recording leaves no file and no History entry

<!-- rule: T-042 -->

- **WHEN** A take is recording and Cancel is used with "Discard recording"
- **THEN** The audio, the files written so far and any text are thrown away, and no History entry is made.

#### Scenario: The next take starts without leftovers

<!-- rule: T-172 -->

- **WHEN** A take is thrown away by Cancel
- **THEN** Its pieces, the way it was started and its live text are dropped.
- **NEVER** The next take goes on with the settings or words of the thrown-away one.

#### Scenario: After a discard Handy is ready again

<!-- rule: Z3-145 -->

- **WHEN** A take was thrown away by Cancel
- **THEN** Handy is idle again, unless another take is still being processed.
- **NEVER** The next press of the shortcut is taken as a stop.

#### Scenario: Discard during processing hides the pill and keeps the History entry

<!-- rule: T-044 -->

- **WHEN** Cancel is used with "Discard recording" while the text is already being made
- **THEN** The pill goes away at once, the tray keeps its state until the work ends, nothing is pasted, and the take still lands in History.
- **NEVER** The pill stays until the end, as if the cancel had not been heard.

#### Scenario: Discard while recording clears the pill and the tray at once

<!-- rule: M4-012 -->

- **WHEN** Cancel is used with "Discard recording" while a take is being recorded
- **THEN** The pill goes away and the tray icon shows idle at once.
- **NEVER** The pill or the tray still shows a recording that no longer exists.

### Requirement: A cancelled take is never delivered late

A cancel that comes after a take was stopped SHALL count until Handy begins to deliver its text; the jump to the target window and the waits before the paste already belong to the delivery. It SHALL NOT keep a later take from being delivered.

#### Scenario: A cancel during the work stops the delivery of that take only

<!-- rule: F-076 -->

- **WHEN** Cancel is used while a take is being processed, before its delivery has begun
- **THEN** That take is recognised as cancelled and is not delivered; the next one is not affected.

#### Scenario: Delivery needs a take that is neither silent nor cancelled

<!-- rule: F-078 -->

- **WHEN** The text of a take is ready to be delivered
- **THEN** It is delivered only if the take was neither finished silently nor cancelled.

#### Scenario: A failed paste of a cancelled take stays off the clipboard

<!-- rule: F-080 -->

- **WHEN** A paste into the window in front (no Jumper place) fails with an error, and the take was cancelled while it ran
- **THEN** The text is not put on the clipboard and no message is shown.
- **NEVER** The text of a cancelled take is on the clipboard.

#### Scenario: A cancel in the moment of stopping is not missed

<!-- rule: T-072 -->

- **WHEN** A take stops
- **THEN** Handy notes which cancels came so far before it takes over the take's jump target, submit key and delivery settings.
- **NEVER** A cancel that comes in between is missed.

### Requirement: Without a working microphone Handy stays ready for the next try

When the microphone cannot be opened, Handy SHALL start no take, undo a mute it has set, reset the pill and the tray, and be ready for the next try. When an opened microphone gives no sound data, the take goes on until the user ends it; then Handy SHALL do the same.

#### Scenario: A failed start gives sound, pill and tray back

<!-- rule: T-056 -->

- **WHEN** Recording could not be started, for example because the microphone does not open
- **THEN** The system sound is unmuted, the tray goes back to idle, and the pill names a microphone problem for 2.5 seconds or goes away at once.
- **NEVER** The PC stays muted, or the tray stays on Recording.

#### Scenario: Handy counts as recording only when the recorder accepted the start

<!-- rule: T-032 -->

- **WHEN** The start of a take has been carried out
- **THEN** Handy counts as recording only if the recorder accepted the start: the microphone was opened, or had at least not refused within 3 seconds.
- **NEVER** A start that was refused leaves the app in "Recording".

#### Scenario: A take without any sound data leaves no History entry

<!-- rule: T-090 -->

- **WHEN** A take ends that did not record a single piece of audio
- **THEN** Pill and tray go back to idle, and there is no History entry.

### Requirement: The PC's sound comes back after a take

When Handy muted the PC for a take, the sound SHALL be on again after the take, also after a very short one.

#### Scenario: A second unmute catches a mute that came late

<!-- rule: T-023 -->

- **WHEN** A take has ended or was cancelled
- **THEN** 1.5 seconds later the system sound is unmuted once more, unless a new take is recording.
- **NEVER** The mute that follows the start sound comes after the stop and leaves the PC muted.

#### Scenario: The late unmute does not disturb a new take

<!-- rule: T-024 -->

- **WHEN** The late unmute comes due while a newer take is recording
- **THEN** The mute of the newer take is left alone.

### Requirement: A new take begins clean

Every take SHALL begin clean: a submit key, a jump target, a "deliver nothing" mark or a pause of an earlier take SHALL have no effect on it.

#### Scenario: Delivery wishes of earlier takes are cleared

<!-- rule: T-033 -->

- **WHEN** A new take starts
- **THEN** A submit key, a jump target, an action after the take and a "deliver nothing" mark left by earlier takes are cleared.
- **NEVER** A leftover of an earlier take changes how this one is delivered.

#### Scenario: A new take is never paused from the start

<!-- rule: Z6-133 -->

- **WHEN** A take starts after one that ended while it was paused
- **THEN** It is not paused.
- **NEVER** A new take starts paused and records nothing.

#### Scenario: Late work of an old take is told apart

<!-- rule: Z6-134 -->

- **WHEN** A take starts
- **THEN** It gets a new number, so that late work of an earlier take can be recognised as such.

### Requirement: A Jumper action at the start comes first and never costs the take

When a Jumper action is set for the start of a dictation, it SHALL run before recording begins, and its failure SHALL NOT stop the take.

#### Scenario: The window changes before the user speaks

<!-- rule: Z3-148 -->

- **WHEN** A take is started and a Jumper action is set for that start
- **THEN** The action runs first, before the microphone opens and before the pill shows.
- **NEVER** The take starts and the window changes while the user already speaks.

#### Scenario: A failed jump does not stop the take

<!-- rule: Z3-149 -->

- **WHEN** The Jumper action at the start of a take fails (the window is gone, the slot is empty)
- **THEN** The take starts all the same.
- **NEVER** The dictation is lost because of the jump.

### Requirement: A take can be paused

The user SHALL be able to pause a take and go on with the same take.

#### Scenario: A paused take stays open

<!-- rule: T-164 -->

- **WHEN** A take is paused
- **THEN** The pill shows Paused and the take stays open.

#### Scenario: On Linux the Pause button works without a shortcut

<!-- rule: G-350 -->

- **WHEN** The Pause button is switched on and the system is Linux
- **THEN** The button works on the pill, but no shortcut for it is offered in the settings.

#### Scenario: Pause pressed again goes on with the same take

<!-- rule: M4-011 -->

- **WHEN** A take is paused, and the Pause shortcut or the button on the pill is pressed again
- **THEN** The same take goes on, and the pill shows recording again.
- **NEVER** A second take is started, or what was said before the pause is lost.

### Requirement: No take starts while an update is being installed

Once an update has reserved Handy for its installation, no take SHALL start; a reservation that did not work out SHALL never block dictation for good.

#### Scenario: A reserved Handy starts no take

<!-- rule: T-008 -->

- **WHEN** An update has reserved Handy for its installation and a take shortcut is pressed
- **THEN** No take starts.
- **NEVER** A take starts while the app is being replaced.

#### Scenario: A press during the installation is not even queued

<!-- rule: T-009 -->

- **WHEN** An update is about to install or its installer runs, and a take shortcut is pressed
- **THEN** The press is refused at once and is not kept for later.

#### Scenario: An unanswered reservation is given up after 2 seconds

<!-- rule: T-031 -->

- **WHEN** The updater asks for the reservation and gets no answer
- **THEN** It waits at most 2 seconds, treats it as refused, and gives back a reservation that may still be granted later.
- **NEVER** The reservation stays and blocks every take.

### Requirement: The rest of Handy knows whether a take is running

Watched folders, the updater and the local server SHALL be able to see at any time whether Handy is idle, recording or processing.

#### Scenario: Idle, recording and processing are told apart

<!-- rule: Z3-143 -->

- **WHEN** Watched folders, the updater or the local server's status call ask what dictation is doing
- **THEN** They get one of three states: idle, recording or processing.
- **NEVER** A running take is read as idle.

#### Scenario: The state changes together with the take

<!-- rule: Z3-144 -->

- **WHEN** A take starts, stops or its processing ends
- **THEN** The state the others read changes with it.
- **NEVER** Handy goes on being reported as idle while the user speaks.
