# shortcuts

## Purpose

The keyboard shortcuts that work in every program: which ones ship, how the user records, clears and resets them, how clashes, refused chords and AltGr are handled, and the two keyboard engines behind them, called here system shortcuts ("Tauri Global Shortcut" in the settings) and Handy Keys. What an action does after its key was pressed belongs to take-lifecycle, text-delivery, jumper and keyboard-typer; keeping shortcuts on this PC during a remote session belongs to remote-shortcut-keeper.

## Requirements

### Requirement: Dictation works from the keyboard right after installation

A fresh installation SHALL give Transcribe, Push-to-talk, Transcribe & Submit, Paste Last Transcription and Type Text a shortcut of their own, the one the documentation names, and on Windows the Jumper as well. No two shipped shortcuts use the same keys, and none of them is Ctrl+Alt with a letter or Space, the keys that AltGr types letters with.

#### Scenario: Transcribe is Ctrl+Space on every system

<!-- rule: P-272 -->

- **WHEN** Handy is installed fresh on Windows, macOS or Linux
- **THEN** The shortcut of Transcribe is Ctrl+Space.
- **NEVER** The default is a chord with Alt, which AltGr can press.

#### Scenario: Push-to-talk is Ctrl+Shift+Space

<!-- rule: P-273 -->

- **WHEN** A fresh install
- **THEN** Push-to-talk is Ctrl+Shift+Space.
- **NEVER** Push-to-talk has no key.

#### Scenario: Transcribe & Submit is Ctrl+Shift+F9

<!-- rule: P-275 -->

- **WHEN** A fresh install
- **THEN** Transcribe & Submit is Ctrl+Shift+F9.
- **NEVER** The default differs from the one the documentation names.

#### Scenario: Paste Last Transcription is Ctrl+Shift+F10

<!-- rule: P-276 -->

- **WHEN** A fresh install
- **THEN** Paste Last Transcription is Ctrl+Shift+F10.
- **NEVER** There is no key that brings the text back after a failed paste.

#### Scenario: Type Text is Ctrl+Shift+F11

<!-- rule: P-277 -->

- **WHEN** A fresh install
- **THEN** Type Text is Ctrl+Shift+F11.
- **NEVER** The default differs from the one the documentation names.

#### Scenario: Transcribe with Post-Processing is Ctrl+Shift+F12 once post-processing is on

<!-- rule: P-274 -->

- **WHEN** Post-processing is switched on after a fresh install
- **THEN** Transcribe with Post-Processing is Ctrl+Shift+F12.
- **NEVER** The function is on and has no key.

#### Scenario: Escape is the Cancel key during a take

<!-- rule: P-278 -->

- **WHEN** A take runs after a fresh install on Windows or macOS
- **THEN** Escape is the shortcut of Cancel.
- **NEVER** Escape is taken from other programs while no take runs.

#### Scenario: Ctrl+Alt+1 to 9 jump to a slot and Ctrl+Alt+Shift+1 to 9 set it on Windows

<!-- rule: P-279 -->

- **WHEN** A fresh install on Windows
- **THEN** Ctrl+Alt+1 to 9 jump to the Jumper slots 1 to 9, and the same chords with Shift set these slots.
- **NEVER** Setting and jumping are swapped.

#### Scenario: Each of the nine Jumper slots has its own set and jump shortcut

<!-- rule: T-165 -->

- **WHEN** Handy connects its shortcuts with its actions
- **THEN** Each of the nine Jumper slots has one action that sets it and one that jumps to it, besides the actions that exist once.

#### Scenario: No two shipped shortcuts use the same keys

<!-- rule: P-390 -->

- **WHEN** A fresh install
- **THEN** No two shipped shortcuts share a chord.
- **NEVER** A shipped shortcut does nothing because another one took its keys.

#### Scenario: No shipped shortcut is Ctrl+Alt with a letter or Space

<!-- rule: P-285 -->

- **WHEN** A version of Handy ships a new or changed default shortcut
- **THEN** No default is Ctrl+Alt with a letter or Space, as AltGr types letters such as ą or ł with the same keys.
- **NEVER** A shipped shortcut takes a letter away that is typed with AltGr.

#### Scenario: Starting the shortcuts twice registers them once

<!-- rule: P-311 -->

- **WHEN** The first-start setup and the main window both ask to start the shortcuts
- **THEN** They are registered once.
- **NEVER** Every chord is reported as already taken.

#### Scenario: Push-to-talk is a shortcut of its own, not a switch

<!-- rule: G-528 -->

- **WHEN** The user looks for a switch that turns push-to-talk on or off
- **THEN** There is no such switch: push-to-talk has its own shortcut beside the one of Transcribe.

### Requirement: Every press and every release reaches its action once

Handy SHALL pass on each press and each release of a registered shortcut once and in order; a press that is ignored because of AltGr takes its release with it. A take that is held by push-to-talk SHALL end when the key is let go, and also when its shortcut is taken away while it is held.

#### Scenario: A chord sends one press and one release with either keyboard engine

<!-- rule: Z4-161 -->

- **WHEN** A chord is pressed or let go, with the system shortcuts or with Handy Keys
- **THEN** The action gets a press for the one and a release for the other, so push-to-talk ends with the key.
- **NEVER** Push-to-talk starts on the release, or records on after the key is up.

#### Scenario: Dictation shortcuts go through one queue, in order

<!-- rule: Z3-132 -->

- **WHEN** A dictation shortcut (Transcribe, Push-to-talk, Transcribe with Post-Processing, Transcribe & Submit) is pressed or released
- **THEN** Press and release both go, in order, to the one queue that starts and ends takes, and nothing else is done with them.
- **NEVER** A shortcut starts or stops a take past the queue, a take starts twice, or a release is lost.

#### Scenario: A held take ends when its shortcut is taken away

<!-- rule: Z3-023 -->

- **WHEN** A shortcut is taken away while a take records: it is edited, a chord is being recorded or the keyboard engine is changed
- **THEN** A release of that shortcut is reported first, so a take that is held by push-to-talk ends.
- **NEVER** An endless take that no key can stop.

#### Scenario: Every other shortcut starts on the press and finishes on the release

<!-- rule: Z3-140 -->

- **WHEN** Any other shortcut (Jumper, Type text, Paste last, Cycle sound source, live text box) is used
- **THEN** The press runs the first part of the action and the release the second, so Paste Last Transcription can act when its keys are let go.
- **NEVER** Paste Last Transcription runs while its main key is still held.

#### Scenario: An event of the system shortcuts goes to exactly one place

<!-- rule: K2-170 -->

- **WHEN** The system shortcuts engine reports a press or a release
- **THEN** The event goes to Handy's handler; only if no handler is set does it go into a waiting line, never to both and never to neither.
- **NEVER** A shortcut fires twice, or presses pile up unread.

#### Scenario: A dictation press kept during a remote session can still be dropped

<!-- rule: Z3-141 -->

- **WHEN** Shortcut Keeper keeps a dictation shortcut on this PC during a remote session
- **THEN** The press goes to the queue for takes together with the mark of that session, so it can still be dropped there.
- **NEVER** It is run as a normal press after the session lost the keyboard.

#### Scenario: Any other press kept during a remote session acts as usual

<!-- rule: Z3-142 -->

- **WHEN** Shortcut Keeper keeps a shortcut that is no dictation shortcut on this PC during a remote session
- **THEN** Its press part runs as for a normal press.
- **NEVER** A shortcut that was kept on this PC has no effect.

#### Scenario: A press that comes too early is dropped with a warning

<!-- rule: Z3-133 -->

- **WHEN** A dictation shortcut is pressed before the queue for takes is ready
- **THEN** The press is dropped and a warning is written to the log.
- **NEVER** The program ends.

#### Scenario: A shortcut without a known action does nothing

<!-- rule: Z3-134 -->

- **WHEN** A shortcut is pressed whose action Handy does not know, for example from old or edited settings
- **THEN** Nothing happens; a warning in the log gives the name of the action, the chord and whether it was pressed or released.
- **NEVER** The program ends.

### Requirement: Cancel, Pause and Undo word hold their keys only while a take runs

On Windows and macOS, Cancel and, when they are switched on, Pause and Undo word SHALL ask for their keys when a take starts and give them back when it stops, so that other programs have Escape and Ctrl+Backspace the rest of the time. Undo word does so only in live takes. Cancel also has its key while the Keyboard Typer is at work. Every other shortcut that has keys, and whose function is on, stays registered, except while a new chord is recorded.

#### Scenario: Escape is free for every program while nothing runs

<!-- rule: P-296 -->

- **WHEN** No take runs and the Keyboard Typer is not at work
- **THEN** Handy has given the keys of Cancel, Pause and Undo word back to the system, so Escape reaches the program in front, unless the user has put another shortcut of Handy on it.
- **NEVER** Escape is taken from other programs merely because Handy is open.

#### Scenario: Cancel, Pause and Undo word become active when recording has started

<!-- rule: T-048 -->

- **WHEN** Recording has really started, on Windows or macOS
- **THEN** Cancel becomes active, and Pause and Undo word do too if their options are on and fit the take.
- **NEVER** They are registered for a start that failed.

#### Scenario: Pause gets its key only with the Pause option on

<!-- rule: T-047 -->

- **WHEN** a take starts
- **THEN** The Pause shortcut is registered only if the Pause button is switched on.

#### Scenario: Undo word gets its key only in a live take with its option on

<!-- rule: T-046 -->

- **WHEN** a take starts
- **THEN** Undo word is registered only if the take is live and the Undo last word option is on.

#### Scenario: Giving back their keys is the first step when a take stops

<!-- rule: T-049 -->

- **WHEN** a take stops
- **THEN** Handy starts to give back Cancel, Pause and Undo word before it deals with the recorded sound, so other programs do not wait for the text.

#### Scenario: A take gives back exactly the keys it took

<!-- rule: Z3-011 -->

- **WHEN** The Pause or Undo word option is changed while a take runs, and the take ends
- **THEN** Exactly the shortcuts that this take registered are removed.
- **NEVER** A shortcut stays taken because its option was switched off meanwhile.

#### Scenario: Ending a take leaves a shortcut with the same keys alone

<!-- rule: X-042 -->

- **WHEN** A take ends whose Cancel, Pause or Undo word chord was never registered, because another action uses the same keys
- **THEN** Nothing is removed and the other action keeps its chord.
- **NEVER** A normal shortcut is dead after the take.

#### Scenario: Undo word that was added in mid-take is removed with the take

<!-- rule: Z3-010 -->

- **WHEN** Undo word was added in the middle of a take
- **THEN** It counts as one of the shortcuts of this take, so it is removed when the take ends.
- **NEVER** Ctrl+Backspace stays taken after the take.

#### Scenario: A take that turns live does not take the Undo key against the option

<!-- rule: Z3-008 -->

- **WHEN** A running take turns live (live text box switched on) and the Undo word option is off
- **THEN** The Undo word chord is not registered.
- **NEVER** Ctrl+Backspace is taken from other programs.

#### Scenario: Switching the live text box off and on does not register Undo word twice

<!-- rule: Z3-009 -->

- **WHEN** A running take turns live a second time (text box off and on again)
- **THEN** Undo word is not registered a second time.
- **NEVER** The working shortcut is reported as already in use.

#### Scenario: The clean-up of one take does not take the Cancel key from the next

<!-- rule: Z4-168 -->

- **WHEN** A take ends and gives back a shortcut while the next take already registers the same one
- **THEN** The old take gives up its claim before the chord is freed, so the claim of the new take stays.
- **NEVER** Cancel works for one take and then never again.

#### Scenario: The first take after the start does not hang

<!-- rule: Z4-174 -->

- **WHEN** A take is started by a shortcut, with either keyboard engine
- **THEN** Cancel is registered in a separate step and not inside the handling of that key press.
- **NEVER** Handy waits for itself and hangs at the start of the take.

#### Scenario: A take goes on without its Cancel key if that cannot be registered

<!-- rule: Z4-150 -->

- **WHEN** Cancel, Pause or Undo word cannot be registered when a take starts, with either keyboard engine
- **THEN** The take goes on, and the failure is written to the log.
- **NEVER** The take does not start.

#### Scenario: New keys for Cancel, Pause or Undo word work in the running take

<!-- rule: K3-102 -->

- **WHEN** Cancel, Pause or Undo word gets a new chord that can be used, on Windows or macOS, while a take runs that uses it
- **THEN** The old chord is given back at once and the new one works in this take.
- **NEVER** The old key stays taken until Handy is closed, or the take cannot be cancelled.

#### Scenario: New keys for an unused Pause or Undo word are only saved during a take

<!-- rule: Z3-013 -->

- **WHEN** The chord of Pause or Undo word is changed while a take runs that does not use this shortcut
- **THEN** The chord is saved and nothing is registered in the running take.
- **NEVER** A shortcut that is switched off becomes active.

#### Scenario: Changing another shortcut never registers Cancel, Pause or Undo word

<!-- rule: Z3-004 -->

- **WHEN** Cancel, Pause or Undo word is on the list of shortcuts that do not work, and another shortcut is changed
- **THEN** They are not registered by that change.
- **NEVER** Escape is taken from other programs while no take runs.

#### Scenario: Starting with Handy Keys leaves Escape free

<!-- rule: Z4-143 -->

- **WHEN** Handy starts with the Handy Keys engine
- **THEN** Cancel, Pause and Undo Word are not registered.
- **NEVER** Escape does nothing in any program while no take runs.

#### Scenario: Recording a new chord never registers Cancel, Pause or Undo word

<!-- rule: Z3-025 -->

- **WHEN** All shortcuts are switched off for the recording of a chord, or switched on again after it
- **THEN** Cancel, Pause and Undo word are not among them.
- **NEVER** Escape is registered with no take running.

#### Scenario: The clean-up also frees the Cancel key of the Keyboard Typer

<!-- rule: Z3-012 -->

- **WHEN** Handy gives back the keys of a take although no take registered any, for example because only the Keyboard Typer used Cancel
- **THEN** Cancel is removed.
- **NEVER** Escape stays taken.

#### Scenario: The keys of a take go to the keyboard engine in use

<!-- rule: Z3-006 -->

- **WHEN** A take starts and Cancel, Pause or Undo word must be registered
- **THEN** It is registered with the keyboard engine that is set at that moment.
- **NEVER** The shortcut goes to the engine that is not in use.

#### Scenario: The keys of a take are removed from the keyboard engine in use

<!-- rule: Z3-007 -->

- **WHEN** A take ends and Cancel, Pause or Undo word must be removed
- **THEN** It is removed from the keyboard engine that is set at that moment.
- **NEVER** Escape stays taken after the take.

### Requirement: Cancel, Pause and Undo word act only when there is something to act on

Cancel, Pause and Undo word SHALL act only on what is running now: Cancel once per press, and Undo word SHALL repeat no longer than its key is held. A press with nothing to act on SHALL change nothing, above all not a take that is already being turned into text.

#### Scenario: Cancel does nothing while nothing records or types

<!-- rule: Z3-137 -->

- **WHEN** Cancel is pressed while nothing is recorded and nothing is typed, also while a finished take is being turned into text
- **THEN** Nothing is cancelled and nothing else happens.
- **NEVER** A finished take is thrown away or not delivered because of a late Escape or one meant for another program.

#### Scenario: Cancel stops the Keyboard Typer before it touches a take

<!-- rule: Z3-136 -->

- **WHEN** Cancel is pressed while the Keyboard Typer types or counts down
- **THEN** Only the typing stops; a take that also runs goes on.
- **NEVER** One press ends both.

#### Scenario: Letting go of Cancel does nothing

<!-- rule: Z3-135 -->

- **WHEN** The Cancel key is released
- **THEN** Nothing happens; only the press cancels.
- **NEVER** One press of Cancel acts twice.

#### Scenario: Undo word stops repeating when the key is let go

<!-- rule: Z3-138 -->

- **WHEN** The Undo word key is let go
- **THEN** The repeat ends: no further word is asked to be removed.
- **NEVER** Handy goes on asking for words to be removed after the key is up.

#### Scenario: Undo word stops repeating when the take ends

<!-- rule: X-035 -->

- **WHEN** The key of Undo word is still held when the take ends
- **THEN** The repeat ends with the take, also if the release of the key is no longer reported.
- **NEVER** A held Undo word goes on repeating after its key is up.

#### Scenario: Pause and Undo word do nothing without a take

<!-- rule: Z3-139 -->

- **WHEN** Pause or Undo word is pressed while no take records
- **THEN** Nothing happens.

### Requirement: No shortcut is taken or offered for a function that is off or missing

Handy SHALL not take keys from other programs for a function that is switched off or does not exist on the operating system in use, and SHALL not show the row of such a shortcut on the Shortcuts page.

#### Scenario: The post-processing shortcut takes no keys while post-processing is off

<!-- rule: P-295 -->

- **WHEN** Handy starts while post-processing is off, with either keyboard engine
- **THEN** The chord of Transcribe with Post-Processing is not registered.
- **NEVER** It takes a chord from other programs.

#### Scenario: The post-processing shortcut is hidden while post-processing is off

<!-- rule: G-291 -->

- **WHEN** post-processing is off
- **THEN** Its shortcut is not on the Shortcuts page.

#### Scenario: Recording a chord does not switch the post-processing shortcut on

<!-- rule: Z3-026 -->

- **WHEN** The shortcuts are switched on again after the recording of a chord while post-processing is off
- **THEN** The post-processing shortcut stays unregistered.
- **NEVER** A chord of a switched-off feature is taken.

#### Scenario: The Pause shortcut is shown only with the Pause button on

<!-- rule: G-292 -->

- **WHEN** the Pause button is off
- **THEN** The Pause shortcut is not on the Shortcuts page.

#### Scenario: The Undo word shortcut is shown only with Undo word on

<!-- rule: G-293 -->

- **WHEN** Undo word is off
- **THEN** Its shortcut is not on the Shortcuts page.

#### Scenario: The Jumper shortcuts are shown on Windows only

<!-- rule: G-295 -->

- **WHEN** The Shortcuts page is opened on macOS or Linux
- **THEN** The 22 shortcuts of the Jumper are not on the page.

#### Scenario: The sound source shortcut is shown on Windows only

<!-- rule: G-294 -->

- **WHEN** The Shortcuts page is opened on macOS or Linux
- **THEN** The shortcut Cycle Sound Source is not on the page.

#### Scenario: Windows-only chords are not registered at the start elsewhere

<!-- rule: P-294 -->

- **WHEN** Handy starts on macOS or Linux, with either keyboard engine
- **THEN** The chords of the Jumper and of Cycle Sound Source are not registered.
- **NEVER** They take keys from other programs and do nothing.

#### Scenario: None of the 22 Jumper shortcuts is ever registered on macOS or Linux

<!-- rule: Z3-020 -->

- **WHEN** Handy runs on macOS or Linux
- **THEN** No Jumper shortcut is ever registered: neither set and jump of the two hot destinations (anchor_set, anchor_jump, anchor_set_2, anchor_jump_2) nor those of the nine slots (jump_set_slot_1 to 9, jump_slot_1 to 9).
- **NEVER** A Jumper chord is taken from other programs where the Jumper does not exist.

#### Scenario: Cycle Sound Source takes no keys where only the microphone can be recorded

<!-- rule: Z3-022 -->

- **WHEN** Handy runs on macOS or Linux and Cycle sound source has a chord
- **THEN** It is not registered, because only the microphone can be recorded there.
- **NEVER** A chord that does nothing is taken.

#### Scenario: Recording a chord does not switch Windows-only shortcuts on elsewhere

<!-- rule: Z3-027 -->

- **WHEN** The shortcuts are switched on again after the recording of a chord on macOS or Linux
- **THEN** The shortcuts of the Jumper and of Cycle Sound Source stay unregistered.
- **NEVER** Windows-only chords are taken there.

#### Scenario: Linux never takes keys for Cancel, Pause and Undo word

<!-- rule: Z4-173 -->

- **WHEN** A take starts or ends on Linux, with either keyboard engine
- **THEN** Cancel, Pause and Undo word are not registered as global keys at the start, so nothing has to be given back at the end.
- **NEVER** Registering keys in mid-work makes the other shortcuts unstable.

#### Scenario: On Linux the Shortcuts page leaves out Cancel, Pause and Undo word

<!-- rule: G-286 -->

- **WHEN** Handy runs on Linux
- **THEN** The shortcuts of Cancel, Pause and Undo word are not on the Shortcuts page, as they are never registered there.
- **NEVER** The Shortcuts page offers a key that never works.

### Requirement: A shortcut is set by pressing its keys

A shortcut field SHALL listen for the keys the user presses, show them, and store them as one chord. While it listens, every shortcut of Handy that is always on SHALL be off, and so SHALL the keys that go back and forward between pages.

#### Scenario: All shortcuts are off while a new chord is recorded

<!-- rule: G-272 -->

- **WHEN** The recording of a new chord starts, also while another field is still recording
- **THEN** All shortcuts of Handy are switched off first and stay off until the last field has finished; only Cancel, Pause and Undo word of a running take, and Cancel while the Keyboard Typer is at work, keep their keys.
- **NEVER** Pressing the keys of an existing shortcut starts a take instead of being recorded.

#### Scenario: The field shows that it waits and which keys are held

<!-- rule: K1-151 -->

- **WHEN** A shortcut field is clicked to set new keys
- **THEN** Its edge turns to the accent colour and a hint with a keyboard sign asks to press the keys; as soon as keys are held they stand there as keycaps in place of the hint.
- **NEVER** Nobody sees that Handy waits for keys.

#### Scenario: Enter or Space starts recording from the keyboard

<!-- rule: X-044 -->

- **WHEN** A shortcut field has the keyboard focus and Enter or Space is pressed
- **THEN** It starts to listen for new keys, as after a click.
- **NEVER** A shortcut can be changed only with the mouse.

#### Scenario: All keys pressed until the last one is let go belong to the chord

<!-- rule: K5-082 -->

- **WHEN** System shortcuts engine: keys are pressed one after another while others are still held
- **THEN** All keys pressed until the last one is let go belong to the chord, each once, also when one of them was let go before.
- **NEVER** Only the keys held at the end are stored, so Ctrl+Shift+F9 becomes F9.

#### Scenario: Nothing is stored while keys are still held

<!-- rule: K5-083 -->

- **WHEN** System shortcuts engine: the user holds Ctrl+Shift and looks for the next key
- **THEN** Nothing is stored until the last key is let go; then the whole chord is saved once.
- **NEVER** A chord of modifiers alone is saved while the user is still pressing.

#### Scenario: With Handy Keys the first key let go stores the chord

<!-- rule: K2-087 -->

- **WHEN** Handy Keys engine: keys are pressed one after another while a shortcut is recorded
- **THEN** The field shows the keys held so far, and the first key let go stores the chord shown last.
- **NEVER** Only the key let go last is stored.

#### Scenario: The modifiers are stored before the main key

<!-- rule: H1-046 -->

- **WHEN** The keys of a chord are pressed in any order while it is recorded
- **THEN** The chord is stored with Ctrl, Shift, Alt and the like first and the main key last.
- **NEVER** The main key stands before a modifier, a form that is refused.

#### Scenario: A held key counts once

<!-- rule: G-267 -->

- **WHEN** keys are held down while a shortcut is recorded
- **THEN** Each key counts once.

#### Scenario: Escape alone ends recording with the system shortcuts, except for Cancel, Pause and Undo word

<!-- rule: G-268 -->

- **WHEN** System shortcuts engine: Escape alone is pressed while a shortcut is recorded
- **THEN** For Cancel, Pause and Undo word Escape is stored; for every other shortcut recording ends and the old keys stay.
- **NEVER** Escape becomes the shortcut of another action by accident.

#### Scenario: Clicking the listening field again changes nothing

<!-- rule: K5-084 -->

- **WHEN** the field that records a shortcut is clicked again
- **THEN** The recording goes on; the keys pressed so far and the old chord are kept.
- **NEVER** The old chord is forgotten, so a cancel cannot bring it back.

#### Scenario: Shortcuts stay off until the last open field has finished

<!-- rule: Z3-028 -->

- **WHEN** Two shortcut fields are recording and one of them ends
- **THEN** Shortcuts stay off until the last one is closed.
- **NEVER** A pressed chord starts a take while the user records it.

#### Scenario: The field fits the keyboard engine in use

<!-- rule: G-277 -->

- **WHEN** The keyboard engine is Handy Keys
- **THEN** The shortcut fields use its recorder, which tells left and right keys apart; with the system shortcuts they use the standard one, which does not.

#### Scenario: Alt+Left and Alt+Right do not change the page while a chord is recorded

<!-- rule: G-288 -->

- **WHEN** Any field is recording a shortcut
- **THEN** The keys Alt+Left and Alt+Right, which otherwise go back and forward between pages, are off.

#### Scenario: The page keys stay off until the last field has finished

<!-- rule: Z5-329 -->

- **WHEN** One field starts to record keys before another one has ended
- **THEN** Alt+Left and Alt+Right stay off until the last one has ended.
- **NEVER** The page changes in the middle of recording.

### Requirement: However recording ends, the shortcuts work again

When the recording of a chord ends, whether it was saved, refused, cancelled or left behind, all shortcuts SHALL work again, and a shortcut that got no new keys SHALL have its old ones.

#### Scenario: Saved, refused or cancelled: all shortcuts are back on

<!-- rule: Z5-321 -->

- **WHEN** The recording of a shortcut ends, saved, refused or cancelled
- **THEN** All shortcuts work again, and one that cannot be registered is named.
- **NEVER** Shortcuts stay off without a word.

#### Scenario: A cancelled recording changes nothing

<!-- rule: K5-081 -->

- **WHEN** The recording of a shortcut is cancelled
- **THEN** The shortcut has its old keys again; one that was None stays None and nothing is stored.
- **NEVER** An empty or half pressed chord is stored.

#### Scenario: A click elsewhere cancels recording

<!-- rule: G-270 -->

- **WHEN** the user clicks elsewhere while recording a shortcut
- **THEN** Recording ends, the old keys stay and all shortcuts work again.

#### Scenario: With Handy Keys a click elsewhere first stops the key recorder

<!-- rule: Z1-217 -->

- **WHEN** Handy Keys engine: the user clicks outside the field while a shortcut is recorded
- **THEN** The key recorder is stopped first, then the old keys are set, and then all shortcuts are switched on.
- **NEVER** Keys go on being recorded.

#### Scenario: Changing to another program cancels recording with the system shortcuts

<!-- rule: G-271 -->

- **WHEN** System shortcuts engine: the window loses the focus while a shortcut is recorded
- **THEN** Recording is cancelled and all shortcuts work again.
- **NEVER** Every shortcut stays off while the user works in another program.

#### Scenario: Minimising or hiding the window cancels recording with the system shortcuts

<!-- rule: H1-048 -->

- **WHEN** System shortcuts engine: the window is minimised or hidden while a shortcut is recorded
- **THEN** Recording is cancelled and all shortcuts work again.
- **NEVER** Every Handy shortcut stays off until the window is opened again.

#### Scenario: Leaving the page switches the shortcuts on again

<!-- rule: H1-049 -->

- **WHEN** The page is left while a shortcut is recorded, with either keyboard engine
- **THEN** All shortcuts are switched on again.
- **NEVER** Dictation is dead after a look at another page.

#### Scenario: Leaving the page stops the key recorder of Handy Keys

<!-- rule: K2-089 -->

- **WHEN** Handy Keys engine: the page is left while a shortcut is being recorded
- **THEN** The key recorder of the app is stopped too.
- **NEVER** The app goes on taking every key press after the page is gone.

#### Scenario: Two reasons to end switch the shortcuts on only once

<!-- rule: Z5-320 -->

- **WHEN** Recording ends in two ways at once, for example the key is let go and the user clicks elsewhere or leaves the window
- **THEN** The shortcuts are switched on again once.

#### Scenario: The action that had the keys before keeps them

<!-- rule: Z3-031 -->

- **WHEN** The user gives a second action a chord that a working action has, and recording ends
- **THEN** Actions that worked before with the same chord are registered first, so the older one keeps the keys and the new one waits.
- **NEVER** The new double takes the chord from the working action.

#### Scenario: Shortcuts that did not work before do not win keys through recording

<!-- rule: K3-104 -->

- **WHEN** A new chord is being recorded and some shortcuts did not work before
- **THEN** Only the working ones are switched off and remembered as working; the failed ones are left as they are.
- **NEVER** A failed shortcut counts as working and takes the chord from the action that had it.

#### Scenario: Clashes found when the shortcuts come back are shown

<!-- rule: Z3-032 -->

- **WHEN** The recording of a chord ends
- **THEN** The list of shortcuts that could not be registered is returned to the screen.
- **NEVER** A clash is not shown.

#### Scenario: One stubborn shortcut does not stop the others

<!-- rule: K3-105 -->

- **WHEN** A shortcut cannot be switched off for the recording of a chord
- **THEN** The others are still switched off and come back afterwards; the failure is written to the log.
- **NEVER** One stubborn shortcut leaves all others active or all others dead.

#### Scenario: A message tells when the old keys cannot be restored

<!-- rule: Z1-219 -->

- **WHEN** The old keys cannot be set again after a cancel
- **THEN** A message says so, and the other shortcuts are switched on all the same.

#### Scenario: Recording a chord in the first-start setup registers nothing yet

<!-- rule: Z3-030 -->

- **WHEN** A chord is recorded in the first-start setup, before the shortcuts were started
- **THEN** Nothing is registered yet; the start registers the saved chords later.
- **NEVER** The start finds every chord already in use.

#### Scenario: Switching on what was never off registers nothing

<!-- rule: Z3-029 -->

- **WHEN** Shortcuts are switched on again although they were not switched off
- **THEN** Nothing is registered and the current list of failures is returned.
- **NEVER** Every shortcut is reported as already in use.

#### Scenario: A click with no recording under way changes nothing

<!-- rule: Z1-216 -->

- **WHEN** The user clicks somewhere while no shortcut is being recorded
- **THEN** Nothing is changed.
- **NEVER** The shortcut is saved again.

### Requirement: Recorded keys are stored under fixed names

With the system shortcuts engine, a shortcut field SHALL store every key under a fixed name in small letters that depends on the place of the key on the keyboard, not on the character it types or the side it is on.

#### Scenario: Letters are stored by their place on a US keyboard

<!-- rule: Z6-184 -->

- **WHEN** a letter key is pressed while a shortcut is recorded
- **THEN** The letter of that key position on a US keyboard is stored, in lower case.
- **NEVER** The character that Shift or AltGr makes is stored.

#### Scenario: Digits are stored as digits, also with Shift

<!-- rule: Z6-185 -->

- **WHEN** A digit key above the letters is pressed while a shortcut is recorded, also with Shift
- **THEN** The digit is stored, not the sign.

#### Scenario: Punctuation is stored as the sign of its place on a US keyboard

<!-- rule: Z6-193 -->

- **WHEN** a punctuation key is pressed while a shortcut is recorded
- **THEN** The sign of that key position on a US keyboard is stored.

#### Scenario: Function keys are stored as f1, f2 and so on

<!-- rule: Z6-183 -->

- **WHEN** a function key is pressed while a shortcut is recorded
- **THEN** It is stored as f1, f2 and so on.

#### Scenario: Escape is stored as escape

<!-- rule: Z6-190 -->

- **WHEN** Escape is pressed while a shortcut is recorded
- **THEN** "escape" is stored, the same name that the default of Cancel has.

#### Scenario: Left and right modifier keys give the same shortcut

<!-- rule: Z6-189 -->

- **WHEN** The left or the right Shift, Ctrl, Alt or Windows key is pressed while a shortcut is recorded
- **THEN** Both sides give the same name.
- **NEVER** A shortcut works with one side only.

#### Scenario: A side in the name of a key is dropped

<!-- rule: Z6-200 -->

- **WHEN** a key name begins with "left " or "right "
- **THEN** The side is dropped, so both sides give one shortcut.

#### Scenario: Alt is stored as option on macOS and as alt elsewhere

<!-- rule: Z6-187 -->

- **WHEN** Alt is pressed while a shortcut is recorded
- **THEN** macOS stores "option", other systems "alt".

#### Scenario: The Command key is stored as command and the Windows key as super

<!-- rule: Z6-188 -->

- **WHEN** the Windows or Command key is pressed while a shortcut is recorded
- **THEN** macOS stores "command", Windows and Linux store "super".

#### Scenario: An unnamed key gets a placeholder name

<!-- rule: Z6-196 -->

- **WHEN** a key gives neither code nor name
- **THEN** "unknown-" and the number of the key are recorded.
- **NEVER** The recording hangs without an answer.

### Requirement: Handy Keys records chords with their sides and stops watching at once

With the Handy Keys engine, the app itself SHALL watch the keyboard while a chord is recorded, send the page the whole chord in one fixed spelling, and stop watching as soon as recording ends.

#### Scenario: Each key event carries the whole chord as text

<!-- rule: Z4-132 -->

- **WHEN** Handy Keys engine: a key is pressed or let go while a chord is recorded
- **THEN** The window gets the event "handy-keys-event" with the key in small letters, whether it went down or up, and the whole chord as text; the page shows and stores this text.
- **NEVER** A chord in another spelling, which is then refused or saved wrong.

#### Scenario: Ctrl is stored with its side, and the modifiers always come in one order

<!-- rule: Z4-137 -->

- **WHEN** Handy Keys engine: Ctrl is held while a chord is recorded
- **THEN** The chord names it with its side, "ctrl_left" or "ctrl_right"; the modifiers always come in the order Ctrl, Alt, Shift, Windows or Command, Fn.

#### Scenario: Alt is stored as option on macOS and as alt elsewhere, with its side

<!-- rule: Z4-138 -->

- **WHEN** Handy Keys engine: Alt or Option is held while a chord is recorded
- **THEN** The chord names it "option" on macOS and "alt" on Windows and Linux, followed by its side, for example "alt_left".
- **NEVER** A name is stored that the engine itself cannot read again.

#### Scenario: Command and the Windows key are stored with their side

<!-- rule: Z4-139 -->

- **WHEN** Handy Keys engine: the Command or Windows key is held while a chord is recorded
- **THEN** The chord names it "command" on macOS and "super" on Windows and Linux, followed by its side, for example "super_left".

#### Scenario: Fn can be part of a chord on macOS

<!-- rule: Z4-140 -->

- **WHEN** Handy Keys engine on macOS: Fn is held while a chord is recorded
- **THEN** The chord names it "fn".
- **NEVER** Fn is left out and another chord is shown.

#### Scenario: An event without any key held is no chord

<!-- rule: Z4-133 -->

- **WHEN** Handy Keys engine: an event comes while a chord is recorded that holds neither a modifier nor a key
- **THEN** The chord text in the event is empty and is not taken as a new chord.

#### Scenario: No key reaches the page after recording has ended

<!-- rule: Z4-131 -->

- **WHEN** Handy Keys engine: the recording of a chord is stopped
- **THEN** No more keys are sent to the window.
- **NEVER** Everything typed later is sent on to the settings page.

#### Scenario: Only one chord is recorded at a time

<!-- rule: Z4-129 -->

- **WHEN** Handy Keys engine: the recording of a chord is started while another one is being recorded
- **THEN** The second is refused with "Already recording".
- **NEVER** Two recorders send the same keys to two fields.

#### Scenario: A recorder that cannot start leaves the way free for the next try

<!-- rule: Z4-130 -->

- **WHEN** Handy Keys engine: the keyboard cannot be watched for recording a chord
- **THEN** An error with the reason is returned and recording is not switched on, so a later try can work.
- **NEVER** The next try is refused as "Already recording".

#### Scenario: Handy Keys does not record while the system shortcuts are in use

<!-- rule: Z4-153 -->

- **WHEN** Recording with Handy Keys is asked for while the system shortcuts are the engine in use
- **THEN** It is refused with a reason.
- **NEVER** A second keyboard watcher is set up next to the engine in use.

#### Scenario: Recording before the engine has started gives an error

<!-- rule: Z4-154 -->

- **WHEN** Recording of a chord is asked for before the Handy Keys engine is started
- **THEN** The error "HandyKeysState not initialized" is returned.
- **NEVER** Handy ends.

#### Scenario: Closing the engine ends recording

<!-- rule: Z4-135 -->

- **WHEN** Handy Keys engine: the engine is closed while a chord is recorded
- **THEN** Recording ends too.

#### Scenario: Waiting for keys costs hardly any computing time

<!-- rule: Z4-134 -->

- **WHEN** Handy Keys engine: no key is pressed while a chord is recorded
- **THEN** Handy looks for keys every 10 ms.
- **NEVER** One processor core is used up while the field waits.

#### Scenario: Middle and side mouse buttons work alone, left and right only with a modifier

<!-- rule: M4-007 -->

- **WHEN** The Handy Keys engine is in use and a mouse button is pressed while a shortcut is being recorded
- **THEN** The middle button and the two side buttons can be a shortcut on their own; the left and the right button count only together with a modifier key such as Ctrl.
- **NEVER** A plain left or right click becomes a shortcut.

### Requirement: A stored chord is read the same way in every version

The system shortcuts engine SHALL read the same text as the same chord in every version, and SHALL refuse a chord that it cannot read completely instead of registering a part of it.

#### Scenario: A single key without a modifier is a valid shortcut

<!-- rule: K5-057 -->

- **WHEN** a shortcut is one single key without a modifier, for example F9 or Pause
- **THEN** It is accepted and registered like any chord.
- **NEVER** Single-key shortcuts, such as Escape for Cancel, stop working after an update.

#### Scenario: A malformed chord is refused as a whole

<!-- rule: K5-058 -->

- **WHEN** a stored chord has two main keys, a modifier after the main key, or an empty part (ctrl++a)
- **THEN** It is refused with a text that names the whole chord; nothing is registered.
- **NEVER** Only a part of the chord is registered, so a plain key is taken from all other apps.

#### Scenario: Modifiers alone are refused by the system shortcuts

<!-- rule: K5-061 -->

- **WHEN** System shortcuts engine: a chord holds modifiers only, for example Ctrl+Shift
- **THEN** It is refused with an error and Handy goes on.
- **NEVER** A crash, or a shortcut that fires at every Ctrl+Shift of another chord.

#### Scenario: Letters and digits have a short and a long name

<!-- rule: K5-062 -->

- **WHEN** a stored chord uses a letter or a digit of the upper row
- **THEN** The short name ('a', '5') and the name of the key code ('keya', 'digit5') mean the same key, in any case.
- **NEVER** Shortcuts stored by another version stop working after an update.

#### Scenario: Sign keys can be stored as the sign or as its English name

<!-- rule: K5-063 -->

- **WHEN** A stored chord uses a sign key such as minus, period, comma or a bracket
- **THEN** The sign itself and its English name mean the same key, for example '.' and 'period'.
- **NEVER** A shortcut on such a key is lost after an update.

#### Scenario: Named keys are found by one-word names, arrows also by short ones

<!-- rule: K5-064 -->

- **WHEN** A stored chord names an arrow, Home, End, Insert, Delete or another key that has a name in one word
- **THEN** The key is found by this name, for example 'home' or 'delete'; an arrow is also found as 'up', 'down', 'left' or 'right', the way the page stores it.
- **NEVER** Arrow shortcuts recorded on the Shortcuts page do not work.

#### Scenario: An unknown key name is refused and named

<!-- rule: K5-067 -->

- **WHEN** a stored chord holds a key name nobody knows
- **THEN** The chord is refused and the text names that key; F13 to F24 are known names.
- **NEVER** The shortcut is silently dead, or keys of macro pads (F13 to F24) cannot be used.

#### Scenario: CmdOrCtrl means Command on macOS and Ctrl elsewhere

<!-- rule: K5-060 -->

- **WHEN** a chord is written with CmdOrCtrl
- **THEN** It means Command on macOS and Ctrl elsewhere.
- **NEVER** A shared chord needs the Windows key on Windows.

#### Scenario: The order of the modifiers makes no difference

<!-- rule: K5-055 -->

- **WHEN** The same chord is given twice with its modifiers in another order, or two chords differ in a modifier or in the key
- **THEN** The first two count as one chord and the others as two, so a press reaches the right action and a chord can be given back later.
- **NEVER** A press starts another action, or a removed shortcut stays taken.

#### Scenario: The engine itself writes a chord in one fixed order

<!-- rule: K5-056 -->

- **WHEN** The system shortcuts engine writes a chord out as text, for example for the log
- **THEN** The order is always Shift, Ctrl, Alt, Windows or Command key (super), then the main key.
- **NEVER** One chord has two spellings and looks like two different shortcuts.

### Requirement: A chord that cannot be used is refused with a reason and the old keys stay

When a new chord is recorded for a shortcut that is always on, Handy SHALL refuse one that the keyboard engine cannot use, give the reason and keep the old keys. A chord that is usable but taken by another program SHALL be stored and reported as not working.

#### Scenario: The old keys work again after a refusal

<!-- rule: H1-047 -->

- **WHEN** A newly recorded chord is refused for a shortcut that is always on
- **THEN** The old chord is put back and works again.
- **NEVER** The action is left without a shortcut.

#### Scenario: The field shows the old keys again after a refusal, also None

<!-- rule: G-085 -->

- **WHEN** A newly recorded chord is refused, or cannot be saved, for a shortcut that is always on
- **THEN** The field shows the old keys again, also when the shortcut was None, and a message gives the reason.
- **NEVER** The field goes on showing keys that are not stored.

#### Scenario: A chord that another program holds is stored and reported

<!-- rule: G-269 -->

- **WHEN** A newly recorded chord for a shortcut that is always on was stored but could not be registered, with either keyboard engine
- **THEN** A message gives the reason; if another shortcut that can fire uses the same keys, there is no message, and the conflict warning beside the field tells it.
- **NEVER** Two messages for one cause, or no word about a chord that does not work.

#### Scenario: The system shortcuts need a main key and cannot use Fn

<!-- rule: Z3-040 -->

- **WHEN** A chord is checked for the system shortcuts engine
- **THEN** A chord without a main key and a chord with Fn are refused with a reason.
- **NEVER** A chord that only Handy Keys can use is saved and never fires.

#### Scenario: Unusable chords from old settings are refused before the system is asked

<!-- rule: Z4-158 -->

- **WHEN** A chord that the system shortcuts cannot use (modifiers only, or with Fn) is registered, for example from old settings
- **THEN** It is refused with the reason, and the system is not asked.

#### Scenario: An unknown key stops only its own shortcut

<!-- rule: Z4-159 -->

- **WHEN** A chord names a key the system shortcuts do not know
- **THEN** That shortcut is refused with the chord and the reason; all others work on.

#### Scenario: A change counts as done although another shortcut still waits

<!-- rule: Z3-005 -->

- **WHEN** After a shortcut change another waiting shortcut still cannot be registered
- **THEN** The other shortcut stays on the list of those that do not work, and the change the user made is reported as done.
- **NEVER** The change fails because of another shortcut.

#### Scenario: A shortcut that older settings lack can be set

<!-- rule: K3-099 -->

- **WHEN** An older settings file lacks an action and the user sets its shortcut
- **THEN** The action is added from its default and the new chord is saved.
- **NEVER** The user cannot set shortcuts of new features after an update.

#### Scenario: A shortcut for an unknown action is not saved

<!-- rule: K3-100 -->

- **WHEN** A shortcut is set for an action that Handy does not know
- **THEN** The answer is "not found" with the name, and nothing is saved.
- **NEVER** Unknown entries pile up in the settings.

#### Scenario: Removing an unreadable chord touches nothing else

<!-- rule: Z4-171 -->

- **WHEN** System shortcuts engine: a chord that cannot be read is to be removed
- **THEN** An error names it; nothing else is touched.

#### Scenario: A chord that the system does not free is reported

<!-- rule: Z4-172 -->

- **WHEN** The system refuses to free a chord
- **THEN** The removal ends with an error that gives the chord and the reason.

### Requirement: None switches a shortcut off until the user sets it again

The user SHALL be able to switch every shortcut off. A shortcut set to None takes no keys and counts as no error, and it stays off until the user sets new keys or resets it.

#### Scenario: The x beside a shortcut sets it to None

<!-- rule: Z5-322 -->

- **WHEN** The x beside a shortcut is pressed
- **THEN** The shortcut is saved as None, its keys are free for other programs and no key triggers it; the keys of other shortcuts do not change.
- **NEVER** The default keys come back.

#### Scenario: None survives a restart and an update

<!-- rule: X-036 -->

- **WHEN** a shortcut is set to None
- **THEN** It is stored as empty and stays empty after a restart or update.
- **NEVER** The default chord comes back by itself.

#### Scenario: The reset arrow brings the shipped keys back

<!-- rule: K2-095 -->

- **WHEN** The arrow beside a shortcut is pressed, and neither another program nor another shortcut holds the shipped keys
- **THEN** The shortcut gets the keys Handy ships for it, or None if it ships without keys; they are saved, and a shortcut that is always on works with them at once.
- **NEVER** The last own keys come back instead.

#### Scenario: A shortcut set to None is not reported as a failure

<!-- rule: Z4-157 -->

- **WHEN** Handy comes to a shortcut that is None while it registers the shortcuts, with either keyboard engine
- **THEN** Nothing is registered and no error is shown.
- **NEVER** A failure notice for a shortcut that is off on purpose.

#### Scenario: Removing a shortcut that holds no keys is no error

<!-- rule: Z4-124 -->

- **WHEN** A shortcut is removed that holds no keys, because it is None or could not be registered before, with either keyboard engine
- **THEN** Nothing happens and no error is given.
- **NEVER** An error message for a shortcut that is off.

#### Scenario: The x cannot be pressed when there is nothing to clear

<!-- rule: K2-094 -->

- **WHEN** A shortcut is None already, or its change is just being saved
- **THEN** The x that clears it cannot be pressed.
- **NEVER** Two changes of one shortcut run at the same time.

#### Scenario: A message tells why a shortcut could not be cleared

<!-- rule: Z5-323 -->

- **WHEN** a shortcut cannot be cleared
- **THEN** A message gives the reason.

### Requirement: An update never changes a chord the user has saved

As long as the saved settings can be read, a new version SHALL add the shortcuts it brings and update what Reset goes back to, but SHALL never rewrite a chord that is saved in them.

#### Scenario: A new action gets its default keys and saved chords stay

<!-- rule: P-280 -->

- **WHEN** The saved settings can be read and do not have an action yet that the update brings
- **THEN** Only the missing action is added, with its default chord.
- **NEVER** A chord the user saved is changed, or the new function has no shortcut row.

#### Scenario: A changed default moves only the target of Reset

<!-- rule: D-061 -->

- **WHEN** An update changes the default chord of an action, and the saved settings can be read
- **THEN** The saved chord stays; only the chord that Reset goes back to, the name and the description follow the new version.
- **NEVER** A chord the user chose is replaced by the new default.

#### Scenario: A shortcut missing in the settings works from the first start

<!-- rule: K3-108 -->

- **WHEN** Handy starts, with either keyboard engine, and an action is missing in the saved settings
- **THEN** Its default chord is registered; for every other action the saved chord wins over the default.
- **NEVER** A new shortcut works only after it was set by hand, or a default replaces the chord the user chose.

### Requirement: Two actions may share their keys, and the clash is always shown

Handy SHALL store a chord that the user gives to a second action, leave the first action working, and show the clash beside both until one of them gets other keys. The page and the app SHALL compare chords in the same form.

#### Scenario: The second action keeps the choice and waits for the keys

<!-- rule: P-300 -->

- **WHEN** The user gives an action the chord that another action has
- **THEN** The choice is stored; the second action stays inactive and takes over when the first moves away.
- **NEVER** The choice is dropped without a word.

#### Scenario: A waiting action works as soon as the keys are free

<!-- rule: P-301 -->

- **WHEN** The action that holds a chord gets other keys or None while another action waits for this chord
- **THEN** The waiting action works at once.
- **NEVER** Only after a restart.

#### Scenario: Both shortcuts show the clash

<!-- rule: P-383 -->

- **WHEN** Two shortcuts that can both fire share a chord
- **THEN** The clash is shown beside both shortcuts and at the top of the Shortcuts page.
- **NEVER** A real clash is hidden.

#### Scenario: The Shortcuts page reports clashes at the top

<!-- rule: G-296 -->

- **WHEN** two active shortcuts have the same keys
- **THEN** A block at the top of the page says so; without a clash it is not there.

#### Scenario: The warning names every action with the same keys

<!-- rule: K5-139 -->

- **WHEN** a shortcut shares its keys with several others
- **THEN** The warning names all of them, in the app language, or by their stored English names when there is no text.
- **NEVER** Only one of them is named, so the clash stays after the user changed it.

#### Scenario: Different spellings of the same keys are seen as a clash

<!-- rule: Z6-204 -->

- **WHEN** Two chords differ only in the spelling of a modifier (option/alt, command/cmd/win/super/meta, control/ctrl), in capital letters, order or side
- **THEN** They count as the same keys, on the page and in the app, and the clash is shown.
- **NEVER** Two shortcuts use the same keys without a warning.

#### Scenario: The page and the app compare chords in the same form

<!-- rule: Z6-206 -->

- **WHEN** Two chords are compared, on the page or in the app
- **THEN** Both use the same form, in which the modifiers come first and each counts once.
- **NEVER** Two spellings of the same keys count as a clash on the page and as different keys in the app.

#### Scenario: A shortcut that cannot fire is no clash

<!-- rule: G-279 -->

- **WHEN** A shortcut that cannot fire now has the same keys as another one: post-processing, Pause or Undo word is off, it belongs to the Jumper outside Windows, or it is Cancel, Pause or Undo word on Linux
- **THEN** No clash is reported.

#### Scenario: Any number of actions can be None without a clash

<!-- rule: G-278 -->

- **WHEN** Two or more actions are set to None
- **THEN** No clash is reported, neither on the page nor by the app.
- **NEVER** Switched-off actions count as a clash.

#### Scenario: An action does not clash with itself

<!-- rule: Z3-002 -->

- **WHEN** The clash check runs for a chord that only the edited action itself already has
- **THEN** No clash is reported.
- **NEVER** An action clashes with itself.

#### Scenario: The system shortcuts refuse keys that Handy already uses

<!-- rule: Z4-160 -->

- **WHEN** System shortcuts engine: a chord is registered that another Handy shortcut already holds
- **THEN** It is refused as "already in use" and the first one goes on working.
- **NEVER** The second takes over in silence and the first does nothing.

#### Scenario: Handy Keys refuses exactly the same chord twice

<!-- rule: Z4-123 -->

- **WHEN** Handy Keys engine: a chord is registered that another Handy shortcut already holds with exactly the same keys and sides
- **THEN** The registration fails with a reason and the first shortcut keeps the chord.
- **NEVER** The first shortcut is lost without a word.

#### Scenario: Only a registered chord counts as held

<!-- rule: Z4-165 -->

- **WHEN** System shortcuts engine: a chord is being registered
- **THEN** Only after the system has accepted it does it count as held by this shortcut.
- **NEVER** A failed shortcut counts as held, and removing it takes the keys from another one.

### Requirement: A shortcut that does not work is named and can be tried again

When the keyboard engine reports that it cannot register a shortcut that is always on, Handy SHALL list this shortcut at once, with its keys and the reason, and SHALL let the user try again without a restart. One refused shortcut never stops the others.

#### Scenario: One message at the start names every dead shortcut

<!-- rule: P-305 -->

- **WHEN** A shortcut cannot be registered when Handy starts, for example because another program holds the chord
- **THEN** One message names every such action with its chord and stays for 10 seconds.
- **NEVER** The user presses a dead key without a hint until the Shortcuts page is opened.

#### Scenario: One refused chord does not stop the others at the start

<!-- rule: K3-109 -->

- **WHEN** One chord cannot be registered when Handy starts, with either keyboard engine
- **THEN** It is written to the log and put on the list of shortcuts that do not work, and all other shortcuts are still registered.
- **NEVER** One taken chord leaves Handy without any shortcut, or a dead shortcut looks like a working one.

#### Scenario: The list on General and Shortcuts changes at once

<!-- rule: P-304 -->

- **WHEN** A shortcut that is always on cannot be registered, or works again
- **THEN** The list on General and Shortcuts changes at once.
- **NEVER** A dead shortcut looks alive.

#### Scenario: Success takes a shortcut off the list, a failure puts it on

<!-- rule: Z3-015 -->

- **WHEN** A shortcut that was listed as not working is registered with success
- **THEN** Its entry leaves the list; when a shortcut that is always on fails, it is put on the list with its action, chord and reason.
- **NEVER** A working shortcut stays listed as dead.

#### Scenario: Failures from before the window opened are not lost

<!-- rule: Z3-016 -->

- **WHEN** The window opens after shortcuts already failed at the start
- **THEN** It gets the list with every failure: action, chord and reason.
- **NEVER** Failures from before the window listened are lost.

#### Scenario: The list is read again when a page opens or a chord changes

<!-- rule: Z3-319 -->

- **WHEN** General or Shortcuts is opened, or a chord is changed
- **THEN** The list of shortcuts that do not work is read again, so failures from the start are shown too.
- **NEVER** A shortcut that failed at the start is never mentioned.

#### Scenario: Retry brings a chord back after the other program was closed

<!-- rule: P-384 -->

- **WHEN** The program that held a chord was closed and Retry is pressed
- **THEN** The chord works without a restart and leaves the list.
- **NEVER** Only a restart helps.

#### Scenario: Retry shows that it is trying and what still fails

<!-- rule: K1-136 -->

- **WHEN** Retry is pressed in the block about shortcuts that do not work
- **THEN** Until the answer comes the button is blocked and says that it is trying; every shortcut that still fails stays in the list with its name, its keys and the reason of the system.
- **NEVER** A second press runs into the first.

#### Scenario: Retry ends with the shortcuts that still do not work

<!-- rule: Z3-019 -->

- **WHEN** Retry has finished
- **THEN** The list shows the shortcuts that still do not work.
- **NEVER** An old list is shown.

#### Scenario: Retry passes over a shortcut that no longer exists

<!-- rule: Z3-018 -->

- **WHEN** A failed shortcut no longer exists in the settings and Retry is pressed
- **THEN** It is passed over and the others are still tried.
- **NEVER** Retry stops at it.

#### Scenario: No block is shown when every shortcut works

<!-- rule: G-280 -->

- **WHEN** every shortcut was registered
- **THEN** The block about shortcuts that do not work is not shown.

#### Scenario: A chord taken by another program is reported with the reason

<!-- rule: Z4-164 -->

- **WHEN** System shortcuts engine: the system refuses the chord of a shortcut that is always on because another program holds it
- **THEN** The error gives the chord and the reason, and the shortcut is shown as not registered.

#### Scenario: The page works on when the list cannot be read

<!-- rule: Z3-320 -->

- **WHEN** The list of shortcuts that do not work cannot be read
- **THEN** The page keeps the list it has; only a line in the developer console tells it.
- **NEVER** The page fails.

### Requirement: Typing with AltGr starts no action

Windows reports AltGr as Ctrl+Alt. On Windows, Alt in a shortcut SHALL therefore mean the left Alt key, unless the user recorded a chord with the right one for Handy Keys. A press that arrives while the right Alt key is held without the left one SHALL run no other shortcut with Alt or Ctrl. When a press was passed on, its release SHALL be passed on too.

#### Scenario: AltGr with a letter does not run a shortcut with Alt or Ctrl

<!-- rule: P-287 -->

- **WHEN** On Windows a key pressed with AltGr matches a chord with Alt or Ctrl, and AltGr is still held without the left Alt key when the press reaches Handy
- **THEN** The press is ignored and no action runs, unless the user recorded the chord with the right Alt key for Handy Keys; chords without Alt and Ctrl still work. With Handy Keys the character is typed as usual; with the system shortcuts Windows may still keep it from the program in front.
- **NEVER** A letter typed with AltGr held starts a take through a chord that uses Ctrl or the left Alt key.

#### Scenario: The system shortcuts check which Alt key is down when a chord fires

<!-- rule: Z4-162 -->

- **WHEN** System shortcuts engine on Windows: a chord with Alt or Ctrl fires
- **THEN** Handy looks at that moment which Alt key is down; if it is only the right one, which is AltGr, the press and its later release are dropped.
- **NEVER** A letter typed with AltGr starts a take.

#### Scenario: With Handy Keys on Windows only the left Alt key fires a chord with Alt

<!-- rule: X-040 -->

- **WHEN** Handy Keys engine on Windows: a chord with Alt and no named side is registered
- **THEN** Only the left Alt key fires it; a chord that names the right Alt key stays as it is.
- **NEVER** AltGr characters trigger a shortcut.

#### Scenario: On macOS and Linux either Alt key fires a chord

<!-- rule: Z4-122 -->

- **WHEN** Handy Keys engine on macOS or Linux: a chord with Alt and no named side is registered
- **THEN** Either Alt (Option) key fires it.
- **NEVER** The right Option key stops working on macOS.

#### Scenario: The left Alt key, or both Alt keys, count as a real Alt

<!-- rule: P-286 -->

- **WHEN** Windows: an Alt key is held while a chord fires
- **THEN** The right Alt key alone counts as AltGr; the left one, or both together, count as Alt.
- **NEVER** A real Ctrl+Alt press is ignored.

#### Scenario: The release of an ignored press is ignored too

<!-- rule: P-288 -->

- **WHEN** The key of an ignored AltGr press is released
- **THEN** The release is ignored too.
- **NEVER** A push-to-talk take hangs or ends by a foreign release.

#### Scenario: A delivered press always gets its release

<!-- rule: P-389 -->

- **WHEN** A press was delivered and AltGr is held by the time the key is let go
- **THEN** The release is delivered too.
- **NEVER** A push-to-talk take never ends.

#### Scenario: Doubt about a dropped press delivers the key

<!-- rule: Z4-163 -->

- **WHEN** Handy cannot tell whether the press of a key was dropped as AltGr
- **THEN** The key event is still delivered.
- **NEVER** All shortcuts are dead.

#### Scenario: Ctrl+Alt with a letter or Space is the risky pattern

<!-- rule: P-284 -->

- **WHEN** Handy judges whether AltGr may type with a chord, in the app and on the page
- **THEN** Ctrl+Alt with a letter or Space is a risk; Ctrl+Alt with a function key, and a chord with only Ctrl or only Alt, are not.
- **NEVER** A default that types a Polish letter ships.

#### Scenario: The log names a saved chord that AltGr may trigger

<!-- rule: Z3-001 -->

- **WHEN** A saved chord is Ctrl+Alt with a letter or Space when Handy starts or the keyboard engine is changed (except at the first change to Handy Keys in a session)
- **THEN** A warning in the log names the action and the chord and says that typing with AltGr can trigger it; the shortcut is registered all the same.
- **NEVER** The chord is refused or changed, or a dead accented key looks like a broken keyboard and the log says nothing.

### Requirement: The AltGr hint appears only where a character is at stake

Beside a shortcut of Ctrl+Alt with a letter or Space, which may get in the way of AltGr, Handy SHALL put a hint; on Windows only if a keyboard of the user types something there, and with the language of that keyboard. The user SHALL be able to switch these hints off.

#### Scenario: A risky chord gets a hint that says why

<!-- rule: G-281 -->

- **WHEN** A shortcut is Ctrl+Alt with a letter or Space, and an installed keyboard types something with AltGr there; on macOS and Linux, where this is not known, every such shortcut
- **THEN** A hint beside the shortcut says that it can get in the way of the AltGr character on this key and, on Windows, names the language of the keyboard; a function key gets no hint.

#### Scenario: No hint when no installed keyboard uses that key

<!-- rule: G-283 -->

- **WHEN** On Windows, no installed keyboard types a character with AltGr on the key of the shortcut
- **THEN** No hint is shown.
- **NEVER** A hint about a character that the user's keyboards do not have.

#### Scenario: The key and Shift are found in every spelling of a chord

<!-- rule: K2-178 -->

- **WHEN** Handy judges whether a shortcut takes away an AltGr character
- **THEN** The last part of the shortcut is its key; capital letters and the side of a key (left, right) make no difference, and Shift counts on either side.
- **NEVER** The hint is missing for a shortcut that was recorded with the right Shift.

#### Scenario: A chord that names the sides of its keys counts too

<!-- rule: Z6-201 -->

- **WHEN** a Ctrl+Alt+letter shortcut names the sides (ctrl_left, alt_right)
- **THEN** It counts as an AltGr risk as well.
- **NEVER** The hint is missing for the right Alt key, which is AltGr.

#### Scenario: The hints are on after installation

<!-- rule: P-282 -->

- **WHEN** A fresh install
- **THEN** The hints about AltGr are switched on.
- **NEVER** Risky chords are never pointed out.

#### Scenario: One switch turns the hints off everywhere

<!-- rule: G-282 -->

- **WHEN** The user switches the hints for AltGr shortcuts off on the Shortcuts page
- **THEN** No shortcut shows them any more, on any page.
- **NEVER** They stay on some pages.

#### Scenario: The hint leads to its switch and does not turn itself off

<!-- rule: K5-151 -->

- **WHEN** "Turn off these hints" is pressed in the AltGr hint of a shortcut
- **THEN** The Shortcuts page opens and the switch for these hints is marked; the hints are not switched off yet.
- **NEVER** The user does not find the switch, or all hints go with one click.

#### Scenario: A keyboard added in Windows counts without a restart

<!-- rule: G-284 -->

- **WHEN** A keyboard is added or removed in Windows and Handy gets the focus again
- **THEN** The AltGr hints follow the new list without a restart.

#### Scenario: Unknown keyboards lead to the general hint, not to an error

<!-- rule: Z6-209 -->

- **WHEN** The list of keyboards cannot be read, or the system is not Windows
- **THEN** The keyboards count as not known, without an error, and every Ctrl+Alt shortcut with a letter or Space gets the general hint; Handy asks again when the window gets the focus.
- **NEVER** The Shortcuts page fails.

#### Scenario: No hint flashes up before the keyboards are known

<!-- rule: Z6-365 -->

- **WHEN** A page with shortcuts opens and the keyboards are not known yet
- **THEN** No AltGr hint is shown until the answer is there.
- **NEVER** A hint flashes up and goes away.

#### Scenario: All shortcut rows share one question to Windows

<!-- rule: Z6-210 -->

- **WHEN** many shortcut rows ask for the keyboards at once
- **THEN** Windows is asked once and all rows share the answer.

#### Scenario: An answer for a closed row is dropped

<!-- rule: Z6-211 -->

- **WHEN** a shortcut row is closed before the answer comes
- **THEN** The late answer is dropped.

### Requirement: Handy knows what AltGr types on the installed keyboards

On Windows, Handy SHALL find out for every installed keyboard on which letters AltGr types a character or starts an accent, list the result once per language, and leave the user's own typing untouched while it looks.

#### Scenario: Windows answers per keyboard, other systems answer unknown

<!-- rule: P-291 -->

- **WHEN** The page asks which keys type a character with AltGr
- **THEN** On Windows the answer lists the installed keyboards; other systems answer "unknown".
- **NEVER** Another system answers that a chord is safe.

#### Scenario: Every letter is looked at, with and without Shift

<!-- rule: Z2-266 -->

- **WHEN** the keys AltGr types something on are asked for
- **THEN** The letters A to Z are looked at, once with AltGr alone and once with AltGr and Shift; Space is added where AltGr types a letter.
- **NEVER** A character that is typed with AltGr and Shift together is overlooked.

#### Scenario: A key that only starts an accent counts as used

<!-- rule: Z2-254 -->

- **WHEN** AltGr with a letter types nothing yet but starts an accent for the next letter
- **THEN** This letter counts as used too.
- **NEVER** No warning although the shortcut blocks the accent.

#### Scenario: Space counts on every keyboard that types letters with AltGr

<!-- rule: Z2-251 -->

- **WHEN** an installed keyboard types letters with AltGr
- **THEN** Space counts as a risky key too, because AltGr is often still held after the letter.

#### Scenario: A keyboard without AltGr characters causes no hint

<!-- rule: Z2-250 -->

- **WHEN** an installed keyboard types nothing with AltGr (US English)
- **THEN** It is not in the list and causes no hint.

#### Scenario: Two keyboards of one language give one entry

<!-- rule: Z2-252 -->

- **WHEN** two keyboards of one language are installed
- **THEN** The language is listed once.
- **NEVER** The same language twice in the warning.

#### Scenario: The keys of two keyboards of one language are joined

<!-- rule: Z2-253 -->

- **WHEN** the keys of two keyboards of one language are joined
- **THEN** Each key that types something on one of them is listed, once.

#### Scenario: A keyboard is listed under the language it was added to

<!-- rule: Z2-255 -->

- **WHEN** a Polish keyboard is added to English (United States)
- **THEN** It is listed as en-US, the language it belongs to in Windows Settings.

#### Scenario: A keyboard without a language name is listed by its number

<!-- rule: Z2-256 -->

- **WHEN** Windows has no name for the language of a keyboard
- **THEN** Its number stands in for the name and the hint is still shown.
- **NEVER** The keyboard is left out.

#### Scenario: Looking at the keyboards does not disturb an accent in progress

<!-- rule: P-290 -->

- **WHEN** Handy reads what AltGr types on the installed layouts
- **THEN** An accent key that the user has just pressed keeps its effect on the next letter.
- **NEVER** An accent the user has just typed is lost.

### Requirement: Risky shortcuts carry a hint that can be opened and used

A shortcut that is one letter, digit or sign alone SHALL carry a hint, because this key may no longer type anything in other programs. The hints beside shortcuts SHALL open on pointing or clicking and close by themselves.

#### Scenario: One typing key without a modifier gets a hint

<!-- rule: G-285 -->

- **WHEN** System shortcuts engine: one letter, digit, sign, Space, Enter, Tab, Backspace, Delete or number pad key alone is the shortcut
- **THEN** A hint says that typing this key in other programs may not work; function keys, Escape, Insert and Pause alone get no hint.
- **NEVER** A plain letter is taken in every program without a warning.

#### Scenario: A shortcut with a modifier or without keys gets no such hint

<!-- rule: Z6-207 -->

- **WHEN** a shortcut has a modifier or is empty
- **THEN** No hint about a single key is shown.

#### Scenario: A hint with a link stays open while the pointer moves to it

<!-- rule: G-488 -->

- **WHEN** a warning has a link inside its help text
- **THEN** The help stays open for a quarter of a second after the pointer has left the sign, long enough to reach the link.

#### Scenario: A hint without a link closes at once

<!-- rule: K4-141 -->

- **WHEN** The pointer leaves a hint sign that has no button in its help text, or a sign with open help is clicked
- **THEN** The help text goes at once.
- **NEVER** Help texts stay open over the page.

### Requirement: A shortcut row can always be read

Every shortcut row SHALL show the name of the action and its keys in readable form, or say clearly that there are none, in every app language and with incomplete settings.

#### Scenario: A row shows its keys in readable form, or None

<!-- rule: K2-093 -->

- **WHEN** A shortcut row is shown
- **THEN** It shows its keys in readable form, or "None" if there are none; hints about a double use, AltGr and a single key stand before them.
- **NEVER** An empty box that looks like a fault.

#### Scenario: Every key stands in its own keycap, also the plus sign

<!-- rule: H1-052 -->

- **WHEN** a chord is shown
- **THEN** Every key stands in its own keycap, also when the key is the plus sign; None is shown as a word.
- **NEVER** A chord with + as its key is cut apart.

#### Scenario: Keys are written with capitals and joined by plus signs

<!-- rule: Z6-198 -->

- **WHEN** A shortcut is written as text in the app
- **THEN** Its keys stand in the stored order, joined by " + " and each with a capital letter; only "fn" stays small.

#### Scenario: A named side is shown in words

<!-- rule: Z6-197 -->

- **WHEN** a stored shortcut names a side (alt_left, ctrl_right)
- **THEN** It is shown as "Left Alt", "Right Ctrl".
- **NEVER** The raw name with an underscore is shown.

#### Scenario: A shortcut without keys gives no empty keycap

<!-- rule: Z6-199 -->

- **WHEN** A shortcut has no keys
- **THEN** Its text is empty, so the row shows None and no keycap.

#### Scenario: Escape stored by an old version looks like Escape

<!-- rule: G-287 -->

- **WHEN** a shortcut was recorded as "esc" by a version before 1.7.0
- **THEN** It is shown as Escape.

#### Scenario: A missing translation falls back to English

<!-- rule: K2-092 -->

- **WHEN** The app language has no text for the name or the help of a shortcut
- **THEN** The English name and help text that are stored with the shortcut are shown.
- **NEVER** A row without a name, or with a technical key such as settings.general...

#### Scenario: A missing shortcut does not break the page

<!-- rule: K2-091 -->

- **WHEN** A page shows the row of a shortcut that is not in the settings
- **THEN** The row says that the shortcut was not found and that no shortcuts are configured; the rest of the page works.
- **NEVER** One missing entry leaves the whole page empty.

#### Scenario: A row drawn before the settings are read says so

<!-- rule: K2-090 -->

- **WHEN** a shortcut row is drawn before the settings are read, or without any stored shortcut
- **THEN** A line says that the shortcuts are loading, or that there are none; the page does not break.
- **NEVER** An empty row or a page that fails to draw.

### Requirement: The keyboard engine can be changed while Handy runs

The user SHALL be able to choose between the system shortcuts and Handy Keys without a restart. Only one engine holds the keys, the saved chords of the shortcuts that are always on move to the new one, and every chord that was set back or does not work is reported.

#### Scenario: Handy Keys is the default on macOS, the system shortcuts elsewhere

<!-- rule: P-307 -->

- **WHEN** Handy is installed fresh
- **THEN** On macOS the Handy Keys engine is used; on Windows and Linux the system shortcuts are.
- **NEVER** Shortcuts with Fn are impossible on macOS.

#### Scenario: The saved engine is used at every start

<!-- rule: K3-096 -->

- **WHEN** Handy starts
- **THEN** The shortcuts are set up with the keyboard engine that is saved: system shortcuts, or Handy Keys.
- **NEVER** The engine is changed without the user.

#### Scenario: The old engine gives up all keys before the new one takes them

<!-- rule: Z3-034 -->

- **WHEN** The keyboard engine is changed
- **THEN** All shortcuts leave the old engine before the new choice is saved and used.
- **NEVER** Both engines handle one key press.

#### Scenario: Chords the new engine rejects are set back, and the user is told

<!-- rule: G-290 -->

- **WHEN** The keyboard engine is changed and the new engine rejects a saved chord, for example one with Fn at the change to the system shortcuts
- **THEN** That shortcut is set back to its default, the answer names every action that was set back, and the page shows a warning. At the first change to Handy Keys in a session nothing is set back: a chord it cannot read goes to the list of shortcuts that do not work.
- **NEVER** Shortcuts change or stop working without a word.

#### Scenario: Chords that were set back stay so after a restart

<!-- rule: Z3-053 -->

- **WHEN** At a change of the keyboard engine some chords were set back to their defaults
- **THEN** The defaults are saved, so they also hold after a restart; if nothing was set back, the settings are not written.
- **NEVER** The refused chord is back after a restart.

#### Scenario: A chord the new engine cannot register is listed as not working

<!-- rule: Z3-052 -->

- **WHEN** A chord cannot be registered with the new keyboard engine
- **THEN** It is put on the list of shortcuts that do not work, and the remaining shortcuts are still registered.
- **NEVER** The others are left out.

#### Scenario: A shortcut that cannot be removed does not stop the change

<!-- rule: Z3-046 -->

- **WHEN** One shortcut cannot be removed from the old keyboard engine
- **THEN** A warning names it and the change goes on with the others.
- **NEVER** The change stops half way.

#### Scenario: Changing the engine ends a take held by push-to-talk

<!-- rule: Z3-045 -->

- **WHEN** The keyboard engine is changed while push-to-talk is held
- **THEN** The release is reported, so the take ends.
- **NEVER** An endless take, as the old engine never reports the release.

#### Scenario: A shortcut set to None stays None

<!-- rule: Z3-051 -->

- **WHEN** An action is set to None and the keyboard engine is changed
- **THEN** It stays None.
- **NEVER** A shortcut the user switched off comes back with its default chord.

#### Scenario: An action missing in old settings gets its default keys

<!-- rule: Z3-050 -->

- **WHEN** The settings come from an older version and lack a shortcut when the keyboard engine is changed
- **THEN** The default chord of that action is registered.
- **NEVER** The action has no shortcut.

#### Scenario: The post-processing shortcut stays off while post-processing is off

<!-- rule: Z3-048 -->

- **WHEN** The keyboard engine is changed while post-processing is off
- **THEN** The chord of Transcribe with Post-Processing is neither checked, set back nor registered.
- **NEVER** A chord of a switched-off feature is taken.

#### Scenario: Windows-only shortcuts stay off on macOS and Linux

<!-- rule: Z3-049 -->

- **WHEN** The keyboard engine is changed on macOS or Linux
- **THEN** The shortcuts of the Jumper and of Cycle Sound Source are not registered.

#### Scenario: Without a take Cancel, Pause and Undo word are left alone

<!-- rule: Z3-044 -->

- **WHEN** The keyboard engine is changed while no take runs
- **THEN** Cancel, Pause and Undo word are not touched.
- **NEVER** A log full of failed removals.

#### Scenario: Choosing the engine in use again changes nothing

<!-- rule: Z3-033 -->

- **WHEN** The keyboard engine that is already in use is chosen again
- **THEN** This counts as success, and no shortcut is removed, set back or registered anew.
- **NEVER** All shortcuts are off for a moment.

#### Scenario: Shortcut Keeper learns of the change at once

<!-- rule: Z3-035 -->

- **WHEN** The keyboard engine is changed while Shortcut Keeper is on
- **THEN** Shortcut Keeper is told at once, as it works with the system shortcuts only.
- **NEVER** It goes on taking keys that no engine handles.

#### Scenario: A new shortcut goes to the engine in use

<!-- rule: Z3-014 -->

- **WHEN** A shortcut is registered
- **THEN** The keyboard engine that is saved in the settings gets it.
- **NEVER** The other engine gets it.

#### Scenario: A removed shortcut leaves the engine in use

<!-- rule: K3-098 -->

- **WHEN** A shortcut is removed
- **THEN** It is removed from the keyboard engine that is in use now.
- **NEVER** A chord stays taken by the engine that is no longer used.

#### Scenario: Handy Keys accepts modifiers alone, single keys and Fn

<!-- rule: Z4-142 -->

- **WHEN** Handy Keys engine: a chord of modifiers alone, a single key or a chord with Fn is chosen
- **THEN** It is accepted; only a chord that Handy Keys cannot read is refused, with the reason.
- **NEVER** The rules of the system shortcuts are applied and a push-to-talk key of modifiers alone is refused.

#### Scenario: An empty chord is refused by the check of Handy Keys

<!-- rule: Z4-141 -->

- **WHEN** An empty chord is checked for the Handy Keys engine
- **THEN** It is refused with "Shortcut cannot be empty".

#### Scenario: The two engines have fixed names

<!-- rule: Z3-039 -->

- **WHEN** The window asks which keyboard engine is in use
- **THEN** The answer is "tauri" or "handy_keys".
- **NEVER** Another spelling, so that the window records chords in the wrong way.

#### Scenario: The same two names are accepted for a change

<!-- rule: Z3-042 -->

- **WHEN** The window asks for a change of the keyboard engine
- **THEN** "tauri" and "handy_keys" are the accepted words.

#### Scenario: An unknown engine name selects the system shortcuts

<!-- rule: Z3-043 -->

- **WHEN** An unknown name of a keyboard engine is sent
- **THEN** A warning is written to the log and the system shortcuts are used.
- **NEVER** Handy is left without a keyboard engine.

### Requirement: The Handy Keys engine answers every request and handles every event in order

The Handy Keys engine SHALL answer every request to add or remove a shortcut before the next step is taken, handle all waiting key events in order, and end its keyboard watcher when it is closed.

#### Scenario: Handy waits until the engine has accepted or refused a shortcut

<!-- rule: K2-171 -->

- **WHEN** Handy Keys engine: a shortcut is registered
- **THEN** Handy waits for the answer of the engine and gets either "done" or the reason of the refusal for exactly this shortcut.
- **NEVER** A refused shortcut is shown as working.

#### Scenario: A changed shortcut is removed before it is added again

<!-- rule: Z4-128 -->

- **WHEN** Handy Keys engine: a shortcut is changed
- **THEN** The old chord is really gone before the new one is registered, because Handy waits for the answer to the removal.
- **NEVER** The old chord still fires or blocks the new one.

#### Scenario: A press is seen within about 10 ms

<!-- rule: Z4-118 -->

- **WHEN** Handy Keys engine: a chord is pressed
- **THEN** Handy sees it within about 10 ms.
- **NEVER** A longer pause cuts the first word.

#### Scenario: Several quick key presses are all handled, in order

<!-- rule: Z4-115 -->

- **WHEN** Handy Keys engine: several keys were pressed and released since the last look
- **THEN** All waiting events are handled, in order, before the next command.
- **NEVER** Only one event per round, so releases come late.

#### Scenario: A press for a shortcut that was just removed is ignored

<!-- rule: Z4-116 -->

- **WHEN** Handy Keys engine: an event comes for a chord that was just unregistered
- **THEN** It is ignored.
- **NEVER** An action runs for a removed shortcut.

#### Scenario: One unreadable chord does not stop the engine

<!-- rule: Z4-121 -->

- **WHEN** Handy Keys engine: a saved chord cannot be read
- **THEN** That shortcut is reported as failed, with the chord in the reason; the others are registered.
- **NEVER** The engine stops at the first bad chord.

#### Scenario: Closing the engine removes the keyboard watcher

<!-- rule: Z4-136 -->

- **WHEN** Handy Keys engine: the engine is closed
- **THEN** Handy waits until the work of the engine has ended, and the keyboard watcher is removed with it.
- **NEVER** Keys stay blocked for other programs.

#### Scenario: The engine ends by itself when its owner is gone

<!-- rule: Z4-120 -->

- **WHEN** Handy Keys engine: the part of Handy that owns the engine is gone without closing it
- **THEN** The engine ends by itself.
- **NEVER** It runs on for ever.

### Requirement: On Windows a system shortcut fires for exactly its keys

With the system shortcuts engine on Windows, a chord SHALL fire once per press for exactly the keys it names and report its release promptly. A chord that Windows refuses SHALL be reported as failed, with the reason.

#### Scenario: A registered chord is reported at once

<!-- rule: K3-087 -->

- **WHEN** A registered chord is pressed on Windows
- **THEN** The press is reported at once for that chord, and other messages of Windows are left alone.

#### Scenario: Holding a chord counts as one press

<!-- rule: K3-081 -->

- **WHEN** A shortcut is held down on Windows
- **THEN** It is reported as pressed once; the key repeat of the keyboard is not.
- **NEVER** Holding the key starts and stops takes many times a second.

#### Scenario: The release is seen as soon as the key is up

<!-- rule: P-186 -->

- **WHEN** Windows: the held key of a chord is let go
- **THEN** The release is reported because the key is no longer down, whatever was pressed before.
- **NEVER** A key press from earlier delays the end of the take.

#### Scenario: A held key costs hardly any computing time

<!-- rule: P-185 -->

- **WHEN** Windows: the key of a chord is held, for example for push-to-talk
- **THEN** Handy looks every 10 ms whether the key is still down.
- **NEVER** One processor core works at 100 % while a key is held.

#### Scenario: Exactly the named modifier keys must be held

<!-- rule: K3-082 -->

- **WHEN** A chord with the Windows key, Alt, Ctrl or Shift is registered on Windows
- **THEN** Exactly these modifier keys must be held for the chord to fire.
- **NEVER** A chord fires with one more modifier key held, or without one of its own.

#### Scenario: Escape, Enter, Space, Tab and Backspace work on every layout

<!-- rule: K3-091 -->

- **WHEN** A shortcut with Escape, Enter, Space, Tab or Backspace is registered on Windows
- **THEN** That key fires it, on every keyboard layout; Cancel is Escape by default.
- **NEVER** Cancel does not work, or another key cancels a take.

#### Scenario: Arrows, End, Home, Insert, Delete and F1 to F11 fire as named

<!-- rule: K3-092 -->

- **WHEN** A shortcut with End, Home, an arrow, Insert, Delete or one of F1 to F11 is registered on Windows
- **THEN** That key fires it.
- **NEVER** Another key fires the action.

#### Scenario: F12 and F13 to F24 can be shortcuts

<!-- rule: K3-093 -->

- **WHEN** A shortcut with F12 or one of F13 to F24 (keys of macro keyboards) is registered on Windows
- **THEN** That key fires it.
- **NEVER** Macro keyboards cannot be used.

#### Scenario: Digits above the letters and on the number pad are different keys

<!-- rule: K3-089 -->

- **WHEN** A shortcut with a digit of the top row is registered on Windows
- **THEN** The digit key above the letters fires it; the same digit on the number pad does not.
- **NEVER** Typing a number on the number pad starts an action.

#### Scenario: Pause and the media keys Next and Previous can be shortcuts

<!-- rule: K3-095 -->

- **WHEN** A shortcut with the Pause key, or with the media keys Next or Previous, is registered on Windows
- **THEN** That key fires it; a key that is not in the list of known keys is refused.

#### Scenario: A chord that Windows refuses is reported with the reason

<!-- rule: K3-083 -->

- **WHEN** Windows refuses the chord of a shortcut that is always on
- **THEN** Registering fails and the reason is shown on the page.
- **NEVER** A chord that does nothing is shown as working.

#### Scenario: A chord held by another program is reported as already registered

<!-- rule: K3-084 -->

- **WHEN** Another program holds the chord on Windows
- **THEN** The error says "already registered"; any other refusal gives the text of Windows.
- **NEVER** The user looks for a fault in Handy instead of the other program.

#### Scenario: A key that Windows has no number for is refused by name

<!-- rule: K3-085 -->

- **WHEN** A chord with a key that Windows has no number for is registered
- **THEN** Registering fails with a text that names the key.
- **NEVER** A chord is saved that can never fire.

#### Scenario: A chord that Windows does not give back is reported

<!-- rule: K3-086 -->

- **WHEN** Windows cannot give a chord back
- **THEN** The removal is reported as failed with the chord.
- **NEVER** The page says it is free while it is still taken.

#### Scenario: Without its hidden window the engine does not start

<!-- rule: K3-080 -->

- **WHEN** Windows cannot make the hidden window that receives the shortcuts
- **THEN** Starting the shortcut engine fails with the reason that Windows gives.
- **NEVER** Handy runs, shows all shortcuts as working, and none fires.

### Requirement: On macOS a system shortcut fires for the key at its place

With the system shortcuts engine on macOS, a chord SHALL fire for exactly its modifier keys and for the key at the same place on every keyboard layout, once on the press and once on the release. A key that macOS cannot use is refused.

#### Scenario: A chord reports one press and one release

<!-- rule: K3-069 -->

- **WHEN** A shortcut is pressed and let go on macOS
- **THEN** macOS reports the press as event 5 and the release as event 6, and Handy passes on one of each, so push-to-talk starts with the keys and ends with them.
- **NEVER** Push-to-talk records on after the keys are let go.

#### Scenario: Exactly the named modifier keys must be held

<!-- rule: K3-055 -->

- **WHEN** A chord with Command, Shift, Option or Control is registered on macOS
- **THEN** Exactly these modifier keys must be held for the chord to fire; Command and "super" are the same key.
- **NEVER** A chord fires without its Command key, or with another one.

#### Scenario: The place of the key decides, not its label

<!-- rule: K3-056 -->

- **WHEN** A chord is registered on macOS
- **THEN** The key is taken by its place on the keyboard, so the same place fires on every keyboard layout.

#### Scenario: Letter shortcuts fire for their own key

<!-- rule: K3-074 -->

- **WHEN** A shortcut with a letter key is registered on macOS
- **THEN** The key at that place of the keyboard fires it: A, S, D, F, H, G, Z, X have the numbers 0 to 7.
- **NEVER** Another key fires the action.

#### Scenario: Digit shortcuts fire for their own digit

<!-- rule: K3-075 -->

- **WHEN** A shortcut with a digit of the top row is registered on macOS
- **THEN** That digit fires it (5 and 6 are not in number order in the system: 6 is 22, 5 is 23).
- **NEVER** 5 fires the shortcut set on 6.

#### Scenario: Sign keys, Enter and Tab fire for their own key

<!-- rule: K3-076 -->

- **WHEN** A shortcut with 0, a bracket, Enter, a quote, a semicolon, a backslash, a comma, a slash, a period or Tab is registered on macOS
- **THEN** The key at that place of a US keyboard fires it.
- **NEVER** Another key fires the action.

#### Scenario: Escape, Space, Backspace, volume keys and the number pad Enter fire for their own key

<!-- rule: K3-077 -->

- **WHEN** A shortcut with Escape, Space, Backspace, a volume key or Enter of the number pad is registered on macOS
- **THEN** That key fires it; the Enter of the number pad is told apart from the main Enter.
- **NEVER** Cancel (Escape) fires on another key.

#### Scenario: F5 to F16 fire for their own key

<!-- rule: K3-078 -->

- **WHEN** A shortcut with one of F5 to F16 is registered on macOS
- **THEN** That key fires it, although the key numbers of macOS follow no order.
- **NEVER** F5 fires the shortcut set on F6.

#### Scenario: F1, F2, F4, F12, arrows, Home, End, Insert and Delete fire for their own key

<!-- rule: K3-079 -->

- **WHEN** A shortcut with F1, F2, F4, F12, an arrow, Home, End, Insert or Delete is registered on macOS
- **THEN** That key fires it; a key that is not in the list of known keys is refused, never guessed.
- **NEVER** F1 fires the shortcut set on F2.

#### Scenario: A chord that macOS refuses is reported and not kept

<!-- rule: K3-057 -->

- **WHEN** macOS refuses a chord (another program or Handy itself has it)
- **THEN** Registering fails with a text that names the key, and nothing is kept for it.
- **NEVER** A chord that never fires is shown as working.

#### Scenario: A key that macOS has no number for is refused by name

<!-- rule: K3-059 -->

- **WHEN** A chord with a key macOS has no number for (F21 to F24, Scroll Lock, Pause) is registered
- **THEN** Registering fails with a text that names the key.
- **NEVER** The chord is saved as working and never fires.

#### Scenario: Removing a shortcut that was never registered is no error

<!-- rule: K3-061 -->

- **WHEN** A shortcut that was never registered is removed on macOS
- **THEN** Nothing happens and it counts as success.
- **NEVER** An error stops the change of a shortcut.

#### Scenario: A chord that macOS does not give back is reported

<!-- rule: K3-062 -->

- **WHEN** macOS cannot give a chord back
- **THEN** The removal is reported as failed with the chord.
- **NEVER** The new chord works and nobody learns that the old one is still taken.

#### Scenario: All chords are given back when Handy ends

<!-- rule: K3-068 -->

- **WHEN** Handy ends on macOS
- **THEN** All its chords are given back.
- **NEVER** A chord stays blocked for other programs.

### Requirement: Media keys can be shortcuts on macOS without disturbing other keys

With the system shortcuts engine on macOS, Play, Next and Previous SHALL work as shortcuts with press and release. Handy SHALL watch only these system keys, only while a shortcut uses one, and pass on every key that is not its own.

#### Scenario: Each media key is recognised as itself

<!-- rule: K3-066 -->

- **WHEN** A play, next, previous, fast forward or rewind key is pressed on macOS
- **THEN** It is recognised as that key. Play (as Play/Pause), Next and Previous can fire a shortcut; fast forward and rewind cannot be set, as a stored chord has no name for them.
- **NEVER** Next fires the shortcut of Previous.

#### Scenario: Press and release of a media key are reported separately

<!-- rule: K3-072 -->

- **WHEN** A media key shortcut is pressed and let go on macOS
- **THEN** "Pressed" is reported on the way down and "released" on the way up.
- **NEVER** Push-to-talk on a media key never ends.

#### Scenario: A media key fires only with exactly the named modifiers

<!-- rule: K3-071 -->

- **WHEN** A media key is pressed together with Shift, Control, Option or Command on macOS
- **THEN** Only the shortcut with exactly these modifier keys fires.
- **NEVER** Play alone fires the shortcut Shift+Play.

#### Scenario: Only Handy gets a media key that is its shortcut

<!-- rule: K3-073 -->

- **WHEN** A media key that is a shortcut of Handy is pressed on macOS
- **THEN** Only Handy gets it; a media key without a shortcut still reaches the player.
- **NEVER** Music starts when a take is started.

#### Scenario: Brightness, volume and eject keys go to the system

<!-- rule: K3-067 -->

- **WHEN** Another special key (brightness, volume, eject) is pressed on macOS
- **THEN** It goes to the system as always.
- **NEVER** Volume or brightness keys stop working.

#### Scenario: Handy does not see ordinary typing through this watcher

<!-- rule: K5-116 -->

- **WHEN** macOS: a media key is a shortcut
- **THEN** Only system events are watched for it; letters, digits and mouse clicks never reach this watcher.
- **NEVER** Handy sees everything the user types.

#### Scenario: Media keys are found as the system events macOS sends

<!-- rule: K5-114 -->

- **WHEN** macOS: a media key (play, next, previous) is a shortcut
- **THEN** It is found as system event 14, the only way macOS reports these keys.
- **NEVER** Media keys can be chosen but never do anything.

#### Scenario: Without the Accessibility permission a media key is reported as failed

<!-- rule: K3-064 -->

- **WHEN** macOS does not allow Handy to watch the media keys (no Accessibility permission)
- **THEN** Registering a media key fails with an error that is shown for that shortcut.
- **NEVER** A media key is shown as working and does nothing.

#### Scenario: A second media key uses the watcher that already runs

<!-- rule: K3-063 -->

- **WHEN** A second media key shortcut is registered on macOS
- **THEN** It is served by the watcher that already runs.
- **NEVER** A second watcher runs and one press fires twice.

#### Scenario: The watcher stops with the last media key shortcut

<!-- rule: K3-060 -->

- **WHEN** The last media key shortcut is removed on macOS
- **THEN** Handy stops listening to media keys; with one left it goes on.
- **NEVER** Handy keeps reading the media keys of the user for nothing.

#### Scenario: The watcher is taken out of the system completely

<!-- rule: K3-065 -->

- **WHEN** The last media key shortcut goes, or Handy ends, on macOS
- **THEN** The key watcher is taken out of the system and freed.
- **NEVER** Media keys lag or stop in other programs.

### Requirement: On Linux with X11 a system shortcut fires once and for exactly its keys

With the system shortcuts engine on Linux with X11, a chord SHALL fire once per press for exactly its keys, whatever the lock keys do, report one release, and leave every other chord untouched when it is added or removed.

#### Scenario: Num Lock and Caps Lock do not stop a shortcut

<!-- rule: K2-055 -->

- **WHEN** Linux: Num Lock, Caps Lock or both are on while a shortcut is pressed
- **THEN** The shortcut works as with both off.
- **NEVER** Shortcuts die as soon as Num Lock is on.

#### Scenario: A held chord counts once and an extra modifier does not fire it

<!-- rule: K2-060 -->

- **WHEN** Linux: a shortcut is held down, or its key is pressed with one more of Ctrl, Shift, Alt or Super
- **THEN** A held shortcut counts as one press; with an extra modifier it does not fire.
- **NEVER** A held key starts and stops takes, or Ctrl+Shift+F5 triggers Ctrl+F5.

#### Scenario: One release follows each press, whichever key goes up first

<!-- rule: K2-061 -->

- **WHEN** Linux: the main key of a held shortcut is let go, whatever happened to Ctrl, Alt or Shift before
- **THEN** Exactly one release follows each press.
- **NEVER** push-to-talk keeps recording because Ctrl was let go first.

#### Scenario: Key repeat does not look like many short takes

<!-- rule: K2-059 -->

- **WHEN** Linux X11: a push-to-talk key is held
- **THEN** The repeats of the keyboard come as presses only; the release comes once, when the key is let go.
- **NEVER** A held key is seen as many short takes.

#### Scenario: A press or release is seen within 50 ms

<!-- rule: K2-063 -->

- **WHEN** Linux: a shortcut is pressed or let go
- **THEN** Handy sees it within 50 ms, and one change to the shortcuts is worked off per 50 ms.
- **NEVER** The first word of a push-to-talk take is cut.

#### Scenario: Letters, backslash and brackets follow the keyboard layout

<!-- rule: K2-064 -->

- **WHEN** Linux: a shortcut on a letter, the backslash or a square bracket is registered
- **THEN** The key that carries this sign in the current keyboard layout triggers it, not a fixed place on the keyboard.
- **NEVER** A shortcut fires for another key on a German or French keyboard.

#### Scenario: Named keys fire for themselves only

<!-- rule: K2-066 -->

- **WHEN** Linux: a shortcut on Enter, Space, Tab, Delete, Home, End, Insert or an arrow is set
- **THEN** That very key fires it.
- **NEVER** Another key fires the action.

#### Scenario: Each modifier name stands for its own key

<!-- rule: K2-069 -->

- **WHEN** Linux: a shortcut has Super (also written Cmd or Command), Alt, Ctrl or Shift
- **THEN** Each stands for the key of that name, and Super is the Windows key.
- **NEVER** A shortcut with Super fires without it.

#### Scenario: Two chords on one main key work side by side

<!-- rule: K2-057 -->

- **WHEN** Linux: two different chords share one key (F5 and Ctrl+F5), or the same chord is registered twice
- **THEN** The two chords work side by side; the second registration of the same chord is refused.
- **NEVER** One of the two shortcuts is lost.

#### Scenario: Removing one chord leaves another on the same key working

<!-- rule: K2-058 -->

- **WHEN** Linux: one shortcut is taken away while another chord uses the same key
- **THEN** Only that chord is given back to the other programs, in all its lock-key forms; the other chord goes on working.
- **NEVER** Changing one shortcut silences another.

#### Scenario: A chord held by another program is reported and not blocked

<!-- rule: K2-056 -->

- **WHEN** Linux: another program already holds the chord
- **THEN** The registration ends with "already registered" and none of its four lock-key forms stays taken.
- **NEVER** Handy blocks the chord without using it.

#### Scenario: A key that the keyboard does not have is refused by name

<!-- rule: K2-054 -->

- **WHEN** Linux: a shortcut uses a key that the keyboard in use does not have
- **THEN** The registration fails with the name of the key.
- **NEVER** A shortcut that looks set and never fires.

#### Scenario: F13 to F24 and a few other keys are refused by name

<!-- rule: K2-068 -->

- **WHEN** Linux: a shortcut uses F13 to F24, the combined Play/Pause key, Enter of the number pad or another key that Handy has no Linux name for
- **THEN** The registration is refused with the name of the key; F1 to F12, the volume keys, Play, Pause, Stop, Next, Previous and the Pause key work.
- **NEVER** The shortcut is stored as if it worked.

### Requirement: With Handy Keys the main key of a shortcut stays with Handy

While the Handy Keys engine is in use, Handy SHALL keep the main key of a registered shortcut from the program in front, and SHALL let every other key and every mouse button through.

#### Scenario: The main key of a shortcut types nothing in the program in front

<!-- rule: M4-008 -->

- **WHEN** The Handy Keys engine is in use on Windows, macOS or Linux with X11, and a registered shortcut such as Ctrl+Space is pressed
- **THEN** The main key, here Space, does not reach the program in front; the modifier keys still do, and so does a mouse button that belongs to a shortcut.
- **NEVER** The shortcut also types a character into the user's text.
