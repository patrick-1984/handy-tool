# live-text

## Purpose

Shows the words of a take while the user still speaks, and lets the user take the last word back. It covers when a take is live, how the live text is read and becomes the final text, Undo last word, the live text box next to the recording pill, the Current Audio page and the floating transcript window. Reading a take in pieces and reporting missing text belong to take-transcription, the pill itself to recording-overlay, and pasting to text-delivery.

## Requirements

### Requirement: Takes are live when the user chose live text

Handy SHALL run a take live when the live text box is on or when the Transcription Mode of the shortcut that started it is Live, and only with a model that runs on this PC. With any other choice the take is recorded without live text.

#### Scenario: The live text box or the shortcut's own mode makes a take live

<!-- rule: T-060 -->

- **WHEN** a take starts with a model that runs on this PC
- **THEN** It is live when the live text box is on, or when the Transcription Mode of its own shortcut is Live; push-to-talk has a mode of its own.
- **NEVER** push-to-talk follows the mode of the normal shortcut.

#### Scenario: Online models never get a live preview

<!-- rule: T-061 -->

- **WHEN** live text is asked for with API Transcription, the Custom STT server, OpenRouter or NVIDIA as the dictation model
- **THEN** The take is recorded without a live preview; with crash-safe recording on, API Transcription and the STT server still get each finished piece of the take, OpenRouter and NVIDIA get nothing before the take stops.
- **NEVER** A preview request goes to an online server while the user speaks.

#### Scenario: Normal takes offer two modes, Live and Post-Recording

<!-- rule: K2-175 -->

- **WHEN** the user opens Transcription Mode for normal takes
- **THEN** There are two choices, Live and Post-Recording, and a choice is saved at once.

#### Scenario: While live text is on, the page says what it costs

<!-- rule: G-351 -->

- **WHEN** the live text box is on, or the Transcription Mode of normal takes is Live
- **THEN** A note under the mode on the General page tells what live text costs in accuracy, processor time and battery; otherwise the note is not there.

#### Scenario: A finished live take leaves nothing behind for the next one

<!-- rule: Z6-142 -->

- **WHEN** a live take ended, was cancelled or changed to another mode
- **THEN** Its audio is no longer passed on, so nothing more reaches its text.
- **NEVER** The next take feeds the text of an earlier one.

### Requirement: Words appear while the user is still speaking

During a live take Handy SHALL show the words spoken so far and refresh them about every one and a half seconds. The amount of audio read for one refresh stays small however long the take is, and a failed or late refresh never ends the take.

#### Scenario: The live text is refreshed after 1.5 seconds of new speech or at a pause

<!-- rule: T-205 -->

- **WHEN** a live take gets new speech
- **THEN** The live text is read again after 1.5 s of new speech, or at once when the speaker pauses.

#### Scenario: Every update carries the whole text so far

<!-- rule: T-170 -->

- **WHEN** one reading of a live take ends
- **THEN** The event live-transcription-chunk carries the whole text so far with a rising index and is_final false.
- **NEVER** Only the new words are sent and the views lose the rest.

#### Scenario: Long speech without a pause: older words are fixed at a word start

<!-- rule: T-125 -->

- **WHEN** someone speaks for more than 6 s without a pause and the engine gives a time for each word
- **THEN** The words before the last 2.5 s are fixed, and only the audio from the next word on is read again.
- **NEVER** The cut goes through a word.

#### Scenario: Long speech without word times: all shown words are fixed

<!-- rule: K2-040 -->

- **WHEN** someone speaks for more than 6 s without a pause and the engine gives no time for each word, or no word starts in the last 2.5 s
- **THEN** All words shown so far are fixed, and the next reading starts where this one ended.
- **NEVER** Words stand twice in the live text.

#### Scenario: A pause without new sound keeps the words as they are

<!-- rule: K2-041 -->

- **WHEN** a pause comes, no sound was added since the last reading, and the words shown were enough for the speech heard
- **THEN** The words shown are fixed in the live text as they are.
- **NEVER** The last words change or vanish during the pause.

#### Scenario: Audio before the open part is read along for context

<!-- rule: T-126 -->

- **WHEN** the open part of a live take is fixed at a pause or at stop, and the engine gives a time for each word
- **THEN** 4 s of audio before it (8 s at stop) are read along, and only the words of the open part are kept.
- **NEVER** Words from before the open part appear twice.

#### Scenario: Too few words for the speech heard: read again with what follows

<!-- rule: T-123 -->

- **WHEN** a reading gives fewer than 0.8 words per second for the part of the take it covers, and this part is 0.6 to 20 s long
- **THEN** That part stays open and is read again together with what follows.
- **NEVER** Real speech is fixed as almost empty text.

#### Scenario: A part without recognisable words is closed after 20 seconds

<!-- rule: T-124 -->

- **WHEN** a part of the take stays open for more than 20 s because too few words are recognised, for example noise
- **THEN** It is fixed as it is.
- **NEVER** Each reading takes in an ever longer part of the take.

#### Scenario: Only one reading runs at a time

<!-- rule: T-127 -->

- **WHEN** new audio arrives faster than the engine can read it
- **THEN** One reading at a time works through what waits, in order; no second one starts.

#### Scenario: On a slow PC only one waiting pause is kept

<!-- rule: T-128 -->

- **WHEN** the live text falls behind over several pauses and nothing was undone
- **THEN** Only the newest pause waits to be read, because its audio holds the earlier ones too.
- **NEVER** One copy of the take is kept per pause, so that a long take on a slow PC runs out of memory.

#### Scenario: A waiting pause is not pushed out by speech that follows

<!-- rule: T-129 -->

- **WHEN** audio from the middle of a sentence arrives while a pause still waits to be read
- **THEN** The waiting pause keeps its place.
- **NEVER** The words before that pause are never fixed.

#### Scenario: A failed reading leaves the shown words and the take alone

<!-- rule: K2-032 -->

- **WHEN** one reading of the live text fails
- **THEN** The words shown so far stay, the take goes on, and the next reading takes in the same audio again.
- **NEVER** Words disappear from the box or the take ends.

#### Scenario: A folder job on the same engine delays the live text, never skips it

<!-- rule: K2-033 -->

- **WHEN** the live text is due while the engine reads a piece of a file from a watched folder
- **THEN** It waits for that piece and comes later.
- **NEVER** A stretch of speech is missing from the live text.

### Requirement: At stop only the end of a live take is read

When a live take stops, Handy SHALL build the final text from the text already fixed during the take plus one reading of the audio after it, so that no part stands twice. It reads the whole take again when words were undone without word times, when an engine without word times failed to read a part, or when no live text is ready to use. When that reading of the whole take fails too, the words shown last are delivered.

#### Scenario: Parakeet: the shown words plus the last seconds are the transcript

<!-- rule: T-108 -->

- **WHEN** a live take with an engine that gives a time for each word (Parakeet) stops
- **THEN** The words shown so far plus a reading of the last seconds are the transcript.
- **NEVER** The whole take is read a second time, unless the live text is empty or cannot be used.

#### Scenario: Whisper: the text fixed at pauses plus the rest is the transcript

<!-- rule: T-109 -->

- **WHEN** a live take with an engine without word times (Whisper) stops and nothing was undone
- **THEN** The parts fixed at pauses plus one reading of the audio after the last of them are the transcript.
- **NEVER** Text that was cut in the middle of a word is delivered.

#### Scenario: Less than 3 seconds after the last fixed part are read together with it

<!-- rule: T-118 -->

- **WHEN** a live take with an engine without word times stops and less than 3 s of audio follow the last part that was read and fixed during the live take
- **THEN** That audio is read together with this part, and the new text replaces the part's text.
- **NEVER** A second of audio is read without its context, which can make Whisper invent words.

#### Scenario: Only the part that is read again is replaced

<!-- rule: T-119 -->

- **WHEN** a short end is read together with the part before it
- **THEN** Only the old text of that part is replaced, by what this reading gives; every earlier part stays, in order.
- **NEVER** The old text of that part stands beside the new one, or an earlier part is changed.

#### Scenario: A part that could not be read leads to a reading of the whole take

<!-- rule: T-112 -->

- **WHEN** reading a part meant for the final text failed during a live take with an engine without word times, even once, or the fixed text reaches beyond the recorded audio
- **THEN** The fixed text is not used and the whole take is read at stop.
- **NEVER** The fixed text with a gap is delivered although the reading of the whole take worked.

#### Scenario: Stop waits for the reading that is still running

<!-- rule: T-105 -->

- **WHEN** a live take in which nothing was undone stops while a reading of the live text is still running
- **THEN** The finish waits for it, at most 15 minutes.
- **NEVER** Two readings run on one engine at the same time.

#### Scenario: A reading that never ends: the whole take is transcribed instead

<!-- rule: T-111 -->

- **WHEN** a live reading is still busy after that wait
- **THEN** The live text is not used and the whole take is transcribed.

#### Scenario: If the last reading fails, the words from the screen are delivered

<!-- rule: F-100 -->

- **WHEN** the reading at stop fails and live text exists
- **THEN** The live text is delivered.
- **NEVER** The take is empty although words were on the screen.

#### Scenario: Custom Words and the filler filter work on live takes too

<!-- rule: T-122 -->

- **WHEN** a live take was read to its end and its text is delivered
- **THEN** Custom Words and the filler filter are applied as in any other take.

#### Scenario: The pill's estimate counts only the audio still to be read

<!-- rule: K2-037 -->

- **WHEN** a live take stops and the pill estimates the work left
- **THEN** It counts the audio still to be read: with word times the audio since the last fixed word plus 8 s before it, without them the audio since the last pause that was fixed, and the whole take when a part could not be read.
- **NEVER** The figure runs to the end long before the text, or crawls.

### Requirement: Whisper text is fixed only at pauses

For engines that give no time for each word, such as Whisper, Handy SHALL build the final text of a live take from long parts that end at a pause, each read as a whole, plus the audio after the last of them. The words shown in between are a preview and are delivered only when the reading at the stop fails.

#### Scenario: A part closes only at a pause after at least 10 seconds of speech

<!-- rule: T-113 -->

- **WHEN** Handy checks whether a part of a live take can be closed for the final text
- **THEN** It closes only at a pause, with at least 10 s of speech since the last closed part, not at stop and not together with an Undo press.

#### Scenario: Each closed part covers at least 10 seconds

<!-- rule: T-114 -->

- **WHEN** a part of a live Whisper take is closed for the final text
- **THEN** It covers at least 10 s of speech.

#### Scenario: A part of up to 20 seconds with too few words stays open

<!-- rule: T-115 -->

- **WHEN** a part of 10 to 20 s gives fewer than 0.8 words per second
- **THEN** It stays open and is read again with what follows; past 20 s it is closed as it is.

#### Scenario: Closed parts are joined in order without gaps

<!-- rule: T-116 -->

- **WHEN** two parts were closed one after the other
- **THEN** Their texts are joined in order and the next part starts where the last one ended.
- **NEVER** Audio between two closed parts is left out, or the text of a part stands twice in the final text.

#### Scenario: A part is read again as a whole when the preview had cut it

<!-- rule: K2-038 -->

- **WHEN** an engine without word times is used, a pause comes at least 10 s after the last closed part, and the preview has fixed some of the words in between
- **THEN** The whole part is read once more from its start, and that reading is the final text.
- **NEVER** The final text is put together from pieces cut in the middle of a word.

#### Scenario: A preview reading of exactly this part is reused

<!-- rule: T-121 -->

- **WHEN** a part closes and the last preview reading covered exactly that part
- **THEN** That reading is used; no second one is made.

#### Scenario: Nothing said since the last reading: the shown words are final

<!-- rule: K2-039 -->

- **WHEN** a pause closes such a part and nothing was said since the last preview reading
- **THEN** The words shown become the final text of this part without a new reading.
- **NEVER** The same audio is read twice for nothing.

#### Scenario: Engines with word times skip this step

<!-- rule: T-120 -->

- **WHEN** the engine gives a time for each word (Parakeet)
- **THEN** No such parts are read; the live words themselves become the final text.

### Requirement: Undo last word takes back exactly the last word

During a live take with an engine that gives word times, Handy SHALL remove one spoken word for each press of the Undo word shortcut, and more words one after the other while it is held, from the text and from the audio the final text is made from. What was said after a press stays, and nothing else is removed.

#### Scenario: Engines without word times: nothing is removed

<!-- rule: T-130 -->

- **WHEN** Undo word is pressed in a live take with an engine that gives no word times, such as Whisper
- **THEN** Nothing is removed.
- **NEVER** A whole sentence is removed.

#### Scenario: The cut is made at the word's own time in the take

<!-- rule: K2-034 -->

- **WHEN** the engine gives a time for each word
- **THEN** The time counts from the start of the take, and a time below zero counts as the start of the audio that was read.
- **NEVER** Undo word cuts the audio at the wrong place.

#### Scenario: Holding the key removes one word after another

<!-- rule: T-134 -->

- **WHEN** the Undo word key is held
- **THEN** One word goes at once, then after 450 ms one more every 150 ms until the key is released, at most 60 more.

#### Scenario: Key repeat of the system does not speed it up

<!-- rule: T-135 -->

- **WHEN** the system repeats the held Undo key
- **THEN** No second row of removals starts.

#### Scenario: More presses than words do no harm

<!-- rule: K2-042 -->

- **WHEN** more Undo presses wait than there are words left
- **THEN** One word goes for each press while there are words; the rest of the presses do nothing and the take goes on.
- **NEVER** An error, or audio before the first word is cut.

#### Scenario: Without a live take the shortcut does nothing

<!-- rule: K2-043 -->

- **WHEN** Undo word is pressed when no live take runs
- **THEN** Nothing happens: no text and no recording is changed.
- **NEVER** A finished take is cut.

#### Scenario: Quick presses add up

<!-- rule: T-166 -->

- **WHEN** Undo word is pressed several times before the live text was refreshed
- **THEN** The presses are added up and carried out together.
- **NEVER** A press gets lost.

#### Scenario: Presses with speech between them each keep their own place

<!-- rule: T-167 -->

- **WHEN** Undo is pressed, more is said so that the live text is due again, and Undo is pressed once more before the live text has caught up
- **THEN** Each press removes the last word that was said before it.
- **NEVER** The second press removes a word said before the first.

#### Scenario: A word said after the press stays

<!-- rule: T-132 -->

- **WHEN** a word is cut out of the take while more audio and more Undo presses wait
- **THEN** Waiting audio that still holds the removed word is dropped, and each waiting press keeps its own audio with the same cut made in it.
- **NEVER** A second press cuts words said after it.

#### Scenario: At stop only the waiting Undo presses are kept

<!-- rule: T-133 -->

- **WHEN** the take stops while readings wait
- **THEN** Only the Undo presses are kept, in order; the last reading covers all the audio.

#### Scenario: A press at the moment of stopping counts fully or not at all

<!-- rule: T-106 -->

- **WHEN** Undo word is pressed at the moment the take stops
- **THEN** The press is either finished before the text is built or finds the take stopped.
- **NEVER** Half an undo is applied.

#### Scenario: All presses are applied before the take is read

<!-- rule: T-107 -->

- **WHEN** a live take with Undo presses stops
- **THEN** All presses are applied to the audio before it is transcribed, and before Handy saves it from memory.
- **NEVER** Removed words come back in the text.

#### Scenario: A press the recorder missed is made up for after stop

<!-- rule: T-168 -->

- **WHEN** the recorder could no longer make an Undo cut because the take had stopped
- **THEN** The same cut is made on the stopped audio, in order, with the same result.

#### Scenario: Undo in a take without word times: the whole take is transcribed

<!-- rule: T-110 -->

- **WHEN** Undo word was pressed in a live take with an engine that gives no word times
- **THEN** The whole take is transcribed at stop.

#### Scenario: Undo word is not offered on Linux

<!-- rule: G-352 -->

- **WHEN** the General page is open on Linux
- **THEN** The Undo word switch is not on the page, because its shortcut is never registered there.

### Requirement: Live text can be switched on or off during a take

Handy SHALL let the user switch the live text box on or off in the middle of a take. The take goes on, and the text already made before the switch is part of the final text exactly once.

#### Scenario: Switched on during a normal take, the take becomes live

<!-- rule: T-136 -->

- **WHEN** the live text box is switched on during a take that is being transcribed in pieces
- **THEN** The take becomes live from there and is finished as a live take.

#### Scenario: The live text starts with everything said so far

<!-- rule: Z6-355 -->

- **WHEN** the live text is switched on during a take
- **THEN** It gets the audio kept so far and the take goes on unchanged.
- **NEVER** The take loses its beginning.

#### Scenario: The words said so far are read at once

<!-- rule: K2-044 -->

- **WHEN** the live text box is switched on during a take
- **THEN** What was said and not transcribed yet is read at once, without waiting for the next pause.
- **NEVER** The box stays empty until the user pauses.

#### Scenario: Pieces read before the switch are not read again

<!-- rule: K2-036 -->

- **WHEN** the live text box was switched on during a take with Whisper, after some pieces of the take had been read
- **THEN** The text of the pieces read before the switch is part of the final text and their audio is not read again.
- **NEVER** The first part of the take is missing or stands twice.

#### Scenario: Undo stops at the text from before the switch

<!-- rule: K2-035 -->

- **WHEN** the live text box was switched on during a take and Undo word is pressed until only the text from before the switch is left
- **THEN** That text stays; Undo removes only words said after the switch.
- **NEVER** A whole piece that was already transcribed disappears.

#### Scenario: If the audio so far cannot be read, the take still goes on

<!-- rule: Z6-141 -->

- **WHEN** the audio so far cannot be read
- **THEN** The live text gets none and the take goes on.

#### Scenario: Without a take there is no audio to show

<!-- rule: Z6-140 -->

- **WHEN** the audio so far is asked for and no take runs
- **THEN** Nothing is given.
- **NEVER** The audio of the last take is shown as the current one.

#### Scenario: Switched off, the box goes at once and the take goes on

<!-- rule: K4-073 -->

- **WHEN** The live text box is switched off, by the T on the pill, its shortcut or the settings page, during a take
- **THEN** The box goes at once, without the 14 s it stays after a normal end; the take and its text go on.
- **NEVER** The box stays over the user's work although it was switched off.

#### Scenario: The switch on the General page follows the pill

<!-- rule: G-356 -->

- **WHEN** the T button on the pill or its shortcut switches the live text box
- **THEN** The switch on the open General page follows.

#### Scenario: A take that becomes live midway gets the Undo word shortcut too

<!-- rule: M3-003 -->

- **WHEN** the live text box is switched on during a take on Windows or macOS, the take becomes live by that, and the Undo word option is on
- **THEN** The Undo word shortcut gets its keys at that moment and works until the take ends.
- **NEVER** The user sees the live text but Undo word does nothing until the next take.

### Requirement: The live text box is only used where it can work

The live text box SHALL not appear with a model that runs online, and the settings page SHALL say why and which models work. On systems where the box cannot be placed safely there is no box, and takes work without it.

#### Scenario: API, NVIDIA, OpenRouter and the STT server count as online

<!-- rule: K3-146 -->

- **WHEN** the live text box is asked for with API Transcription, NVIDIA, OpenRouter or the STT server as the model
- **THEN** Handy treats these four as online and shows no live text; every other model, also FLM on the NPU, may have it.
- **NEVER** A new online engine shows an empty box for the whole take.

#### Scenario: Switching it on with an online model is refused with a reason

<!-- rule: G-353 -->

- **WHEN** the live text box is switched on while the chosen model runs online
- **THEN** It stays off and a message names the downloaded models it works with, or says that none is downloaded.

#### Scenario: The T button and the shortcut are refused as well

<!-- rule: D-361 -->

- **WHEN** the live text box is switched on in any other way while API Transcription, NVIDIA, OpenRouter or the STT server is the dictation model
- **THEN** The command returns an error and the box stays off.

#### Scenario: An online model chosen later: the page says that the box cannot work

<!-- rule: G-354 -->

- **WHEN** the live text box is on and an online model is chosen afterwards
- **THEN** The setting stays on and a line says that the box cannot work with this model.

#### Scenario: With an online model the switch promises no options

<!-- rule: K3-147 -->

- **WHEN** The live text box is off and the chosen model runs online
- **THEN** The switch does not promise more options below it.
- **NEVER** The user switches it on to see options and gets none.

#### Scenario: No live text box on Wayland and macOS

<!-- rule: T-312 -->

- **WHEN** live text is on in a Linux Wayland session, or on macOS
- **THEN** No live text box is made and the take works without it.
- **NEVER** A window that could take the focus gets the paste.

#### Scenario: With the pill switched off there is no live text box, but the take still runs live

<!-- rule: M3-001 -->

- **WHEN** Overlay Position is None, and the live text box or "Show the text as it's transcribed" is switched on
- **THEN** No live text box appears, neither during a take nor after it stops; a take that is live stays live, and its words are still shown on the Current Audio page and in the floating transcript window.
- **NEVER** A text box stands on the screen although the user wants nothing there, or the take loses its live text because the box is missing.

### Requirement: The live text box never disturbs the work below it

The live text box SHALL be for reading only: it never takes the keyboard focus, lets clicks through, stays clear of the recording pill and is not on the screen while there is no text.

#### Scenario: The box takes no focus and lets clicks through

<!-- rule: T-313 -->

- **WHEN** the live text box is on screen
- **THEN** It never takes focus and clicks go through it.
- **NEVER** The paste lands in the box.

#### Scenario: The box is centred on the pill, 8 pixels away from it

<!-- rule: K4-045 -->

- **WHEN** The live text box appears next to a pill of any size
- **THEN** It has the same middle as the pill and 8 px between them; "Whole text" is as high as the chosen lines, at most half of the screen.
- **NEVER** The box covers the pill.

#### Scenario: The box grows away from the pill

<!-- rule: H1-091 -->

- **WHEN** the pill is at the top of the screen
- **THEN** The live text box sits under it and grows down; with the pill at the bottom it sits above and grows up.
- **NEVER** The box covers the pill.

#### Scenario: No empty box before the first word

<!-- rule: G-444 -->

- **WHEN** a take runs and nothing was heard yet
- **THEN** No empty box is on the screen.

#### Scenario: A take uses the look that is stored when it starts

<!-- rule: K4-047 -->

- **WHEN** A take starts and the live text box appears
- **THEN** The box gets mode, fading, side of the pill and text size (11 to 28) as they are stored at this moment, and on Windows it is on top of other windows.
- **NEVER** A look changed a minute ago is used only after a restart.

### Requirement: The user chooses how the live text box looks

Handy SHALL offer the content, width, height, text size and fading of the live text box, start with quiet defaults, and keep every value inside the allowed range.

#### Scenario: After a fresh install all live extras are off

<!-- rule: H6-085 -->

- **WHEN** Handy was freshly installed
- **THEN** The live text box, the pause button, Undo word and the text shown after stop are off.

#### Scenario: The box starts as one line, 460 pixels wide, text size 15

<!-- rule: H6-084 -->

- **WHEN** a fresh install, or settings that lack these values; the live text box is switched on
- **THEN** It shows the last words in one line, 460 logical pixels wide, with a text size of 15, without fading; "whole text" uses 6 lines.

#### Scenario: The page offers fixed widths, text sizes and heights

<!-- rule: H6-086 -->

- **WHEN** The look of the live text box is chosen
- **THEN** Widths 360, 460, 640 and 860, text sizes 13, 15, 18 and 22, and 3, 6, 10 or 16 lines are offered.

#### Scenario: The height is only offered for the whole text

<!-- rule: G-355 -->

- **WHEN** the box shows the last words only
- **THEN** The height is not offered.

#### Scenario: Six lines is shown until another height is chosen

<!-- rule: K3-148 -->

- **WHEN** The live text box shows the whole text and no height was ever chosen
- **THEN** 6 lines is shown as the choice; another height is saved at once as a number of lines.

#### Scenario: Text size 15 is shown until another size is chosen

<!-- rule: K3-149 -->

- **WHEN** The text size of the live text box is changed
- **THEN** It is saved as a size in pixels and used by the box; 15 is shown when none was chosen.

#### Scenario: The shortcut for the box stands with its options

<!-- rule: K3-150 -->

- **WHEN** The live text box is on
- **THEN** A row to set the shortcut for switching it on and off stands with its options.

#### Scenario: Widths outside 240 to 1200 are corrected

<!-- rule: D-101 -->

- **WHEN** A live text width outside 240-1200 is sent
- **THEN** The nearest allowed value is stored, and an open live text box changes at once.

#### Scenario: Text sizes outside 11 to 28 are corrected

<!-- rule: Z1-118 -->

- **WHEN** A live text size outside 11-28 is sent
- **THEN** The nearest allowed value is stored, and an open live text box changes at once.

#### Scenario: Heights outside 2 to 30 lines are corrected

<!-- rule: Z1-120 -->

- **WHEN** A number of live text lines outside 2-30 is sent
- **THEN** The nearest allowed value is stored, and an open live text box changes at once.

#### Scenario: The one-line box is as high as its text size needs

<!-- rule: K4-044 -->

- **WHEN** The live text box shows the last words
- **THEN** It is one line high for the chosen text size (40 px at size 15, 8/3 of the size) and has the chosen width.
- **NEVER** A big text size is cut off at the bottom.

#### Scenario: The whole-text box never takes more than half of the screen

<!-- rule: T-314 -->

- **WHEN** 'Whole text' is shown with many lines or a large font
- **THEN** The box takes 2-30 lines at 11-28 px and never more than half of the screen.

### Requirement: The live text is easy to follow with the eyes

The live text box SHALL bring new words in gently, SHALL keep the newest lines in view when it shows the whole text, and SHALL respect the system setting for less motion.

#### Scenario: New words are typed in letter by letter

<!-- rule: T-445 -->

- **WHEN** new live text arrives
- **THEN** Its new letters are typed in at 8 to 45 ms each, so that up to about 110 new letters take at most 0.9 s.

#### Scenario: Words that stayed the same are not typed again

<!-- rule: T-501 -->

- **WHEN** a new reading corrects the last words
- **THEN** The part that stayed the same is not typed again.
- **NEVER** The whole text flickers.

#### Scenario: Final text, or less motion: the text appears at once

<!-- rule: G-442 -->

- **WHEN** the system asks for less motion, or the final text of a take arrives
- **THEN** The whole text appears at once instead of letter by letter.

#### Scenario: Long text: the newest lines stay in view

<!-- rule: H1-092 -->

- **WHEN** whole text is chosen and the text is longer than the box may be
- **THEN** The newest lines stay in view; the oldest slide out at the top, faded.
- **NEVER** The box stops at the first lines.

#### Scenario: With fading on, the box fades after 3 quiet seconds

<!-- rule: G-443 -->

- **WHEN** fading is on and no new word came for 3 seconds
- **THEN** The box fades; the next word brings it back. With fading off it stays.

#### Scenario: A new take starts with an empty box

<!-- rule: T-448 -->

- **WHEN** a new take begins
- **THEN** The box is emptied; showing it again after a pause keeps the text.
- **NEVER** Text of the last take stands in the new one.

### Requirement: The live text box leaves calmly after the take

After a take the live text box SHALL stay just long enough to read the last words and then go by itself, unless a new take needs it.

#### Scenario: The final text stays 1.5 seconds

<!-- rule: G-441 -->

- **WHEN** a take ends
- **THEN** The box goes 1.5 s after the final text came or was typed in completely; it waits at most 12 s for the typing.

#### Scenario: Text that came last is still typed in before the box goes

<!-- rule: H1-093 -->

- **WHEN** the box is told to hide right after new text came
- **THEN** The text is still typed in before the box goes.
- **NEVER** The last words of a take are never seen.

#### Scenario: A new take keeps the box open

<!-- rule: G-440 -->

- **WHEN** a new take starts while the last text still fades out
- **THEN** The box stays for the new take.
- **NEVER** The box of the new take disappears after a second.

#### Scenario: The window behind the box is closed after 14 seconds at the latest

<!-- rule: T-302 -->

- **WHEN** a take with the live text box ends
- **THEN** Its window stays up to 14 s so that the text can finish and be read, unless a new take starts.

### Requirement: The text can be shown while a stopped take is transcribed

With "Show the text as it's transcribed" on, a take without live text SHALL show its text in the live text box after it stops, wherever this box exists. The box is only for watching and changes nothing about what is delivered.

#### Scenario: The switch is saved and counts for the next take

<!-- rule: K6-003 -->

- **WHEN** the switch "Show the text as it's transcribed" under General > Transcription is changed
- **THEN** The setting live_text_after_stop follows it and counts for the next take; the switch can be used while the live text box itself is off; it is there on every system.

#### Scenario: The text appears after stop and grows piece by piece

<!-- rule: T-174 -->

- **WHEN** "Show the text as it's transcribed" is on for a take in pieces that was not live
- **THEN** The live text box appears after stop and grows piece by piece.

#### Scenario: A take read in one go shows its final wording

<!-- rule: K2-029 -->

- **WHEN** "show the text after stop" is on and a take not cut into pieces is ready
- **THEN** The live text box shows the final text (converted and post-processed), without the prefix and suffix that are pasted with it.
- **NEVER** The box shows another wording than the one pasted, apart from the prefix and suffix.

#### Scenario: The live text box is not opened a second time

<!-- rule: T-315 -->

- **WHEN** 'show the text as it is transcribed' is on and the live text box is on as well
- **THEN** The box is not opened a second time at stop.

### Requirement: The Current Audio page follows the take

While it is open, the Current Audio page SHALL show the text of the running take, or of the last one, as one whole text that can be copied.

#### Scenario: The first take of a visit shows that it is recording

<!-- rule: Z3-290 -->

- **WHEN** The first take since the page was opened runs and has no words yet
- **THEN** The box says that it is recording instead of the idle hint.
- **NEVER** The page looks as if nothing happens.

#### Scenario: Every update replaces the text on the page

<!-- rule: Z3-287 -->

- **WHEN** Words arrive while a take is live
- **THEN** Each message holds the whole text so far and replaces the last one.
- **NEVER** The same words are shown again and again.

#### Scenario: The last text stays until the new take has words

<!-- rule: G-434 -->

- **WHEN** a new take starts (event live-transcription-reset)
- **THEN** The page shows the recording mark and keeps the last transcript until the new take has text; the floating window empties at once instead.

#### Scenario: The page scrolls to the newest words

<!-- rule: Z3-284 -->

- **WHEN** New words arrive on the Current Audio page
- **THEN** The text box scrolls to its end.
- **NEVER** The newest words are out of view.

#### Scenario: Line breaks are kept

<!-- rule: Z3-291 -->

- **WHEN** The text has line breaks (paragraphs, speakers)
- **THEN** They are shown.
- **NEVER** All runs into one line.

#### Scenario: Copy takes the whole text

<!-- rule: Z3-283 -->

- **WHEN** Copy is pressed on the Current Audio page
- **THEN** The whole text on the page goes to the clipboard, without spaces at its ends.

#### Scenario: Without text there is nothing to copy

<!-- rule: G-436 -->

- **WHEN** there is no text
- **THEN** Nothing is copied; the Copy button is not shown.

#### Scenario: Leaving the page ends its listening

<!-- rule: Z3-288 -->

- **WHEN** The Current Audio page is left
- **THEN** It stops listening; when it is opened again it is empty until new text comes.
- **NEVER** Text is set twice after some visits.

#### Scenario: The hint leads to the transcription mode

<!-- rule: G-526 -->

- **WHEN** the hint under Current Audio is followed
- **THEN** General opens, where the transcription mode is set.

#### Scenario: The page opens the floating window

<!-- rule: Z3-289 -->

- **WHEN** "Open floating window" is pressed on the Current Audio page
- **THEN** The floating transcript window opens.

#### Scenario: The text of a take that was not live appears when it is ready

<!-- rule: M3-002 -->

- **WHEN** a take that was not live has been transcribed, and the Current Audio page or the floating transcript window is open
- **THEN** The whole text of the take appears there as it was transcribed, before any AI post-processing, and the sign that a recording runs goes.
- **NEVER** The page or the window stays empty for everybody who dictates without live text.

### Requirement: The floating transcript window shows the same text beside other work

Handy SHALL offer a separate, resizable window that shows the text of the take while the user works in other programs. Its problems never stop dictation.

#### Scenario: It opens with the focus and closing only hides it

<!-- rule: T-317 -->

- **WHEN** the user opens the floating transcription window
- **THEN** It is shown and gets the focus; closing only hides it.

#### Scenario: A new take empties the window and shows that it listens

<!-- rule: G-437 -->

- **WHEN** a new take starts while the floating window is open
- **THEN** The window empties and shows that it listens.

#### Scenario: Every update replaces the shown text

<!-- rule: H1-094 -->

- **WHEN** new live text reaches the floating window during a take
- **THEN** It replaces the text shown, as every update carries the whole text so far.
- **NEVER** Words are shown twice.

#### Scenario: The final text ends the listening sign

<!-- rule: T-453 -->

- **WHEN** the final text arrives
- **THEN** The floating window shows it and stops Listening.

#### Scenario: The window scrolls to the newest words

<!-- rule: Z5-333 -->

- **WHEN** new words come into the full floating window
- **THEN** It scrolls to the newest.
- **NEVER** The newest words are below the edge.

#### Scenario: Copy takes the whole text and confirms it for 2 seconds

<!-- rule: T-454 -->

- **WHEN** Copy is clicked in the floating window
- **THEN** The whole shown text goes to the clipboard and the button says so for 2 s.

#### Scenario: Without text there is no Copy button

<!-- rule: G-438 -->

- **WHEN** the floating window has no text
- **THEN** It has no Copy button.

#### Scenario: An idle window says that it waits

<!-- rule: K5-145 -->

- **WHEN** the floating window is open, no take runs and it has no text
- **THEN** One line says that it waits for a recording; the line goes as soon as a take starts or text is there.
- **NEVER** An empty window that looks broken, or the waiting line stays while words come in.

#### Scenario: A model name that cannot be read does not matter

<!-- rule: G-439 -->

- **WHEN** the name of the model cannot be read
- **THEN** The footer shows the earlier name or none; the text still works.

#### Scenario: If the window cannot be made, dictation still works

<!-- rule: K4-052 -->

- **WHEN** The floating transcript window cannot be made at the start
- **THEN** Handy starts and dictates; the log has an error with the reason; opening the window later does nothing.

#### Scenario: On macOS the window follows to every Space

<!-- rule: K4-053 -->

- **WHEN** macOS, the floating transcript window is open and the user changes to another Space
- **THEN** The window is there too, above normal windows; it can be resized, down to 400 x 150.
- **NEVER** The transcript stays behind on the first Space.

#### Scenario: The window has the colours chosen in Handy

<!-- rule: K6-048 -->

- **WHEN** the user picks Light or Dark in Handy while the system uses the other one, and opens the floating transcription window
- **THEN** The window has the colours the user picked; with System it follows the system, also while it is open.
- **NEVER** A white window beside a dark app.

#### Scenario: Keyboard focus on Copy is clearly visible

<!-- rule: K6-050 -->

- **WHEN** Copy in the floating transcription window is reached with the Tab key
- **THEN** A clear cyan frame is around the button, in light and dark.

#### Scenario: The window speaks the language of the app

<!-- rule: K6-059 -->

- **WHEN** Handy was started with another app language than English and the floating transcription window is open
- **THEN** Its words (Listening, Copy, Copied) are in the language of the app.
- **NEVER** Raw key names are shown.

### Requirement: Both text windows work in the installed program

The live text box and the floating transcript window SHALL each have a page of their own in the built program, so that neither is empty after installation.

#### Scenario: The floating window has its own page

<!-- rule: K6-058 -->

- **WHEN** the floating transcription window is opened in the installed program
- **THEN** It shows the text and its footer; its page is a separate one at src/floating/index.html.
- **NEVER** An empty window in the installed program.

#### Scenario: The live text box has its own page

<!-- rule: K6-056 -->

- **WHEN** the live text box is switched on in the installed program, on Windows or on Linux with X11, and a take starts
- **THEN** The box shows the words; its page is a separate one at src/livetext/index.html.
- **NEVER** An empty box in the installed program.

#### Scenario: The live text box carries no text of Handy itself

<!-- rule: K6-057 -->

- **WHEN** the live text box is shown in any language
- **THEN** It holds only the words of the user, no text of Handy itself, so its page loads no translations and starts fast; a text of Handy put into it needs the translations loaded there first.
- **NEVER** A raw key name is shown over the words of the user.
