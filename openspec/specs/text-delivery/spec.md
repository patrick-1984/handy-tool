# text-delivery

## Purpose

How the text of a take reaches the user: pasting, typing or an own script, the submit key, the clipboard, Paste Last Transcription, the slower pace for remote sessions, and what happens when a delivery fails. "Rescued" means: put on the clipboard if the clipboard setting of the take allows it, otherwise kept in History. Remembered fields belong to jumper, changes to the words to transcript-shaping, typing of prepared text to keyboard-typer.

## Requirements

### Requirement: A finished take is delivered once, a cancelled one is not

When a take is finished and has a text, Handy SHALL hand it over for delivery once and by itself, on Windows without freezing its own windows. A nearly silent take that gave only a stock phrase such as "Thank you" is kept in History and not pasted. For a take that was cancelled in time or finished silently Handy SHALL deliver nothing.

#### Scenario: A cancel before the delivery begins stops it

<!-- rule: T-143 -->

- **WHEN** The user cancels while the finished take is still being transcribed or its delivery has not begun yet
- **THEN** Nothing is pasted and no submit key is pressed; a cancel that comes once the delivery has begun, its short waits included, no longer stops the paste.
- **NEVER** A take that was cancelled before its delivery began is still pasted.

#### Scenario: Windows: waiting for a slow target does not freeze Handy

<!-- rule: T-145 -->

- **WHEN** A take is delivered on Windows
- **THEN** The waits and the paste run beside the user interface, so all windows of Handy stay usable.
- **NEVER** A delay for a remote window freezes every window of Handy.

#### Scenario: macOS and Linux: keystrokes come from the main thread

<!-- rule: P-349 -->

- **WHEN** A take is delivered on macOS or Linux
- **THEN** The paste and every keystroke run on the main thread of the app; only Windows uses a separate thread.
- **NEVER** The key interface of macOS is called from another thread and ends the app.

### Requirement: Text and keys never go into the wrong window

Handy SHALL deliver into the window that is in front when the delivery begins, or into the window of the slot. On Windows, when Windows named that window, Handy SHALL check directly before each paste key, typed part and submit key that it is still in front, and SHALL stop when it is not. A paste through an external script is checked only before the script starts, and only in a delivery to a slot.

#### Scenario: Without a slot the text goes to the window in front

<!-- rule: Z1-110 -->

- **WHEN** A take has no slot as its target
- **THEN** The text goes to the window that is in front when the delivery begins; on Windows a helper window of Handy, such as the recording pill, is refused instead.
- **NEVER** A slot set earlier gets the text.

#### Scenario: Windows: every keystroke needs the window that was in front at the start

<!-- rule: F-011 -->

- **WHEN** On Windows a take without a slot is delivered, and the window in front was noted when the delivery began
- **THEN** Directly before the paste keys, every typed piece and the submit key Handy looks whether that same window is still in front, and sends them only when it is.
- **NEVER** Text or Enter is sent although this look found another window in front.

#### Scenario: Focus changes just before the paste chord: nothing is pasted

<!-- rule: F-020 -->

- **WHEN** on Windows the window in front was noted, and another window is in front when Handy looks once more directly before the paste keys
- **THEN** The paste keys are not sent and the delivery ends as "focus changed".
- **NEVER** The paste keys are sent although another window was found in front.

#### Scenario: Focus changes while text is being typed: typing stops

<!-- rule: F-045 -->

- **WHEN** on Windows text is typed in pieces into a window that Handy noted at the start, and another window comes to the front in the middle
- **THEN** Typing stops before the next piece; only a piece that is already being sent can still arrive.
- **NEVER** A further piece is typed into the new window.

#### Scenario: The window is checked after the pause, directly before the keys

<!-- rule: Z2-180 -->

- **WHEN** On Windows the front window changed during the pause between two typed pieces
- **THEN** The check comes after the pause, directly before the keys, and the piece is not sent.
- **NEVER** One more piece goes into the wrong window.

#### Scenario: A window that cannot be read does not block typing

<!-- rule: Z1-013 -->

- **WHEN** On Windows text is typed in pieces into the window in front, without a slot
- **THEN** The window noted at the start is compared before each piece; if none could be read at the start there is nothing to compare and typing goes on.
- **NEVER** Every delivery is blocked because Windows did not name the window.

#### Scenario: Typing into a slot stops at once when the field changes

<!-- rule: Z5-287 -->

- **WHEN** text is typed into a slot's target and the target changes
- **THEN** The next piece is stopped at once, without waiting whether it comes back.
- **NEVER** Typing goes on after a wait into another field.

#### Scenario: After a jump the target is checked once more before the paste

<!-- rule: F-044 -->

- **WHEN** The wait after a jump to a slot is over and the text is about to be pasted or typed
- **THEN** The target is checked once more; if its window is no longer in front, or Windows reports another field in focus, nothing is sent.
- **NEVER** Handy pastes although Windows reports another window in front or another field in focus.

#### Scenario: No window noted: the delivery is not blocked

<!-- rule: F-012 -->

- **WHEN** The window in front could not be noted when the delivery began, as always on macOS and Linux
- **THEN** The delivery goes on without this check.
- **NEVER** A system that cannot name the window in front blocks every paste.

#### Scenario: The pill and the live text box never receive the text

<!-- rule: F-041 -->

- **WHEN** On Windows a take without a slot is delivered while the recording pill, the live text box or another helper window of Handy is in front
- **THEN** Nothing is typed or pasted into it; the delivery fails, the text is rescued and the message says why.
- **NEVER** The text disappears into the pill.

#### Scenario: Dictating into the main window of Handy works

<!-- rule: Z2-257 -->

- **WHEN** Handy starts on Windows
- **THEN** It notes its main window, so text can be dictated into it (as on "Try it" of the first setup) while the pill and the other helper windows are refused.
- **NEVER** A dictation into the main window of Handy is refused.

#### Scenario: Windows of other programs are never taken for helper windows

<!-- rule: Z2-258 -->

- **WHEN** On Windows the window in front belongs to another program, or has just closed
- **THEN** It never counts as a helper window of Handy.
- **NEVER** A paste into a normal program is refused.

#### Scenario: macOS and Linux: a slot from Windows settings is ignored

<!-- rule: Z1-111 -->

- **WHEN** On Linux or macOS a take has a slot as its target (settings from a Windows PC)
- **THEN** The text is pasted normally into the window in front.
- **NEVER** The delivery fails or the text is lost.

### Requirement: A failed delivery never loses the text

When the delivery of a take fails, Handy SHALL keep the text within reach: on the clipboard if the clipboard setting of that take allows it and the clipboard can be written, otherwise in History and with Paste Last Transcription. Unless the take was cancelled meanwhile, its main window SHALL show for 8 seconds what failed and where the text is.

#### Scenario: "Copy to Clipboard": the text of a failed paste goes on the clipboard

<!-- rule: T-147 -->

- **WHEN** The delivery of a take that was not cancelled fails and its clipboard setting is "Copy to Clipboard"
- **THEN** Handy puts the text on the clipboard, ready to be pasted by hand; if the clipboard cannot be written, the message points to History and Paste Last Transcription instead.
- **NEVER** The message says that the text is on the clipboard although it could not be put there.

#### Scenario: "Don't Modify Clipboard": the text is kept in History only

<!-- rule: F-003 -->

- **WHEN** The delivery of a take fails and its clipboard setting is "Don't Modify Clipboard"
- **THEN** The text is not left on the clipboard; it is in History and Paste Last Transcription pastes it.
- **NEVER** The transcript stays on the clipboard against the setting.

#### Scenario: The user is told about a failed paste and where the text is

<!-- rule: T-148 -->

- **WHEN** The paste of a take fails and the take was not cancelled meanwhile
- **THEN** The main window shows an error with the reason and says whether the text is on the clipboard.
- **NEVER** A take ends without its text and without a word.

#### Scenario: "On your clipboard" is said only when it is true

<!-- rule: G-008 -->

- **WHEN** a paste failure reports that the text was left on the clipboard
- **THEN** The warning says the text is on the clipboard; otherwise it only says how to recover it.
- **NEVER** The user is told to press Ctrl+V when the clipboard does not hold the text.

#### Scenario: The message names the Paste Last shortcut

<!-- rule: G-006 -->

- **WHEN** A dictation could not be pasted, its text was not left on the clipboard and Paste Last Transcription has a shortcut
- **THEN** The message names that shortcut as the way to get the text back.
- **NEVER** A shortcut that is not set is named.

#### Scenario: Without a Paste Last shortcut the message points to History

<!-- rule: G-007 -->

- **WHEN** A dictation could not be pasted, its text was not left on the clipboard and Paste Last Transcription has no shortcut
- **THEN** The message points to History instead.
- **NEVER** The message names an empty key.

#### Scenario: The clipboard cannot be written either: the message does not claim it

<!-- rule: Z5-286 -->

- **WHEN** A delivery failed, the text should go on the clipboard and the clipboard cannot be written either
- **THEN** The user is told that the text is in History (clipboard state "failed").
- **NEVER** The message says that the text can be pasted from the clipboard.

#### Scenario: The event "paste-failed" says what happened

<!-- rule: F-081 -->

- **WHEN** An ordinary paste fails
- **THEN** The main window gets the event "paste-failed" with the reason ("error"), whether the text is on the clipboard ("parked") and the state of the clipboard ("clipboard").
- **NEVER** The window has to guess where the text is.

#### Scenario: The clipboard state is one of three fixed words

<!-- rule: F-005 -->

- **WHEN** An event about a failed delivery names the state of the clipboard
- **THEN** The word is "parked" (the text is on it), "withheld" (left alone because of the setting) or "failed" (it could not be written).
- **NEVER** A renamed word makes the message claim the wrong state.

#### Scenario: A rescue that fails does not cancel the return of the old clipboard

<!-- rule: F-002 -->

- **WHEN** The text of a failed delivery is put on the clipboard
- **THEN** It is written first; only when that worked is a return of the old clipboard that is still waiting called off.
- **NEVER** A failed rescue also keeps the old clipboard from coming back.

#### Scenario: No keyboard control: the delivery fails before any window moves

<!-- rule: F-037 -->

- **WHEN** Keyboard control never started and a take should be delivered
- **THEN** The delivery fails before any window is brought to the front, and the text is rescued.
- **NEVER** A jump to another window without a paste.

#### Scenario: Typing stopped halfway: the message says that a part may be there

<!-- rule: F-046 -->

- **WHEN** Typing stops after a part of the text was already sent
- **THEN** The message says that a part of the text may already be in the target.
- **NEVER** It says that nothing was typed.

#### Scenario: The app cannot start the paste: the text is rescued

<!-- rule: F-082 -->

- **WHEN** On macOS or Linux the delivery cannot be handed to the main thread of the app
- **THEN** The text is rescued as after a failed paste.
- **NEVER** The take ends without a word.

### Requirement: Each way of delivering does what its name says

Handy SHALL deliver text by the paste method that is set: over the clipboard with exactly the chosen keys, by typing without touching the clipboard, by an own script on Linux, or not at all.

#### Scenario: Fresh install: Linux types, Windows and macOS paste

<!-- rule: P-340 -->

- **WHEN** Handy is installed fresh and a normal or push-to-talk take is delivered
- **THEN** On Linux the text is typed directly; on Windows it is pasted with Ctrl+V and on macOS with Cmd+V.
- **NEVER** Ctrl+V goes into a Linux terminal that does not paste with it.

#### Scenario: Paste methods send exactly the chosen keys

<!-- rule: K4-031 -->

- **WHEN** The paste method is Ctrl+V (Cmd+V on macOS), Ctrl+Shift+V or Shift+Insert
- **THEN** The text goes on the clipboard, exactly these keys are sent after the set paste delay, and the old clipboard comes back later unless "Copy to Clipboard" is chosen.
- **NEVER** Other keys than the chosen ones are sent.

#### Scenario: "Direct" types and never touches the clipboard

<!-- rule: K4-030 -->

- **WHEN** The paste method is "Direct", on any system
- **THEN** The text is typed as keys; it goes on the clipboard only when "Copy to Clipboard" is chosen as well.
- **NEVER** With "Don't Modify Clipboard" the typed text can be read on the clipboard by other programs or is copied to a remote PC.

#### Scenario: "None" pastes and types nothing

<!-- rule: K4-029 -->

- **WHEN** The paste method is "None"
- **THEN** Nothing is pasted or typed; the text is in History, and on the clipboard only with "Copy to Clipboard".
- **NEVER** Text appears in the front window of a user who switched pasting off.

#### Scenario: "None" does not bring a slot to the front either

<!-- rule: F-038 -->

- **WHEN** The paste method is "None" and the take was meant for a slot of the Jumper
- **THEN** No window is brought to the front.
- **NEVER** The user is moved to another window in which nothing appears.

#### Scenario: 60 ms between the clipboard and the paste keys

<!-- rule: Z4-020 -->

- **WHEN** Fresh install; a take is pasted
- **THEN** Handy waits 60 ms between putting the text on the clipboard and pressing the paste keys.
- **NEVER** The old clipboard is pasted because the keys came too early.

#### Scenario: The Debug page shows the paste delay in use

<!-- rule: K6-022 -->

- **WHEN** The Debug page is opened and the paste delay was never changed
- **THEN** The slider Paste Delay stands at 60 ms, on a scale from 10 to 200 ms in steps of 10, with the number and "ms" beside it.

### Requirement: Each kind of take has its own paste method

Normal takes, push-to-talk, Transcribe & Submit and Paste Last Transcription SHALL each have a paste method of their own; changing one SHALL be saved at once and leave the others alone.

#### Scenario: Method for normal takes: every known word is stored as itself

<!-- rule: Z3-062 -->

- **WHEN** The paste method for normal takes is chosen
- **THEN** "ctrl_v", "direct", "none", "shift_insert", "ctrl_shift_v" and "external_script" are stored as that method and saved at once.
- **NEVER** Another way of pasting is stored.

#### Scenario: Changing normal takes leaves the other three alone

<!-- rule: Z3-063 -->

- **WHEN** The paste method for normal takes is changed
- **THEN** Only this setting changes; push-to-talk, Submit and Paste last keep their own method.
- **NEVER** One choice changes all four.

#### Scenario: Method for push-to-talk: every known word is stored as itself

<!-- rule: Z3-065 -->

- **WHEN** The paste method for push-to-talk is chosen
- **THEN** "ctrl_v", "direct", "none", "shift_insert", "ctrl_shift_v" and "external_script" are stored as that method and saved at once.
- **NEVER** Another way of pasting is stored.

#### Scenario: Changing push-to-talk leaves normal takes alone

<!-- rule: Z3-066 -->

- **WHEN** The push-to-talk paste method is changed
- **THEN** Only push-to-talk changes.
- **NEVER** Normal takes change too.

#### Scenario: A push-to-talk take is delivered by the push-to-talk method

<!-- rule: F-035 -->

- **WHEN** A take was made with push-to-talk and not ended with Transcribe & Submit
- **THEN** The paste method for push-to-talk is used.
- **NEVER** The method for normal takes is used.

#### Scenario: Method for Transcribe & Submit: every known word is stored as itself

<!-- rule: Z3-074 -->

- **WHEN** The paste method of Transcribe & Submit is chosen
- **THEN** "ctrl_v", "direct", "none", "shift_insert", "ctrl_shift_v" and "external_script" are stored as that method and saved at once.
- **NEVER** Another way of pasting is stored.

#### Scenario: Changing Submit leaves normal takes alone

<!-- rule: Z3-075 -->

- **WHEN** The Submit paste method is changed
- **THEN** Only takes ended with Transcribe & Submit use it.
- **NEVER** Normal takes change too.

#### Scenario: An unknown word for Submit becomes Ctrl+V

<!-- rule: Z3-076 -->

- **WHEN** An unknown Submit paste method is sent
- **THEN** A warning is logged and Ctrl+V is stored, the default of this setting on every system.

#### Scenario: Method for Paste Last: every known word is stored as itself

<!-- rule: Z3-077 -->

- **WHEN** The paste method of Paste last transcription is chosen
- **THEN** "ctrl_v", "direct", "none", "shift_insert", "ctrl_shift_v" and "external_script" are stored as that method and saved at once.
- **NEVER** Another way of pasting is stored.

#### Scenario: Changing Paste Last leaves normal dictation alone

<!-- rule: Z7-299 -->

- **WHEN** The paste method of Paste Last Transcription is changed
- **THEN** Only Paste Last Transcription uses it; normal dictation keeps its own setting.
- **NEVER** Normal takes change too.

#### Scenario: An unknown word for Paste Last becomes Ctrl+V

<!-- rule: Z3-079 -->

- **WHEN** An unknown Paste last method is sent
- **THEN** A warning is logged and Ctrl+V is stored.

#### Scenario: Push-to-talk never set: the list shows the default of the system

<!-- rule: G-345 -->

- **WHEN** no paste method for push-to-talk was chosen
- **THEN** Linux shows typing, other systems Ctrl+V.

#### Scenario: Paste Last never set: the list shows Ctrl+V

<!-- rule: Z7-297 -->

- **WHEN** No paste method is stored for Paste Last Transcription
- **THEN** Ctrl+V (Cmd+V on macOS) is shown.

### Requirement: Only delivery methods that work on this system are offered

The lists SHALL offer only the paste methods made for this operating system and only the typing tools that are installed.

#### Scenario: Paste methods offered for normal takes on each system

<!-- rule: P-350 -->

- **WHEN** The list of paste methods for normal takes is opened
- **THEN** Ctrl+V (Cmd+V on macOS), Direct and None are there on every system; Ctrl+Shift+V and Shift+Insert only on Windows and Linux; External Script only on Linux.
- **NEVER** A method is offered that cannot work on this system.

#### Scenario: Push-to-talk offers the same methods as normal takes

<!-- rule: K2-163 -->

- **WHEN** the way of delivering text is chosen for push-to-talk
- **THEN** Paste with Ctrl+V (Cmd+V on macOS), typing and none are offered everywhere; Ctrl+Shift+V and Shift+Insert only on Windows and Linux, an own script only on Linux, as for normal takes.
- **NEVER** A way is offered that does not work on this system.

#### Scenario: Transcribe & Submit offers the same methods as normal takes

<!-- rule: K3-200 -->

- **WHEN** The paste methods of Transcribe & Submit are listed
- **THEN** They are the same as for normal takes on this system.
- **NEVER** A method is offered that does not exist on this system.

#### Scenario: Choosing External Script shows a field for its path

<!-- rule: G-343 -->

- **WHEN** On Linux External Script is chosen as the paste method for normal takes
- **THEN** A field for the path of the script appears under the list.
- **NEVER** The user cannot say which script to run.

#### Scenario: The typing tool is a choice on Linux only

<!-- rule: G-346 -->

- **WHEN** The Transcription page is opened
- **THEN** On Linux the choice of a typing tool is there when normal takes are typed (Direct); on Windows and macOS there is no such choice.
- **NEVER** Windows and macOS users see a setting that does nothing for them.

#### Scenario: Linux: only installed typing tools are listed, after Auto

<!-- rule: F-026 -->

- **WHEN** The list of typing tools is opened on Linux
- **THEN** "Auto" comes first, then only the tools that are installed.
- **NEVER** A tool is offered that is not installed.

#### Scenario: Linux: installed tools cannot be read, so only Auto is offered

<!-- rule: K4-135 -->

- **WHEN** On Linux the installed typing tools cannot be read
- **THEN** Auto is the only choice and the page works.
- **NEVER** A tool is offered that is not installed.

### Requirement: Each kind of take has its own clipboard rule

The user SHALL decide separately for normal takes, Transcribe & Submit and Paste Last Transcription whether the old clipboard comes back or the text stays on it; without a choice the old clipboard comes back.

#### Scenario: Fresh install: the clipboard is as it was before the take

<!-- rule: H6-013 -->

- **WHEN** Handy is installed fresh and text on the clipboard was copied before the take
- **THEN** After the paste the clipboard holds that text again, for normal takes, Transcribe & Submit and Paste Last Transcription alike.
- **NEVER** The user loses what was copied before.

#### Scenario: Which clipboard rule counts when several are set

<!-- rule: F-006 -->

- **WHEN** Transcribe & Submit, Paste Last Transcription and the normal setting each have a clipboard rule
- **THEN** A take ended with Transcribe & Submit uses the rule of Submit, a Paste Last its own, and everything else the normal one.
- **NEVER** A take follows the rule of another flow.

#### Scenario: The clipboard list has two choices, and keeping the clipboard is the default

<!-- rule: K2-173 -->

- **WHEN** the clipboard setting for normal takes is opened
- **THEN** There are two choices, keep the clipboard as it was and leave the text on it; the first is shown when nothing was chosen.
- **NEVER** The user loses what was on the clipboard without having chosen it.

#### Scenario: The choice under Transcribe counts for normal takes

<!-- rule: K6-014 -->

- **WHEN** The user picks "Don't Modify Clipboard" or "Copy to Clipboard" on the Transcription page, group Transcribe
- **THEN** clipboard_handling becomes "dont_modify" or "copy_to_clipboard"; it counts for every take that is not ended with Transcribe & Submit, push-to-talk included; Transcribe & Submit and Paste Last Transcription have their own; the row is there on every system.
- **NEVER** The choice changes what Transcribe & Submit leaves on the clipboard.

#### Scenario: Clipboard rule for normal takes: both words are stored as themselves

<!-- rule: Z3-070 -->

- **WHEN** Clipboard handling for normal takes is chosen
- **THEN** "dont_modify" (old clipboard comes back) and "copy_to_clipboard" (the text stays there) are stored and saved at once.
- **NEVER** The two are swapped.

#### Scenario: An unknown clipboard word for normal takes keeps the clipboard

<!-- rule: Z3-071 -->

- **WHEN** An unknown clipboard handling word is sent
- **THEN** A warning is logged and "dont_modify" is stored.
- **NEVER** The user's clipboard is overwritten.

#### Scenario: Clipboard rule for Submit: stored for Submit only

<!-- rule: Z3-109 -->

- **WHEN** Clipboard handling of Transcribe & Submit is chosen
- **THEN** "dont_modify" and "copy_to_clipboard" are stored for Submit only and saved at once.
- **NEVER** The two are swapped, or normal takes change.

#### Scenario: An unknown clipboard word for Submit keeps the clipboard

<!-- rule: Z3-110 -->

- **WHEN** An unknown Submit clipboard word is sent
- **THEN** A warning is logged and "dont_modify" is stored.
- **NEVER** The user's clipboard is overwritten.

#### Scenario: Clipboard rule for Paste Last: stored for Paste Last only

<!-- rule: Z3-080 -->

- **WHEN** The clipboard rule of Paste Last Transcription is chosen
- **THEN** "dont_modify" or "copy_to_clipboard" is stored for Paste Last Transcription only and saved at once.
- **NEVER** The two are swapped, or normal takes change.

#### Scenario: An unknown clipboard word for Paste Last keeps the clipboard

<!-- rule: Z3-081 -->

- **WHEN** An unknown Paste last clipboard word is sent
- **THEN** A warning is logged and "dont_modify" is stored.
- **NEVER** The user's clipboard is overwritten.

#### Scenario: Paste Last never set: "Don't Modify Clipboard" is shown

<!-- rule: Z7-298 -->

- **WHEN** No clipboard rule is stored for Paste Last Transcription
- **THEN** "Don't Modify Clipboard" is shown; the only other choice is "Copy to Clipboard".

### Requirement: The old clipboard comes back after a paste and nothing newer is overwritten

With "Don't Modify Clipboard" Handy SHALL put the text it found on the clipboard back shortly after the paste, and SHALL never overwrite something the user copied in the meantime.

#### Scenario: The old clipboard comes back 50 ms plus the set delay after the paste

<!-- rule: F-042 -->

- **WHEN** Text is pasted and the old clipboard must come back
- **THEN** It comes back 50 ms plus the chosen delay after the paste, without holding up the delivery.
- **NEVER** The old clipboard comes back at once, or the paste waits for it.

#### Scenario: "Copy to Clipboard": the text stays on it

<!-- rule: F-043 -->

- **WHEN** The clipboard setting of a take is "Copy to Clipboard"
- **THEN** The text stays on the clipboard and the old content does not come back.
- **NEVER** The text disappears from the clipboard after the paste.

#### Scenario: Something copied after the paste is left alone

<!-- rule: F-015 -->

- **WHEN** The old clipboard should come back, but the clipboard no longer holds the text of the take
- **THEN** It is left as it is.
- **NEVER** Something the user copied after the paste is overwritten.

#### Scenario: Two quick takes: the user's own clipboard comes back

<!-- rule: F-013 -->

- **WHEN** A second paste starts while the old clipboard has not come back after the first one yet
- **THEN** The second paste remembers the original clipboard of the user, not the text of the first take.
- **NEVER** The text of the first take becomes the "original" that comes back.

#### Scenario: Something copied between two pastes counts as the original

<!-- rule: F-014 -->

- **WHEN** The user copied something new between two pastes
- **THEN** The new copy is taken as the original to restore.
- **NEVER** An older clipboard comes back over it.

#### Scenario: A newer paste makes older restores void

<!-- rule: F-017 -->

- **WHEN** A newer paste has put its text on the clipboard before an older restore ran
- **THEN** Every older restore that is still waiting is void and does nothing.
- **NEVER** An older restore overwrites the newer text.

#### Scenario: A failed restore is tried three times in all

<!-- rule: F-016 -->

- **WHEN** Putting the old clipboard back fails
- **THEN** It is tried again after 60 ms and after another 150 ms, then Handy gives up and writes a warning to the log.
- **NEVER** Endless attempts.

#### Scenario: A clipboard held by another program is not overwritten

<!-- rule: F-024 -->

- **WHEN** Another program holds the clipboard when the old content should come back
- **THEN** This counts as a failed attempt and is tried again like any other one.
- **NEVER** Handy overwrites a clipboard that it could not read.

#### Scenario: The clipboard comes back even when the paste keys fail

<!-- rule: F-022 -->

- **WHEN** The paste keys cannot be sent after the text was put on the clipboard
- **THEN** The old clipboard still comes back after the set delay.
- **NEVER** The text stays on the clipboard for good.

#### Scenario: The log says when the old content of the clipboard cannot be put back

<!-- rule: K4-002 -->

- **WHEN** A picture or files are on the clipboard, which Handy cannot put back, and a text is pasted with "Don't Modify Clipboard"
- **THEN** The log has one warning that this content cannot be put back; with "Copy to Clipboard" there is no such warning.
- **NEVER** Such content is gone and the log has no trace of it.

#### Scenario: Wayland: a dictated text does not stay on the clipboard when nothing can be put back

<!-- rule: K4-014 -->

- **WHEN** On Wayland with wl-copy installed the clipboard held no text that could be put back, and a take is pasted with "Don't Modify Clipboard"
- **THEN** After the paste the dictated text is taken off the clipboard with wl-copy --clear; if this fails it counts as a failed restore and is tried again.
- **NEVER** The text stays on the clipboard for every program to read.

#### Scenario: The log line about a restore never holds the copied words

<!-- rule: K4-003 -->

- **WHEN** Debug logging is on and a return of the old clipboard is planned
- **THEN** The log line about it has the delay, the length of the transcript and the length of the old text (or "non-text").
- **NEVER** The line about the clipboard holds a word of the copied text, such as a password.

### Requirement: The wait before the old clipboard comes back can be set

The user SHALL be able to lengthen this wait for normal takes, for Transcribe & Submit and for remote windows; the chosen time SHALL be used exactly, on top of a basic 50 ms, also when it comes from an older version.

#### Scenario: Fresh install: no extra wait

<!-- rule: H6-012 -->

- **WHEN** Fresh install
- **THEN** No extra time is added before the old clipboard comes back.

#### Scenario: "Off" means no extra wait

<!-- rule: Z4-022 -->

- **WHEN** The clipboard restore delay is "Off (instant)" (stored as "none")
- **THEN** The old clipboard comes back after the basic 50 ms, with no extra wait.

#### Scenario: A delay from 100 to 1000 ms is waited exactly

<!-- rule: Z4-023 -->

- **WHEN** A clipboard restore delay between 100 and 1000 ms is chosen
- **THEN** Exactly that time is waited on top of the basic 50 ms: 100, 200, 250, 300, 400, 500, 600, 700, 800, 900 or 1000 ms.
- **NEVER** The wait is shorter than shown, so a remote program gets the old clipboard.

#### Scenario: 1.5 and 2 seconds are waited exactly

<!-- rule: Z4-024 -->

- **WHEN** The clipboard restore delay 1.5 s or 2 s is chosen
- **THEN** 1500 ms or 2000 ms are waited on top of the basic 50 ms.

#### Scenario: A remote window uses the remote delay, also in Submit

<!-- rule: F-008 -->

- **WHEN** On Windows the target is a remote session and a restore delay for remote desktops is set
- **THEN** The remote delay is used, also for Transcribe & Submit.
- **NEVER** The old clipboard is put back before the remote program has read the text.

#### Scenario: No remote delay set: remote windows use the delay of the take

<!-- rule: D-023 -->

- **WHEN** No restore delay for remote desktops is stored
- **THEN** Remote windows use the delay that the take has anyway: that of Transcribe & Submit for its takes, otherwise the normal one.
- **NEVER** A made-up remote value is shown as chosen.

#### Scenario: Remote delay never set: shown as "Not set", which is not "Off"

<!-- rule: K4-146 -->

- **WHEN** No restore delay for remote desktops was ever chosen
- **THEN** "Not set (use the delay above)" is shown, which is not the same as "Off (instant)"; an older stored value such as 2.5 s keeps its own name.
- **NEVER** The page says Off and the user believes that the clipboard comes back at once.

#### Scenario: Choosing "Not set" makes remote windows follow the normal delay

<!-- rule: G-361 -->

- **WHEN** "Not set (use the delay above)" is chosen as the restore delay for remote desktops
- **THEN** No remote delay is stored, so later changes of the normal delay count for remote windows too.
- **NEVER** The remote windows keep the value of the day the entry was chosen.

#### Scenario: The rows under Transcribe and Submit store separate delays

<!-- rule: K6-015 -->

- **WHEN** the user picks a Clipboard restore delay on the Transcription page
- **THEN** The row in the group Transcribe writes clipboard_restore_delay and the row in the group Transcribe & Submit writes submit_clipboard_restore_delay; neither changes the other; both are there on every system.
- **NEVER** A delay set for slow remote sessions lands on the wrong flow and the old clipboard is pasted.

#### Scenario: Each row shows its own stored delay

<!-- rule: K3-225 -->

- **WHEN** The delay before the old clipboard comes back is shown for normal takes or for Transcribe & Submit
- **THEN** Each shows its own stored value; "Off (instant)" when none is stored.
- **NEVER** A change for one also changes the other.

#### Scenario: Every offered delay is stored as exactly that delay

<!-- rule: Z3-082 -->

- **WHEN** A clipboard restore delay is chosen (normal, remote or Submit)
- **THEN** The words none, ms100, ms200, ms250, ms300 and on in hundreds to ms1000, ms1500 and ms2000 are stored as exactly that delay.
- **NEVER** A word stores a shorter delay, so a remote window gets the old clipboard.

#### Scenario: A delay that is no longer offered is still shown and kept

<!-- rule: K6-016 -->

- **WHEN** A stored delay is no longer on the list (250 ms, 2.5 s or 5 s from an older version or a restored backup)
- **THEN** The list shows this value as the chosen one and it stays in use until the user picks another.
- **NEVER** "Select an option" stands over a delay that is in use.

#### Scenario: Old settings with 2.5 or 5 seconds still load

<!-- rule: D-016 -->

- **WHEN** Settings of an older version hold the clipboard restore delay "ms2500" or "ms5000"
- **THEN** They load, and exactly 2500 or 5000 ms are waited on top of the basic 50 ms.
- **NEVER** The value is refused or changed.

#### Scenario: The old values are accepted when they are saved again

<!-- rule: D-017 -->

- **WHEN** The window sends the old value "ms2500" or "ms5000" back
- **THEN** It is stored unchanged, although it is no longer offered.
- **NEVER** It becomes "none" or another delay without a word.

### Requirement: The paste keys do not depend on a typed letter and reach slow programs

On Windows and macOS Handy SHALL press the paste keys by key and not by letter, and its own key sender SHALL hold Ctrl, Cmd or Shift long enough for a slow program to see the whole chord.

#### Scenario: Windows: Ctrl+V works on Russian, French and Dvorak layouts

<!-- rule: K3-191 -->

- **WHEN** Text is pasted with Ctrl+V on Windows with a Russian, French or Dvorak layout
- **THEN** The V key is sent by key and not by letter, so it pastes on every layout.
- **NEVER** Another shortcut of the target program runs.

#### Scenario: macOS: Cmd+V is sent by key position

<!-- rule: P-348 -->

- **WHEN** Text is pasted with the Cmd+V method on macOS
- **THEN** Cmd and the key at the place of V are pressed, whatever layout is set.
- **NEVER** Ctrl+V is sent on macOS.

#### Scenario: Ctrl+Shift+V is sent by key on Windows and macOS

<!-- rule: Z2-176 -->

- **WHEN** The paste method is Ctrl+Shift+V
- **THEN** Windows gets Ctrl+Shift with the V key and macOS Cmd+Shift with it, both by key and not by letter; Linux gets the letter v.
- **NEVER** On Windows another shortcut runs on a Russian, AZERTY or Dvorak layout.

#### Scenario: Ctrl or Cmd stays down for 100 ms after the V

<!-- rule: K3-192 -->

- **WHEN** Handy's own key sender (Windows, macOS, and Linux without a tool for it) pastes with Ctrl+V or Cmd+V
- **THEN** The modifier stays down for 100 ms after the V.
- **NEVER** A slow program sees a bare V and types "v".

#### Scenario: Both modifiers stay down for 100 ms after the V

<!-- rule: Z2-177 -->

- **WHEN** Handy's own key sender (Windows, macOS, and Linux without a tool for it) pastes with Ctrl+Shift+V
- **THEN** Both modifiers stay down for 100 ms after the V, then Shift and Ctrl are let go.
- **NEVER** A slow app sees a bare V.

### Requirement: Typed text arrives complete and in the right order

When Handy types text itself, that is without a Linux typing tool, it SHALL send it in small pieces with short pauses and turn line breaks and tabs into single key presses, so that slow and remote programs receive the text in order.

#### Scenario: Fresh install: pieces of 40 characters

<!-- rule: Z4-017 -->

- **WHEN** After a fresh install Handy itself types a take, without a Linux typing tool
- **THEN** The text goes out in pieces of 40 characters.
- **NEVER** The whole text in one burst, which loses characters over Remote Desktop.

#### Scenario: Fresh install: 15 ms between two pieces

<!-- rule: Z4-018 -->

- **WHEN** After a fresh install Handy itself types a take in pieces
- **THEN** There are 15 ms between two pieces; for a very long text (above about 26,000 characters) the pause gets shorter, so that all pauses together stay near 10 seconds.

#### Scenario: The pause stands only between two pieces

<!-- rule: Z2-179 -->

- **WHEN** Handy itself types a text in pieces
- **THEN** The pause is only between two pieces, not before the first or after the last; a pause of 0 sends them without a break.

#### Scenario: Piece size 0: no splitting

<!-- rule: Z2-181 -->

- **WHEN** The size of the typed pieces is set to 0 and Handy itself types a text
- **THEN** The text between two line breaks or tabs is sent in one piece.

#### Scenario: The text before a line break is typed first

<!-- rule: K3-193 -->

- **WHEN** Handy itself types a text with a line break
- **THEN** The text before it is typed first, then Return is pressed once at that place; both keep the pause between pieces and stop when the target is no longer in front.
- **NEVER** Lines in the wrong order, or the rest is typed into another window.

#### Scenario: Enter and Tab wait like a piece of text

<!-- rule: F-047 -->

- **WHEN** Handy itself types a text with line breaks or tabs
- **THEN** Each Enter or Tab waits the same pause as a piece of text.
- **NEVER** Two Enters at machine speed into a remote session.

#### Scenario: Every kind of line end gives exactly one Enter

<!-- rule: Z2-182 -->

- **WHEN** Handy itself types a text with Windows line ends (CR and LF) or a lone CR
- **THEN** Each of them gives exactly one Enter.
- **NEVER** A blank line appears after every line, or two lines run together.

#### Scenario: A tab in the text presses the Tab key

<!-- rule: X-030 -->

- **WHEN** Handy itself types a text that holds a tab
- **THEN** The Tab key is pressed at that place, after the text before it.

#### Scenario: A NUL character is left out, the rest is typed

<!-- rule: Z2-183 -->

- **WHEN** Handy itself types a text that holds a NUL character
- **THEN** It is left out and the rest is typed.
- **NEVER** The whole delivery fails.

#### Scenario: Pieces stop at 1000 characters and pauses at 500 ms

<!-- rule: M4-015 -->

- **WHEN** The settings file asks for typed pieces of more than 1000 characters or a pause of more than 500 ms between them
- **THEN** At most 1000 characters go out in one piece, and the pause between two pieces is at most 500 ms.
- **NEVER** Typing stands still for minutes because of one wrong number.

### Requirement: A submit key is pressed only when the user wants one, and after the text

After a plain dictation Handy SHALL press the submit key only when Auto Submit is on. Any submit key SHALL follow the text after a pause of at least 50 ms, plus the delay that is set for a remote target or for a jump to a slot. With the paste method Direct, a line break inside the text is typed as Enter, whether Auto Submit is on or off.

#### Scenario: Fresh install: no Enter after a plain dictation

<!-- rule: D-342 -->

- **WHEN** Fresh install
- **THEN** No Enter is sent after a plain dictation.
- **NEVER** A message sent without the user asking.

#### Scenario: Choosing a key switches Auto Submit on, "Off" switches it off

<!-- rule: G-319 -->

- **WHEN** A key or "Off" is chosen under Auto Submit
- **THEN** With "Off" no key is sent after a normal paste; any other choice switches Auto Submit on with that key.
- **NEVER** A key is sent although "Off" is chosen.

#### Scenario: The list shows "Off" while no key is sent

<!-- rule: K2-161 -->

- **WHEN** Auto Submit is off while a key is stored
- **THEN** The list shows "Off", not the stored key; with no key stored Enter is the one that is used when Auto Submit is switched on.
- **NEVER** The page says Enter although none is sent, or the other way round.

#### Scenario: The third key is named as on the user's keyboard

<!-- rule: K2-162 -->

- **WHEN** the list of keys after pasting is opened
- **THEN** The third key is called Cmd+Enter on macOS and Super+Enter elsewhere.
- **NEVER** A key is named that the keyboard does not have.

#### Scenario: Enter, Ctrl+Enter and Cmd+Enter are stored as themselves

<!-- rule: Z3-072 -->

- **WHEN** The auto-submit key is chosen
- **THEN** "enter", "ctrl_enter" and "cmd_enter" are stored as that key and saved at once.
- **NEVER** A chat message is sent with another key.

#### Scenario: An unknown key becomes Enter

<!-- rule: Z3-073 -->

- **WHEN** An unknown auto-submit key is sent
- **THEN** A warning is logged and Enter is stored.

#### Scenario: No Enter without any text

<!-- rule: F-032 -->

- **WHEN** The paste method of a take is "None", and Auto Submit is on or the take was ended with Transcribe & Submit
- **THEN** No submit key is pressed.
- **NEVER** Enter is pressed without any text.

#### Scenario: At least 50 ms between the text and the submit key

<!-- rule: H6-009 -->

- **WHEN** A submit key follows the text
- **THEN** It is pressed at the earliest 50 ms after the text, plus the extra wait for a jump, a remote window or typed text.
- **NEVER** The submit key follows the text without any pause.

#### Scenario: Typed text gets one more pause before the submit key

<!-- rule: F-007 -->

- **WHEN** The text is typed (Direct) and a submit key follows
- **THEN** An extra wait for the typed text is added before the key; paste chords get none.

#### Scenario: A remote window already in front gets the remote submit delay

<!-- rule: F-009 -->

- **WHEN** On Windows a take submits into a remote window that was already in front, so without a jump
- **THEN** The remote submit delay is waited before the submit key.
- **NEVER** Enter arrives in the remote session before the text.

#### Scenario: A local window already in front gets no extra wait

<!-- rule: F-010 -->

- **WHEN** A take submits into the local window that was already in front
- **THEN** No extra pacing delay is added.

#### Scenario: The window changed after the paste: no submit key

<!-- rule: F-049 -->

- **WHEN** On Windows the text went into a window that Windows had named, and another window is in front when the submit key is due
- **THEN** The submit key is not pressed, and the message says that the text was delivered but not sent.
- **NEVER** The submit key is pressed although Windows reports another window in front.

#### Scenario: After a jump the focus stays 100 ms on the target after the submit key

<!-- rule: F-001 -->

- **WHEN** A delivery jumped to a slot, pressed the submit key and will go back to the window the user came from
- **THEN** The focus stays on the target for at least 100 ms after the submit key.
- **NEVER** The focus leaves the target before the program has taken the key.

#### Scenario: Enter is pressed once, alone or with Ctrl or Cmd held

<!-- rule: M4-014 -->

- **WHEN** A submit key is chosen and the text has been put in
- **THEN** It is pressed exactly once: Enter alone, or Enter while Ctrl or Cmd (the Windows or Super key on other systems) is held; the held key is let go right after.

### Requirement: Transcribe & Submit sends one take and has its own settings

A take ended with Transcribe & Submit SHALL be delivered with the paste method, submit key and clipboard rule of Transcribe & Submit, for that one take only.

#### Scenario: Fresh install: paste with Ctrl+V, then Enter

<!-- rule: H6-014 -->

- **WHEN** Handy is installed fresh and Transcribe & Submit is used
- **THEN** The text is pasted with Ctrl+V (Cmd+V on macOS), then Enter is pressed.

#### Scenario: The submit choice is not carried over to the next plain take

<!-- rule: F-018 -->

- **WHEN** A take finished with Transcribe & Submit is delivered
- **THEN** The submit choice is used once and removed; the next plain take follows the Auto Submit setting again.
- **NEVER** The next plain take presses the submit key because of the earlier Transcribe & Submit.

#### Scenario: The submit choice belongs to the take that was stopped

<!-- rule: T-075 -->

- **WHEN** A take is ended with Transcribe & Submit
- **THEN** The choice to submit moves into this take at the moment it stops.
- **NEVER** A later take is submitted instead.

#### Scenario: The Submit settings count for one take only

<!-- rule: Z5-284 -->

- **WHEN** Transcribe & Submit finishes a take
- **THEN** Its paste method, submit key, clipboard choice and restore delay are set for this take only; a newer one replaces one not used yet.

#### Scenario: The submit key is saved for Transcribe & Submit only

<!-- rule: K3-201 -->

- **WHEN** The submit key of Transcribe & Submit is chosen: Enter, Ctrl+Enter or Super+Enter (Cmd+Enter on macOS)
- **THEN** It is saved for Transcribe & Submit only, and the Auto Submit key of normal takes stays; the list is blocked until it is saved.
- **NEVER** Normal takes send messages.

#### Scenario: The three submit keys are stored as themselves

<!-- rule: Z3-090 -->

- **WHEN** The key of Transcribe & Submit is chosen
- **THEN** "enter", "ctrl_enter" and "cmd_enter" are stored as that key and saved at once.
- **NEVER** The text is sent with another key.

#### Scenario: An unknown submit key becomes Enter

<!-- rule: Z3-092 -->

- **WHEN** An unknown Submit key is sent
- **THEN** A warning is logged and Enter is stored.

#### Scenario: Never set up: the options show what really happens

<!-- rule: K3-199 -->

- **WHEN** Transcribe & Submit was never set up
- **THEN** Its options show Ctrl+V and Enter, the same as it does.

#### Scenario: Pressing it with no take running: start a recording or do nothing

<!-- rule: K3-202 -->

- **WHEN** The user chooses what Transcribe & Submit does while no take runs
- **THEN** Two answers are offered: "Start a recording", which is the default, and "Do nothing".
- **NEVER** The user cannot keep the key as a pure finisher.

### Requirement: Paste Last Transcription brings the newest text back

Paste Last Transcription SHALL paste the text of the take that was delivered last, or after a restart that of the newest History entry, wherever the cursor is, with its own settings and without a submit key.

#### Scenario: Paste Last knows a take before its paste begins

<!-- rule: T-144 -->

- **WHEN** A take is delivered
- **THEN** Paste Last Transcription has its text before the paste begins.
- **NEVER** Paste Last pastes the take before.

#### Scenario: Nothing in memory: the newest History entry is used

<!-- rule: Z6-274 -->

- **WHEN** Paste Last Transcription is used and no text is kept in memory
- **THEN** The text of the newest History entry is pasted.
- **NEVER** An empty paste.

#### Scenario: After a restart the processed text is pasted

<!-- rule: K2-051 -->

- **WHEN** Paste Last is used after a restart and the newest History entry was post-processed
- **THEN** The processed text is pasted; when that is empty, the text of the engine.
- **NEVER** An empty paste.

#### Scenario: Paste Last uses its own settings and never presses Enter

<!-- rule: T-153 -->

- **WHEN** Paste Last Transcription is used, also while Auto Submit is on
- **THEN** Its own paste method and clipboard rule apply and no submit key is sent.
- **NEVER** A repeated paste sends a message.

#### Scenario: A waiting Submit choice does not touch other pastes

<!-- rule: F-033 -->

- **WHEN** Paste Last Transcription is used, or a text is pasted through the local MCP server or the command line
- **THEN** A submit choice that was made for a take is not applied to it.
- **NEVER** A repeated or external paste is submitted like a take.

### Requirement: Paste Last waits until the shortcut keys are up

Because the shortcut keys are often still held, Handy SHALL paste only when the shortcut is let go and SHALL make sure that no held key changes the paste or types into the target.

#### Scenario: The paste comes when the shortcut is let go

<!-- rule: T-151 -->

- **WHEN** Paste Last Transcription is pressed
- **THEN** The text is pasted when the shortcut is let go, not when it is pressed; on Windows Handy then also waits until the key of the shortcut is up, for at most 2 s.
- **NEVER** The held keys turn the paste into another shortcut.

#### Scenario: Windows: no paste while the letter of the shortcut is down

<!-- rule: Z2-172 -->

- **WHEN** On Windows Paste Last Transcription fires while its own letter is still down, which the Handy Keys engine can do
- **THEN** Nothing is pasted until this key is up, for at most 2 s.
- **NEVER** Repeats of the letter land in the target.

#### Scenario: Windows: a key held longer than 2 s does not stop the paste

<!-- rule: Z2-174 -->

- **WHEN** On Windows the key of Paste Last stays down longer than the limit (2 s)
- **THEN** The paste is tried all the same.
- **NEVER** A thread waits for ever.

#### Scenario: Windows: the wait ends 10 ms after the key is up

<!-- rule: Z2-268 -->

- **WHEN** On Windows the key of Paste Last was let go
- **THEN** The wait ends once the key stayed up for 10 ms.
- **NEVER** A noticeable pause before each Paste Last.

#### Scenario: Windows: F keys, letters and digits are watched by name

<!-- rule: K2-050 -->

- **WHEN** On Windows the Paste Last shortcut ends in F1 to F24, a letter or a digit
- **THEN** Handy waits for exactly that key; for a key that it cannot name it waits until no key except Ctrl, Alt, Shift and Windows is down.
- **NEVER** The paste lands while the shortcut key is still held.

#### Scenario: Windows: Space, Tab, Enter, Backspace, Insert and Delete are watched by name

<!-- rule: K2-048 -->

- **WHEN** On Windows the Paste Last shortcut ends in Space, Tab, Enter, Backspace, Insert or Delete
- **THEN** Handy waits for exactly that key to come up before it pastes.
- **NEVER** The held key types into the field together with the text.

#### Scenario: "KeyO" and "Digit1" mean the keys o and 1

<!-- rule: K2-049 -->

- **WHEN** the Paste Last shortcut is stored as "ctrl+alt+KeyO" or "ctrl+alt+Digit1"
- **THEN** It is the same key as "o" or "1".
- **NEVER** The wrong key is watched.

#### Scenario: Windows: held modifiers do not hold up the wait for an unknown key

<!-- rule: Z2-267 -->

- **WHEN** On Windows Handy waits for an unknown shortcut key and the user still holds Ctrl, Alt, Shift or a Windows key
- **THEN** These keys do not hold up the wait; they are released in the next step.
- **NEVER** The paste comes only after the full 2 s.

#### Scenario: Windows: a modifier still held is let go for the target

<!-- rule: Z2-169 -->

- **WHEN** On Windows the user let go of the letter of Paste Last but still holds Ctrl, Alt, Shift or a Windows key
- **THEN** Handy releases left and right of all four for the target and pastes at once.
- **NEVER** The paste waits until the user lets go.

#### Scenario: Windows: right Ctrl and AltGr are released as right-hand keys

<!-- rule: Z2-170 -->

- **WHEN** On Windows right Ctrl or right Alt (AltGr) is held at Paste Last
- **THEN** It is released as the right-hand key.
- **NEVER** AltGr stays down for the target and the paste chord is another shortcut.

#### Scenario: Windows blocks the release of the keys: the paste is still tried

<!-- rule: Z2-171 -->

- **WHEN** Windows blocks the release of the held keys, for example because a window with administrator rights is in front
- **THEN** A line in the log says how many of the 8 key releases went through, and the paste is still tried.
- **NEVER** The paste is given up without a trace.

#### Scenario: Windows: a modifier that still counts as down delays the paste

<!-- rule: Z2-165 -->

- **WHEN** On Windows Ctrl, Alt, Shift or a Windows key still counts as down after Handy has let it go for Paste Last Transcription
- **THEN** The paste waits for it, at most 300 ms; keys that were only pressed earlier do not count.
- **NEVER** Ctrl+Alt+V reaches the app in place of Ctrl+V and nothing is pasted.

#### Scenario: Windows: all modifiers up for 10 ms, then the paste starts

<!-- rule: Z2-166 -->

- **WHEN** On Windows all modifier keys are up
- **THEN** The paste starts after they stayed up for 10 ms, looked at every 5 ms.
- **NEVER** A key that bounces changes the paste.

#### Scenario: Windows: a stuck modifier does not stop the paste

<!-- rule: Z2-167 -->

- **WHEN** On Windows a modifier key still counts as down after 300 ms (it is stuck, or a macro holds it)
- **THEN** The paste is tried all the same.
- **NEVER** The text is never pasted.

#### Scenario: macOS and Linux: a fixed wait of 300 ms

<!-- rule: Z2-175 -->

- **WHEN** Paste Last Transcription is used on macOS or Linux
- **THEN** The keys themselves are not checked; after the shortcut is let go a fixed wait of 300 ms applies.

### Requirement: Remote sessions are recognised and get their own pace

On Windows Handy SHALL recognise a remote desktop window by the list of match names and use the remote delays there, while every other window is treated as local.

#### Scenario: The window that is judged is the window that gets the text

<!-- rule: K4-026 -->

- **WHEN** On Windows a text goes to the window in front, without a slot
- **THEN** Whether it is remote or local, and which window must stay in front for every key, are read in one look at the window in front.
- **NEVER** The way of delivery is chosen for one window and used in another.

#### Scenario: A remote window is recognised by app, window or inner field

<!-- rule: Z1-017 -->

- **WHEN** The window in front is checked for "remote desktop"
- **THEN** The app name, the window class and the class of the field in focus are all compared with the list; without a field in focus the window itself is used.
- **NEVER** A remote window that only its inner field gives away is missed.

#### Scenario: Empty list of remote names: every window is local

<!-- rule: Z1-015 -->

- **WHEN** The list of remote desktop names is empty
- **THEN** Every window in front counts as local.

#### Scenario: No window in front: the delivery goes on as local

<!-- rule: Z1-014 -->

- **WHEN** Text is delivered and Windows reports no window in front
- **THEN** The target counts as local and unknown, and the delivery goes on.
- **NEVER** The delivery is refused.

#### Scenario: Handy's own windows are never remote

<!-- rule: Z1-016 -->

- **WHEN** Text is delivered while one of Handy's own windows is in front
- **THEN** It counts as local, never as a remote desktop.
- **NEVER** Remote delays for a text field of Handy.

#### Scenario: macOS and Linux: no window counts as remote

<!-- rule: K4-025 -->

- **WHEN** A text is delivered on macOS or Linux
- **THEN** No target counts as a remote session: the remote delays for the clipboard, the paste and the submit key are not used there.
- **NEVER** A Mac or Linux user waits for a remote delay.

### Requirement: Linux: the typing tool follows the desktop or the user's choice

On Linux Handy SHALL choose the typing tool by the running desktop (X11, KDE under Wayland, other Wayland) and by what is installed, or use only the tool the user chose, and SHALL report the tool's own error when typing fails.

#### Scenario: How Handy tells Wayland from X11

<!-- rule: Z7-195 -->

- **WHEN** Handy runs on Linux
- **THEN** It is a Wayland session when WAYLAND_DISPLAY exists or XDG_SESSION_TYPE says wayland in any letter case; otherwise X11.
- **NEVER** Xdotool is used under Wayland, where it reaches nothing.

#### Scenario: How Handy recognises KDE

<!-- rule: Z7-197 -->

- **WHEN** Handy runs on a Linux desktop
- **THEN** It is KDE when XDG_CURRENT_DESKTOP contains KDE in any letter case or KDE_SESSION_VERSION exists.

#### Scenario: KDE under Wayland: kwtype, dotool or ydotool, never wtype

<!-- rule: Z7-198 -->

- **WHEN** Text is delivered on KDE under Wayland and the typing tool is Auto
- **THEN** Wtype is not used; kwtype types the text when it is installed, otherwise dotool, then ydotool; paste keys go through dotool or ydotool; with none of them the built-in key sender is used.
- **NEVER** Wtype is called although KDE does not support it, and nothing arrives.

#### Scenario: X11: xdotool types, else ydotool

<!-- rule: K4-007 -->

- **WHEN** On Linux with X11 the paste method is "Direct" and the typing tool is "Auto"
- **THEN** Xdotool types the text if it is installed, else ydotool, else the built-in key sender.

#### Scenario: The user's choice of a tool is kept

<!-- rule: P-342 -->

- **WHEN** On Linux the user chose one typing tool and the paste method is "Direct"
- **THEN** Only that tool types the text; when it is missing the delivery fails with an error that names it.
- **NEVER** Another tool types without a word.

#### Scenario: Every typing tool is stored as itself

<!-- rule: Z3-068 -->

- **WHEN** The Linux typing tool is chosen
- **THEN** "auto", "wtype", "kwtype", "dotool", "ydotool" and "xdotool" are stored as that tool and saved at once.
- **NEVER** Another tool is stored.

#### Scenario: An unknown typing tool becomes Auto

<!-- rule: Z3-069 -->

- **WHEN** An unknown typing tool is sent
- **THEN** A warning is logged and "auto" is stored.
- **NEVER** A tool that is not there is used.

#### Scenario: wtype: a text that starts with a dash is typed as it is

<!-- rule: K4-008 -->

- **WHEN** A transcript that starts with a dash ("- first point", "--help") is typed with wtype
- **THEN** It is typed exactly as it is.
- **NEVER** The text is read as an option of the tool: nothing is typed, or the tool ends with an error.

#### Scenario: wtype fails: the user learns why

<!-- rule: K4-009 -->

- **WHEN** wtype ends with an error while typing
- **THEN** The delivery fails with "wtype failed:" and the words of the tool, and the text is rescued like after every failed delivery.
- **NEVER** The take counts as delivered and the text is gone.

#### Scenario: ydotool without its service: the user learns why

<!-- rule: K4-011 -->

- **WHEN** ydotool cannot reach its background service (ydotoold is not running)
- **THEN** The delivery fails with "ydotool failed:" and the reason of the tool; the text is rescued.
- **NEVER** The user sees nothing typed and no reason.

#### Scenario: kwtype gets the whole text at once and its errors count

<!-- rule: K4-012 -->

- **WHEN** On KDE under Wayland kwtype types the text of a take
- **THEN** The whole text is given at once, also when it starts with a dash; when kwtype ends with an error the delivery fails with "kwtype failed:" and its words.
- **NEVER** A failed typing counts as delivered.

#### Scenario: xdotool: held shortcut keys do not change the typed text

<!-- rule: P-345 -->

- **WHEN** Text is typed with xdotool while the shortcut keys are still held
- **THEN** The held modifiers do not change the typed text.
- **NEVER** Letters become shortcuts of the target.

### Requirement: Linux: the paste keys go through a tool of the desktop

On Linux Handy SHALL send the chosen paste keys with an installed tool that belongs to the running desktop, or with its own key sender when there is none, and SHALL count a tool's error as a failed delivery.

#### Scenario: Wayland: a paste writes the clipboard with wl-copy

<!-- rule: P-344 -->

- **WHEN** On Wayland with wl-copy installed a paste puts its text on the clipboard, or the old text is put back
- **THEN** wl-copy writes it.
- **NEVER** The clipboard is empty after the app loses the focus.

#### Scenario: X11: xdotool sends the keys, else ydotool

<!-- rule: K4-005 -->

- **WHEN** On Linux with X11 the paste method is one of the key chords
- **THEN** Xdotool sends the chord if it is installed, else ydotool, else the built-in key sender; wtype and dotool are not used on X11.
- **NEVER** The chord goes to a tool that cannot work under X11.

#### Scenario: X11: xdotool sends the chosen keys

<!-- rule: K4-019 -->

- **WHEN** On X11 xdotool sends the paste chord
- **THEN** Ctrl+v, ctrl+shift+v or shift+Insert is sent as chosen.

#### Scenario: X11: held shortcut keys do not change the paste

<!-- rule: K4-021 -->

- **WHEN** On X11 the paste chord is sent while the keys of the shortcut are still held
- **THEN** Xdotool lifts the held modifiers for the chord, so the target sees only the paste chord.
- **NEVER** Ctrl+V arrives as Ctrl+Alt+V and nothing is pasted.

#### Scenario: Wayland: wtype sends the chosen keys

<!-- rule: K4-015 -->

- **WHEN** On Wayland wtype sends the paste keys
- **THEN** Ctrl+V, Shift+Insert or Ctrl+Shift+V is sent as chosen in the settings.
- **NEVER** The target gets other keys, for example a plain v.

#### Scenario: dotool sends the chosen keys and never the text

<!-- rule: K4-016 -->

- **WHEN** dotool sends the paste chord
- **THEN** Ctrl+V, Shift+Insert or Ctrl+Shift+V is sent as chosen; only the name of the chord goes through the shell, never the transcript.
- **NEVER** Dictated text runs as a shell command.

#### Scenario: dotool fails: the text is rescued

<!-- rule: K4-018 -->

- **WHEN** dotool cannot send the paste chord (no right to /dev/uinput)
- **THEN** The delivery fails with "dotool failed" and the text is rescued.
- **NEVER** The take counts as pasted although nothing arrived.

#### Scenario: ydotool lets every pressed key go again

<!-- rule: K4-017 -->

- **WHEN** ydotool sends the paste chord
- **THEN** Every key that goes down goes up again, in the reverse order: Ctrl (29) and V (47); Shift (42) and Insert (110); or Ctrl, Shift and V.
- **NEVER** Ctrl or Shift stays down and the next typed letters are shortcuts.

#### Scenario: ydotool fails: the text is rescued

<!-- rule: K4-020 -->

- **WHEN** ydotool ends with an error when it sends the paste chord
- **THEN** The delivery fails with "ydotool failed:" and its words, and the text is rescued; with "Don't Modify Clipboard" the old clipboard is still put back.

### Requirement: Linux: an own script can deliver the text

On Linux the user SHALL be able to hand the text to a program of their own, safely as one argument, and SHALL be told when that program fails.

#### Scenario: The script gets the whole text as one argument

<!-- rule: F-030 -->

- **WHEN** An external script delivers the text
- **THEN** The whole text is handed over as one argument of the program.
- **NEVER** The text passes through a shell, which could run a part of it as a command.

#### Scenario: A script that ends with an error counts as a failed delivery

<!-- rule: F-029 -->

- **WHEN** The external paste script ends with an error code
- **THEN** The delivery fails, the user is told the script name, its exit code and its output, and the text is rescued.
- **NEVER** It counts as delivered and the text is lost in silence.

#### Scenario: No script path set: the message says so

<!-- rule: F-031 -->

- **WHEN** The paste method is External Script and no path is set
- **THEN** The delivery fails, the message names this reason, and the text is rescued.
- **NEVER** The take ends without its text and without a reason.

### Requirement: Keyboard control can start while Handy runs

When the Accessibility permission of macOS is missing Handy SHALL say so above every page, and when it is given on the permission screen pasting and typing SHALL work without a restart.

#### Scenario: macOS: a card asks for the missing Accessibility permission

<!-- rule: G-363 -->

- **WHEN** The app runs on macOS without the Accessibility permission
- **THEN** A card above every page asks for it; on other systems, or once the permission is there, the card is not shown.
- **NEVER** Pasting does not work and nothing in the app says why.

#### Scenario: Permission given on the permission screen: pasting works at once

<!-- rule: Z8-254 -->

- **WHEN** On macOS the Accessibility permission is given on the permission screen while Handy runs
- **THEN** Pasting and typing work from then on without a restart.
- **NEVER** Handy must be restarted after the permission.

#### Scenario: Starting keyboard control again changes nothing

<!-- rule: Z8-253 -->

- **WHEN** Keyboard control is started again although it runs (after the permission page, in the first setup, at each start)
- **THEN** This counts as success and the control that is there stays.
- **NEVER** A second one is started, or an error is shown at each start.

#### Scenario: Keyboard control not allowed: an error, and another try later

<!-- rule: Z8-255 -->

- **WHEN** Keyboard control is not allowed or cannot start
- **THEN** The app gets an error and can try again later; on macOS the log says that the permission may be missing.
- **NEVER** Handy ends, or it takes the control for ready and pastes nothing.

### Requirement: Delay lists show clear times

Every list of clipboard, paste and submit delays SHALL offer the same steps, show times in the way of the app language, and show a stored value even when it is not one of the steps.

#### Scenario: The steps of every delay list

<!-- rule: H6-011 -->

- **WHEN** A delay list is opened (restore clipboard, paste, submit; local or remote)
- **THEN** It offers "Off (instant)", 100 to 1000 ms in steps of 100, 1.5 s and 2 s; a stored older value that is not in the list is shown in its place.
- **NEVER** A stored delay is shown as "Select an option".

#### Scenario: Times are written as the app language does

<!-- rule: K1-145 -->

- **WHEN** A delay list is shown in another app language
- **THEN** Times under 1 s are in ms, longer ones in seconds with at most one decimal, written as the language does (1.5 s, German 1,5 s).

#### Scenario: "Off" or an unknown word adds no line to the list

<!-- rule: Z7-295 -->

- **WHEN** a stored delay is 'none' or a word that is no delay
- **THEN** No extra line is added to the list.
- **NEVER** An entry 'NaN ms'.

#### Scenario: The number in a stored delay is milliseconds

<!-- rule: Z7-296 -->

- **WHEN** A stored delay such as "ms1500" is read
- **THEN** The digits after "ms" are milliseconds, here 1500.

### Requirement: Copy buttons put the text on the clipboard

A press on Copy SHALL put the shown text on the clipboard of the computer.

#### Scenario: Copy in the floating window and in History

<!-- rule: P-172 -->

- **WHEN** Copy is pressed in the floating transcript window or in History
- **THEN** The text is on the clipboard.
- **NEVER** Copy does nothing.
