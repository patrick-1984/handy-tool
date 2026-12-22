# recording-durability

## Purpose

This capability keeps what the user said safe on disk: speech is written while it is spoken, an interrupted recording comes back at the next start, long takes are cut into files and joined, and the transcript is saved as a text file beside the recording. It also protects files in the recordings folder that Handy did not write. How a take starts and ends belongs to take-lifecycle, turning it into text to take-transcription, and deleting old recordings by age or number to history-retention.

## Requirements

### Requirement: Speech is written to disk while the user speaks

With crash-safe recording on, which is the default, Handy SHALL write the speech it records to the recordings folder about every half second while the user is still speaking. As long as the folder can be written, a crash of Handy costs no more than about the last second; after a power cut more can be missing.

#### Scenario: Every half second of speech is a complete page on disk

<!-- rule: T-247 -->

- **WHEN** a crash-safe take records and the recordings folder can be written
- **THEN** About every 0.5 s of recorded speech is written as a complete page and handed to the operating system at once.
- **NEVER** A crash of Handy then loses more than about a second of recorded speech.

#### Scenario: A fresh install has crash-safe recording switched on

<!-- rule: D-338 -->

- **WHEN** Handy is installed fresh, or the settings hold no choice for crash-safe recording
- **THEN** Speech is written to disk while the user speaks, as long as the recordings folder can be written.
- **NEVER** With untouched settings crash-safe recording is off.

#### Scenario: The switch in History decides about the next take

<!-- rule: K6-018 -->

- **WHEN** the switch Crash-Safe Recording on the Settings tab of History is changed
- **THEN** The choice is stored and counts from the next take; the switch is there on every system.
- **NEVER** Takes are held only in memory although the switch shows on.

#### Scenario: Without a stored choice the switch shows On

<!-- rule: K5-152 -->

- **WHEN** the settings do not hold a choice for crash-safe recording
- **THEN** The switch shows On, which is what the app then does.
- **NEVER** The page says Off while audio is written to disk, and the user switches off a protection believed to be off.

#### Scenario: Switched off: nothing on disk until the take ends

<!-- rule: D-394 -->

- **WHEN** crash-safe recording is switched off
- **THEN** No pieces are written while the user speaks; the take is saved as one WAV file at the end.

#### Scenario: The file is readable from its first moment

<!-- rule: Z1-147 -->

- **WHEN** the file for a piece is opened
- **THEN** The two header pages are written to the file at once, before any sound.
- **NEVER** An early crash leaves a file without a header, which cannot be repaired.

#### Scenario: A new file begins at a silence after 10 minutes of speech

<!-- rule: T-198 -->

- **WHEN** a take passes 10 minutes of recorded speech
- **THEN** The file is closed at the next silence and a new one starts; at 11 minutes this happens without waiting for a silence.

#### Scenario: The take is transcribed in short parts while it runs

<!-- rule: T-062 -->

- **WHEN** a take that is not live starts with crash-safe recording on
- **THEN** It is transcribed while it is recorded, in parts that are cut at pauses, or after about 45 s without one, whatever the 10-minute files on disk do; with OpenRouter and NVIDIA the parts are only kept, and the whole recording is read after the stop.

#### Scenario: Speech needs about 11 MB an hour

<!-- rule: T-257 -->

- **WHEN** a take is stored with crash-safe recording on
- **THEN** It is Opus, mono, at about 24 kbit/s, which is about 11 MB for an hour of speech.

#### Scenario: A missing recordings folder is made when a take starts

<!-- rule: Z1-145 -->

- **WHEN** The recordings folder does not exist when a take starts with crash-safe recording on
- **THEN** It is made.
- **NEVER** The take fails.

### Requirement: An interrupted recording comes back at the next start

When Handy was ended while a take was recorded with crash-safe recording on, the next start SHALL try to repair the unfinished piece, put all pieces together and list the recording once in History, ready to be transcribed again. A piece that holds no complete stretch of sound is removed. A recording that cannot be repaired SHALL never keep Handy from starting.

#### Scenario: Every complete page of a cut-off file is kept

<!-- rule: T-251 -->

- **WHEN** a recording file was cut off by a crash
- **THEN** The repair keeps every complete page up to the first damaged spot, cuts the file there and closes it properly.
- **NEVER** A file with complete pages of sound is refused because its end is torn.

#### Scenario: A repaired file ends the way a finished one does

<!-- rule: T-253 -->

- **WHEN** a file cut off anywhere is repaired
- **THEN** Its last page is marked as the end and gets a new, correct checksum.
- **NEVER** A player reports a damaged or endless file.

#### Scenario: A cut-off piece without any sound is not recovered

<!-- rule: T-252 -->

- **WHEN** a cut-off piece holds no complete header, or no whole page of sound
- **THEN** There is nothing to recover: the leftover piece is removed and gets no History row of its own.

#### Scenario: One row marked (Recovered), with the original time and no text

<!-- rule: F-361 -->

- **WHEN** an interrupted recording was repaired
- **THEN** It gets one History row with the time of the recording, marked '(Recovered)' and without text.
- **NEVER** Each start adds another row.

#### Scenario: A recording that has a row already gets no second one

<!-- rule: D-133 -->

- **WHEN** A recovered recording already has a History row
- **THEN** No second row is added.

#### Scenario: Several pieces are joined in the order they were spoken

<!-- rule: D-130 -->

- **WHEN** A recording of several pieces is recovered
- **THEN** The pieces are joined in number order (10 after 9).
- **NEVER** The speech is in the wrong order.

#### Scenario: A single piece is renamed, not copied

<!-- rule: D-132 -->

- **WHEN** A recovered recording has one piece
- **THEN** It is renamed to the full name, no second copy is kept.

#### Scenario: The History page shows recovered recordings at once

<!-- rule: D-134 -->

- **WHEN** at least one recording was recovered
- **THEN** History is told to reload its list.

#### Scenario: A failed recovery never stops the start

<!-- rule: D-135 -->

- **WHEN** Recovery fails at start
- **THEN** The app starts all the same and logs it.
- **NEVER** A bad recording stops the start.

### Requirement: Handy touches only files it made itself

In the recordings folder, which users also keep files of their own in, Handy SHALL by itself rename, join, replace or delete only files whose names follow its own pattern, such as handy-{time}.opus; only the restore of a backup also replaces .opus and .ogg files with other names. A saved or recovered WAV file SHALL get a free name instead of writing over an existing one.

#### Scenario: Recovery leaves the user's files in the folder alone

<!-- rule: D-124 -->

- **WHEN** Handy looks through the recordings folder for interrupted recordings at start
- **THEN** Only files whose names follow Handy's own pattern for recordings are repaired, renamed, joined or removed; the name alone decides.
- **NEVER** A file with any other name is changed or removed.

#### Scenario: Old interrupted WAV files are known by their name

<!-- rule: F-393 -->

- **WHEN** the start looks for interrupted WAV recordings of older versions
- **THEN** Handy tries to repair only files named handy-*.recording.wav, and gives a recovered recording a .wav name that is still free; the name alone decides.
- **NEVER** A file with another name is changed by this step.

#### Scenario: The pieces of a take carry the time and a number

<!-- rule: T-209 -->

- **WHEN** a crash-safe take records
- **THEN** Its files are named handy-{time}-chunk-{number}.opus in the recordings folder, so recovery and clean-up know them.
- **NEVER** A piece has a name that recovery and clean-up do not find.

#### Scenario: Pieces of another take are never mixed in

<!-- rule: Z5-272 -->

- **WHEN** pieces of several takes lie in the folder
- **THEN** Only pieces with the start time of this take belong to it.
- **NEVER** Pieces of another take are joined or deleted.

#### Scenario: A piece still being written is not joined

<!-- rule: Z5-271 -->

- **WHEN** pieces of a take are looked for while one is still being written
- **THEN** The unfinished piece is not counted as a piece.
- **NEVER** A half piece is joined to a recording.

#### Scenario: A second WAV of the same second gets the next free name

<!-- rule: X-026 -->

- **WHEN** a recording is saved as WAV and a WAV of the same second exists
- **THEN** The new one gets the next free second as its name.
- **NEVER** An older recording is overwritten.

#### Scenario: A recovered WAV never replaces an existing recording

<!-- rule: D-127 -->

- **WHEN** the usual name of a recovered WAV is already taken
- **THEN** It is named handy-{time}-recovered-{number}.wav.
- **NEVER** An existing recording is overwritten.

### Requirement: A piece still being written never passes for a finished one

Each file that Handy writes while the user speaks SHALL carry a mark in its name and SHALL get its final name only when it is complete.

#### Scenario: A piece being written has -temp in its name

<!-- rule: T-248 -->

- **WHEN** a piece of a take is still being written
- **THEN** It carries '-temp' in its name until it is complete.
- **NEVER** Half a file is taken for a finished one.

#### Scenario: The final name comes after the last page

<!-- rule: T-249 -->

- **WHEN** a piece is closed
- **THEN** It loses the '-temp' in its name only after its last page was written and flushed to the disk.
- **NEVER** Half a piece stands under a final name.

#### Scenario: An unfinished file that is not needed is removed quietly

<!-- rule: Z1-148 -->

- **WHEN** a take is discarded, or its last piece holds no sound
- **THEN** The unfinished '-temp' file is closed and deleted; if that fails, only the log says so.
- **NEVER** The cancel or the stop fails because of it.

### Requirement: Every take worth keeping leaves one recording

When a take ends, Handy SHALL leave one playable recording of it under its time, whatever its length, SHALL keep it when the transcription failed, and SHALL make no History row for an accidental tap.

#### Scenario: A take under about 10 minutes is one file

<!-- rule: T-207 -->

- **WHEN** a take under about 10 minutes of speech stops
- **THEN** Its only piece is renamed to handy-{time}.opus.
- **NEVER** A second copy with '-chunk-1' in its name stays behind.

#### Scenario: A longer take keeps its pieces and gets a joined file

<!-- rule: T-208 -->

- **WHEN** a take with more than about 10 minutes of speech stops
- **THEN** Its pieces stay, and a joined handy-{time}.opus is written beside them.

#### Scenario: Joined pieces play one after the other

<!-- rule: T-254 -->

- **WHEN** several pieces are joined into one recording
- **THEN** Each keeps a stream number of its own, so Handy, and every player that knows joined Ogg files, goes through them one after the other.
- **NEVER** Handy reads only the first 10 minutes.

#### Scenario: A tap without speech leaves no row and no file

<!-- rule: D-147 -->

- **WHEN** a take that is not live holds less than 1 s of speech, has no text and did not fail
- **THEN** No History row and no recording stay.
- **NEVER** Tapped shortcuts fill History with empty rows.

#### Scenario: Only the tap's own files are deleted

<!-- rule: T-099 -->

- **WHEN** a take that is not live ends and is not worth a History row
- **THEN** Its own handy-{time} recordings are deleted, and nothing else.
- **NEVER** Its audio stays in the folder without a row, or a file of the user is deleted.

#### Scenario: Longer pauses are left out, so a recording is shorter than the take

<!-- rule: M3-025 -->

- **WHEN** the user is silent for more than about a second in the middle of a take
- **THEN** The recording keeps only up to 450 ms after the last word and up to 450 ms before the next one; the rest of the pause is left out, so the file and its length in History are shorter than the time the take ran.
- **NEVER** Long silences fill the disk and are sent to the speech engine.

### Requirement: Discarded speech does not stay on disk

When the user discards a take while it records, Handy SHALL delete everything it had written of it.

#### Scenario: Discard deletes all pieces of the take

<!-- rule: T-194 -->

- **WHEN** a take is cancelled while recording and the cancel setting is Discard
- **THEN** All its pieces are deleted.
- **NEVER** Discarded speech stays on disk or comes back as a recovered recording at the next start.

### Requirement: A disk problem does not end the take

When the file of a take cannot be made, Handy SHALL go on recording and transcribing. It SHALL save the sound it still holds in memory when a take that was not transcribed in parts has no Opus file at the end, and SHALL treat a WAV file that could not be written in full as an error.

#### Scenario: No file can be made: the take goes on in memory

<!-- rule: T-210 -->

- **WHEN** the file for crash-safe recording cannot be created
- **THEN** The take goes on and is held in memory.

#### Scenario: The log names the file that could not be made

<!-- rule: Z1-146 -->

- **WHEN** the file for a piece cannot be created (no rights, disk full)
- **THEN** Nothing more of this take is written while speaking, and the log names the file.
- **NEVER** The log says nothing about a take that is not on disk.

#### Scenario: A missing Opus file is replaced by a WAV from memory

<!-- rule: D-389 -->

- **WHEN** a take worth keeping that was not transcribed in parts (a live take, for example) ends and its Opus file is missing
- **THEN** The audio is saved as WAV from memory.
- **NEVER** The audio is lost although it is still in memory.

#### Scenario: A full disk is an error, not a short file

<!-- rule: Z5-328 -->

- **WHEN** the disk is full while a take is saved as WAV
- **THEN** Saving fails with an error.
- **NEVER** A file with a wrong length counts as saved.

#### Scenario: Saved WAV files are 16 kHz, mono, 16 bit

<!-- rule: Z5-326 -->

- **WHEN** a take is saved as WAV
- **THEN** The file is 16 000 samples a second, one channel, 16 bit.
- **NEVER** It plays too fast or cannot be read again.

#### Scenario: Too loud sound is cut at the maximum

<!-- rule: Z5-327 -->

- **WHEN** a take that is louder than full scale is saved as WAV
- **THEN** Loud parts are cut at the maximum in the file.
- **NEVER** They jump to the opposite sign.

#### Scenario: A missing recordings folder is made at start

<!-- rule: Z5-274 -->

- **WHEN** Handy starts and the recordings folder is missing
- **THEN** It is made.
- **NEVER** The first take cannot be saved.

### Requirement: The text of a take lies beside its recording

While the option is on, which is the default, Handy SHALL write the transcript of a take that is saved with a text, as it was before any AI post-processing, into a text file with the name of its recording, unless a file with that name is already there or the file cannot be written. Handy SHALL replace an existing text file only when it still holds the earlier text from History, apart from blanks and line breaks at its ends.

#### Scenario: Text files are on by default

<!-- rule: D-026 -->

- **WHEN** Handy is installed fresh, or the settings hold no choice for text files
- **THEN** Text files beside the recordings are switched on.

#### Scenario: The switch shows what Handy does and counts from the next saved take

<!-- rule: K4-134 -->

- **WHEN** The switch for text files beside recordings is shown and nothing was chosen yet
- **THEN** It is on, like the program itself; a change is stored at once and counts from the next saved take.
- **NEVER** The switch says off while text files are written.

#### Scenario: An existing text file or an empty transcript: nothing is written

<!-- rule: D-136 -->

- **WHEN** A take is saved and a text file with that name exists, or the text is empty
- **THEN** No text file is written.
- **NEVER** A note of the user is overwritten.

#### Scenario: A text file appears complete or not at all

<!-- rule: D-137 -->

- **WHEN** a text file of a take is written on a disk that supports hard links (NTFS, APFS and ext4 do)
- **THEN** It appears complete or not at all, and never in the place of an existing file.
- **NEVER** Half a text file is left.

#### Scenario: Without hard links an existing text file is left alone too

<!-- rule: K3-138 -->

- **WHEN** the text file is there already on a disk without hard links
- **THEN** It stays as it is, and the take is saved without an error.

#### Scenario: Only a file with exactly the take's text counts as Handy's

<!-- rule: D-138 -->

- **WHEN** Handy is about to change or remove the text file of a take
- **THEN** It counts as Handy's only when its content is exactly the text of the History row, apart from blanks and line breaks at its ends.
- **NEVER** A file whose text the user changed, by more than blanks and line breaks at its ends, is changed or removed.

#### Scenario: A text file that cannot be written does not cost the take

<!-- rule: D-383 -->

- **WHEN** The text file of a take cannot be written
- **THEN** The take is saved all the same.
- **NEVER** A take is lost because of its text file.

#### Scenario: Row and text file change together

<!-- rule: D-385 -->

- **WHEN** A take is saved while another row is deleted or transcribed again
- **THEN** Row and text file of each take change together.
- **NEVER** A text file is left without its row.

#### Scenario: The text file of a post-processed take holds the plain transcript

<!-- rule: M3-026 -->

- **WHEN** a take is post-processed and saved while text files beside recordings are switched on
- **THEN** Its text file holds the transcript as it was before the post-processing; the improved text is what is pasted, and History has both.
- **NEVER** The text file holds only the words of the model, so nobody can read there what was really said.

### Requirement: The text file follows when a take is transcribed again

After 'Transcribe again' Handy SHALL bring its own text file in line with the new text, leave a file the user changed as it is, and lose no text when something fails on the way.

#### Scenario: A text file the user edited stays as it is

<!-- rule: D-139 -->

- **WHEN** "Transcribe again" gives new text and the user changed the text file by more than blanks and line breaks at its ends
- **THEN** The user's file stays as it is.

#### Scenario: No file is made when the option is off

<!-- rule: D-140 -->

- **WHEN** 'Transcribe again' gives new text, there is no text file and text files are switched off
- **THEN** No file is made.

#### Scenario: A new empty text removes Handy's text file

<!-- rule: D-384 -->

- **WHEN** "Transcribe again" gives no text and the text file is Handy's
- **THEN** The text file is removed.

#### Scenario: The old text stays until the new one is complete

<!-- rule: D-141 -->

- **WHEN** Handy replaces its own take text file
- **THEN** The old text stays until the new one is complete.

#### Scenario: A failed try puts the old text file back

<!-- rule: Z5-276 -->

- **WHEN** "Transcribe again" failed and the old text file must come back, while text files are switched off
- **THEN** It is put back all the same.
- **NEVER** The user's text file is gone after a failed try.

#### Scenario: A locked text file: Transcribe again ends with an error and changes nothing

<!-- rule: M3-027 -->

- **WHEN** "Transcribe again" has a new text, but the text file of the take cannot be read because another program holds it locked
- **THEN** It ends with an error, and the History row and the text file both stay as they were; it can be tried again later.
- **NEVER** The row has the new text while the file beside the recording still has the old one.

### Requirement: Recordings are standard files other programs can open

The Opus files Handy writes SHALL be regular Ogg Opus with correct headers, numbering, times and checksums, so that players that know the format, joined recordings included, accept them and show the right length.

#### Scenario: The header names the format of the sound

<!-- rule: Z1-152 -->

- **WHEN** A recording file is opened by a player
- **THEN** Its header says Opus version 1, one channel, 16,000 Hz, 312 samples to skip, no gain.

#### Scenario: The length is that of the speech, without padding

<!-- rule: T-250 -->

- **WHEN** a piece is closed
- **THEN** Its length is the real number of samples, without the encoder's padding.

#### Scenario: Each page has the header the format demands

<!-- rule: Z1-138 -->

- **WHEN** A recording page is written
- **THEN** The header has the Ogg order: OggS, version 0, flags, time, stream number, page number, checksum, number of entries; numbers with the low byte first.

#### Scenario: The checksum is the one of the Ogg format

<!-- rule: Z1-136 -->

- **WHEN** A recording page is written
- **THEN** Its checksum is the Ogg one (polynomial 04C11DB7, start value 0, bits not mirrored), so other players accept the file.
- **NEVER** The checksum of ZIP files is used, which players refuse.

#### Scenario: The checksum covers the whole page

<!-- rule: Z1-139 -->

- **WHEN** The checksum of a page is made
- **THEN** It is made over the whole page with the checksum field set to zero and then put in.

#### Scenario: Each page carries the time of its last packet

<!-- rule: Z1-141 -->

- **WHEN** Sound is added to a page
- **THEN** The time in the page header is the time of the last packet in it, so players show the right position; the last page of a file carries the end of the speech.

#### Scenario: Pages are numbered without a gap

<!-- rule: Z1-144 -->

- **WHEN** Pages are written one after the other
- **THEN** They are numbered 0, 1, 2 and so on without a gap; the file of every piece starts at 0 again.
- **NEVER** Players report lost pages.

#### Scenario: Only the first page says begin, only the last says end

<!-- rule: Z1-143 -->

- **WHEN** the file of a piece is written
- **THEN** Only its first page is marked as the beginning and only its last page as the end.

#### Scenario: Pages without sound are left out

<!-- rule: Z1-142 -->

- **WHEN** A page without sound would be written
- **THEN** It is left out, except for the last page of the file.
- **NEVER** Files are full of empty pages, or have no end mark.

#### Scenario: A packet that does not fit starts a new page

<!-- rule: Z1-140 -->

- **WHEN** A packet no longer fits into the page (255 entries)
- **THEN** The page is written first and the packet starts a new one.
- **NEVER** A page has a wrong number of entries.

#### Scenario: The end of every packet can be found

<!-- rule: Z1-137 -->

- **WHEN** A packet of 255 bytes, or a multiple of it, is written
- **THEN** A closing entry of 0 follows, so the reader knows where the packet ends.
- **NEVER** Two packets run together.

### Requirement: Interrupted recordings of old versions are still recovered

WAV files that an older version left behind after a crash SHALL be repaired at the start and listed in History, as far as they hold any sound.

#### Scenario: The sizes are worked out from the real length of the file

<!-- rule: Z4-254 -->

- **WHEN** a handy-*.recording.wav left by a crash of an older version is found at start and the sizes in its header are wrong
- **THEN** Both are worked out again from the length of the file, so the file opens and all sound up to the crash can be played.
- **NEVER** Only the part up to the last written size is kept.

#### Scenario: A file shorter than a WAV header is not recovered

<!-- rule: Z4-255 -->

- **WHEN** such an old WAV file is shorter than a WAV header (44 bytes)
- **THEN** It cannot hold any sound: it is refused by the repair, removed and gets no History row.
- **NEVER** An empty or broken recording enters History.

#### Scenario: A repaired file without any sound gets no row

<!-- rule: Z4-256 -->

- **WHEN** the sizes in such an old WAV file were repaired and it holds no sound
- **THEN** It is removed and gets no History row.
- **NEVER** An empty row in History.
