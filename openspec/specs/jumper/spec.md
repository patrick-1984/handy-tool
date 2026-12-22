# jumper

## Purpose

Remembering text fields in slots on Windows, jumping back to them, and delivering a finished take into a remembered field: setting and clearing slots, the checks that keep text out of wrong windows and password fields, tracking the last place, waits for remote windows, mouse position, and remembering places across restarts. How text is pasted or typed and how the clipboard is handled belongs to text-delivery; recording the shortcuts belongs to shortcuts; the wizard belongs to guided-setups.

## Requirements

### Requirement: A slot remembers the field that has the focus

On Windows the user SHALL be able to store the text field that has the focus in one of eleven slots, called Hot 1, Hot 2 and Slot 1 to Slot 9. The slot SHALL keep this field until it is set again, is cleared, or is used after its window was closed; without "Remember slots across restarts" it also ends with Handy.

#### Scenario: The jump shortcut of a hot slot goes to the field and pastes nothing

<!-- rule: K2-046 -->

- **WHEN** the jump shortcut of the Hot slot is pressed
- **THEN** Handy goes to the remembered field and does nothing else: no text is pasted and the slot stays set.
- **NEVER** A jump pastes the last text.

#### Scenario: Setting a used slot replaces its place at once

<!-- rule: Z1-069 -->

- **WHEN** A slot that is already used is set by the user
- **THEN** The new place replaces the old one at once, whatever is running.
- **NEVER** A question or a refusal.

#### Scenario: The Jumper page shows a newly set place at once

<!-- rule: Z1-071 -->

- **WHEN** A slot was set
- **THEN** The Jumper page shows the new place at once, without reloading.

#### Scenario: There are exactly eleven slots, numbered 0 to 10

<!-- rule: F-053 -->

- **WHEN** Any slot number is used
- **THEN** Slots 0 to 10 exist (hot 1, nine static, hot 2).
- **NEVER** An index past 10 is read or stored.

#### Scenario: Hot 1 is slot 0, the fixed slots are 1 to 9 and Hot 2 is slot 10

<!-- rule: K5-125 -->

- **WHEN** the card Hot 2 of the Jumper page is used
- **THEN** Its status, mouse switch and position mode belong to slot 10; Hot 1 is slot 0 and the fixed slots are 1 to 9.
- **NEVER** A change on Hot 2 alters Hot 1 or a fixed slot.

#### Scenario: The guided setup waits at most ten seconds before it remembers a place

<!-- rule: Z1-113 -->

- **WHEN** The Jumper setup asks to remember a place after a delay
- **THEN** Handy waits that long, 10 seconds at most, and the app stays usable meanwhile.
- **NEVER** A wait without end or a frozen window.

#### Scenario: The guided setup saves the field in focus when the time is up

<!-- rule: Z1-114 -->

- **WHEN** The delay of the Jumper setup is over
- **THEN** The field in focus at that moment is saved with the same refusals as the Set shortcut, and the setup gets the reason of a refusal.
- **NEVER** The field that had the focus when the button was pressed.

#### Scenario: A place that could not be stored does not count as set

<!-- rule: Z1-070 -->

- **WHEN** The place could not be stored in memory
- **THEN** Setting the slot counts as failed.
- **NEVER** Success is reported without a stored place.

#### Scenario: Clearing a slot that does not exist does nothing

<!-- rule: Z1-026 -->

- **WHEN** Clear is asked for a slot number above 10
- **THEN** Nothing happens.
- **NEVER** A crash or another slot is cleared.

#### Scenario: The app of a place is known by its program name without folder and .exe

<!-- rule: Z1-020 -->

- **WHEN** A place is stored or shown, or a window is compared with the remote names
- **THEN** The app is its program file name without folder and without .exe ("notepad").
- **NEVER** A full path, which would break saved places after an update of that app.

#### Scenario: A program that Windows does not let Handy look at is stored as "unknown"

<!-- rule: Z1-019 -->

- **WHEN** The app behind a window is identified and Windows refuses access to it
- **THEN** There is no app name: a new place is stored as "unknown" and the window is never matched with a saved place.
- **NEVER** An error that stops the delivery.

#### Scenario: Very long window class names are cut the same way every time

<!-- rule: Z1-011 -->

- **WHEN** A window has a class name longer than 127 characters
- **THEN** It is cut at 127 characters, the same way when it is saved and when it is compared.

#### Scenario: A window without a class name matches no saved place

<!-- rule: Z1-012 -->

- **WHEN** Windows gives no class name (the window just closed)
- **THEN** The name is empty and so does not match a saved place.
- **NEVER** A match with any window.

### Requirement: Password fields and Handy's own windows are never a target

Handy SHALL refuse to store a password field in a slot and to deliver a take to a slot whose field is one, as far as Windows reports the field as such. It SHALL refuse a jump to a slot whose field has become a standard Windows password box, and SHALL refuse to store one of its own windows in a slot. A plain dictation goes to the field that has the focus, without this check.

#### Scenario: A standard Windows password box cannot be stored in a slot

<!-- rule: F-060 -->

- **WHEN** Set slot is pressed in a standard Windows password box (window class Edit)
- **THEN** It is refused and the slot keeps what it had.
- **NEVER** That password box is stored in the slot.

#### Scenario: A web password field that Windows reports as one cannot be stored in a slot

<!-- rule: F-061 -->

- **WHEN** Set slot is pressed in a password field of a web page that Windows UI Automation reports as one
- **THEN** It is refused, also when the field lives in another process (WebView2).

#### Scenario: A delivery stops when the focused field turns out to be a password field

<!-- rule: F-062 -->

- **WHEN** The slot window came to the front, and Windows reports the field that has the focus as a password field
- **THEN** The delivery is refused, nothing is pasted, and Handy asks Windows to bring the window the user was in back to the front, if that window still exists.
- **NEVER** Text is pasted into a field that Windows reported as a password field at this check.

#### Scenario: A field that became a password box is refused right before each key

<!-- rule: H3-015 -->

- **WHEN** The target field turns into a standard Windows password box (window class Edit) after the slot was checked
- **THEN** The last check before the paste, before each typed part and before the submit key refuses it. For password fields of web pages Handy asks Windows when the slot is set, and before and right after the window is brought to the front.
- **NEVER** Handy sends text or Enter although the check right before it found such a password box.

#### Scenario: A jump to a field that is now a password box is refused

<!-- rule: Z1-096 -->

- **WHEN** The user jumps to a place whose field is a classic password box by now
- **THEN** The jump is refused with a reason; no window is switched.

#### Scenario: A Handy window cannot be stored in a slot

<!-- rule: F-059 -->

- **WHEN** Set slot is pressed while a Handy window is in front
- **THEN** It is refused.
- **NEVER** Handy saves itself as a target.

#### Scenario: Without a working Windows accessibility service the Jumper still works

<!-- rule: Z1-006 -->

- **WHEN** COM cannot be switched on in either mode, so Windows UI Automation cannot be asked
- **THEN** The answer is "unknown" and setting or using a slot goes on; classic Windows password boxes are still recognised.
- **NEVER** The Jumper stops working on a PC without a working UI Automation.

### Requirement: The password check leaves the rest of the program untouched

The password check through Windows UI Automation SHALL switch the Windows component system (COM) on only for itself and SHALL switch off only what it switched on, so that the windows of Handy keep working.

#### Scenario: COM is switched off only if this check switched it on

<!-- rule: Z1-002 -->

- **WHEN** A password check through UI Automation is over on a thread
- **THEN** Windows COM is released only if this check had switched it on.
- **NEVER** COM is released under the web view that switched it on.

#### Scenario: The answer "already on in the same mode" is balanced later

<!-- rule: Z1-003 -->

- **WHEN** Windows answers "already on in the same mode" (S_FALSE) when COM is switched on
- **THEN** It counts as our own switch-on and is released again later.

#### Scenario: COM that runs in another mode is used and left as it was

<!-- rule: Z1-004 -->

- **WHEN** COM is already on in another mode on this thread (the window thread)
- **THEN** The password check still runs and COM is left as it was.
- **NEVER** The check is given up or COM is released.

#### Scenario: The second mode is tried before the check is given up

<!-- rule: Z1-005 -->

- **WHEN** Switching COM on in the first mode fails with another error
- **THEN** The second mode is tried before the password check is given up.

### Requirement: A jump brings the field to the front and pastes nothing

A jump SHALL bring the remembered window to the front, put the focus into the remembered field where Windows allows it, and change neither text nor clipboard. When the window does not come to the front or the field is gone, the jump SHALL count as failed, and Test on the Jumper page SHALL show the reason.

#### Scenario: A jump to an empty slot fails and leaves the window in front

<!-- rule: Z1-095 -->

- **WHEN** A jump goes to an empty slot
- **THEN** It fails with "jump slot N is not set" and the window in front stays.

#### Scenario: A minimised window is restored first

<!-- rule: H3-018 -->

- **WHEN** The target window is minimised
- **THEN** It is restored before it is brought to the front, for jumps and for deliveries.
- **NEVER** A jump to a window that stays in the taskbar.

#### Scenario: A slow window gets time before stronger ways are tried

<!-- rule: K5-080 -->

- **WHEN** Handy brings the target window to the front
- **THEN** Windows gets up to 0.2 s for the plain request; only then Handy joins the keyboard input of the window in front, asks once more for up to 0.2 s and leaves that input again at once; the last try goes the way of the task switcher.
- **NEVER** A window that needs a moment is reported as refused at once, or Handy and another app go on sharing their keyboard input.

#### Scenario: A jump may take the topmost of several windows that fit

<!-- rule: F-067 -->

- **WHEN** A remembered place fits several open windows, their titles do not single one out, and the user only jumps
- **THEN** The jump goes to the topmost window that fits.

#### Scenario: A jump that finds a missing window again turns its slot back to normal

<!-- rule: Z1-094 -->

- **WHEN** A jump finds the window of a remembered place that was shown as not found
- **THEN** The Jumper page turns from red to normal at once.

#### Scenario: Another field of the same window is good enough for a jump

<!-- rule: H3-019 -->

- **WHEN** After a jump the focus is on another field of the same window than the saved one
- **THEN** The jump counts as done; before text is pasted the stricter check of the exact field still applies.
- **NEVER** A field in another window is accepted, or a jump reports a failure although the window is in front.

#### Scenario: A jump counts as done when only the field did not take the focus

<!-- rule: Z1-098 -->

- **WHEN** A jump brings the window to the front but the field does not take the focus
- **THEN** The jump counts as done.

#### Scenario: A missing field makes the jump fail but keeps the slot

<!-- rule: Z1-097 -->

- **WHEN** A jump finds that only the field is gone or changed, while the window is still open
- **THEN** The jump fails but the slot keeps its place.
- **NEVER** The slot is emptied for a passing problem.

#### Scenario: A remote desktop window that reports no focused field is accepted

<!-- rule: Z1-092 -->

- **WHEN** A remote desktop window is in front but reports no field with the focus
- **THEN** Focusing counts as done, because the right window is in front.
- **NEVER** Deliveries to Citrix or RDP always fail.

#### Scenario: Handy lets go of the keyboard input of the other app at once

<!-- rule: Z1-090 -->

- **WHEN** Handy joined the input of the target app to set the focus
- **THEN** It leaves it again right after, whether the focus worked or not.
- **NEVER** Keys of both apps stay tied together.

### Requirement: A finished take is delivered to its own slot and never to a guess

When a take is to be delivered to a slot, Handy SHALL bring the window and input field found for that slot to the front before it pastes, and SHALL rather fail than paste while Windows reports another window in front or another field in focus. The text of a failed delivery stays in History, if it could be saved there, and SHALL go on the clipboard when the user lets Handy leave text there and the clipboard can be written.

#### Scenario: Each take carries the number of its own target slot

<!-- rule: T-074 -->

- **WHEN** a take is stopped
- **THEN** The number of the slot it is meant for is fixed for this take; the place stored in that slot is looked up when the text is delivered.
- **NEVER** The slot number of a newer take is used for the text of an older take.

#### Scenario: A slot delivery counts for one take only

<!-- rule: F-055 -->

- **WHEN** A take asked for a slot delivery and a later take did not
- **THEN** Only the first take is delivered to the slot.
- **NEVER** A later take inherits the slot.

#### Scenario: The finishing shortcut only addresses the delivery to the slot

<!-- rule: T-035 -->

- **WHEN** a take ends and its finish action is "Jump / deliver to slot"
- **THEN** The delivery of this take is addressed to the slot; its window comes to the front only when the text is ready.

#### Scenario: A delivery never picks by itself between several windows that fit

<!-- rule: D-315 -->

- **WHEN** More than one open window fits a remembered place, their titles do not single one out, no jump has picked one yet, and text is to be delivered
- **THEN** Nothing is guessed: the delivery fails as if the slot were not set, and the failed text is handled like that of any failed delivery. Only a jump the user asked for may pick a window, and later deliveries to this slot then go to that window.
- **NEVER** The delivery itself picks the topmost look-alike.

#### Scenario: A delivery to an empty slot fails and the text is rescued

<!-- rule: F-068 -->

- **WHEN** A take is set to deliver to an empty slot
- **THEN** Delivery fails with "jump slot N is not set" and the text is rescued.
- **NEVER** A paste in the current window.

#### Scenario: Without the target window in front nothing is pasted

<!-- rule: F-065 -->

- **WHEN** All ways to bring the target window to the front failed
- **THEN** The delivery fails with "Windows refused to bring the target window to the foreground".
- **NEVER** A paste without a verified front window.

#### Scenario: A field that vanishes while it should get the focus stops the delivery

<!-- rule: Z1-089 -->

- **WHEN** The target field disappears while it should get the focus
- **THEN** The delivery fails with a reason.
- **NEVER** A paste without a field.

#### Scenario: A focus outside the target window stops the delivery

<!-- rule: Z1-093 -->

- **WHEN** The focus is neither in the target field nor in its window
- **THEN** The delivery fails and the message gives this reason.

#### Scenario: After a failed delivery the user is back in the window of before

<!-- rule: H3-017 -->

- **WHEN** The target window came to the front but the field cannot be reached
- **THEN** The delivery fails with the reason and the window the user was in comes back to the front.
- **NEVER** The user is left in the target program without text.

#### Scenario: Handy lets the window settle for 60 ms before the last check

<!-- rule: F-070 -->

- **WHEN** The target was brought to the front and is no password field
- **THEN** Handy waits 60 ms before the last check and the paste.

#### Scenario: Paste Last pastes where the user is, never into a slot

<!-- rule: M2-022 -->

- **WHEN** Paste Last Transcription is used on Windows while "Jump / deliver to slot" is set for the finish of Transcribe
- **THEN** The text goes into the window that is in front; no slot is used and no other window comes to the front.
- **NEVER** A repeated text lands in the remembered field in place of the window the user is in.

### Requirement: The target is checked again right before every key

Immediately before the paste keys, each typed part and the submit key of a delivery to a slot, Handy SHALL check that the stored window and input field still exist, that the window is in front and that Windows reports no other field in focus, and SHALL stop if one of these fails or cannot be checked. Fields inside one web page or remote session are not told apart. An external script is checked only before it starts.

#### Scenario: Same window and field, and the focus: both must hold before keys are sent

<!-- rule: Z1-101 -->

- **WHEN** The paste keys, a typed part or the submit key are about to be sent to a slot target
- **THEN** Two things are checked directly one after the other, and both must hold: it is still the same window and field, and the field still has the focus (or, in a window that reports no focused field, the window is still in front).
- **NEVER** One of the two is enough.

#### Scenario: A window handle that now belongs to another program counts as gone

<!-- rule: F-063 -->

- **WHEN** The handle of the saved window now belongs to another program
- **THEN** The place counts as gone and nothing is delivered.
- **NEVER** Text goes to a stranger that got the same handle.

#### Scenario: Process, thread and class of the window must be unchanged

<!-- rule: Z1-076 -->

- **WHEN** A target window is checked again before typing
- **THEN** Process, thread and class of the window must all be the same as at the start.
- **NEVER** A window that only took over the handle is accepted.

#### Scenario: A field of another type or process is refused

<!-- rule: Z1-078 -->

- **WHEN** The field behind the target handle is now of another type or another process
- **THEN** The target is refused.
- **NEVER** Text goes into a stranger field.

#### Scenario: A field that became another kind of control is refused with a reason

<!-- rule: F-064 -->

- **WHEN** The field behind the saved handle is now another kind of control
- **THEN** The place is refused with a reason.

#### Scenario: Fields that live in a process of their own, as in Teams, are accepted

<!-- rule: Z1-077 -->

- **WHEN** The target field runs in another process than its window (Teams, WebView2)
- **THEN** It is accepted while it is still in the process it had when it was saved; its thread is not compared.
- **NEVER** Every delivery to Teams is refused.

#### Scenario: An error from Windows about the focus counts as not ready

<!-- rule: F-071 -->

- **WHEN** Windows returns an error when it is asked which field has the focus
- **THEN** The target is treated as not ready and nothing is pasted.
- **NEVER** A paste on a guess.

#### Scenario: A window that reports no focused field is accepted while it is in front

<!-- rule: H3-016 -->

- **WHEN** The target window is in front and Windows reports no focused field in it, as is usual for Remote Desktop and Citrix
- **THEN** The delivery goes on as long as that window stays in front; another field with the focus stops the delivery.
- **NEVER** Remote sessions can never get text.

#### Scenario: Remote windows get up to 250 ms until their focus has settled

<!-- rule: F-072 -->

- **WHEN** A remote window was just activated and its inner focus still settles
- **THEN** Handy checks every 25 ms for up to 250 ms whether the field is ready; for a local window it checks once.

#### Scenario: Another window coming to the front ends that wait as a failure

<!-- rule: F-073 -->

- **WHEN** During this wait another window comes to the front
- **THEN** The wait ends at once as a failure.
- **NEVER** Handy pulls the target to the front again.

#### Scenario: A window or field that closes ends that wait at once

<!-- rule: Z1-100 -->

- **WHEN** During the short wait for a remote window the target window or field is closed
- **THEN** The wait ends at once and the text is rescued.
- **NEVER** Handy waits on and types into a field that took over the handle.

#### Scenario: Only a closed window frees the slot

<!-- rule: F-069 -->

- **WHEN** A slot is used whose window was closed since it was set or found, or whose window handle now belongs to another program
- **THEN** The use fails with a reason and the slot no longer points to that window, unless somebody set it again meanwhile.
- **NEVER** A slot is cleared because of a passing focus problem.

### Requirement: After a delivery the user is back where they were

After a delivery that had to change the window, Handy SHALL go back to the window the user was in if the flow that finished the take asks for it, but SHALL never pull the user out of a window they opened in the meantime.

#### Scenario: Going back is on until the user switches it off

<!-- rule: H6-017 -->

- **WHEN** The choice "Return focus after delivery" was never changed, as after a fresh install, and a take was delivered to another window
- **THEN** Handy goes back to the window the user was in, for Transcribe and for Transcribe & Submit; a plain jump stays in the target window.

#### Scenario: Focus returns only while the target is still in front

<!-- rule: F-074 -->

- **WHEN** A delivery is over and focus should return
- **THEN** Focus goes back only if the target is still in front.
- **NEVER** It pulls the user out of a window they opened meanwhile.

#### Scenario: The return comes after the text and the submit key

<!-- rule: K4-035 -->

- **WHEN** A delivery to a slot ends, well or with an error of the paste itself
- **THEN** The return choice of the finishing flow is applied after the text and the submit key; the slot keeps its place in both cases.
- **NEVER** The submit key lands in the window the user came from.

#### Scenario: A delivery that lost its window is ended exactly once

<!-- rule: K4-028 -->

- **WHEN** The slot window or its field lost the focus before the paste, so nothing was pasted
- **THEN** The delivery is ended once: Handy goes back only if the flow that finished the take has "Return focus after delivery" on and the slot window is still in front.
- **NEVER** The user is moved twice, or pulled out of a window opened in the meantime.

#### Scenario: Without a jump or a return there is no extra wait at the end

<!-- rule: K4-032 -->

- **WHEN** A submit key was sent without a jump, or the focus will stay in the slot window
- **THEN** The extra 100 ms, which otherwise give the target time to take the submit key before Handy leaves it, are not waited.
- **NEVER** Every submitted take is slower for no reason.

#### Scenario: Transcribe and Transcribe & Submit have their own return choice

<!-- rule: Z3-105 -->

- **WHEN** "Return focus after delivery" is switched for one flow
- **THEN** "output" changes normal takes only, "submit" Transcribe & Submit only.
- **NEVER** Both flows change.

#### Scenario: An unknown flow name is refused

<!-- rule: Z3-106 -->

- **WHEN** Going back is switched for an unknown flow
- **THEN** An error is returned and nothing is saved.

#### Scenario: A slot whose window is already in front gets its text without a jump

<!-- rule: M2-024 -->

- **WHEN** A take is delivered to a slot whose window is already in front
- **THEN** The text goes into the remembered field without a change of window: the wait before the paste after a jump is left out, and no other window comes to the front afterwards.
- **NEVER** The user waits for a jump that did not take place, or is moved to another window.

### Requirement: A failed delivery gives the reason and keeps the text

When a delivery to a slot fails, Handy SHALL tell the user the reason and where the text is now, and SHALL not lose the text: it stays in History, and it goes on the clipboard when the user lets Handy leave text there. A failed Test of a slot SHALL show its reason.

#### Scenario: The warning says whether the text is on the clipboard or only in History

<!-- rule: G-009 -->

- **WHEN** delivering to a jump slot fails
- **THEN** The warning says whether the text was parked on the clipboard or only kept in History.

#### Scenario: A focus lost in the middle of a delivery ends it as failed

<!-- rule: K4-034 -->

- **WHEN** The focus moved away while the text was typed or before the submit key
- **THEN** The delivery is ended as failed: the text goes on the clipboard when the user lets Handy leave text there and otherwise stays in History, a tracked slot does not move, and Handy goes back only if the finishing flow asks for it and the slot window is still in front.
- **NEVER** A half-done delivery moves the tracked slot, or the submit key goes to another window.

#### Scenario: A failed Test of a slot shows the reason

<!-- rule: G-313 -->

- **WHEN** Test of a slot fails
- **THEN** A message gives the reason.

### Requirement: Each flow chooses what happens to a slot at start and finish

For Transcribe and for Transcribe & Submit the user SHALL be able to choose separately what happens at the start and at the finish of a take: nothing, jump or deliver to a slot, set a slot, or clear a slot. Until then no take SHALL touch a slot.

#### Scenario: In a new installation no take jumps, sets or clears

<!-- rule: K6-162 -->

- **WHEN** a fresh install; a take is started or finished with Transcribe or with Transcribe & Submit
- **THEN** Handy jumps to no place, sets none and clears none; all four moments (start and finish of both flows) are on "Do nothing".
- **NEVER** A first dictation lands in another window than the one in front.

#### Scenario: Each of the four moments has its own action

<!-- rule: Z3-095 -->

- **WHEN** A jump action is chosen for one of the four moments output_idle, output_stop, submit_idle, submit_stop
- **THEN** Only that moment changes (idle = at the start of a take, stop = at its end; output = normal, submit = Transcribe & Submit).
- **NEVER** The action runs at another moment or in the other flow.

#### Scenario: none, jump, set and clear are stored as exactly that action

<!-- rule: Z3-093 -->

- **WHEN** A jump action for a take flow is chosen
- **THEN** "none", "jump", "set" and "clear" are stored as that action.
- **NEVER** A take overwrites or empties a slot instead of jumping.

#### Scenario: Pressing Transcribe & Submit while idle runs its start action once

<!-- rule: T-019 -->

- **WHEN** No take is running and Transcribe & Submit is pressed, also when this key is set to start no take while idle
- **THEN** Its start action for the slot runs once.

#### Scenario: The finish action runs whichever shortcut started the take, until this is changed

<!-- rule: H3-021 -->

- **WHEN** The user never touched "Only jump on finish if started the same way"
- **THEN** It is off: the jump on finish runs whichever of the two shortcuts started the take.

#### Scenario: Same flow only: finishing with Transcribe & Submit skips its finish action

<!-- rule: T-015 -->

- **WHEN** a take started with another shortcut is finished with Transcribe & Submit while "Only jump on finish if started the same way" is on
- **THEN** The finish action of Transcribe & Submit does not run; the text is still pasted and submitted.

#### Scenario: Same flow only: finishing with Transcribe skips its finish action

<!-- rule: T-016 -->

- **WHEN** a take started with Transcribe & Submit is finished with Transcribe while "Only jump on finish if started the same way" is on
- **THEN** The finish action of Transcribe does not run; the text is still pasted.

#### Scenario: A refused change of that switch is explained and the switch stays

<!-- rule: Z1-213 -->

- **WHEN** "Only jump on finish if started the same way" is changed and the app refuses it
- **THEN** The reason is shown and the switch keeps its old state; if it works, the page reads the settings again.

#### Scenario: With "Do nothing" the slot list is visible but locked

<!-- rule: G-306 -->

- **WHEN** the slot action is Do nothing
- **THEN** The slot list stays visible but cannot be changed.

#### Scenario: The slot list shows Hot 1, Hot 2 and then 1 to 9

<!-- rule: H3-020 -->

- **WHEN** A slot list is opened for a jump action
- **THEN** It shows Hot 1, Hot 2 and then 1 to 9.
- **NEVER** Hot 2 at the end as number 10.

#### Scenario: An unknown action is stored as "none" with a warning in the log

<!-- rule: Z3-094 -->

- **WHEN** An unknown jump action is sent for a known moment
- **THEN** A warning is logged and "none" is stored.
- **NEVER** A slot is changed by mistake.

#### Scenario: An unknown moment is refused

<!-- rule: Z3-096 -->

- **WHEN** A jump action is sent for an unknown moment
- **THEN** An error is returned and nothing is saved.

#### Scenario: A slot number that is too high becomes the last slot

<!-- rule: D-081 -->

- **WHEN** A slot above the last one is sent for one of the four jump actions
- **THEN** The last slot (Hot 2) is stored.
- **NEVER** A slot outside the list is stored.

#### Scenario: A damaged slot number in the settings leads to the last slot

<!-- rule: D-328 -->

- **WHEN** A stored flow rule names a slot that does not exist (edited or damaged file) and a take starts or ends
- **THEN** The last slot (Hot 2) is used.
- **NEVER** The program ends or a slot outside the list is read.

#### Scenario: At the start Jump, Set and Clear are carried out at once

<!-- rule: M2-021 -->

- **WHEN** A take is started with Transcribe or Transcribe & Submit, and an action other than "Do nothing" is set for the start of that shortcut
- **THEN** The action is carried out at once, before the recording begins: Jump brings the remembered field to the front, Set stores the field that has the focus in the chosen slot, and Clear empties that slot.
- **NEVER** The slot changes only at the end of the take.

### Requirement: Set and Clear on finish run after the text is delivered

The finish actions "Set slot to current focus" and "Clear slot" SHALL run once, at the end of the delivery of their own take and never before it, and SHALL give way to anything the user did with the slot in the meantime.

#### Scenario: Set or Clear on finish waits for the delivery

<!-- rule: T-036 -->

- **WHEN** the finish action "Set slot to current focus" or "Clear slot" is chosen and the take ends
- **THEN** It is kept for this take and runs after the delivery, not before.
- **NEVER** The slot changes before the text was delivered.

#### Scenario: A cancelled take or one without text drops the action

<!-- rule: T-149 -->

- **WHEN** a take has a planned Set or Clear and is cancelled, is finished silently, has no text, or cannot be pasted at all, for example because the clipboard cannot be written
- **THEN** The planned action is dropped and the slot stays as it was.
- **NEVER** A cancelled take still changes a slot.

#### Scenario: Set on finish saves the field in front after the paste

<!-- rule: Z1-106 -->

- **WHEN** The paste of a take is complete, with its submit key if it has one, and Set on finish was planned
- **THEN** The field that is in front then is saved in the slot, unless the slot was changed since the press.

#### Scenario: Clear on finish empties the slot after the paste

<!-- rule: Z1-107 -->

- **WHEN** The paste of a take is complete and Clear on finish was planned
- **THEN** The slot is emptied, unless it was changed since the press.

#### Scenario: The action runs only once

<!-- rule: F-056 -->

- **WHEN** A Set or Clear on finish is planned for a take
- **THEN** It runs once.

#### Scenario: The state of the slot at the finishing press counts

<!-- rule: Z1-103 -->

- **WHEN** The finishing shortcut is pressed and its finish action is Set or Clear
- **THEN** Handy notes the state of the slot at the press, not at the end of the transcription; if the slot is changed after that, the action is dropped.
- **NEVER** A slot the user changed in between is overwritten.

#### Scenario: A slot that was empty at the press is protected as well

<!-- rule: Z1-083 -->

- **WHEN** A Set or Clear on finish is planned for a slot that was never used, and the slot is set before the take ends
- **THEN** The plan is dropped and the new place stays.
- **NEVER** The new place is lost because the slot was empty when the plan was made.

#### Scenario: A place set by the user during the transcription stays

<!-- rule: Z1-086 -->

- **WHEN** The user sets a slot while a take with on-finish Set for that slot is still being transcribed
- **THEN** The user's place stays.
- **NEVER** The take overwrites it at its end.

#### Scenario: The mouse choice of the slot is taken from the moment of the press

<!-- rule: Z1-104 -->

- **WHEN** An on-finish Set is planned
- **THEN** The mouse-position switch of that slot is taken along from the moment of the press; a second plan replaces the first.

#### Scenario: A refused field leaves the slot as it was

<!-- rule: Z1-084 -->

- **WHEN** The on-finish Set runs and the field in front is refused (password, Handy itself)
- **THEN** The slot keeps its old place and only the log says so.
- **NEVER** The take fails or the slot is emptied.

#### Scenario: A cancel drops an action that is still planned

<!-- rule: Z1-105 -->

- **WHEN** A take is cancelled while its on-finish Set or Clear is still planned
- **THEN** The plan is dropped.
- **NEVER** A cancelled take changes a slot.

### Requirement: The newest user action on a slot always wins

When several actions on the same slot overlap, Handy SHALL keep the result of the newest user action, in the running program and on disk. The only exception is tracking: while it is on, a successful delivery SHALL always be stored in the tracked slot.

#### Scenario: An older action changes nothing once the slot was set again

<!-- rule: F-058 -->

- **WHEN** A slot was set again while an older action on it was still running
- **THEN** The older action changes nothing.
- **NEVER** A newer place is overwritten.

#### Scenario: A cleared place does not come back

<!-- rule: Z1-027 -->

- **WHEN** A slot is cleared, even an empty one, while an older set or search for it is still running
- **THEN** The older action changes nothing afterwards.
- **NEVER** The cleared place comes back.

#### Scenario: A place set or cleared during the window search stays

<!-- rule: Z1-042 -->

- **WHEN** The user sets or clears the slot while the remembered window is still searched
- **THEN** What the user did stays; the found window is dropped.
- **NEVER** The old remembered place replaces it.

#### Scenario: A new place survives an automatic clear that was planned before

<!-- rule: Z1-087 -->

- **WHEN** A slot gets a new place after an automatic clear was planned (on-finish Clear, or a closed window was found)
- **THEN** The new place stays.
- **NEVER** The fresh place is cleared.

#### Scenario: A live place is never replaced by a remembered one

<!-- rule: Z1-009 -->

- **WHEN** A slot already holds a live place
- **THEN** The remembered place from disk is not looked for.
- **NEVER** A place found on disk replaces the live one.

#### Scenario: The state of the slot is noted before the search starts

<!-- rule: Z1-010 -->

- **WHEN** A slot is empty and its remembered place is going to be searched
- **THEN** Handy notes the state of the slot in the same step in which it sees that it is empty, before the search starts, and compares it afterwards.
- **NEVER** A place the user sets during the search is overwritten.

#### Scenario: Two slots changed together are written to disk one after the other

<!-- rule: Z1-007 -->

- **WHEN** Two slots are set or cleared at nearly the same time while places are remembered
- **THEN** They are written to disk one after the other, also after an earlier writer crashed.
- **NEVER** One write undoes the other on disk.

#### Scenario: Disk gets what the slot holds at the moment of writing

<!-- rule: Z1-008 -->

- **WHEN** A slot is set twice quickly and the first write to disk comes last
- **THEN** Disk gets what the slot holds at the moment of writing.
- **NEVER** An older place overwrites the newer one on disk.

### Requirement: A slot can follow the place where text last landed

With "Track last output location" switched on, Handy SHALL store a place in the chosen slot after each successful paste: the field the text was delivered to, or the field in front after a normal paste. Transcribe and Transcribe & Submit SHALL each have their own switch and slot.

#### Scenario: The slot follows a successful paste only

<!-- rule: F-051 -->

- **WHEN** Tracking is on and a take was pasted
- **THEN** The slot takes the place of the text: after a delivery to a slot the field that was checked, after a normal paste without a submit key the field that is in front; after a failure it does not change.
- **NEVER** A failed paste moves the tracked slot.

#### Scenario: The field that got the text is saved, not the window after Enter

<!-- rule: Z1-075 -->

- **WHEN** Tracking is on, a take was delivered to a slot and the submit key brought another window to the front
- **THEN** The tracked slot gets the window and field that really received the text.
- **NEVER** Tracking saves the window that is in front after Enter.

#### Scenario: A target that is gone after the delivery changes nothing

<!-- rule: H3-013 -->

- **WHEN** After a delivery the target window was closed (for example because Enter closed a dialog), its field is gone, or its handle now belongs to another window or field
- **THEN** Tracking is skipped and the slot keeps its old place.
- **NEVER** The slot takes the window that is in front now, the whole window in place of the field, or a stranger.

#### Scenario: The tracked slot is overwritten whatever it held

<!-- rule: Z1-082 -->

- **WHEN** Tracking is on and the delivery worked
- **THEN** The tracked slot is overwritten, whatever it held, and the page and disk follow.

#### Scenario: The finishing shortcut decides which tracking choice counts

<!-- rule: H3-014 -->

- **WHEN** A take is finished with Transcribe & Submit
- **THEN** The tracking switch and slot of Transcribe & Submit are used; a take finished with Transcribe uses its own pair.
- **NEVER** The start shortcut decides, or both flows share one switch.

#### Scenario: Switching tracking for one flow leaves the other alone

<!-- rule: Z3-098 -->

- **WHEN** "Track last output location" is switched for Transcribe or for Transcribe & Submit
- **THEN** Only that flow changes, also when both are switched quickly one after the other.
- **NEVER** One switch undoes the other.

#### Scenario: The list "Save location into" starts with Hot 1 and Hot 2

<!-- rule: K5-137 -->

- **WHEN** the slot for "Track last output location" is chosen
- **THEN** The list has Hot 1, Hot 2 and the slots 1 to 9 in this order; when none is stored Hot 1 is the choice.
- **NEVER** Hot 2 stands behind slot 9 under the name 'slot 10', or another slot is overwritten than the one named.

#### Scenario: The slot list is hidden while tracking is off

<!-- rule: G-307 -->

- **WHEN** "Track last output location" is off
- **THEN** Its slot list is not shown.

#### Scenario: A tracking slot that does not exist is refused

<!-- rule: D-082 -->

- **WHEN** A slot above 10 is sent as the slot for "Save location into"
- **THEN** An error is returned and nothing is stored.

#### Scenario: A damaged tracking slot in the settings becomes Hot 1

<!-- rule: D-065 -->

- **WHEN** A stored tracking slot does not exist
- **THEN** It is put back to slot 0 (Hot 1).
- **NEVER** A crash or a write outside the slots.

#### Scenario: An unknown flow name is refused

<!-- rule: Z3-097 -->

- **WHEN** "Track last output location" is switched for an unknown flow
- **THEN** An error is returned and nothing is saved.
- **NEVER** The switch of another flow changes.

#### Scenario: Paste Last and texts from other programs do not move the tracked slot

<!-- rule: M2-023 -->

- **WHEN** "Track last output location" is on, and a text is pasted by Paste Last Transcription or for another program (MCP server or command line)
- **THEN** The tracked slot keeps its place; only the text of a finished take moves it.
- **NEVER** The slot points to a field that a script or a repeated paste wrote into.

### Requirement: After a jump Handy waits as long as the window needs

After it brought a window to the front, Handy SHALL wait before the paste and before the submit key for the times the user chose, with separate values for local and for remote desktop windows. The remote wait before the submit key SHALL apply even without a jump.

#### Scenario: Local and remote windows get their own wait, and only after a jump

<!-- rule: K4-027 -->

- **WHEN** A delivery brought another window to the front, and that window is a remote session, or a local one
- **THEN** The remote paste delay is waited for a remote window, the local one for a local window, before the last check and the paste; without a jump neither is waited.
- **NEVER** A freshly opened remote window gets only the shorter wait of a local one.

#### Scenario: A local window gets 300 ms before the paste by default

<!-- rule: H6-016 -->

- **WHEN** Fresh install; a take jumps to a local window
- **THEN** Handy waits 300 ms after the jump before it pastes.

#### Scenario: A remote window gets 600 ms before the paste by default

<!-- rule: D-036 -->

- **WHEN** No remote paste delay was ever chosen
- **THEN** After a jump to a remote desktop window Handy waits 600 ms before the paste.
- **NEVER** The default for remote windows is shorter than the one for local windows.

#### Scenario: A local window gets 300 ms before the submit key by default

<!-- rule: D-032 -->

- **WHEN** No submit delay was ever chosen, as after a fresh install, and a take jumps to a local window and submits
- **THEN** Handy waits an extra 300 ms before the submit key.

#### Scenario: A remote window gets 600 ms before the submit key by default

<!-- rule: D-035 -->

- **WHEN** No remote submit delay was ever chosen and a take submits into a remote desktop window
- **THEN** Handy waits an extra 600 ms before the submit key, also when that window was already in front.
- **NEVER** The default for remote windows is shorter than the one for local windows.

#### Scenario: Wait before paste and wait before submit are set separately

<!-- rule: K4-133 -->

- **WHEN** The waits after a jump are set
- **THEN** The wait before the paste and the wait before the submit key are two rows with their own names, each with a value for local and one for remote windows, and each stored on its own.
- **NEVER** Changing one wait changes the other.

#### Scenario: The page shows the default waits that are really used

<!-- rule: K4-132 -->

- **WHEN** The waits after a jump are shown before the settings are read, or none was ever chosen
- **THEN** 300 ms for local and 600 ms for remote windows are shown, the same values that are used.
- **NEVER** The page shows another wait than the one that is used.

#### Scenario: The chosen wait before the paste is kept exactly

<!-- rule: Z4-029 -->

- **WHEN** A paste delay is chosen (local or remote)
- **THEN** Exactly that time is waited after the jump, before the paste: 100, 200, 250, 300, 400, 500, 600, 700, 800, 900, 1000, 1500 or 2000 ms.
- **NEVER** Another time is waited than the one the user chose.

#### Scenario: The chosen wait before the submit key is kept exactly

<!-- rule: Z4-026 -->

- **WHEN** A submit delay is chosen (local or remote)
- **THEN** Exactly that extra time is waited before the submit key: 100, 200, 250, 300, 400, 500, 600, 700, 800, 900, 1000, 1500 or 2000 ms.
- **NEVER** Another time is waited than the one the user chose.

#### Scenario: "Off" sends the paste without this wait

<!-- rule: Z4-028 -->

- **WHEN** The wait before the paste after a jump is "none"
- **THEN** The paste keys are sent without this wait.

#### Scenario: "Off" sends the submit key without this wait

<!-- rule: Z4-025 -->

- **WHEN** The wait before the submit key after a jump is "none"
- **THEN** Enter is sent without this wait.

#### Scenario: Every offered paste delay is stored as chosen

<!-- rule: Z3-085 -->

- **WHEN** The wait between jump and paste is chosen, for local or remote windows
- **THEN** The words none, ms100, ms200, ms250, ms300, ms400, ms500, ms600, ms700, ms800, ms900, ms1000, ms1500 and ms2000 are stored as exactly that delay.
- **NEVER** A word stores another delay, or a long wait falls back to 250 ms, so the paste comes before the field is ready.

#### Scenario: Every offered submit delay is stored as chosen

<!-- rule: Z3-084 -->

- **WHEN** The wait between jump and submit key is chosen, for local or remote windows
- **THEN** The words none, ms100, ms200, ms250, ms300, ms400, ms500, ms600, ms700, ms800, ms900, ms1000, ms1500 and ms2000 are stored as exactly that delay.
- **NEVER** A word stores another delay, or a long wait falls back to 250 ms, so Enter comes before the text.

#### Scenario: An unknown submit delay becomes a short wait, with a warning in the log

<!-- rule: Z3-087 -->

- **WHEN** An unknown wait before the submit key is sent
- **THEN** A log warning names the word, and a short wait of at most 300 ms is used instead.

#### Scenario: "Same as local" for the remote clipboard delay stores no value

<!-- rule: D-094 -->

- **WHEN** The remote clipboard delay is set to "same as local"
- **THEN** Nothing is stored for remote and the local value is used.

### Requirement: Remote desktop windows are recognised by a list of names

Handy SHALL treat a target as a remote desktop window when its program, window class or field class contains one of the user's "Remote match strings", in capitals or not, and the user SHALL be able to change that list freely.

#### Scenario: The list starts with msrdc, mstsc and Citrix

<!-- rule: D-037 -->

- **WHEN** The list of remote names was never changed
- **THEN** The list starts with msrdc, mstsc and Citrix.

#### Scenario: A slot in a remote window carries the mark "Remote"

<!-- rule: G-312 -->

- **WHEN** a slot points at a remote desktop window
- **THEN** It carries the mark "Remote ✓", and the remote values of the waits are used for it.

#### Scenario: An empty list or blank words make no window remote

<!-- rule: D-038 -->

- **WHEN** The list of remote names is empty or holds blank words
- **THEN** No window counts as remote because of them.
- **NEVER** Every window treated as remote.

#### Scenario: A list that was emptied stays empty after a restart

<!-- rule: G-534 -->

- **WHEN** every remote name was removed
- **THEN** The list is empty and stays empty after a restart, so every window counts as local.

#### Scenario: A name is added with Enter or Add, without surrounding spaces

<!-- rule: K1-124 -->

- **WHEN** A name is typed in the list of remote programs and Enter or Add is pressed
- **THEN** It is saved at the end of the list without the spaces around it, and the field is empty for the next one.

#### Scenario: A click on a name removes only that name

<!-- rule: K1-125 -->

- **WHEN** A name in the list of remote programs is clicked
- **THEN** Only this name is taken out, at once and without a question; screen readers say 'remove' with the name; while the list is saved no other can be clicked.

#### Scenario: Empty names and names over 100 characters are not added

<!-- rule: G-315 -->

- **WHEN** an empty text or one over 100 characters is added to the remote names
- **THEN** It is not added.

#### Scenario: A name that is already there is refused with a message

<!-- rule: G-316 -->

- **WHEN** a name is added that is already in the list in other capitals
- **THEN** A message says so and the list is unchanged.

#### Scenario: Blank and double names are dropped when the list is stored

<!-- rule: D-354 -->

- **WHEN** The list of remote names is stored with blank or double words in it
- **THEN** They are dropped; names that differ only in capital letters A to Z count as double. An empty list is allowed and means no window is remote.

#### Scenario: The mark "Remote" follows a change of the list at once

<!-- rule: M2-025 -->

- **WHEN** The list of remote names is changed while the Jumper page is open
- **THEN** The mark "Remote" appears on or goes from the slots at once, as the new list says, without a slot being set again.
- **NEVER** A slot shows the mark of the old list.

### Requirement: Slots are remembered across restarts only if the user wants it

Places SHALL be written to disk only while "Remember slots across restarts" is on. Switching it off SHALL clear the stored places and delete the file that held them as soon as the system allows it, and window titles SHALL never be readable on disk.

#### Scenario: Remembering is off in a new installation

<!-- rule: K6-161 -->

- **WHEN** a fresh install
- **THEN** Remembered places are forgotten when Handy ends; keeping them has to be switched on.
- **NEVER** The places are written to disk without the user having asked for it.

#### Scenario: While it is off no place is written to disk

<!-- rule: D-309 -->

- **WHEN** "Remember slots across restarts" is off
- **THEN** No place is written to disk.
- **NEVER** Window titles or app names stored without consent.

#### Scenario: Switching it off removes all stored places

<!-- rule: D-448 -->

- **WHEN** "Remember slots across restarts" is switched off
- **THEN** All stored places and the hint file are removed.

#### Scenario: Window titles are kept only as a keyed hash

<!-- rule: D-449 -->

- **WHEN** Places are remembered
- **THEN** Window titles are kept only as a keyed hash, in the data folder in use.
- **NEVER** A window title readable on disk.

#### Scenario: Switching it on stores all slots as they are now

<!-- rule: Z1-046 -->

- **WHEN** "Remember slots" is switched on
- **THEN** All 11 slots are written as they are now, with app, window class, field class and mouse position; empty slots are written as empty.
- **NEVER** Only places that are set later are remembered.

#### Scenario: Switching it on also stores what tells two windows of one app apart

<!-- rule: Z1-043 -->

- **WHEN** "Remember slots" is switched on while slots are set
- **THEN** Each set slot also gets its window hint now, so two windows of one app can be told apart after the restart.

#### Scenario: Clearing a slot also removes its remembered place

<!-- rule: Z1-029 -->

- **WHEN** A slot is cleared while places are remembered
- **THEN** The remembered place and its hint are removed from disk too, also when its window was not found.
- **NEVER** The place is back after a restart.

#### Scenario: Setting or clearing a slot changes only its own window hint

<!-- rule: Z1-025 -->

- **WHEN** A slot is set again or cleared
- **THEN** Its old hint is replaced or removed; the hints of other slots stay.
- **NEVER** A new place is matched by the title of the old window.

#### Scenario: A start with the switch off leaves all slots empty

<!-- rule: Z1-047 -->

- **WHEN** Handy starts and "Remember slots" is off
- **THEN** No window is searched and all slots are empty.

#### Scenario: With the switch off an empty slot starts no window search

<!-- rule: Z1-034 -->

- **WHEN** A slot is empty and "Remember slots" is off
- **THEN** A jump or delivery does not search any window.
- **NEVER** A place from an earlier time comes back.

#### Scenario: With the switch off only places of this run are listed

<!-- rule: K5-078 -->

- **WHEN** the Jumper page, MCP or the command line asks for the places and "Remember slots across restarts" is off
- **THEN** Only places set in this run are given; with the switch on, a place set now comes before the stored one of the same slot.
- **NEVER** Old places come back that the user has switched off, or a new place is shown with the name of the old window.

#### Scenario: A place is not stored when the switch goes off at the same moment

<!-- rule: D-447 -->

- **WHEN** "Remember slots across restarts" is switched off while a place is being stored
- **THEN** The place is not stored.
- **NEVER** A place back on disk after the user said no.

#### Scenario: Quick on and off leaves nothing on disk

<!-- rule: Z1-045 -->

- **WHEN** "Remember slots" is switched on and off again quickly
- **THEN** If it is off at the moment of writing, nothing is stored.
- **NEVER** Places on disk although the switch is off.

#### Scenario: Two changes of the switch are carried out one after the other

<!-- rule: Z1-112 -->

- **WHEN** "Remember slots" is switched on and off at the same time (page and another client)
- **THEN** One switch is done completely before the other starts.
- **NEVER** Off is shown but places are stored.

#### Scenario: A missing or locked hint file does not stop switching off

<!-- rule: Z1-050 -->

- **WHEN** "Remember slots" is switched off and there is no hint file, or it cannot be deleted
- **THEN** Switching off still works; a file that cannot be deleted is named in the log.
- **NEVER** The switch stays on because of the file.

#### Scenario: Without a data folder a slot still works until Handy closes

<!-- rule: Z1-023 -->

- **WHEN** There is no data folder when a place should be remembered
- **THEN** Storing the place counts as failed; the slot itself works until Handy closes.

### Requirement: Remembered places find their windows again

After a restart Handy SHALL look for the window of each remembered place among the open windows by program, window class and title. For a delivery it SHALL never guess between several windows that fit, and a place for which no window was found since the start SHALL stay remembered.

#### Scenario: Remembered places are looked for at the start and again when used

<!-- rule: D-395 -->

- **WHEN** Handy starts with remembered places
- **THEN** They are looked for among the open windows once, and later again when used.
- **NEVER** Saved places are dropped at every start.

#### Scenario: A place without a window stays stored and is shown as not found

<!-- rule: D-314 -->

- **WHEN** A stored place finds no window after a restart
- **THEN** It stays stored and is shown as not found.
- **NEVER** The place deleted.

#### Scenario: A place whose app is not open yet is searched again at the next use

<!-- rule: Z1-035 -->

- **WHEN** A slot with a remembered place is used and its window has not been found since Handy started
- **THEN** The use fails as "not set", the place stays remembered and is searched again at the next use.

#### Scenario: The only window that fits is taken even with another title

<!-- rule: Z1-036 -->

- **WHEN** Exactly one open window fits a remembered place
- **THEN** It is taken, also when its title is another one than before.

#### Scenario: Among several windows the one with the saved title is taken

<!-- rule: Z1-037 -->

- **WHEN** Several open windows fit a remembered place
- **THEN** The one whose title now is the same as when the place was saved is taken, if it is the only one.
- **NEVER** A window with another title is taken as sure.

#### Scenario: Several windows that fit leave the slot unresolved at the start

<!-- rule: Z1-048 -->

- **WHEN** At the start several windows fit a remembered place and the saved title does not single one out
- **THEN** The slot stays unresolved and is shown as not found.
- **NEVER** The top window is taken without the user seeing it.

#### Scenario: The search looks at all windows before it decides

<!-- rule: Z1-033 -->

- **WHEN** The first window that fits a remembered place is found
- **THEN** The search goes on through all windows, so two windows that fit are seen as two.
- **NEVER** The first one is taken as if it were the only one.

#### Scenario: The program name must match, in capitals or not

<!-- rule: Z1-032 -->

- **WHEN** A window of the right class is found
- **THEN** It fits only if its program has the saved name; upper and lower case do not matter.
- **NEVER** A window of another program with the same class.

#### Scenario: The window class must match exactly

<!-- rule: Z1-031 -->

- **WHEN** A remembered place is searched
- **THEN** Only windows with exactly the saved window class are considered.

#### Scenario: Hidden windows are left out

<!-- rule: Z1-030 -->

- **WHEN** A remembered place is searched among the open windows
- **THEN** Hidden windows are left out.
- **NEVER** A hidden helper window of the same app takes the place.

#### Scenario: A place without a field of its own points to the window again

<!-- rule: Z1-038 -->

- **WHEN** The remembered place was the window itself, without a field of its own
- **THEN** The window itself is the target again.

#### Scenario: A field in a process of its own keeps that process for later checks

<!-- rule: Z1-040 -->

- **WHEN** The field found again belongs to another process than the window (WebView2, Teams)
- **THEN** The process of the field itself is kept for the later checks.
- **NEVER** The jump is refused as "replaced by another".

#### Scenario: A window that closes while it is found leaves the slot as stored

<!-- rule: K5-079 -->

- **WHEN** a stored place matches one open window, but that window closes at this very moment
- **THEN** The slot stays as stored and can be found again later; nothing is restored.
- **NEVER** The slot is tied to a window that is gone and a delivery goes nowhere.

#### Scenario: An open Jumper page is told once that places were found

<!-- rule: Z1-049 -->

- **WHEN** At least one remembered place was found at the start
- **THEN** An open Jumper page is told the new state once.

#### Scenario: A window without a title is remembered without a hint

<!-- rule: Z1-024 -->

- **WHEN** The window of a new place has no title
- **THEN** The place is remembered without a hint; if later several windows fit it, a delivery does not guess.
- **NEVER** The place is not remembered at all, or the empty title counts as a match.

#### Scenario: A hint that belongs to another place is not used

<!-- rule: D-311 -->

- **WHEN** A hint belongs to another place than the one stored in the slot
- **THEN** It is not used.
- **NEVER** Text sent to a wrong window.

#### Scenario: A place is not stored when its hint cannot be written

<!-- rule: D-313 -->

- **WHEN** The file with the window hints cannot be written or put in place
- **THEN** The write counts as failed and the place is not stored without its hint.
- **NEVER** A new place is stored with the hint of the old one, or can match a wrong window.

#### Scenario: The hint file is replaced as a whole

<!-- rule: Z1-021 -->

- **WHEN** The window hints are written and Handy or the PC stops in the middle
- **THEN** The old hint file is still whole, because a new file is written first and then renamed.
- **NEVER** A half hint file.

#### Scenario: A hint file in another format is ignored

<!-- rule: D-310 -->

- **WHEN** jumper_slot_hints.json has another format version
- **THEN** It is ignored.
- **NEVER** Wrong windows matched.

### Requirement: Every slot decides for itself whether it saves the mouse position

Saving the mouse position SHALL be off until the user switches it on for a slot, and the switch and the position mode of one slot SHALL never change those of another.

#### Scenario: In a new installation a jump leaves the pointer where it is

<!-- rule: K6-163 -->

- **WHEN** a fresh install; a jump goes to a remembered place
- **THEN** The mouse pointer stays where it is; saving and restoring its position has to be switched on for each place.
- **NEVER** The pointer moves on its own.

#### Scenario: A slot with the switch off stores no mouse position

<!-- rule: Z1-068 -->

- **WHEN** A slot is set by shortcut, by the page, by the guided setup or by a finish action, or it is tracked, and "Save mouse position" is off for it
- **THEN** No mouse position is stored and a jump leaves the pointer where it is.
- **NEVER** The pointer moves at the next jump, or the slot takes the choice of another slot or flow.

#### Scenario: A slot follows the window or keeps the exact screen pixel

<!-- rule: Z3-102 -->

- **WHEN** The mouse position mode of a slot is chosen
- **THEN** "AppRelative" (same spot in the window) and "ScreenAbsolute" (same pixel on the screen) are stored for that slot.
- **NEVER** The two are swapped.

#### Scenario: The position mode is locked while the switch is off

<!-- rule: G-314 -->

- **WHEN** a slot does not save the mouse position
- **THEN** Its position mode is visible but cannot be changed.

#### Scenario: The position mode is unlocked as soon as the switch is on

<!-- rule: Z1-211 -->

- **WHEN** "Save mouse position" of a slot was changed
- **THEN** The page reads the settings again, so the position mode under it can be used or is greyed out at once.

#### Scenario: A refused change of the switch is explained and undone

<!-- rule: Z1-210 -->

- **WHEN** "Save mouse position" is changed and the app refuses it
- **THEN** The reason is shown and the switch keeps its old state.
- **NEVER** The switch shows a state that was not saved.

#### Scenario: A refused change of the mode is explained and undone

<!-- rule: Z1-212 -->

- **WHEN** The position mode of a slot is changed and the app refuses it
- **THEN** The reason is shown and the old mode stays in the list; if it works, the page reads the settings again.

#### Scenario: A slot without a stored value is shown as off

<!-- rule: Z1-209 -->

- **WHEN** The stored list has no entry for a slot, or the settings are not loaded yet
- **THEN** "Save mouse position" of that slot is shown as off.

#### Scenario: A missing entry in the stored list counts as off

<!-- rule: F-054 -->

- **WHEN** The cursor option of a slot is asked, also for a short or old list
- **THEN** Each slot answers for itself; a missing entry is off.
- **NEVER** A panic or a neighbour's value.

#### Scenario: A missing mode counts as "follows the window"

<!-- rule: Z1-001 -->

- **WHEN** The mouse position mode of a slot is asked and the stored list is short, empty or has no such slot
- **THEN** The answer is AppRelative (follows the window); each slot uses only its own entry.
- **NEVER** A crash or the mode of a neighbour slot.

#### Scenario: A list that is too short is filled with "off"

<!-- rule: Z3-100 -->

- **WHEN** The stored list of slots is shorter than 11 (older settings) and one slot is switched
- **THEN** Missing slots are filled with "off" and the chosen one is set.
- **NEVER** The program ends, or other slots switch on.

#### Scenario: Changing one slot keeps the old common mode for all others

<!-- rule: Z3-104 -->

- **WHEN** Settings from before the per-slot mode are used and one slot's mode is changed
- **THEN** All other slots get the one mode the user had chosen for all.
- **NEVER** They fall back to the built-in default.

#### Scenario: The switch of a slot that does not exist is refused

<!-- rule: Z3-099 -->

- **WHEN** Save mouse position is switched for a slot number of 11 or more
- **THEN** An error is returned before anything is saved.
- **NEVER** The program ends on an index error, or half of a change is stored.

#### Scenario: The mode of a slot that does not exist is refused

<!-- rule: Z3-101 -->

- **WHEN** The mouse position mode is set for a slot number of 11 or more
- **THEN** An error is returned and nothing is saved.

#### Scenario: An unknown mode is refused and the old one stays

<!-- rule: Z3-103 -->

- **WHEN** An unknown mouse position mode is sent
- **THEN** An error is returned and the old mode stays.

### Requirement: The mouse position is saved so that it fits a moved window

When a slot saves the mouse position, Handy SHALL store it both as a screen position and, where it can, as a position inside the window, and SHALL never fail to set the slot because of the pointer.

#### Scenario: The position is kept as a share of the inner size of the window

<!-- rule: Z1-053 -->

- **WHEN** The mouse position is saved for a slot
- **THEN** It is kept as a share of the inner width and height of the window (middle = 0.5), so it fits after the window was resized.
- **NEVER** A distance in pixels from the corner.

#### Scenario: It is measured from the inside of the top window

<!-- rule: Z1-061 -->

- **WHEN** A mouse position is saved relative to the window
- **THEN** It is measured from the inside of the top window (without title bar and frame), not from the field.

#### Scenario: The screen position is always kept as well

<!-- rule: Z1-059 -->

- **WHEN** The pointer position is saved
- **THEN** The screen pixel is always kept; the position inside the window only if it could be read.

#### Scenario: Tracking saves the pointer position of the delivery

<!-- rule: Z1-080 -->

- **WHEN** A delivery is tracked into a slot that saves the mouse position
- **THEN** The pointer position of this moment is saved, relative to the window that got the text.
- **NEVER** The position of the old slot content is copied.

#### Scenario: For a minimised window only the screen position is saved

<!-- rule: Z1-051 -->

- **WHEN** The mouse position is saved while the window has no inner area (minimized)
- **THEN** Only the screen position is saved.
- **NEVER** A division by zero or a nonsense position.

#### Scenario: Without a readable pointer the slot is saved without a position

<!-- rule: Z1-058 -->

- **WHEN** Windows does not tell the pointer position (locked or remote screen)
- **THEN** The place is saved without a mouse position.
- **NEVER** Setting the slot fails.

#### Scenario: Large distances between several monitors are handled correctly

<!-- rule: Z1-052 -->

- **WHEN** The pointer and the window are very far apart on several monitors
- **THEN** The position inside the window is still right.
- **NEVER** A number overflow.

### Requirement: The pointer returns to a visible place that makes sense

At a jump or after a delivery Handy SHALL put the pointer back in the way that was chosen for the slot when it was set, SHALL keep it on a monitor that is connected, and SHALL let the jump or delivery count even if the pointer cannot be moved.

#### Scenario: The pointer follows a window that was moved or resized

<!-- rule: H3-003 -->

- **WHEN** A slot was set while its mode was to follow the window, and its window was moved or resized since then
- **THEN** The pointer goes to the same relative spot inside the window as it is now.
- **NEVER** The pointer lands where the window used to be.

#### Scenario: "Screen-absolute" always goes to the saved pixel

<!-- rule: Z1-055 -->

- **WHEN** The slot was set while its mode was "Screen-absolute"
- **THEN** The pointer goes to the saved screen pixel, even when a position inside the window is known.

#### Scenario: The exact screen position is the fallback

<!-- rule: H3-004 -->

- **WHEN** The mode is "Screen-absolute (exact coordinates)", or the position inside the window could not be read
- **THEN** The exact screen position from the time of saving is used.
- **NEVER** No pointer move without a word.

#### Scenario: A position with only one known axis is not used

<!-- rule: Z1-056 -->

- **WHEN** The slot follows the window but the position inside the window could not be read when it was saved
- **THEN** The saved screen pixel is used; one known axis is not enough.
- **NEVER** The pointer goes to the edge of the window.

#### Scenario: A position that cannot be worked out leads to the saved pixel

<!-- rule: Z1-064 -->

- **WHEN** The position inside the window cannot be worked out
- **THEN** The pointer goes to the saved screen pixel.
- **NEVER** The pointer stays or goes to 0,0.

#### Scenario: A window that is gone leads to the saved pixel

<!-- rule: Z1-062 -->

- **WHEN** The target window is gone when the pointer should be put back
- **THEN** The saved screen pixel is used.
- **NEVER** An error.

#### Scenario: A window without a usable size leads to the saved pixel

<!-- rule: Z1-054 -->

- **WHEN** A window reports an inner width or height of zero or less
- **THEN** The saved screen position is used; huge sizes are cut to the largest number.

#### Scenario: A monitor that is gone leads to the nearest one

<!-- rule: Z1-065 -->

- **WHEN** The monitor of the saved position was unplugged, or the point lies between two monitors
- **THEN** The pointer goes to the nearest point of the nearest monitor that is there now.
- **NEVER** The pointer is sent outside all screens.

#### Scenario: A point outside the monitor is moved to its edge

<!-- rule: Z1-057 -->

- **WHEN** A saved point lies outside the monitor
- **THEN** It is moved to the last visible pixel of that monitor; an empty monitor area gives its corner.
- **NEVER** The pointer one pixel outside, on the next monitor.

#### Scenario: The mouse position comes back with a place found after a restart

<!-- rule: Z1-041 -->

- **WHEN** A remembered place with a saved mouse position is found again after a restart
- **THEN** The mouse position comes back with it.

#### Scenario: Without scaling per monitor the pointer is left alone

<!-- rule: Z1-066 -->

- **WHEN** Windows runs Handy without scaling per monitor (version 2)
- **THEN** The pointer is not moved and the log says so once; jumps and deliveries go on.
- **NEVER** The pointer lands at a wrongly scaled spot.

#### Scenario: A refused pointer move does not fail the jump

<!-- rule: Z1-067 -->

- **WHEN** Windows refuses to move the pointer
- **THEN** The jump or delivery still counts as done.

### Requirement: The Jumper page shows the true state of every slot

The Jumper page SHALL show for every slot which app and field it points to, SHALL take over a place that is set or found while the page is open, and SHALL make plain when a remembered window has not been found.

#### Scenario: The page takes over a place that is set or found

<!-- rule: K5-124 -->

- **WHEN** the Jumper page is open and a place is set, replaced or found again
- **THEN** All eleven slots are read once when the page opens and then follow each 'anchor-changed' message.
- **NEVER** The page keeps showing a place that was replaced.

#### Scenario: A remembered place without a window is shown in red

<!-- rule: G-311 -->

- **WHEN** the window of a remembered place has not been found since Handy started
- **THEN** The slot is shown in red as saved with its window not found yet, and it can be cleared.
- **NEVER** It looks like a place that is ready to use.

### Requirement: On macOS and Linux the Jumper stays out of the way

The Jumper works on Windows only. On other systems Handy SHALL say so on the Jumper page, SHALL offer no setting that can do nothing there, and SHALL ignore stored slot actions.

#### Scenario: The Jumper page only says that it is for Windows

<!-- rule: G-310 -->

- **WHEN** the Jumper page is opened on macOS or Linux
- **THEN** It only says that the Jumper is for Windows.

#### Scenario: No slot actions are offered for the two flows

<!-- rule: G-305 -->

- **WHEN** the settings of Transcribe or Transcribe & Submit are opened on macOS or Linux
- **THEN** No action for a slot is shown there.

#### Scenario: "Track last output location" is not offered

<!-- rule: K5-136 -->

- **WHEN** the settings of Transcribe or Transcribe & Submit are opened on macOS or Linux
- **THEN** "Track last output location" is not shown.
- **NEVER** A switch that can do nothing there.

#### Scenario: The waits after a jump are not offered

<!-- rule: G-308 -->

- **WHEN** the settings of Transcribe or Transcribe & Submit are opened on macOS or Linux
- **THEN** The waits after a jump are not offered.

#### Scenario: A stored Set on finish does nothing

<!-- rule: Z1-108 -->

- **WHEN** On Linux or macOS an on-finish Set runs
- **THEN** Nothing is stored and nothing fails.

#### Scenario: A stored Clear on finish does nothing

<!-- rule: Z1-109 -->

- **WHEN** On Linux or macOS an on-finish Clear runs
- **THEN** Nothing changes and nothing fails.

### Requirement: Older Jumper settings are carried over once

When settings of an older version are loaded, Handy SHALL carry over slots, places and choices once, so that remembered places stay and the old choices go on working, and SHALL not repeat it after that.

#### Scenario: The carry-over runs once

<!-- rule: D-062 -->

- **WHEN** Settings from before jumper version 2 are loaded
- **THEN** The migration runs once and is marked done.
- **NEVER** It runs again and undoes later choices.

#### Scenario: A new installation needs no carry-over

<!-- rule: D-070 -->

- **WHEN** Fresh install
- **THEN** No jumper migration runs.
- **NEVER** A migration changes fresh defaults.

#### Scenario: The old single return choice becomes the choice of both flows

<!-- rule: D-063 -->

- **WHEN** The version 2 migration runs
- **THEN** The old single return-focus choice becomes the choice of each flow.

#### Scenario: The old return switch is read but no longer written

<!-- rule: D-021 -->

- **WHEN** Old settings hold the single return-focus switch
- **THEN** It is read for the migration only and no longer written.

#### Scenario: Tracking of one flow becomes common tracking into Hot 1

<!-- rule: D-327 -->

- **WHEN** Settings from before version 2 had tracking for one flow only
- **THEN** The common tracking switch is on if one of the two old switches was on, and tracking uses Hot 1.

#### Scenario: Common tracking becomes the tracking of both flows

<!-- rule: D-064 -->

- **WHEN** Settings with one common tracking switch are carried over (version 3)
- **THEN** The switch and its slot become the switch and the slot of both flows, Transcribe and Transcribe & Submit.
- **NEVER** Tracking that was on is off after the update.

#### Scenario: The old common mouse mode becomes the mode of every slot

<!-- rule: D-326 -->

- **WHEN** Settings from the time of one common mouse mode are loaded
- **THEN** They load, and every slot starts with the old common mode.
- **NEVER** All slots put back to the default mode.

#### Scenario: Lists of mouse switches get the right length

<!-- rule: D-066 -->

- **WHEN** The stored list of mouse-position switches is shorter or longer than the slot count
- **THEN** It is brought to the slot count; new slots start with the mouse position not saved.

#### Scenario: Lists of saved places get the right length and keep their places

<!-- rule: D-067 -->

- **WHEN** The stored list of saved places has another length
- **THEN** It is brought to the slot count and the existing places stay.
- **NEVER** Saved places lost by an update.

#### Scenario: Hot 2 moves from slot 5 to slot 10 with its place

<!-- rule: D-068 -->

- **WHEN** Settings from the time when Hot 2 was slot 5 are loaded
- **THEN** Hot 2 moves to slot 10 with its saved place, once.
- **NEVER** Slot 5 and Hot 2 mixed up.

#### Scenario: Slot 5 starts empty after Hot 2 has moved

<!-- rule: D-329 -->

- **WHEN** The version 4 migration runs
- **THEN** Slot 5 becomes an empty slot without the settings of the old Hot 2.

#### Scenario: Actions that pointed to the old Hot 2 point to the new one

<!-- rule: D-069 -->

- **WHEN** A flow rule pointed at the old Hot 2 number
- **THEN** It points at the new Hot 2 number after the migration.
- **NEVER** The flow delivers to slot 5.

#### Scenario: The window hint of Hot 2 moves with it

<!-- rule: D-312 -->

- **WHEN** The hint file is from the time when Hot 2 was slot 5
- **THEN** The hint of Hot 2 moves to slot 10.

#### Scenario: The old submit delay of 250 ms still loads

<!-- rule: D-033 -->

- **WHEN** Old settings hold the 250 ms step for the submit delay
- **THEN** It still loads and waits 250 ms.
- **NEVER** Settings file rejected for a retired step.

#### Scenario: The old paste delay of 250 ms still loads

<!-- rule: D-034 -->

- **WHEN** Old settings hold the 250 ms paste step
- **THEN** It still loads and waits 250 ms.
- **NEVER** Settings file rejected for a retired step.
