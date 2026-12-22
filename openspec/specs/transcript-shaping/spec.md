# transcript-shaping

## Purpose

What Handy does to recognised words before they are delivered: the user's Custom Words, the removal of filler sounds and engine loops, holding back phrases that engines invent on silence, and the user's own text before and after. Turning speech into words belongs to take-transcription, Chinese variants and translation to language-and-translation, rewriting by an AI model to post-processing, and the paste itself to text-delivery.

## Requirements

### Requirement: Custom Words repair names and jargon

Handy SHALL replace heard words that look or sound like one of the user's Custom Words with the spelling the user entered, also when the engine split the name into two or three words.

#### Scenario: A word that sounds right but is spelled differently is corrected

<!-- rule: X-011 -->

- **WHEN** A heard word sounds like a Custom Word but is spelled differently
- **THEN** Only 30 % of the spelling difference counts, so a word whose spelling alone would be too far away can still be replaced.
- **NEVER** A name is left wrong only because the engine wrote it as it sounds.

#### Scenario: A name heard as two or three words becomes one word

<!-- rule: X-013 -->

- **WHEN** The engine wrote one Custom Word as two or three separate words ("Open AI", "Charge B")
- **THEN** The group is tried as a whole before its single words, and what fits is written as the one Custom Word.
- **NEVER** "Charge B" is corrected in its first half and the "B" stays behind.

#### Scenario: Capital letters follow the spoken word

<!-- rule: X-014 -->

- **WHEN** A replaced word of two or more letters was heard all in capitals, or a replaced word with a capital first letter
- **THEN** The Custom Word is written all in capitals, or with a capital first letter and the rest as the user entered it; signs around it stay. A word in capitals with a sign behind it ("GPT,") counts as one with a capital first letter; with a sign in front of it the Custom Word is used as entered.

#### Scenario: A word heard in small letters takes the user's exact spelling

<!-- rule: Z6-249 -->

- **WHEN** the heard word is in small letters
- **THEN** The Custom Word is used exactly as entered.

#### Scenario: For a group of words the first one decides about capitals

<!-- rule: Z6-246 -->

- **WHEN** several words become one Custom Word, and the first of them is longer than one letter
- **THEN** The capitals of the first heard word decide.

#### Scenario: The comma or full stop beside a corrected word stays

<!-- rule: X-015 -->

- **WHEN** A replaced word has a comma, a full stop or another plain sign directly before or after it
- **THEN** The sign stays where it was.
- **NEVER** The comma after a corrected name is lost.

#### Scenario: Several closing signs all stay, and a digit is not doubled

<!-- rule: Z6-251 -->

- **WHEN** A corrected word ends with several plain signs ("hello...") or with a digit ("GPT4")
- **THEN** All the signs stay after the correction and the digit appears once.
- **NEVER** "GPT4" becomes "GPT-44" when the Custom Word is "GPT-4".

### Requirement: A word is replaced only when it is close enough to a Custom Word

A heard word, or two or three neighbouring words read as one, SHALL be replaced only when it is close enough to a Custom Word in length, spelling and sound; how close is close enough is one threshold the user can change.

#### Scenario: A fresh install uses the careful threshold 0.18

<!-- rule: H6-002 -->

- **WHEN** Handy is freshly installed, or the settings hold no threshold for Custom Words
- **THEN** A heard word is replaced only when its difference score is below 0.18; the value can be changed on the Debug page.
- **NEVER** A higher default replaces words the user really said.

#### Scenario: The threshold is a slider from 0 to 1 on the Debug page

<!-- rule: K1-153 -->

- **WHEN** The slider "Word Correction Threshold" on the Debug page is moved
- **THEN** The setting word_correction_threshold takes a value from 0.00 to 1.00 in steps of 0.01, shown with two decimals, and counts for the next take; a higher value means that less similar words are replaced too.

#### Scenario: Of several candidates the closest one wins

<!-- rule: X-012 -->

- **WHEN** Several Custom Words are near a heard word
- **THEN** Only one whose score is below the threshold is taken, and of those the closest; with equal scores the one that stands first in the list.

#### Scenario: A word of clearly different length is never replaced

<!-- rule: X-010 -->

- **WHEN** A heard word and a Custom Word differ in length by more than a quarter of the longer one and by more than 2 letters
- **THEN** They are not compared and the heard word stays.
- **NEVER** "openaigpt" becomes "OpenAI" and the rest is lost, or a short common word turns into a long Custom Word.

#### Scenario: Empty and very long words are not compared

<!-- rule: X-016 -->

- **WHEN** A heard word, or a group of up to three joined words, is empty or longer than 50 bytes (50 plain letters; an accented letter counts at least double)
- **THEN** It is not compared with Custom Words and stays as it is.

#### Scenario: Without Custom Words no word is replaced

<!-- rule: Z6-241 -->

- **WHEN** The list of Custom Words is empty
- **THEN** No word is corrected, whatever the threshold is.

### Requirement: The list of Custom Words changes one word at a time

The list of Custom Words SHALL follow each single change the user makes, without losing or reordering the other words, and SHALL keep working with entries from older versions.

#### Scenario: Removing one word leaves the others in order

<!-- rule: K4-110 -->

- **WHEN** The X on a custom word is pressed
- **THEN** Only this word goes, at once and without a question; the others keep their order.

#### Scenario: Quick changes one after the other do not undo each other

<!-- rule: K4-111 -->

- **WHEN** Several custom words are removed or added quickly one after the other
- **THEN** A word can be changed again only when the last change is stored, so none is lost.
- **NEVER** The second change is built on the old list and brings a removed word back.

#### Scenario: An old entry with a space in it still matches

<!-- rule: Z6-242 -->

- **WHEN** A Custom Word from older settings has a space in it ("MacBook Pro")
- **THEN** It is compared without the space and written with it.
- **NEVER** An old entry stops working.

#### Scenario: Enter adds a word at the end, and a word already there is refused

<!-- rule: M4-018 -->

- **WHEN** A word is typed into the Custom Words field and Enter is pressed
- **THEN** It is added at the end of the list; a word that is already there is refused with a message that it already exists, and the list stays as it is.
- **NEVER** The same word stands in the list twice.

#### Scenario: Only single words of at most 50 characters are added

<!-- rule: M4-019 -->

- **WHEN** An entry with a space inside it or with more than 50 characters is typed into the Custom Words field and Enter is pressed
- **THEN** It is not added; the list stays as it is, and the entry stays in the field, where it can be corrected.

### Requirement: Filler sounds and engine loops are removed

Handy SHALL take filler sounds, stutters and the word loops of a confused engine out of the text, and SHALL keep doubled words and repeated figures as they were said.

#### Scenario: "um", "uh" and "hm" disappear from an English text

<!-- rule: X-004 -->

- **WHEN** A hesitation sound such as um, umm, uh, uhm, ah, eh, hm or hmm stands in an English text as a word of its own, in small or capital letters
- **THEN** It is removed together with one comma or full stop directly after it.
- **NEVER** Letters are removed from inside another word such as "umbrella" or "human".

#### Scenario: A stuttered short word is written once

<!-- rule: X-005 -->

- **WHEN** A word of one or two letters comes three or more times in a row ("I I I think")
- **THEN** One of them is left; two in a row stay as they are.
- **NEVER** "no no" is changed.

#### Scenario: A loop of a longer word shrinks to two

<!-- rule: X-006 -->

- **WHEN** A word of three or more letters comes four or more times in a row, as when an engine is caught in a loop
- **THEN** The first and the last one are kept; three in a row stay as they are.
- **NEVER** "really really really" is shortened.

#### Scenario: Repeated figures all stay

<!-- rule: X-008 -->

- **WHEN** The engine writes figures several times in a row ("0 0 0 0", "5 5 5")
- **THEN** Every one of them stays.
- **NEVER** A phone number or a code written in figures loses digits.

#### Scenario: Repeats are not joined across the end of a sentence

<!-- rule: Z6-257 -->

- **WHEN** The same word ends one sentence and starts the next ("No. No no no.")
- **THEN** The first sentence and its sign stay, and the repeats are counted anew after it, so the result is "No. no.".
- **NEVER** Two sentences are run together.

#### Scenario: The closing sign of a stuttered sentence is kept

<!-- rule: Z6-260 -->

- **WHEN** a stutter ends a sentence
- **THEN** The word with the closing sign is the one kept.

### Requirement: The text comes out as one tidy line

Whatever spacing an engine returns, the recognised text SHALL come out on one line with single spaces between the words and none at its ends; in a text with speakers this holds for the words of each speaker.

#### Scenario: Line breaks and double spaces become single spaces

<!-- rule: Z6-262 -->

- **WHEN** An engine returns text with line breaks or double spaces, with or without Custom Words in the list
- **THEN** The text comes out on one line, its words parted by one space.

#### Scenario: Nothing but spaces counts as no text

<!-- rule: Z6-256 -->

- **WHEN** a text is empty or only spaces
- **THEN** It comes back empty.

### Requirement: Files get the same clean-up as dictation

Text read from a picked file or a watched folder SHALL pass through the same Custom Words and the same removal of fillers as a dictated take.

#### Scenario: A local model reads a file

<!-- rule: Z6-084 -->

- **WHEN** a file or folder piece was read by a local model
- **THEN** Custom Words, then the filler filter are applied as in dictation.

#### Scenario: The NPU engine reads a file

<!-- rule: Z6-030 -->

- **WHEN** A file was read by the NPU engine (FastFlowLM)
- **THEN** Custom Words are applied first and the fillers are removed after them, as for a take.

#### Scenario: SenseVoice writes digits and punctuation for files

<!-- rule: Z6-063 -->

- **WHEN** a file is read by SenseVoice
- **THEN** Numbers come as digits and the text has punctuation.

### Requirement: Phrases invented on silence are not pasted

When a take holds almost no speech and its whole text is a phrase that the chosen kind of engine is known to invent on silence, Handy SHALL not paste it, and SHALL keep it where the user can still get it.

#### Scenario: "Thank you." out of a near-silent take is held back

<!-- rule: F-101 -->

- **WHEN** A take with less than 1.1 s of kept speech gives nothing but a typical phantom phrase ("Thank you.", "Cheers.", a subtitle credit), and the dictation model is not Parakeet, Moonshine or SenseVoice, which do not invent such phrases
- **THEN** Nothing is pasted; the text stays in History, and one press of Paste Last puts it in.

#### Scenario: A real sentence that starts like a phantom phrase is pasted

<!-- rule: X-017 -->

- **WHEN** A take says more than such a phrase, for example "Thank you for the report, I will check it" or "Cheers to the team"
- **THEN** It does not count as a phantom phrase; only a text that is nothing but such a phrase does.
- **NEVER** Real words are held back because they begin with "Thank you" or "Cheers".

#### Scenario: Case, spaces and signs do not hide a phantom phrase

<!-- rule: Z6-252 -->

- **WHEN** a whole text is checked for being a stock phrase
- **THEN** Case, spaces and signs do not count.

#### Scenario: Polish phantom phrases are recognised with their accents

<!-- rule: Z6-253 -->

- **WHEN** A near-silent take gives a Polish stock phrase written with its accents ("Dziękuję.")
- **THEN** It is recognised as a phantom phrase.

### Requirement: The user's own text goes around what is delivered

Handy SHALL put the text the user chose before and after a take around the delivered text only, using the pair that belongs to the way the take is delivered.

#### Scenario: The delivered text carries prefix and suffix, History does not

<!-- rule: T-100 -->

- **WHEN** A take is delivered while a text before or after it is switched on
- **THEN** Only the delivered text carries them; History keeps the transcript without them.
- **NEVER** Paste Last adds them a second time.

#### Scenario: Transcribe & Submit uses its own pair

<!-- rule: Z4-045 -->

- **WHEN** A take is delivered with Transcribe & Submit
- **THEN** The text before and after set for Transcribe & Submit is added.
- **NEVER** The pair set for plain Transcribe is added instead.

#### Scenario: Plain Transcribe and push-to-talk use the other pair

<!-- rule: Z4-046 -->

- **WHEN** A take is delivered with plain Transcribe or push-to-talk, and Transcribe & Submit has another text before or after
- **THEN** The text set for Transcribe is added; each take gets the text of its own flow only.
- **NEVER** A text meant for a chat prompt is added to plain dictation.

#### Scenario: Each flow has its own choice of new lines

<!-- rule: Z4-047 -->

- **WHEN** The new-line switches are set differently for Transcribe and for Transcribe & Submit
- **THEN** Each flow uses its own choice for the text before and for the text after.

#### Scenario: The user's own speech server adds an inner pair

<!-- rule: H6-008 -->

- **WHEN** A take came from the user's own speech server (STT server)
- **THEN** The text before and after set for that server is added first and the pair of the flow goes around it; there is one server pair for the plain text and another for the text with speakers.
- **NEVER** The plain pair is used on a text with speakers.

#### Scenario: An empty transcript stays empty

<!-- rule: D-056 -->

- **WHEN** The transcript is empty and a text before or after is switched on
- **THEN** The result stays empty.
- **NEVER** A paste is made of nothing but the user's own text before and after.

#### Scenario: A switched-on but empty text adds nothing

<!-- rule: D-345 -->

- **WHEN** The text before or the text after is switched on but its field is empty
- **THEN** Nothing is added for it, not even a line break.

### Requirement: The text before and after is set separately for each place

The text before and the text after SHALL be separate settings for each of the five places that offer them, off until the user switches them on, and kept exactly as typed.

#### Scenario: Five places, five separate pairs

<!-- rule: K5-118 -->

- **WHEN** A text before or after is set in one of the five places: Transcribe, Transcribe & Submit, STT server plain text, STT server text with speakers, Combine recordings
- **THEN** It is stored and used for that place only; Combine recordings puts the text of Transcribe around each take only when its own option for that is on.
- **NEVER** One text is added in all five places.

#### Scenario: On a fresh install all of them are off and empty

<!-- rule: H6-007 -->

- **WHEN** Handy is freshly installed and a text before or after is switched on for the first time
- **THEN** In all five places the texts start switched off and empty, and the new-line switch beside each starts on.

#### Scenario: Before and after have a switch each

<!-- rule: K5-119 -->

- **WHEN** the text before or the text after is switched on
- **THEN** Each has its own switch; both are off when nothing is stored.
- **NEVER** Text is added to dictations although the user set none.

#### Scenario: A switched-off text is hidden, not deleted

<!-- rule: G-318 -->

- **WHEN** The text before or the text after is switched off
- **THEN** Its text field and its new-line switch are hidden; the stored text stays and is there again when it is switched on.

#### Scenario: Spaces at the ends of the typed text are kept

<!-- rule: K5-120 -->

- **WHEN** a text before or after was typed and the field is left
- **THEN** It is stored exactly as typed, with spaces at its ends, and only when it changed.
- **NEVER** 'Note: ' loses its space and runs into the dictated words.

### Requirement: A space after each dictation is available on request

Handy SHALL add one space at the very end of every delivered text while Append Trailing Space is on, and none while it is off.

#### Scenario: One space follows the delivered text

<!-- rule: H6-001 -->

- **WHEN** Append Trailing Space is on and a text is delivered
- **THEN** One space is added at the very end, after the user's own text after the take; the switch is off on a fresh install.
- **NEVER** A space is added while the switch is off.

#### Scenario: The switch stands under General > Transcription

<!-- rule: K6-004 -->

- **WHEN** the switch Append Trailing Space under General > Transcription is changed
- **THEN** The setting append_trailing_space follows it; the row is there on every system.
- **NEVER** Two dictations in a row run together and the user has no switch against it.
