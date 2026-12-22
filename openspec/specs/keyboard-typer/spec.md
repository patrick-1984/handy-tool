# keyboard-typer

## Purpose

The Keyboard Typer types a text that the user supplies as single key presses into the window that has the focus. It is made for places where pasting does not work: remote consoles, viewers of virtual machines, password prompts. This specification also holds the limits for dictated text that Handy types instead of pasting. How dictated text is pasted, submitted or sent to a remembered window belongs to text-delivery and jumper; how shortcuts are recorded and registered belongs to shortcuts.

## Requirements

### Requirement: The text to type is not saved

The Keyboard Typer SHALL hold the text, which is often a password, in memory for typing, and SHALL never save it in a setting, in History or in a backup. With the log level on Info, the default, the log SHALL say no more about the text than how many characters it has.

#### Scenario: After a restart the Keyboard Typer is empty

<!-- rule: F-312 -->

- **WHEN** A text (often a password) is in the Keyboard Typer
- **THEN** Handy holds it in memory for typing, and after a restart the field is empty and there is nothing to type.
- **NEVER** It is in the settings, in History or in a backup.

#### Scenario: The log line about a finished run holds only the number of characters

<!-- rule: Z6-306 -->

- **WHEN** The typing is done
- **THEN** The page gets "done" with the count, and the line about it in the log holds the number of characters.
- **NEVER** The line about the finished run holds the typed text.

#### Scenario: The text box does not complete, correct or spell-check the text

<!-- rule: Z4-207 -->

- **WHEN** Text (often a password) is entered on the page
- **THEN** The box switches off the browser's completion, correction and spell check.
- **NEVER** The text is remembered or marked by the web view.

### Requirement: Typing starts after a delay, never at once

The Keyboard Typer SHALL give the user time to click into the target window and to let go of the keys before the first character is typed.

#### Scenario: Go on a fresh install counts down 10 seconds

<!-- rule: Z4-015 -->

- **WHEN** Handy is freshly installed and Go is pressed on the Keyboard Typer page
- **THEN** It counts down 10 seconds before it types, so there is time to click into the target, and then leaves 15 ms between two keys.
- **NEVER** Typing starts at once in the wrong window.

#### Scenario: The 1, 3 and 5 second buttons use their own delay once

<!-- rule: Z4-208 -->

- **WHEN** One of the start buttons 1, 3 or 5 s is pressed
- **THEN** Typing starts after that time; the stored start delay stays.
- **NEVER** The preset replaces the user's own delay.

#### Scenario: A start delay typed just before Go already counts

<!-- rule: Z4-201 -->

- **WHEN** Go is pressed right after a new start delay was typed into the box
- **THEN** The new delay is checked, saved and used for this countdown.
- **NEVER** The old delay is used.

#### Scenario: The shortcut counts down only 1 second

<!-- rule: H6-020 -->

- **WHEN** Typing is started with the Type Text shortcut
- **THEN** It counts down 1 second instead of the start delay of the page, because the target window already has the focus; the 0.6 s for letting go of the keys follow.

#### Scenario: The keys of the shortcut are let go before the first character

<!-- rule: Z6-298 -->

- **WHEN** The countdown ends, whether typing was started with the shortcut or on the page, also with a delay of 0
- **THEN** Another 0.6 s pass before the first key, and a cancel in that time still counts.
- **NEVER** Shortcut keys that are still held down turn the first characters into shortcuts.

#### Scenario: The page gets the seconds left once a second

<!-- rule: Z6-296 -->

- **WHEN** typing is started with a delay
- **THEN** The page gets the seconds left, once a second, down to 1.

### Requirement: The newest text is the one that is typed

Handy SHALL type the text that was entered last on the Keyboard Typer page, also when typing is started with the shortcut while another window is in front.

#### Scenario: Go pressed right after a change types the changed text

<!-- rule: G-397 -->

- **WHEN** Go is pressed right after typing
- **THEN** The newest text is handed over first.
- **NEVER** An older text is typed.

#### Scenario: The shortcut can type the text a quarter of a second after the last change

<!-- rule: G-395 -->

- **WHEN** The text on the page is changed
- **THEN** 250 ms after the last change the shortcut can type the new text in another window.

#### Scenario: Without a text nothing is counted down or typed

<!-- rule: M2-026 -->

- **WHEN** Typing is started, for example with the Type Text shortcut, and no text was entered on the Keyboard Typer page since Handy was started
- **THEN** The start is refused with the reason "No text to type"; nothing is counted down and no key is pressed.
- **NEVER** An empty run blocks the next start or takes the Cancel shortcut.

### Requirement: Typing can be stopped at any time

The user SHALL be able to stop a countdown or a typing run from the page, with the typing shortcut and, on Windows and macOS, with the Cancel shortcut. No further character is typed after that.

#### Scenario: Cancel stops before the next character

<!-- rule: F-315 -->

- **WHEN** Cancel during the typing
- **THEN** It stops before the next character.

#### Scenario: A second press of the typing shortcut stops the run

<!-- rule: H6-019 -->

- **WHEN** The typing shortcut is pressed while text is being typed or counted down
- **THEN** Typing stops before the next key.
- **NEVER** A second session, or typing that cannot be stopped from the other window.

#### Scenario: Cancel on the page stops countdown and typing

<!-- rule: Z4-202 -->

- **WHEN** Cancel is pressed on the page during countdown or typing
- **THEN** The typing stops.
- **NEVER** Text goes on into the wrong window.

#### Scenario: Escape stops the typing and is given back afterwards

<!-- rule: H6-021 -->

- **WHEN** Text is being typed on Windows or macOS and no take was recorded since the typing started
- **THEN** The Cancel shortcut (Escape) stops the typing; when the typing has ended, the key belongs to other apps again.
- **NEVER** Escape is kept from other apps after the typing ended.

#### Scenario: The take keeps the Cancel shortcut when typing ends during it

<!-- rule: F-316 -->

- **WHEN** Text is typed on Windows or macOS while a take is being recorded
- **THEN** The Cancel shortcut stays registered for the take when the typing ends, so it can still cancel the take.
- **NEVER** The end of the typing takes the Cancel shortcut away from the take.

#### Scenario: A cancel during the countdown takes effect within 0.1 s

<!-- rule: Z6-297 -->

- **WHEN** Cancel comes during the countdown
- **THEN** It ends within 0.1 s and "cancelled" is sent.

#### Scenario: A cancel ends the run in progress and no later one

<!-- rule: Z6-295 -->

- **WHEN** Cancel comes during the countdown or the typing
- **THEN** Exactly that run ends; a later one is not touched.

#### Scenario: A cancel while nothing is typed has no effect on the next run

<!-- rule: Z6-294 -->

- **WHEN** Cancel comes while nothing is typed
- **THEN** The next typing is not cancelled.

#### Scenario: Leaving the page does not stop a countdown or a typing run

<!-- rule: M2-027 -->

- **WHEN** A countdown or a typing run goes on and another page of Handy is opened
- **THEN** The run goes on to its end; the typing shortcut and, on Windows and macOS, the Cancel shortcut still stop it.
- **NEVER** A look at another page cuts the text off in the middle.

### Requirement: Only one text is typed at a time

Handy SHALL run one typing session at a time and SHALL always be ready for the next one when it has ended.

#### Scenario: A second start during a run is refused

<!-- rule: F-314 -->

- **WHEN** A second run is asked for while one is running, in another way than with the typing shortcut, which stops the run
- **THEN** It is refused with a reason.
- **NEVER** Two texts are typed at once and their characters mix.

#### Scenario: A new run can start right after any kind of end

<!-- rule: K5-150 -->

- **WHEN** a typing run ends in any way: done, cancelled or failed
- **THEN** The next one can be started at once.
- **NEVER** After one cancel every start is refused until Handy restarts.

### Requirement: Every character arrives as the right key, at a pace the target can follow

Handy SHALL send the text one character at a time, with line breaks and tabs as real keys and with the chosen pause between two keys, so that remote windows do not lose characters.

#### Scenario: Line breaks become Enter and tabs become the Tab key

<!-- rule: H6-023 -->

- **WHEN** The text has line breaks, also in the Windows form of two characters, or tabs
- **THEN** Each line break is one press of Enter, and each tab is one press of the Tab key, so the next field of a form gets the focus.
- **NEVER** Two presses of Enter for one Windows line end.

#### Scenario: The pause between two keys is 15 ms on a fresh install

<!-- rule: Z4-016 -->

- **WHEN** Fresh install; text is typed key by key
- **THEN** There are 15 ms between two keys.
- **NEVER** No pause, so a remote session loses characters.

#### Scenario: The pause between keys is fixed when the first key is typed

<!-- rule: Z6-299 -->

- **WHEN** Text is typed
- **THEN** The key delay that is set when the countdown is over counts for the whole run; a change during the typing counts from the next run on.
- **NEVER** Characters are lost in a slow remote window because the chosen pause is left out.

#### Scenario: A key that cannot be sent ends the run with a reason

<!-- rule: F-317 -->

- **WHEN** A key cannot be sent
- **THEN** Typing stops and the page shows the reason; the characters before it stay typed.

### Requirement: The page shows what the typing does

While it is open, the Keyboard Typer page SHALL follow the state of the run, also when it was started with the shortcut, and SHALL offer only the actions that fit that state.

#### Scenario: The page follows a run that the shortcut started

<!-- rule: Z4-196 -->

- **WHEN** The typing goes on in the background (countdown, typing, done, cancelled), also when it was started by the shortcut
- **THEN** The page follows the "typing-status" events.
- **NEVER** The page says idle while text is typed.

#### Scenario: The page shows the seconds, then the characters, then the result

<!-- rule: H6-022 -->

- **WHEN** Text is being typed
- **THEN** The page shows the seconds left, then the number of typed characters (after every 5 and at the last one), then done, cancelled or the error.

#### Scenario: Before the first run the page tells how to start

<!-- rule: Z4-203 -->

- **WHEN** Nothing was typed since the page was opened
- **THEN** The status line tells how to start (Go, or the shortcut in the target).

#### Scenario: The countdown is shown in seconds

<!-- rule: Z4-204 -->

- **WHEN** The countdown runs
- **THEN** The status line shows the seconds left.

#### Scenario: The status line counts the typed characters and shows the end

<!-- rule: Z4-205 -->

- **WHEN** Text is typed
- **THEN** The status line shows how many of how many characters are typed; at the end the total, after a cancel "Cancelled".

#### Scenario: Letters outside ASCII count as one character each

<!-- rule: Z6-300 -->

- **WHEN** The text has letters outside ASCII, such as é or 漢
- **THEN** The typed number and the total are counted in characters, so the count ends at the total.
- **NEVER** The count stops short of the total.

#### Scenario: A failed run is shown as an error

<!-- rule: Z4-206 -->

- **WHEN** The typing failed
- **THEN** The status line shows the reason, in the error colour.
- **NEVER** A failed typing looks like a finished one.

#### Scenario: A start that is refused shows its reason

<!-- rule: G-399 -->

- **WHEN** Typing is started on the page and cannot start
- **THEN** The reason is shown in the status line.

#### Scenario: Go, the presets and the start delay are locked during a run

<!-- rule: Z4-197 -->

- **WHEN** A countdown or typing runs
- **THEN** Go, the presets and the start delay box are locked; after done, cancelled or an error they work again.
- **NEVER** The page stays locked after a cancel.

#### Scenario: Go needs a text, and Cancel is there only during a run

<!-- rule: G-398 -->

- **WHEN** there is no text or a session runs
- **THEN** Go and the preset buttons cannot be pressed; Cancel is shown while it runs.

### Requirement: Start delay, key delay and shortcut are set on the page

The Keyboard Typer page SHALL let the user set the start delay, the pause between keys and the shortcut. It SHALL save only valid numbers and show the stored value again after a wrong one.

#### Scenario: The boxes show the defaults when nothing is stored

<!-- rule: Z4-194 -->

- **WHEN** The Keyboard Typer page opens and no key delay is stored
- **THEN** The boxes show 10 seconds start delay and 15 ms key delay.
- **NEVER** An empty box, which would count as 0.

#### Scenario: A wrong start delay goes back to the stored one

<!-- rule: G-396 -->

- **WHEN** The start delay is below 0, over 9999 or not a number when the box is left or Go is pressed
- **THEN** The box goes back to the stored value.

#### Scenario: A key delay from 0 to 99999 ms is accepted

<!-- rule: Z4-198 -->

- **WHEN** The key delay box is left with a number from 0 to 99999
- **THEN** That many milliseconds are used between two keys; 0 means no pause.

#### Scenario: A wrong key delay goes back to the stored one

<!-- rule: Z4-200 -->

- **WHEN** The key delay box is left empty, below 0, over 99999 or with letters
- **THEN** The box shows the stored value again and nothing is saved.
- **NEVER** 0 ms is saved, and a remote session loses characters.

#### Scenario: The 5, 15, 50 and 500 ms buttons set the key delay at once

<!-- rule: Z4-210 -->

- **WHEN** One of the key delay buttons 5, 15, 50 or 500 ms is pressed
- **THEN** That delay is shown and saved at once; the button in use is marked.

#### Scenario: Enter in the key delay box saves the value

<!-- rule: Z4-209 -->

- **WHEN** Enter is pressed in the key delay box
- **THEN** The value is checked and saved as when the box is left.

#### Scenario: An unchanged key delay is not saved again

<!-- rule: Z4-199 -->

- **WHEN** The key delay box is left and the number did not change
- **THEN** Nothing is saved.

#### Scenario: The boxes follow a value that was changed elsewhere

<!-- rule: Z4-195 -->

- **WHEN** The start or key delay is changed elsewhere while the page is open (restore, another window)
- **THEN** The boxes follow the stored value.
- **NEVER** The old number is saved back when the box is left.

#### Scenario: The typing shortcut can be seen and changed on the page

<!-- rule: Z4-211 -->

- **WHEN** The Keyboard Typer page is open
- **THEN** The shortcut that types the text can be seen and changed there.

### Requirement: Dictated text that is typed instead of pasted is sent in bounded batches

When a dictated text is delivered with the paste method Direct and Handy sends the keys itself, it SHALL send the text in batches with a short pause between them. A batch size or a pause above the maximum SHALL NOT be used, whatever the settings file holds.

#### Scenario: A batch size or pause above the maximum is cut to the maximum

<!-- rule: D-048 -->

- **WHEN** The settings file holds more than 1000 characters per batch (typing_chunk_chars) or a pause of more than 500 ms (typing_chunk_delay_ms)
- **THEN** 1000 characters and 500 ms are used.

#### Scenario: The pauses of a long text stay near 10 seconds in total

<!-- rule: D-049 -->

- **WHEN** The batch size is at least 1, and batch size and pause together would add more than 10 seconds of pauses for this text, line breaks and tabs included
- **THEN** The pause is shortened so that all pauses together stay at about 10 seconds; it never goes below 1 ms.
- **NEVER** A long text blocks the delivery for minutes.
