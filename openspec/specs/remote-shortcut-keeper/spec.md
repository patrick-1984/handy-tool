# remote-shortcut-keeper

## Purpose

Shortcut Keeper lets shortcuts the user ticked run Handy Tool on this PC while a Remote Desktop session has the keyboard (Remote Desktop Connection and the Windows App, on Windows only). Recording and registering shortcuts belongs to shortcuts, pasting into a session to text-delivery, and the step-by-step setup to guided-setups.

## Requirements

### Requirement: Shortcut Keeper is off until the user switches it on

Handy SHALL watch the keyboard for Remote Desktop only after the user switched Shortcut Keeper on. The switch SHALL work at once, in both directions, and the choice SHALL be remembered.

#### Scenario: A fresh install watches no keys

<!-- rule: P-283 -->

- **WHEN** A fresh install
- **THEN** Shortcut Keeper is off and no low-level keyboard hook is set.
- **NEVER** A keyboard hook nobody asked for.

#### Scenario: Switched off, nothing is started with Handy

<!-- rule: Z5-024 -->

- **WHEN** Handy starts and Shortcut Keeper is switched off
- **THEN** No watcher thread and no keyboard hook is made.
- **NEVER** A hook in the keyboard path nobody asked for.

#### Scenario: Switching on works at once, even inside a session

<!-- rule: Z5-028 -->

- **WHEN** Shortcut Keeper is switched on
- **THEN** It works at once, also in a session that already has the keyboard.
- **NEVER** A restart is needed.

#### Scenario: Switching off gives the shortcuts back at once

<!-- rule: Z5-029 -->

- **WHEN** Shortcut Keeper is switched off while a session has the keyboard
- **THEN** The shortcuts go to the session again at once.
- **NEVER** They are kept until Handy is restarted.

#### Scenario: The choice survives a restart

<!-- rule: Z5-027 -->

- **WHEN** Shortcut Keeper is switched on or off
- **THEN** The choice is saved and is the same after a restart.

#### Scenario: Left switched on, it starts together with Handy

<!-- rule: M4-003 -->

- **WHEN** Handy starts on Windows with the default keyboard engine (system shortcuts), and Shortcut Keeper was left switched on
- **THEN** Shortcut Keeper starts together with Handy, without a visit to its page.
- **NEVER** The ticked shortcuts go to the remote PC again after every restart of Handy.

### Requirement: A kept shortcut runs Handy on this PC and not in the session

While a Remote Desktop session has the keyboard, a ticked shortcut that Handy keeps SHALL run in Handy, never twice for one press, and the session SHALL see nothing of its main key, neither the press nor the repeats nor the release. A shortcut that Handy cannot take when its key goes down SHALL go to the session instead of being lost.

#### Scenario: The session does not get a kept press

<!-- rule: Z5-067 -->

- **WHEN** a press of a ticked shortcut is kept
- **THEN** The session does not get the key.
- **NEVER** The shortcut runs in Handy and in the session.

#### Scenario: Repeats and release of a kept key are kept too

<!-- rule: T-433 -->

- **WHEN** a kept shortcut is held and released
- **THEN** Its repeats and its release are kept too, also when the session lost the keyboard meanwhile.
- **NEVER** The remote session sees a lone key release.

#### Scenario: Paste Last runs on release, all others on press

<!-- rule: Z5-070 -->

- **WHEN** A kept shortcut is carried out
- **THEN** Paste Last runs when its key is released; every other kept shortcut runs when it is pressed.
- **NEVER** Keys that are still held spoil the paste.

#### Scenario: Kept presses run in the order they were made

<!-- rule: Z5-069 -->

- **WHEN** a kept press is carried out
- **THEN** It runs on the main thread, in the order of the presses, like a normal shortcut.
- **NEVER** Start and stop of a take change places.

#### Scenario: The right Ctrl or Shift works like the left one

<!-- rule: Z5-021 -->

- **WHEN** the right Ctrl (or right Shift) is used for a kept shortcut
- **THEN** It works like the left one.

#### Scenario: A press Handy cannot take goes to the session

<!-- rule: T-436 -->

- **WHEN** Handy cannot take a shortcut when its key goes down, because too many presses are waiting
- **THEN** The key goes to the session.
- **NEVER** The key is swallowed and nothing happens.

#### Scenario: A key that comes while the watcher is busy goes to the session

<!-- rule: Z5-066 -->

- **WHEN** the watcher is busy when a key comes
- **THEN** The key goes to the session.
- **NEVER** The key is swallowed.

#### Scenario: A kept key without a release is let go after 5 s

<!-- rule: T-434 -->

- **WHEN** The release of a kept key never comes
- **THEN** The key is let go about 5 s after it was last seen.
- **NEVER** The key is dead in the session.

### Requirement: Every other key still reaches the session

Shortcut Keeper SHALL pass on every key that is not part of a fresh, physical press of a ticked shortcut, so that typing in the session, accented letters included, works as without it.

#### Scenario: AltGr characters reach the session

<!-- rule: T-429 -->

- **WHEN** AltGr is held
- **THEN** The key goes to the remote session.
- **NEVER** Accented letters cannot be typed.

#### Scenario: Only the left Alt belongs to a shortcut

<!-- rule: Z5-022 -->

- **WHEN** Alt is part of a kept shortcut
- **THEN** Only the left Alt counts; the right one is AltGr.
- **NEVER** Typing an accented letter starts a take.

#### Scenario: Nothing is kept while a Windows key is held

<!-- rule: T-430 -->

- **WHEN** a Windows key is held
- **THEN** No shortcut is kept.

#### Scenario: Keys sent by another program are passed on

<!-- rule: T-428 -->

- **WHEN** A program, such as a macro tool or password manager, sends keys
- **THEN** They never count as pressed or released and are passed on.

#### Scenario: Adding a modifier to a held key makes no shortcut

<!-- rule: T-435 -->

- **WHEN** a key becomes a shortcut only because a modifier is added while it is held
- **THEN** It is not kept.

#### Scenario: Keys pressed in another window go to that window

<!-- rule: K2-125 -->

- **WHEN** the keys of a kept shortcut are pressed while another window than the served session window has the keyboard
- **THEN** The press goes on to that window; Handy neither swallows it nor runs the shortcut through the hook.
- **NEVER** A key press is lost in a program that has nothing to do with the session.

#### Scenario: An unknown key code is passed on

<!-- rule: Z5-019 -->

- **WHEN** the hook gets a key code above 255
- **THEN** The key goes on to the session and changes nothing.

#### Scenario: An event Windows only passes through is left alone

<!-- rule: Z5-065 -->

- **WHEN** Windows calls the keyboard hook with a negative code, which means that the event is only passing through
- **THEN** The event is only passed on.

#### Scenario: Ctrl, Shift and Alt of a kept shortcut still reach the session

<!-- rule: M4-004 -->

- **WHEN** A kept shortcut such as Ctrl+Space is pressed in a remote session
- **THEN** Ctrl, Shift and Alt still reach the session when they go down and when they come up; only the main key, here Space, stays on this PC.
- **NEVER** A modifier key seems to be held down in the session after it was released.

### Requirement: Keys that were already held never start a shortcut

Handy SHALL count a key only when it saw the real press. A main key that was down before Handy began to watch SHALL not start its shortcut, and a modifier that was down before SHALL block every shortcut, until that key was really released.

#### Scenario: A modifier held before the watch blocks every shortcut

<!-- rule: T-431 -->

- **WHEN** A modifier (Ctrl, Alt, Shift or a Windows key) is already down when the hook comes
- **THEN** No shortcut is kept until that key was really released.
- **NEVER** Ctrl+Shift+P in the session starts a take on Ctrl+P.

#### Scenario: Only a real release frees a key held before

<!-- rule: T-432 -->

- **WHEN** A key that was held before the hook came is let go
- **THEN** Only its real release frees it, not one sent by a program.

#### Scenario: Escape held at the start of a take does not cancel it

<!-- rule: Z5-044 -->

- **WHEN** Cancel (Escape) becomes a shortcut at the start of a take while Escape is held down in the session
- **THEN** That hold does not cancel the take; the next press does.
- **NEVER** A take is cancelled by a key pressed before it.

#### Scenario: All eight modifiers are checked when the watch begins

<!-- rule: Z5-076 -->

- **WHEN** the keys held are read when the hook goes in
- **THEN** All eight modifiers (left and right) are read with the ticked keys.
- **NEVER** A held Windows key is missed.

#### Scenario: A key released before the watch does not count as held

<!-- rule: Z5-077 -->

- **WHEN** a key was pressed and released before the hook goes in
- **THEN** It does not count as held.
- **NEVER** The shortcut is blocked although nothing is held.

#### Scenario: No key press slips through while the hook is set

<!-- rule: Z5-055 -->

- **WHEN** A key is pressed in the moment the hook is set
- **THEN** The held keys are read after the hook is in, so the press is seen either by that reading or by the hook.
- **NEVER** A held modifier is missed and Ctrl+Shift+P runs Ctrl+P.

#### Scenario: Each key is remembered on its own

<!-- rule: Z5-015 -->

- **WHEN** several keys are held at once during a session
- **THEN** Each of the 256 keys is remembered on its own.
- **NEVER** One key counts as another one.

#### Scenario: Two held keys both count

<!-- rule: Z5-016 -->

- **WHEN** a second key goes down while a first is held
- **THEN** Both count as held.
- **NEVER** The first is forgotten.

#### Scenario: Releasing one key leaves the other held

<!-- rule: Z5-017 -->

- **WHEN** one of two held keys is released
- **THEN** Only that one counts as released.
- **NEVER** The other modifier is lost and the shortcut stops matching.

#### Scenario: A general Shift, Ctrl or Alt code counts as the left key

<!-- rule: Z5-018 -->

- **WHEN** a keyboard driver reports the general Shift, Ctrl or Alt code
- **THEN** It counts as the left key of that kind.
- **NEVER** The modifier is not seen and the shortcut goes to the session.

### Requirement: Only the window of a real Remote Desktop session is served

Handy SHALL keep keys only while the input window of a session of Remote Desktop Connection or the Windows App is in front and has the keyboard. In every other program all keys SHALL work as usual.

#### Scenario: No key is taken from a normal program

<!-- rule: T-424 -->

- **WHEN** another program than Remote Desktop or the Windows App has the keyboard
- **THEN** No key that is pressed there is kept.
- **NEVER** Keys are taken from a normal app.

#### Scenario: A session window in the background is not served

<!-- rule: T-425 -->

- **WHEN** the remote session's input window is not in the foreground window
- **THEN** No hook is installed.

#### Scenario: The connection list and the sign-in window are not served

<!-- rule: Z5-071 -->

- **WHEN** another part of the Remote Desktop program has the keyboard (its connection list, sign-in window)
- **THEN** No key is kept.

#### Scenario: The client is recognised by its file name (mstsc or msrdc)

<!-- rule: Z5-074 -->

- **WHEN** the Remote Desktop client runs from any folder and in any letter case (MSTSC.EXE)
- **THEN** It is recognised by its file name without folder and ending.

#### Scenario: A window of an unknown program is not served

<!-- rule: Z5-073 -->

- **WHEN** Windows does not say which program owns the focused window
- **THEN** It is not taken for a session, no key is kept.

#### Scenario: A control that cannot be read is not served

<!-- rule: Z5-072 -->

- **WHEN** the class of the focused control cannot be read
- **THEN** It is not taken for a session.

#### Scenario: A session run as administrator is reported, not served

<!-- rule: T-442 -->

- **WHEN** the remote client runs as administrator and Handy does not
- **THEN** The status says so and no key is kept.
- **NEVER** It says active although Windows blocks it.

#### Scenario: A program with unknown rights is not served

<!-- rule: Z5-075 -->

- **WHEN** the rights level of a program cannot be read
- **THEN** No key is kept there, and the state is the same as for a session that runs as administrator.

### Requirement: Kept shortcuts go on working through a long session

The Remote Desktop client puts its own keyboard hook in front again and again. Handy SHALL put its hook back in front without the user's help, with never more than one hook in place and without disturbing keys that are held. Until it is back in front, a shortcut can still go to the session.

#### Scenario: The hook is set 50, 250 and 1000 ms after entering

<!-- rule: T-426 -->

- **WHEN** a remote session gets the keyboard
- **THEN** The hook is installed again after 50, 250 and 1000 ms so that it lies before the client's own.

#### Scenario: After the third try the renewal every second takes over

<!-- rule: Z5-064 -->

- **WHEN** the last of the three tries after entering a session has run
- **THEN** The once-a-second renewal takes over.
- **NEVER** It waits for a timer that is gone.

#### Scenario: After a second without a key the hook is renewed

<!-- rule: T-427 -->

- **WHEN** the client put its hook in front again and no key was seen for a second
- **THEN** The hook is renewed without forgetting held keys.
- **NEVER** Shortcuts stop working after some seconds in the session.

#### Scenario: No renewal while a kept key is held

<!-- rule: T-498 -->

- **WHEN** the hook should be renewed while a kept key is held
- **THEN** It waits until the key is up.
- **NEVER** The release of that key reaches the session.

#### Scenario: No renewal while a shortcut key is down

<!-- rule: T-500 -->

- **WHEN** The key or a modifier of a shortcut is down when the hook should be renewed
- **THEN** The renewal waits.

#### Scenario: A try that was put off starts again after the release

<!-- rule: Z5-057 -->

- **WHEN** One of the three tries after entering a session was put off because a kept key was held, and that key is released now
- **THEN** The three tries start again from the first (50 ms).
- **NEVER** The client stays in front of Handy.

#### Scenario: The old hook goes before the new one comes

<!-- rule: Z5-052 -->

- **WHEN** the hook is put in again
- **THEN** The old one is taken out first, so there is never more than one.
- **NEVER** Each renewal adds a hook.

#### Scenario: A hook Windows refused is tried again every second

<!-- rule: Z5-054 -->

- **WHEN** the hook cannot be set when a session gets the keyboard
- **THEN** It is tried again every second while the session has the keyboard.
- **NEVER** The shortcuts stay dead for the whole session.

#### Scenario: Repeated refusals are logged once

<!-- rule: Z5-053 -->

- **WHEN** Windows refuses the hook again and again
- **THEN** One warning is logged, not one a second, and later how many tries it took.

### Requirement: Leaving the session gives the keyboard back

As soon as the session loses the keyboard, Handy SHALL stop keeping shortcuts and SHALL take its hook out of the keyboard path when the last kept key is up. When it cannot see that a session is left, it SHALL keep nothing.

#### Scenario: Outside a session no keyboard hook is in place

<!-- rule: Z5-060 -->

- **WHEN** no session has the keyboard and no kept key is held
- **THEN** The keyboard hook is removed from Windows.
- **NEVER** Handy stays in the keyboard path of every program.

#### Scenario: No new shortcut is kept after the session was left

<!-- rule: Z5-050 -->

- **WHEN** the session has lost the keyboard and the hook is still in because a kept key is held
- **THEN** No new shortcut is kept.
- **NEVER** Keys of the next program are swallowed.

#### Scenario: A key still held is kept until it is up

<!-- rule: Z5-058 -->

- **WHEN** the session lost the keyboard and a kept key is still down
- **THEN** The hook goes only after that key is up.
- **NEVER** The rest of a held key reaches the next program.

#### Scenario: Moving to another session starts afresh

<!-- rule: Z5-047 -->

- **WHEN** the keyboard goes from one session window straight to another
- **THEN** The first is left and the second is served as a new one.
- **NEVER** Keys held in the first session count in the second.

#### Scenario: A repeated focus message changes nothing

<!-- rule: Z5-084 -->

- **WHEN** the focus is reported again for the session that is already served
- **THEN** Nothing starts over: held and kept keys stay as they are.
- **NEVER** Each focus event drops a kept key.

#### Scenario: A missed change of focus is noticed within a second

<!-- rule: T-499 -->

- **WHEN** A served session lost the keyboard and Windows did not report it
- **THEN** Handy looks again once a second while its hook is in place, and leaves the session.

#### Scenario: Without focus tracking nothing is kept

<!-- rule: T-497 -->

- **WHEN** focus changes cannot be followed
- **THEN** No key is kept.
- **NEVER** Keys are kept after the session was left.

#### Scenario: One of two focus trackers alone is not used

<!-- rule: Z5-063 -->

- **WHEN** only one of the two focus trackers can be set
- **THEN** The other is removed too and no key is kept.

#### Scenario: With nothing to keep, focus is not followed at all

<!-- rule: Z5-045 -->

- **WHEN** no ticked shortcut is registered
- **THEN** Focus changes are not followed and no hook is set.

### Requirement: A waiting press belongs to its session and its shortcut

A kept press that waits to be carried out SHALL be dropped when its session lost the keyboard or its shortcut was changed meanwhile.

#### Scenario: A press is dropped when its session loses the keyboard

<!-- rule: T-439 -->

- **WHEN** A kept press waits to be carried out and its session window loses the keyboard
- **THEN** The press is dropped, wherever it waits; a kept press runs only while the same session window still has the keyboard.
- **NEVER** A take starts in another program or after the user left the session.

#### Scenario: A press of a removed or changed shortcut is dropped

<!-- rule: Z5-043 -->

- **WHEN** a kept press waits in the queue and its shortcut is unticked, cleared or gets other keys
- **THEN** The waiting press does not run.
- **NEVER** The old shortcut acts after it was removed.

#### Scenario: Old presses are dropped, later ones still run

<!-- rule: Z5-068 -->

- **WHEN** several kept presses wait and the session changed
- **THEN** Each old one is dropped, later ones still run.

### Requirement: What the user types stays private

Handy SHALL never log or store ordinary typing that passes through its keyboard hook, SHALL know no more of it than which keys are down at this moment, and SHALL do no slow work in the hook.

#### Scenario: Ordinary typing is never noted

<!-- rule: T-444 -->

- **WHEN** Keys go through a session
- **THEN** Ordinary typing is neither logged nor stored; Handy knows only which keys are down at this moment, and of all presses the log names only those of ticked shortcuts, for example one that went to the session and why.
- **NEVER** The keyboard hook writes typed text or passwords to the log.

#### Scenario: The hook only hands the press on

<!-- rule: T-443 -->

- **WHEN** the keyboard hook sees a shortcut
- **THEN** It only puts it in a short queue; the work happens on another thread.
- **NEVER** Windows removes the hook because it is slow.

### Requirement: The user learns which shortcuts can be kept and why others cannot

Handy SHALL offer every shortcut that can work in a session and SHALL give the reason for each one that cannot be kept, or that is kept at the price of a function in the session.

#### Scenario: Dictation, pause, typing and Paste Last can be kept

<!-- rule: Z5-012 -->

- **WHEN** the shortcuts that may be kept in a session are listed
- **THEN** Transcribe, Transcribe & Submit, with post-processing, Cancel, Pause, Live text box, Sound source, Type text and Paste Last are among them.
- **NEVER** One of them is refused as "needs a held key".

#### Scenario: Jumper shortcuts can be kept

<!-- rule: Z5-013 -->

- **WHEN** a Jumper shortcut (set or jump to a slot) is ticked
- **THEN** It can be kept like the others.

#### Scenario: Push-to-talk and Undo word need a held key

<!-- rule: T-437 -->

- **WHEN** push-to-talk or Undo word is chosen for keeping
- **THEN** It is refused with the reason that it needs a held key.

#### Scenario: Windows key or Alt alone cannot be kept

<!-- rule: T-495 -->

- **WHEN** A shortcut uses the Windows key, or Alt without Ctrl
- **THEN** It is refused for keeping with its own reason.
- **NEVER** Start or the menu bar opens in the session.

#### Scenario: Ctrl+Alt+Del and Win+L belong to Windows

<!-- rule: T-494 -->

- **WHEN** Ctrl+Alt+Del or Win+L is a shortcut
- **THEN** It is refused for keeping as reserved by Windows.

#### Scenario: A shortcut with a meaning in the session gets a warning

<!-- rule: T-496 -->

- **WHEN** A shortcut is Ctrl+Alt+Home, Ctrl+Alt+End, Ctrl+Space or any key with Ctrl+Shift, which can mean something in a session
- **THEN** It can be kept, with a warning that names the clash; for Ctrl+Space the warning is shown only while the option for Chinese, Japanese and Korean typing is on.

#### Scenario: Keys that are not recognised are refused

<!-- rule: Z5-006 -->

- **WHEN** a shortcut uses a number-pad key, Print Screen, Menu or a sign such as "-"
- **THEN** It is refused as a key that cannot be kept.
- **NEVER** It is taken for another key.

#### Scenario: Two main keys cannot be kept

<!-- rule: Z5-010 -->

- **WHEN** a shortcut has two ordinary keys (Ctrl+A+B)
- **THEN** It cannot be kept.
- **NEVER** Only the first key counts.

#### Scenario: Modifiers alone cannot be kept

<!-- rule: Z5-011 -->

- **WHEN** a shortcut has modifiers only (Ctrl+Shift)
- **THEN** It cannot be kept; the reason says that a main key is missing.

#### Scenario: A shortcut without keys cannot be ticked and says so

<!-- rule: M4-005 -->

- **WHEN** A shortcut that could be kept has no keys set
- **THEN** It cannot be ticked, and the reason beside it is "No keys are set for this shortcut.".

### Requirement: A shortcut is matched to exactly its own keys

Handy SHALL translate the stored keys of a shortcut to exactly one key and its modifiers, also when a modifier is stored under another of its names, and SHALL never keep a neighbouring key instead.

#### Scenario: Letters mean their own key

<!-- rule: Z5-001 -->

- **WHEN** a shortcut on a letter a-z is ticked for Remote Desktop
- **THEN** It is recognised by that letter key.
- **NEVER** Another letter is kept.

#### Scenario: Digits mean the upper row

<!-- rule: Z5-002 -->

- **WHEN** a shortcut on a digit 0-9 is ticked
- **THEN** The digit in the upper row is meant.
- **NEVER** The number pad is kept instead.

#### Scenario: F1 to F24 can be kept

<!-- rule: Z5-003 -->

- **WHEN** a shortcut on F1 to F24 is ticked
- **THEN** It can be kept; F0, F25 and names like f01 are refused as unknown.

#### Scenario: Space, Enter, Tab, Escape and Backspace can be kept

<!-- rule: Z5-004 -->

- **WHEN** a shortcut on Space, Enter, Tab, Escape or Backspace is ticked
- **THEN** It can be kept.
- **NEVER** It is refused as unknown key.

#### Scenario: Arrow and paging keys can be kept

<!-- rule: Z5-005 -->

- **WHEN** a shortcut on Insert, Delete, Home, End, Page Up/Down or an arrow key is ticked
- **THEN** It can be kept and matches exactly that key.
- **NEVER** Page Up is taken for Page Down.

#### Scenario: Capitals and spaces do not matter

<!-- rule: Z5-007 -->

- **WHEN** a stored shortcut is written with capitals or spaces ("Control + Space")
- **THEN** It means the same as "ctrl+space".

#### Scenario: A named left or right side is ignored

<!-- rule: Z5-008 -->

- **WHEN** a stored shortcut names a side (ctrl_left, shift_right)
- **THEN** The side is ignored when the keys are compared.
- **NEVER** The shortcut is refused as unknown.

#### Scenario: Other names of the modifiers are understood

<!-- rule: Z5-009 -->

- **WHEN** a stored shortcut says control, option, win, windows, meta, command or cmd
- **THEN** Each is taken as Ctrl, Alt or the Windows key.
- **NEVER** An old spelling makes the shortcut unknown.

### Requirement: Ticks and changed shortcuts count at once

The list of kept shortcuts SHALL hold exactly the ticked shortcuts that can be kept and that Handy has registered now, and every change to it SHALL be saved and take effect without a restart.

#### Scenario: Only ticked, possible and registered shortcuts are kept

<!-- rule: T-438 -->

- **WHEN** The list of kept shortcuts is made
- **THEN** It holds the name and keys of the shortcuts that are ticked, can be kept and are really registered at this moment, and no other.
- **NEVER** A shortcut whose registration failed or that was given back is still taken from the session.

#### Scenario: Only a shortcut that can be kept can be ticked

<!-- rule: Z5-031 -->

- **WHEN** a shortcut that cannot be kept is ticked
- **THEN** It is refused and not saved; one with a warning is accepted.
- **NEVER** push-to-talk is ticked and never works.

#### Scenario: An unknown shortcut is refused

<!-- rule: Z5-030 -->

- **WHEN** a shortcut that does not exist is ticked
- **THEN** It is refused with its name; nothing is saved.

#### Scenario: A shortcut is listed once

<!-- rule: Z5-032 -->

- **WHEN** a shortcut is ticked twice
- **THEN** It is in the saved list once.

#### Scenario: Removing one tick leaves the others

<!-- rule: Z5-033 -->

- **WHEN** the tick of a shortcut is removed
- **THEN** Only that one leaves the list, also when its keys are not supported any more.
- **NEVER** The others lose their tick.

#### Scenario: A tick counts from the next press on

<!-- rule: Z5-034 -->

- **WHEN** a shortcut is ticked or unticked while a session has the keyboard
- **THEN** It is kept or let go from the next press on.
- **NEVER** Only after the session is left.

#### Scenario: A newly registered shortcut is kept at once

<!-- rule: Z4-166 -->

- **WHEN** A shortcut was registered while Shortcut Keeper is on
- **THEN** Keeper learns the new list at once, without a restart.

#### Scenario: An unregistered shortcut is let go at once

<!-- rule: Z4-169 -->

- **WHEN** A shortcut is unregistered while Shortcut Keeper is on
- **THEN** Keeper lets go of it at once, also when unregistering fails afterwards.
- **NEVER** Keeper swallows keys for a shortcut that is gone.

#### Scenario: A session already open is served when Handy starts

<!-- rule: Z5-039 -->

- **WHEN** the watcher starts
- **THEN** It builds the kept list and looks at the focus at once, without waiting for a window change.
- **NEVER** A session already open is not served until the user clicks elsewhere.

#### Scenario: A change during the start is not lost

<!-- rule: Z5-038 -->

- **WHEN** a setting changes in the moment the watcher starts
- **THEN** The change reaches it.
- **NEVER** The first message is lost and the list stays empty.

#### Scenario: A change during a rebuild leads to one more rebuild

<!-- rule: Z5-040 -->

- **WHEN** a shortcut changes while the kept list is being rebuilt
- **THEN** One more rebuild follows.
- **NEVER** The last change is not seen.

#### Scenario: Many changes in a row lead to one rebuild

<!-- rule: Z5-035 -->

- **WHEN** all shortcuts are registered again one after the other
- **THEN** One rebuild of the kept list waits, not dozens.

#### Scenario: A lost message does not block later changes

<!-- rule: Z5-036 -->

- **WHEN** a rebuild of the kept list could not be asked for
- **THEN** The next change asks again.
- **NEVER** One lost message blocks every later change.

### Requirement: Where Shortcut Keeper cannot run, it says so and stays out

Shortcut Keeper SHALL run only on Windows with the default keyboard engine. Elsewhere it SHALL set no hook and SHALL refuse to be switched on, with the reason.

#### Scenario: Outside Windows or with another engine it is unavailable

<!-- rule: P-357 -->

- **WHEN** Shortcut Keeper is asked for on macOS or Linux, or with the Handy Keys keyboard engine
- **THEN** It does nothing, sets no keyboard hook and says "unavailable".
- **NEVER** Two keyboard hooks fight.

#### Scenario: On macOS and Linux it is not on the page

<!-- rule: G-297 -->

- **WHEN** macOS or Linux
- **THEN** Shortcut Keeper is not on the page.

#### Scenario: Switching on is refused where it cannot run

<!-- rule: Z5-083 -->

- **WHEN** Shortcut Keeper is switched on under macOS, Linux or the Handy Keys engine
- **THEN** It is refused with that reason and the setting stays off.

#### Scenario: After the other engine ran, a restart is needed

<!-- rule: Z5-025 -->

- **WHEN** Shortcut Keeper is switched on after the other keyboard engine was in use since Handy was started
- **THEN** It is refused with the request to restart; the setting stays off.
- **NEVER** Two hooks run side by side.

#### Scenario: A later change of the keyboard engine stops it

<!-- rule: Z5-042 -->

- **WHEN** the setting is on, but the keyboard engine was changed to one that does not allow it
- **THEN** Nothing is kept.

#### Scenario: A reason why it cannot run comes before "off"

<!-- rule: Z5-023 -->

- **WHEN** the page asks for the state of Shortcut Keeper
- **THEN** "not available" or "needs restart" comes before "off"; only when it is on the live state is shown.
- **NEVER** It says off where it could never run.

#### Scenario: The switch keeps showing the saved choice

<!-- rule: Z5-082 -->

- **WHEN** Shortcut Keeper is on but cannot run (other keyboard engine, needs restart)
- **THEN** The switch still shows the saved choice beside the state.
- **NEVER** The switch jumps to off by itself.

#### Scenario: The switch is locked with the other keyboard engine

<!-- rule: G-298 -->

- **WHEN** the Handy Keys backend is or was in use in this run
- **THEN** The switch cannot be used and the status says why.

### Requirement: The page always shows what Shortcut Keeper is doing now

The line under the switch SHALL name the present state in plain words and SHALL follow each change without a reload.

#### Scenario: Each state has its own words

<!-- rule: Z4-297 -->

- **WHEN** The state of Shortcut Keeper changes (off, waiting, active, session as administrator, needs a restart, not available)
- **THEN** The line under the switch says that state in its own words, without a reload.
- **NEVER** The line still shows the state from before the change.

#### Scenario: Without a session the state is waiting

<!-- rule: Z5-085 -->

- **WHEN** Shortcut Keeper is on, and no session window has the keyboard or nothing is ticked
- **THEN** The state is "waiting" and no key is kept.

#### Scenario: The page opened during a session shows the live state

<!-- rule: Z5-037 -->

- **WHEN** the settings page is opened while a session has the keyboard
- **THEN** It shows the last state of the watcher (waiting, active, session runs as administrator).

#### Scenario: A changed list sends the new state to the page

<!-- rule: Z5-046 -->

- **WHEN** the kept list was rebuilt
- **THEN** The page gets the new state at once.
- **NEVER** The page shows the old state after a switch.

#### Scenario: An unchanged state sends nothing

<!-- rule: Z5-048 -->

- **WHEN** Handy looks at the focus again and the state of Shortcut Keeper did not change
- **THEN** No new message and no new log line is sent.
- **NEVER** One message a second.

#### Scenario: No change is missed while the page opens

<!-- rule: K4-148 -->

- **WHEN** The Shortcuts page opens while a remote session is entered or left
- **THEN** The page listens first and then asks for the state, so no change in between is missed.
- **NEVER** The line says "waiting" while the shortcuts are kept.

#### Scenario: No state is shown before it is known

<!-- rule: Z4-296 -->

- **WHEN** The Shortcuts page opens and the state of Shortcut Keeper is not known yet
- **THEN** No status line is shown.
- **NEVER** A wrong or empty state for a moment.

### Requirement: The Keep on this PC box shows what can be kept and why not

With the default keyboard engine on Windows, each shortcut on the Shortcuts page SHALL have a box with the user's choice, SHALL never show a tick for keys that cannot be kept, and, while Shortcut Keeper is on, SHALL show the reason or caution that belongs to its present keys.

#### Scenario: The box is on the Shortcuts page and in the setup only

<!-- rule: G-274 -->

- **WHEN** the same shortcut row is shown on the Shortcuts page and on a feature page
- **THEN** The Keep on this PC box is there only on the Shortcuts page and in the Remote Desktop setup.

#### Scenario: The boxes are locked while Shortcut Keeper is off

<!-- rule: G-303 -->

- **WHEN** Shortcut Keeper is off
- **THEN** The boxes cannot be changed and their hint says to switch Shortcut Keeper on first.

#### Scenario: New keys that cannot be kept untick the box

<!-- rule: G-301 -->

- **WHEN** Shortcut Keeper is on and a kept shortcut was changed to keys that cannot be kept
- **THEN** Its box is shown unticked with the reason.
- **NEVER** A tick for a shortcut that goes to the remote computer.

#### Scenario: A caution comes with the tick, a refusal always

<!-- rule: G-302 -->

- **WHEN** Shortcut Keeper is on and a shortcut can be kept, but with a caution
- **THEN** The caution is shown once the box is ticked; a "cannot be kept" reason is always shown.

#### Scenario: New keys are checked at once

<!-- rule: H2-108 -->

- **WHEN** a shortcut gets other keys on the Shortcuts page
- **THEN** Handy checks again at once whether these keys can be kept on this PC.
- **NEVER** The old answer stands beside the new keys.

#### Scenario: The Ctrl+Space caution is for East Asian typing only

<!-- rule: H2-107 -->

- **WHEN** Ctrl+Space is kept on this PC and the option for Chinese, Japanese and Korean typing is off
- **THEN** No caution is shown; with the option on it is.

#### Scenario: The East Asian typing option needs Shortcut Keeper

<!-- rule: G-299 -->

- **WHEN** Shortcut Keeper is off
- **THEN** The option for Chinese, Japanese and Korean typing cannot be changed.
