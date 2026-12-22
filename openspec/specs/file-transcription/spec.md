# file-transcription

## Purpose

Turns sound files that the user picks or drops on the Files page into text: one file at a time or a batch in a chosen order, with a model of its own, and with the text saved where the user wants it. It includes reading the sound formats and the second place in memory for the file model. Watching folders for new files belongs to watched-folders, which shares the reader, the cutting and that second place; turning dictated takes into text belongs to take-transcription, and past takes belong to history-library.

## Requirements

### Requirement: A sound file becomes text by picking or dropping it

The user SHALL get the text of a recording by picking the file on the Files page or dropping it there. The file is transcribed with the model and the save choice shown on the page, and if it cannot start, the page says why.

#### Scenario: One dropped file starts alone, several open the order window

<!-- rule: G-244 -->

- **WHEN** sound files are picked or dropped on the Files page
- **THEN** One file starts the single-file flow; several open the Order files window.

#### Scenario: Choose file accepts several files of the types Handy reads

<!-- rule: Z5-217 -->

- **WHEN** Choose file is pressed
- **THEN** Several files can be picked, and the window offers the sound types Handy reads.

#### Scenario: Closing the file window without a choice changes nothing

<!-- rule: Z5-218 -->

- **WHEN** the file window is closed without a choice
- **THEN** Nothing changes.

#### Scenario: With Ask every time nothing runs before the question is answered

<!-- rule: Z5-216 -->

- **WHEN** one file is picked and the save choice is Ask every time
- **THEN** Nothing is transcribed before the question is answered; with a fixed choice it starts at once.

#### Scenario: A file is transcribed with the model and save choice shown on the page

<!-- rule: Z5-219 -->

- **WHEN** one file is transcribed
- **THEN** The model shown on the page and the save choice of this file are used.

#### Scenario: A drop is recognised on a screen with 125 % or 150 % scaling

<!-- rule: H2-055 -->

- **WHEN** a file is dropped on a screen with 125 % or 150 % scaling
- **THEN** The drop point, which comes in physical pixels, is converted before it is compared with the box.
- **NEVER** A drop in the box is missed, or one beside it counts.

#### Scenario: Files that are not sound are named and the others are taken

<!-- rule: G-245 -->

- **WHEN** files of other types are picked or dropped together with sound files
- **THEN** A message names them and the rest is taken.

#### Scenario: A folder, a missing file or another file type counts as not supported

<!-- rule: Z7-101 -->

- **WHEN** a folder, a missing file or another file type is dropped
- **THEN** It counts as not supported and its length is not read.

#### Scenario: A drop while a file runs or the model is missing is refused aloud

<!-- rule: G-247 -->

- **WHEN** files are dropped on the box while a file runs or the chosen model is not downloaded
- **THEN** Nothing starts and a message names these two possible reasons.

#### Scenario: Choose file is off while a file is being transcribed

<!-- rule: G-249 -->

- **WHEN** a file is being transcribed
- **THEN** Another file cannot be chosen.

#### Scenario: A file that cannot start gives a message with the reason

<!-- rule: Z5-220 -->

- **WHEN** a file cannot be started: another one is being transcribed, it no longer exists, its model is not downloaded, or an update is being installed
- **THEN** A message gives the reason.
- **NEVER** Nothing happens after the click.

#### Scenario: A second file job is refused while one is read or transcribed

<!-- rule: X-046 -->

- **WHEN** a second file job is asked for while one is read or transcribed
- **THEN** It is refused with this reason.
- **NEVER** Two jobs work at the same time and one loses its result.

#### Scenario: A start without an answer to the save question is an error

<!-- rule: D-446 -->

- **WHEN** a file is started with the save choice "ask" and without an answer to the question
- **THEN** An error is returned and nothing starts.

#### Scenario: A background job that cannot start ends as failed, not as running

<!-- rule: F-371 -->

- **WHEN** The worker for a file cannot be started
- **THEN** The job ends as failed.
- **NEVER** All later files and updates are refused.

#### Scenario: A new single file replaces the result of the last batch

<!-- rule: Z5-215 -->

- **WHEN** a single file is picked while the result of a batch is shown
- **THEN** The batch result goes and the new file's progress is shown.
- **NEVER** The page still shows the old batch.

### Requirement: The common sound formats are read without extra software

Handy SHALL read WAV, Ogg Opus, MP3, M4A, MP4, AAC and FLAC files by itself, on every platform and without another program on the computer. A file of another type fails with a reason that names the types that work.

#### Scenario: All offered sound types are read, in small or capital letters

<!-- rule: H6-094 -->

- **WHEN** a sound file is given to Files or lies in a watched folder
- **THEN** WAV, Ogg Opus (.ogg, .opus), MP3, M4A and MP4 (their AAC sound), AAC and FLAC are read, whether the ending is in small or capital letters; any other type is refused.
- **NEVER** A type that the page offers fails as unsupported.

#### Scenario: MP3, M4A, MP4, AAC and FLAC need no extra program

<!-- rule: X-048 -->

- **WHEN** a .mp3, .m4a, .mp4, .aac or .flac file is transcribed
- **THEN** It is read by a reader built into Handy, without another program on the computer; .wav, .ogg and .opus have readers of their own.

#### Scenario: An .ogg or .opus file is read as Ogg with Opus inside

<!-- rule: Z7-132 -->

- **WHEN** an .ogg or .opus file is transcribed
- **THEN** It is read as Ogg with Opus inside.

#### Scenario: The ending of the name decides which reader is used

<!-- rule: Z7-131 -->

- **WHEN** a recording is called TALK.MP3
- **THEN** It is read like talk.mp3; the ending alone decides which reader is used.

#### Scenario: Another file type gives an error that lists the eight types that work

<!-- rule: X-049 -->

- **WHEN** a file of another type reaches the reader
- **THEN** The error names its ending and the eight types that work: .wav, .ogg, .opus, .mp3, .m4a, .mp4, .aac and .flac.
- **NEVER** The app ends or the file is changed.

#### Scenario: A file with a sound ending but other content is refused

<!-- rule: Z7-138 -->

- **WHEN** an MP3, M4A, MP4, AAC or FLAC file holds something that is not sound in a known format
- **THEN** The file fails with 'not a readable audio file' and its path.

#### Scenario: An unknown sample rate or an unknown codec is named as the reason

<!-- rule: Z7-140 -->

- **WHEN** an MP3, M4A, MP4, AAC or FLAC file does not say its sample rate, says 0, or uses a codec Handy cannot read (for example Apple Lossless in an M4A)
- **THEN** The file fails with "unknown sample rate" in the first two cases and with "unsupported audio codec" in the third.
- **NEVER** The text comes from sound at the wrong speed.

#### Scenario: A WAV that says 0 Hz is refused before reading

<!-- rule: Z7-148 -->

- **WHEN** a WAV says 0 Hz
- **THEN** It is refused before reading.
- **NEVER** A division by zero ends the app.

### Requirement: The whole sound of a file reaches the speech engine at the right speed

Whatever sample rate, bit depth or number of channels a file has, Handy SHALL turn it into the 16,000 Hz single-channel sound the engines need: at the right speed, with every channel in it and with the last words. The bit depth does not change the loudness.

#### Scenario: Stereo and multi-channel sound is averaged, so no side is lost

<!-- rule: X-056 -->

- **WHEN** a file with two or more channels is read
- **THEN** The average of all channels is used, each with the same weight.
- **NEVER** Only one channel is heard, so a speaker recorded on one side of an interview is missing.

#### Scenario: Of several tracks only the first sound track is read

<!-- rule: Z7-139 -->

- **WHEN** a file has several tracks
- **THEN** The first sound track is read and packets of all others are skipped.
- **NEVER** Two tracks are mixed into each other.

#### Scenario: WAV files of 8 to 32 bits and with float samples keep their loudness

<!-- rule: Z7-150 -->

- **WHEN** a WAV has float samples, or whole numbers of 8 to 32 bits
- **THEN** Both are read at full scale.
- **NEVER** 24-bit recordings are too loud or too quiet for the engine.

#### Scenario: A recording with 16,000 samples per second is not resampled

<!-- rule: Z7-154 -->

- **WHEN** a recording already has 16,000 samples per second
- **THEN** Its speed is left as it is: no resampling takes place.

#### Scenario: The last words are converted although the last block is not full

<!-- rule: Z7-156 -->

- **WHEN** a file is converted to 16 kHz
- **THEN** Silence fills up its last block, so that block is converted too and the last words reach the engine.
- **NEVER** The last block is dropped because it is shorter than the others.

#### Scenario: An unusual sample rate falls back to a simpler conversion

<!-- rule: Z7-155 -->

- **WHEN** the good resampler cannot work with the rate of a file or fails at a part
- **THEN** A simple one does the whole file and the log says so.
- **NEVER** The file fails, or half of it is missing.

### Requirement: Ogg Opus recordings are read whole and in order

An undamaged Ogg file that holds only Opus sound and is shorter than 2 hours, including the recordings Handy makes itself, SHALL be read from its first to its last sound. Parts that carry their own stream number, as Handy joins them, SHALL follow one another in the order of the file, and only their sound is decoded.

#### Scenario: A recording longer than 10 minutes is read through all its joined parts

<!-- rule: Z7-163 -->

- **WHEN** An undamaged take longer than 10 minutes and shorter than 2 hours (several Opus streams joined in one file) is read
- **THEN** The streams are put one after another in the order of the file.
- **NEVER** Only the first ten minutes, or parts in the wrong order.

#### Scenario: A packet spread over several segments or pages is joined first

<!-- rule: Z7-166 -->

- **WHEN** a packet is longer than one segment or one page
- **THEN** Its parts are joined before decoding.

#### Scenario: The run-in at the start of a stream is left out exactly

<!-- rule: Z7-157 -->

- **WHEN** an Opus stream says how much of its start is only run-in
- **THEN** Exactly that much is left out at the start of each stream.
- **NEVER** A click, or the first sound is missing.

#### Scenario: The packet with the tags gives no sound

<!-- rule: Z7-159 -->

- **WHEN** the second packet of an Opus stream is read
- **THEN** It is taken as the tags and gives no sound.
- **NEVER** Tags are decoded as noise.

#### Scenario: A packet whose beginning is missing is thrown away

<!-- rule: Z7-164 -->

- **WHEN** a stream begins or goes on in the middle of a packet whose start is missing
- **THEN** That packet is thrown away and reading goes on with the next.
- **NEVER** Noise is decoded.

#### Scenario: Half a packet is never glued to another one

<!-- rule: Z7-165 -->

- **WHEN** a page promised a continuation that never came
- **THEN** The unfinished packet is dropped.
- **NEVER** Two halves of different packets are glued together.

### Requirement: Damaged packets or a cut-off end do not cost the rest of a recording

When single packets of a recording are damaged or its end is cut off, Handy SHALL transcribe the part that can still be read. A WAV file cut off in its samples and an M4A or MP4 that lost its index fail as a whole, with a reason.

#### Scenario: A file cut off at its end is transcribed up to the cut

<!-- rule: X-050 -->

- **WHEN** an MP3, M4A, MP4, AAC or FLAC file is cut off at its end
- **THEN** Everything before the cut is transcribed; only an M4A or MP4 whose index stood in the lost part cannot be opened any more.
- **NEVER** The whole recording is refused although its beginning can be read.

#### Scenario: One damaged packet is left out and the rest is transcribed

<!-- rule: Z7-143 -->

- **WHEN** one packet in the middle of an MP3, M4A, MP4, AAC, FLAC, Ogg or Opus file is damaged
- **THEN** It is left out and the rest is transcribed.
- **NEVER** The whole recording is refused.

#### Scenario: A damaged Opus recording is transcribed up to the damage

<!-- rule: Z7-162 -->

- **WHEN** the structure of an Ogg or Opus file is damaged at some point or ends too early
- **THEN** Everything before the damage is transcribed.

#### Scenario: A WAV that ends in the middle of its samples fails as a whole

<!-- rule: Z7-151 -->

- **WHEN** a WAV is cut off in the middle of its samples
- **THEN** The whole file fails with a reason, unlike a cut-off MP3 or Opus file.

### Requirement: A file that is too long or empty is refused with a reason

Handy SHALL refuse a file with more than 2 hours of sound, or one without any sound data, and say why. A file that is too long gives no text at all, not the text of its first two hours.

#### Scenario: More than 2 hours of sound is refused, whatever the format

<!-- rule: H6-095 -->

- **WHEN** a file holds more than 2 hours of sound
- **THEN** It fails with "audio too long" and no text is made from it.
- **NEVER** Text of only the first two hours given as the whole.

#### Scenario: A WAV longer than 2 hours is refused from its header

<!-- rule: X-053 -->

- **WHEN** a WAV file is longer than 120 minutes
- **THEN** It is refused from its header, before the samples are read, with its length and the limit in minutes.

#### Scenario: Reading an MP3, M4A or FLAC stops as soon as the limit is reached

<!-- rule: Z7-144 -->

- **WHEN** an MP3, M4A, MP4, AAC or FLAC file is longer than 120 minutes (less above 48,000 samples per second)
- **THEN** Reading stops as soon as the limit is reached, and the file fails with "audio too long" and the limit in minutes.
- **NEVER** The whole file is unpacked into memory first, or a part of the text is given as if it were all.

#### Scenario: Unpacking an Opus file stops at 2 hours and the file is refused

<!-- rule: X-054 -->

- **WHEN** an Ogg or Opus file holds 2 hours of sound or more
- **THEN** Each stream in it is unpacked up to 2 hours at most, and the file is refused as too long.

#### Scenario: Above 48,000 samples per second the time limit is shorter

<!-- rule: Z7-141 -->

- **WHEN** an MP3, M4A, MP4, AAC or FLAC file has more than 48,000 samples per second
- **THEN** The length limit shrinks with the rate, so memory stays the same as for 48 kHz.
- **NEVER** A file that claims a huge rate fills the memory.

#### Scenario: Too little memory fails this file and Handy goes on

<!-- rule: Z7-145 -->

- **WHEN** the memory runs out while an MP3, M4A, MP4, AAC or FLAC file is being unpacked
- **THEN** This file fails with "not enough memory".
- **NEVER** Handy closes.

#### Scenario: A file without any sound fails instead of giving an empty text

<!-- rule: Z7-147 -->

- **WHEN** a file can be opened but holds no sound: a WAV with a header only, an Ogg file without a readable sound packet, or a sound track without content
- **THEN** It fails with that reason.
- **NEVER** An empty text is saved as the result or replaces an older text.

### Requirement: A file is cut at its pauses and longer silence is left out

Handy SHALL cut a file into pieces of about 40 seconds at most, at pauses wherever there are any, and leave longer silence out. Where speech has no pause, the next piece starts exactly where the last one ended. The texts of the pieces are joined into one clean text.

#### Scenario: A file with nothing but silence gives no invented text

<!-- rule: Z3-264 -->

- **WHEN** A file holds only silence
- **THEN** There is nothing to transcribe, because a stretch of 50 ms below a level of 0.0015 never counts as speech.
- **NEVER** Silence is transcribed and gives invented text.

#### Scenario: Short pauses stay inside a piece, longer ones end it

<!-- rule: Z3-267 -->

- **WHEN** Speech in a file has short pauses
- **THEN** A pause of up to 400 ms stays inside a piece; a longer one ends the piece and is left out, apart from 100 ms on each side.
- **NEVER** Sentences are cut at every breath.

#### Scenario: Each piece keeps 100 ms before and after the speech

<!-- rule: Z3-268 -->

- **WHEN** A piece of speech is cut out of a file
- **THEN** 100 ms before and after are kept.
- **NEVER** Soft first and last sounds are cut off.

#### Scenario: A piece of 40 seconds or less is not cut

<!-- rule: Z3-266 -->

- **WHEN** a stretch of speech in a file, with the 100 ms kept on each side, is 40 seconds long or shorter
- **THEN** It is not cut.

#### Scenario: Speech without a pause is cut at its quietest point between 25 and 40 seconds

<!-- rule: Z3-269 -->

- **WHEN** Speech in a file goes on for more than 40 s
- **THEN** It is cut at the quietest 50 ms between 25 s and 40 s, and the next piece starts right there.
- **NEVER** Words are lost or cut although there is a pause.

#### Scenario: A file without sound data gives no piece and no error

<!-- rule: Z3-263 -->

- **WHEN** A file without any sound data is cut into pieces
- **THEN** There is no piece and no error.
- **NEVER** The program ends on an index error.

#### Scenario: A piece without sound costs no request and starts no engine

<!-- rule: K3-016 -->

- **WHEN** a piece of a file holds no sound
- **THEN** Its text is empty and no engine is asked: no request goes to an online engine, no FastFlowLM server is started, and the local engine is not used.
- **NEVER** A paid request, a server start or an error for nothing.

#### Scenario: The texts of the pieces are joined with one space

<!-- rule: Z7-093 -->

- **WHEN** the pieces of a take or file are put together
- **THEN** They are trimmed, empty ones are left out and the rest is joined with one space.
- **NEVER** Double spaces or words glued together.

### Requirement: The model for files is chosen on the Files page and dictation keeps its own

The user SHALL be able to pick any speech model for files, on the PC or online, without changing the dictation model. The page shows which model will do the work and whether it still has to be downloaded, and lists online models under a heading of their own.

#### Scenario: Picking a model on the Files page leaves the dictation model alone

<!-- rule: K2-085 -->

- **WHEN** a model is picked on the Files page
- **THEN** It is remembered for files, and for watched folders without a model of their own; the dictation model stays.
- **NEVER** Dictation changes its model.

#### Scenario: The dictation model steps in when the chosen file model is gone

<!-- rule: G-243 -->

- **WHEN** the model chosen for files is no longer in the list, or none was ever chosen
- **THEN** The dictation model is used for files and shown on the page.
- **NEVER** Transcribe fails with an unknown model.

#### Scenario: The list starts with the dictation model and ends with models to download

<!-- rule: Z5-210 -->

- **WHEN** the model list for files is opened
- **THEN** The dictation model comes first, then the downloaded models, then the online ones, then those still to download.

#### Scenario: Each group of models has its own heading

<!-- rule: Z5-211 -->

- **WHEN** the model list for files is opened
- **THEN** Each group has its own heading (Your dictation model, Downloaded, Online, Not downloaded) and holds what the heading says.
- **NEVER** An online model stands under Downloaded.

#### Scenario: Models that send the file to a server stand under Online

<!-- rule: K2-079 -->

- **WHEN** the file models are sorted into groups
- **THEN** The API, NVIDIA, OpenRouter and speech server models stand under Online; the one that is also the dictation model stands first, under its own heading.
- **NEVER** An online model stands among the downloaded ones.

#### Scenario: Local models show their size, online ones do not

<!-- rule: K2-080 -->

- **WHEN** the model list of the Files page is open
- **THEN** Each model on the PC shows its size where it is known, downloaded or not; an online model shows none, and one that is not downloaded has a download sign.
- **NEVER** A size of 0 beside an online model.

#### Scenario: The closed list says when the model is the dictation model or not downloaded

<!-- rule: K2-081 -->

- **WHEN** the list is closed
- **THEN** The chosen model is named with the note that it is the dictation model, or that it is not downloaded, when that is so.
- **NEVER** The user starts with a model that is not there.

#### Scenario: The model list is filled although the Models page was never opened

<!-- rule: K2-078 -->

- **WHEN** the Files page is the first page opened after a start
- **THEN** The model list is filled, and Choose file can be used once a model is ready and no other file is being transcribed.
- **NEVER** The model list stays empty until the Models page has been opened.

#### Scenario: A model that is not downloaded puts Download first and Choose file on hold

<!-- rule: G-248 -->

- **WHEN** the file model is not on the PC
- **THEN** Download with its size is the main button and Choose file waits.

#### Scenario: The download shows its percentage in place of the button

<!-- rule: K2-082 -->

- **WHEN** Download beside the file model is pressed
- **THEN** The download of that model starts; its percentage takes the place of the button.
- **NEVER** The button stays and a second press starts it again.

#### Scenario: The model cannot be changed while a file or batch runs

<!-- rule: K2-084 -->

- **WHEN** a file or a batch is being transcribed
- **THEN** The model on the Files page cannot be changed until it is over.
- **NEVER** The page names another model than the one at work.

#### Scenario: Changing the dictation model does not change the model of a running file

<!-- rule: Z7-089 -->

- **WHEN** the user changes the dictation model while a file runs
- **THEN** The rest of the file goes on with the file's own model, in the slot that fits now.
- **NEVER** The file goes on with the new model.

#### Scenario: A file is not started with a model that is not downloaded

<!-- rule: K5-087 -->

- **WHEN** a file is started with a model that is not downloaded, or no longer
- **THEN** The start is refused with "download the model first"; if the model disappears right after the start, the file fails with "the model isn't downloaded" before its sound is read, and nothing is written.
- **NEVER** The file is read for minutes and fails only then, or another model is used without a word.

#### Scenario: An unknown model is refused and the old choice stays

<!-- rule: D-238 -->

- **WHEN** An unknown model is chosen for Files
- **THEN** An error is returned and the old choice stays.

### Requirement: Dictation stays usable while a file is transcribed

A file SHALL never take the dictation model away or hold up a take for longer than one piece or the loading of a model. Handy reads files beside dictation, takes turns with it piece by piece where both need the same engine or graphics card, and keeps showing the dictation model as the active one.

#### Scenario: A take waits for one piece of a file at most, not for the file

<!-- rule: Z7-087 -->

- **WHEN** a take ends while a local model is reading a piece of a file
- **THEN** The take waits for that piece at most, not for the whole file.
- **NEVER** The take is refused because the engine is busy.

#### Scenario: A file read by an online model leaves the dictation model loaded

<!-- rule: T-456 -->

- **WHEN** a file is transcribed with an online model
- **THEN** The request goes beside the dictation slot, which keeps its model.
- **NEVER** A running take loses its model.

#### Scenario: A file read by FastFlowLM goes straight to its server

<!-- rule: Z7-085 -->

- **WHEN** a file is transcribed with FastFlowLM, also when that is the dictation model
- **THEN** Each piece goes straight to its server, without an engine slot and without waiting for other engines.
- **NEVER** Dictation with another engine waits for the NPU.

#### Scenario: A dictation model unloaded meanwhile is loaded again for the file

<!-- rule: Z7-086 -->

- **WHEN** a file uses the dictation model and it was unloaded meanwhile
- **THEN** It is loaded again before the piece.
- **NEVER** The rest of the file fails after an idle unload.

#### Scenario: Two models are never loaded at the same moment

<!-- rule: Z6-347 -->

- **WHEN** a file model is loaded while the dictation model loads or unloads
- **THEN** One waits for the other.
- **NEVER** Two loads at once take the memory twice or fight for the graphics card.

#### Scenario: Loading Whisper for a file waits for the graphics card

<!-- rule: Z6-343 -->

- **WHEN** Whisper is loaded for a file while dictation uses the graphics card
- **THEN** The load waits for it.
- **NEVER** Two loads on one card at the same time.

#### Scenario: Whisper for a file and dictation take turns on the graphics card

<!-- rule: Z6-060 -->

- **WHEN** a file is read by Whisper while dictation loads or uses the graphics card
- **THEN** One waits for the other.
- **NEVER** Both are in the graphics driver at once and Handy crashes.

#### Scenario: The footer keeps naming the dictation model

<!-- rule: Z6-068 -->

- **WHEN** a model is loaded for files or folders
- **THEN** The footer keeps showing the dictation model; no change of the dictation model is announced (no model-state-changed event).
- **NEVER** The footer names the file model.

### Requirement: A file is read by the model chosen for it or not at all

Every piece of a file SHALL be read by the model chosen for that file. A model that other work pushed out of its place is loaded back once. When the model is missing or cannot do the job, the file fails with a reason; no other model quietly takes over.

#### Scenario: A model Handy no longer knows fails the file by name

<!-- rule: K3-015 -->

- **WHEN** a piece of a file is to be read by a model that Handy no longer knows
- **THEN** It fails with "Model not found" and the id of the model, and no server is started.
- **NEVER** The dictation model or any other model reads the file without a word.

#### Scenario: A model that is not downloaded is neither fetched nor replaced

<!-- rule: Z6-067 -->

- **WHEN** the model for files or folders is not downloaded
- **THEN** The load fails with "Model not downloaded".
- **NEVER** A download starts, or the dictation model is used without a word.

#### Scenario: Another model in the second slot is noticed before reading

<!-- rule: Z6-081 -->

- **WHEN** the second slot holds another model than the job expects
- **THEN** The engine is put back and the piece fails with both names.
- **NEVER** A file is read by the wrong model, or the slot is left empty.

#### Scenario: A model pushed out by the watched folders is loaded back once

<!-- rule: Z7-088 -->

- **WHEN** the watched folders put their own model into the second slot between two pieces of a file
- **THEN** The file's model is loaded back and the piece is tried once more; the second failure ends the file.
- **NEVER** A file fails because another job used the slot.

#### Scenario: An empty second slot fails the piece so that the model is loaded again

<!-- rule: Z6-080 -->

- **WHEN** a piece is to be read and the second slot is empty
- **THEN** The piece fails with that reason so the caller loads the model and tries again.
- **NEVER** The dictation model is used instead.

#### Scenario: Online and FastFlowLM models never enter the second slot

<!-- rule: Z6-066 -->

- **WHEN** an online or FLM model is to be loaded beside dictation
- **THEN** It is refused with a reason, before anything is loaded or replaced.

#### Scenario: An engine that is not local fails with a reason, not with empty text

<!-- rule: Z6-064 -->

- **WHEN** an engine that is not local lands in the second slot
- **THEN** The piece fails with a reason.
- **NEVER** Empty text.

#### Scenario: A model on the PC is never sent the online way

<!-- rule: K3-022 -->

- **WHEN** A model on this PC is sent the online way by mistake
- **THEN** It fails and names the model as not an online one.
- **NEVER** A file is sent to a server although a local model was chosen.

#### Scenario: The FastFlowLM server is started only for a FastFlowLM model

<!-- rule: Z6-021 -->

- **WHEN** a file piece is sent the FLM way with a model that is not an FLM model
- **THEN** It fails with that model named.
- **NEVER** The FLM server is started for it.

### Requirement: A file model is used again while it is loaded and goes when nothing needs it

Beside the dictation model there is one second place in memory (the second slot), shared by files and watched folders. Handy SHALL use a model that is already there again instead of loading it for each file, let a piece in progress finish before the model goes, and give the memory back when nothing else needs the model.

#### Scenario: The model is unloaded after the file when nothing else needs it

<!-- rule: Z7-098 -->

- **WHEN** a file ends and nothing else needs its model
- **THEN** It is unloaded from the second slot, but only when that slot still holds this very model; the dictation model stays.
- **NEVER** The model of another job is unloaded.

#### Scenario: The model is let go before the page is told how a file ended

<!-- rule: K5-088 -->

- **WHEN** a single file ends: done, stopped or failed
- **THEN** Its model is let go first, then the page is told how it ended.
- **NEVER** A model that nothing else needs stays in memory beside the dictation model after a failed or stopped file.

#### Scenario: In a batch the model stays loaded for the next file

<!-- rule: Z7-096 -->

- **WHEN** a file of a batch ends
- **THEN** Its model stays loaded for the next one.
- **NEVER** The model is loaded anew for every file of a batch.

#### Scenario: A model that the watched folders also use stays loaded

<!-- rule: Z7-097 -->

- **WHEN** a file ends and the running watched folders use the same model
- **THEN** The model stays in memory.

#### Scenario: A model that is already in the second slot is not loaded again

<!-- rule: Z6-065 -->

- **WHEN** the second slot already has the wanted model
- **THEN** Nothing is loaded again.
- **NEVER** Each file loads the model anew.

#### Scenario: A failed load leaves the former model of the second slot usable

<!-- rule: Z6-069 -->

- **WHEN** another model is loaded into the second slot and that fails
- **THEN** The model that was there stays usable.

#### Scenario: A model replaced during a piece is dropped after that piece

<!-- rule: Z6-070 -->

- **WHEN** the second slot gets another model while a piece still uses the old one
- **THEN** The old engine is dropped after its piece, not put back.
- **NEVER** A later piece is read by the old model.

#### Scenario: The text of a piece counts although its model was replaced meanwhile

<!-- rule: Z6-351 -->

- **WHEN** the second slot got another model while a piece was being read
- **THEN** The text of the piece is still used and only the old engine is thrown away.
- **NEVER** The piece is lost.

#### Scenario: After a piece, even a failed one, the engine is kept for the next

<!-- rule: Z6-082 -->

- **WHEN** a piece is done, also with an error, and nobody changed the second slot meanwhile
- **THEN** The engine goes back for the next piece.
- **NEVER** A failed piece throws the model away.

#### Scenario: The idle time of a model starts when it is loaded

<!-- rule: Z6-071 -->

- **WHEN** a model was just loaded into the second slot
- **THEN** Its idle time counts from now.
- **NEVER** It is unloaded before its first piece.

#### Scenario: Each piece starts the idle time again

<!-- rule: Z6-077 -->

- **WHEN** a file or folder piece begins
- **THEN** The idle time of the second slot starts again.
- **NEVER** A slow job loses its model half way.

#### Scenario: Unloading the file model leaves the dictation model loaded

<!-- rule: Z6-072 -->

- **WHEN** the second slot is unloaded
- **THEN** Only that model leaves the memory; the dictation model stays.
- **NEVER** Unloading the file model empties dictation.

#### Scenario: Unloading gives the memory back for every local engine

<!-- rule: Z6-349 -->

- **WHEN** the second slot is unloaded, whatever local engine it holds
- **THEN** Its memory is given back; an empty slot is no error.
- **NEVER** The graphics memory stays taken after the last file.

#### Scenario: After unloading, no model counts as loaded in the second slot

<!-- rule: Z6-350 -->

- **WHEN** the second slot was unloaded
- **THEN** No model counts as loaded there, so the next job loads its own.
- **NEVER** A job believes its model is still there.

#### Scenario: Unloading during a piece lets the piece finish

<!-- rule: Z6-073 -->

- **WHEN** the second slot is unloaded while a piece is being read
- **THEN** The piece finishes and its engine is dropped afterwards.
- **NEVER** The unloaded model comes back into memory.

#### Scenario: Unload immediately waits for a file job that shares the model

<!-- rule: Z6-075 -->

- **WHEN** unload is "Immediately" for folders and a Files job shares that model
- **THEN** It stays until the job is done.

#### Scenario: Unload immediately takes effect as soon as no job runs

<!-- rule: Z6-085 -->

- **WHEN** the unload time for watched folders is "Immediately" and a piece was read in the second slot
- **THEN** The model leaves the memory right after a piece that succeeded, if no file job and no folder job is running; otherwise, and after a failed piece, the check made every 10 seconds unloads it once the work is over.

### Requirement: Files are read with the same engine settings as dictation

An engine on the PC SHALL read files with the same version of a model, the same graphics card setting and the same clean-up of filler words as dictation.

#### Scenario: Parakeet prefers its int8 files, as in dictation

<!-- rule: Z6-056 -->

- **WHEN** Parakeet is loaded for files or folders
- **THEN** Int8 files are preferred as in dictation; the error text names engine and model.
- **NEVER** Files are read with another version of the model than dictation.

#### Scenario: Moonshine uses the same variant as in dictation

<!-- rule: Z6-344 -->

- **WHEN** Moonshine reads files
- **THEN** The same variant as in dictation is used.

#### Scenario: SenseVoice prefers its int8 file, as in dictation

<!-- rule: Z6-345 -->

- **WHEN** SenseVoice reads files
- **THEN** The int8 file is preferred, as in dictation.

#### Scenario: Filler words are removed from files read by FastFlowLM too

<!-- rule: K3-011 -->

- **WHEN** A file was read by FLM and no custom words are set
- **THEN** Filler words such as "uh" and "hmm" and endlessly repeated words are still removed from the text.
- **NEVER** A file has the "uhm"s that the same speech dictated does not have.

#### Scenario: A graphics card that is gone does not stop file jobs

<!-- rule: Z6-054 -->

- **WHEN** Whisper is loaded for files or folders and the chosen graphics card is gone
- **THEN** It loads with Auto.
- **NEVER** File jobs fail while dictation works.

#### Scenario: A failed load on the chosen card is tried once more with the defaults

<!-- rule: Z6-055 -->

- **WHEN** Whisper for files cannot load on the chosen card
- **THEN** It is tried once with the defaults; with CPU only or Auto it fails at once.
- **NEVER** CPU only is broken by a second try on the card.

#### Scenario: An engine error names the engine and the reason

<!-- rule: Z6-346 -->

- **WHEN** a local engine fails on a file piece
- **THEN** The error names the engine and the reason.

### Requirement: Files can be read by online engines with the settings of a take

An online engine SHALL read a file with the address, key, language and translation setting that dictation uses. It never sends a guess about the language, and the user is told once when an API server turns out to have no translation.

#### Scenario: With Auto-detect no language is sent to the API

<!-- rule: K3-018 -->

- **WHEN** A file is read by the API engine and the spoken language is Auto-detect
- **THEN** No language is sent; a chosen language is sent.
- **NEVER** Speech in another language comes back in English.

#### Scenario: Translation happens only where the online model can translate

<!-- rule: K3-017 -->

- **WHEN** A file is read online with "translate to English" on
- **THEN** It is translated only if the online model can translate; else the text stays in the spoken language.
- **NEVER** A file is said to be translated and is not, or a model gets a request it refuses.

#### Scenario: A server that cannot translate is reported once and the text is kept

<!-- rule: K3-019 -->

- **WHEN** A file is read by an API server that cannot translate while translation is on
- **THEN** The user is told so once for this server and the text in the spoken language is kept.
- **NEVER** The file fails, or the missing translation is not mentioned.

#### Scenario: NVIDIA uses the saved key, function and language

<!-- rule: K3-020 -->

- **WHEN** A file is read by NVIDIA
- **THEN** The saved NVIDIA key, function and language are used, the same as for a take.

#### Scenario: The speech server gives plain text for a file, without speaker letters

<!-- rule: K3-021 -->

- **WHEN** A file is read by the speech server
- **THEN** Plain text comes back, without speaker letters, also when speakers are on for takes; Custom Words are applied once.
- **NEVER** Speaker letters start again in each piece of the file, or words are corrected twice.

### Requirement: Files can be read by FastFlowLM whatever dictation uses

On Windows and Linux with FastFlowLM installed, a file SHALL be readable by FastFlowLM on the NPU while dictation uses another model. Handy starts the server when it is needed, keeps it alive during a request and lets it stop afterwards.

#### Scenario: A server that is not running or has died is started for the file

<!-- rule: Z6-023 -->

- **WHEN** a file or folder uses FLM and its server is not running or has died
- **THEN** The dead one is ended and a new one is started before the request.
- **NEVER** The file fails because dictation uses another model.

#### Scenario: The server cannot be stopped while a piece is being read

<!-- rule: Z6-025 -->

- **WHEN** a file piece is about to be read by FLM
- **THEN** The server is reserved before anything can stop it (idle stop, unload, model change).
- **NEVER** The server goes away under the request.

#### Scenario: A server that is gone fails the piece instead of giving empty text

<!-- rule: Z6-027 -->

- **WHEN** the FLM server is gone when the piece is sent
- **THEN** The piece fails with that reason.
- **NEVER** An empty text counts as success.

#### Scenario: After a request, even a failed one, the idle time of the server starts

<!-- rule: Z6-029 -->

- **WHEN** the FLM request of a file ended, also with an error
- **THEN** The reservation ends and the idle time starts from now.
- **NEVER** The server can never be stopped again.

### Requirement: The user decides where the text of a file is saved

Handy SHALL ask where to save the text until the user makes a lasting choice: in its own folder, next to the recording, or not at all. A copy of the audio is made only if the user wants one, and every choice can be changed later.

#### Scenario: By default Handy asks where to save and keeps no copy of the audio

<!-- rule: H6-091 -->

- **WHEN** the save choice or "Keep a copy of the audio" was never changed, for example after a fresh installation
- **THEN** The unchanged one keeps its default: Handy asks where to save the text, and makes no copy of the audio.
- **NEVER** A text goes to a folder nobody chose, or copies of large files pile up unnoticed.

#### Scenario: Clicking an answer starts the transcription at once

<!-- rule: K2-074 -->

- **WHEN** one of the three answers of the save question is clicked
- **THEN** The transcription starts at once with this answer; there is no second button to press.
- **NEVER** The user waits for a job that did not start.

#### Scenario: An answered question closes and starts the file once

<!-- rule: Z5-221 -->

- **WHEN** the save question is answered
- **THEN** The window closes and the file starts with that answer, once.
- **NEVER** The same file starts twice.

#### Scenario: Escape in the save question transcribes nothing

<!-- rule: G-242 -->

- **WHEN** Escape is pressed in the question about saving the text
- **THEN** Nothing is transcribed.

#### Scenario: A click beside the save question works like Cancel

<!-- rule: K2-073 -->

- **WHEN** the user clicks beside the save question
- **THEN** It closes like Cancel: nothing is transcribed and no setting changes; a click inside it does not close it.
- **NEVER** A click beside it starts a long job.

#### Scenario: Remember my choice is not ticked when the question opens

<!-- rule: K2-072 -->

- **WHEN** the save question opens
- **THEN** "Remember my choice" is not ticked.
- **NEVER** One quick click changes the setting for good.

#### Scenario: A remembered answer ends the question for good

<!-- rule: G-525 -->

- **WHEN** the save question is answered with Remember my choice ticked, for one file or for a batch
- **THEN** That choice becomes the setting and the question is not asked again; without the tick the question comes again.

#### Scenario: The save choice on the page can be changed at any time

<!-- rule: K2-086 -->

- **WHEN** the save choice is changed on the Files page
- **THEN** It is stored at once and offers four ways: ask every time, in Handy's folder, next to the recording, do not save.
- **NEVER** No way back to "ask me" after Remember my choice.

#### Scenario: The first answer has the keyboard focus

<!-- rule: H1-074 -->

- **WHEN** the question where to save the text opens
- **THEN** The first answer has the keyboard focus: Enter chooses it and Tab goes on to the next.

#### Scenario: A long folder is shortened in the middle, so its end stays readable

<!-- rule: K2-071 -->

- **WHEN** a folder in the save question is longer than 42 characters
- **THEN** Its first 3 and last 39 characters are shown with one ellipsis between, on one line.
- **NEVER** The end of the path, which tells the folders apart, is cut off.

#### Scenario: The whole path of a shortened folder appears on hover

<!-- rule: K2-075 -->

- **WHEN** the pointer rests on a shortened folder in the save question
- **THEN** The whole path is shown.
- **NEVER** The user cannot tell where the text will go.

#### Scenario: The folder setting is hidden when nothing goes there

<!-- rule: G-521 -->

- **WHEN** texts go next to the file or are not saved, and copies are not kept
- **THEN** The folder setting is hidden.

#### Scenario: Without a chosen folder the files folder in the data folder is used

<!-- rule: D-236 -->

- **WHEN** No folder is chosen for Files
- **THEN** The folder "files" in the data folder is used.

#### Scenario: A chosen folder is shown with a way back to the default

<!-- rule: G-250 -->

- **WHEN** a folder for the texts was chosen
- **THEN** Its path and a way back to the default are shown.

#### Scenario: Closing the folder window keeps the folder

<!-- rule: K2-083 -->

- **WHEN** the window for the texts folder is closed without a choice
- **THEN** The folder stays as it was.
- **NEVER** The texts go to the default folder from then on.

#### Scenario: A folder that does not exist is refused and the old one stays

<!-- rule: D-237 -->

- **WHEN** A folder that does not exist is chosen
- **THEN** An error is returned and the old folder stays.

#### Scenario: Open makes the folder when it does not exist yet

<!-- rule: M1-028 -->

- **WHEN** Open beside the folder for texts and audio copies is pressed, and this folder does not exist yet
- **THEN** The folder is made and opened in the file manager.
- **NEVER** Nothing happens because no text was saved there yet.

### Requirement: Saving never overwrites a file and never touches the original

Handy SHALL only read the original recording and SHALL write the text and the audio copy under names that are free when it picks them, so no file that is there at that moment is replaced or changed.

#### Scenario: The original recording is only read

<!-- rule: Z7-083 -->

- **WHEN** the audio copy is made
- **THEN** The original recording is only read.
- **NEVER** The original is moved or changed.

#### Scenario: A taken name gets a number instead of being overwritten

<!-- rule: D-232 -->

- **WHEN** a text or an audio copy would get a name that already exists in the target folder
- **THEN** The new file gets " (2)", " (3)" and so on at the end of its name.
- **NEVER** A file that is already there when Handy picks the name is overwritten.

#### Scenario: A dot inside the name does not lead to another file

<!-- rule: D-233 -->

- **WHEN** The audio is copied and its name has a dot inside
- **THEN** The copy gets exactly the name that was checked.
- **NEVER** Another file overwritten.

#### Scenario: Next to the recording, the text takes the name of the recording

<!-- rule: Z7-080 -->

- **WHEN** the text is saved next to the recording
- **THEN** It gets the name of the recording with .txt, or (2), (3) when that text exists; the recording itself does not count as taken.

#### Scenario: A text and its audio copy get the same free name

<!-- rule: Z7-078 -->

- **WHEN** text and audio copy both go to Handy's folder
- **THEN** They get the same name, free for both.
- **NEVER** Talk (2).txt belongs to talk.m4a.

#### Scenario: Only the audio is copied when the text is not to be saved

<!-- rule: Z7-081 -->

- **WHEN** the text is not to be saved but 'Keep a copy of the audio' is on
- **THEN** Only the audio is copied.

#### Scenario: No empty folder appears when nothing goes into it

<!-- rule: Z7-077 -->

- **WHEN** neither the text nor the audio goes to Handy's folder
- **THEN** That folder is not made.
- **NEVER** An empty folder appears for a user who saves next to the file.

### Requirement: The text survives a failed save and the page tells the place or the reason

When the text of a file was made, it SHALL be shown on the page and added to the list even if its own text file cannot be written. The page names the saved file, or the reason when saving failed.

#### Scenario: A text that could not be saved is still shown, listed and copyable

<!-- rule: H1-076 -->

- **WHEN** the text was made but its file could not be written
- **THEN** The text is shown, can be copied and is kept in the list, with the reason of the failed save under it.
- **NEVER** An hour of transcription is lost because a folder is read-only, or the failed save goes unnoticed.

#### Scenario: A folder that cannot be made does not fail the transcription

<!-- rule: Z7-079 -->

- **WHEN** Handy's folder cannot be made
- **THEN** The text is still returned and shown, with the reason that saving failed.
- **NEVER** The whole transcription counts as failed.

#### Scenario: Two failures at once report the first, and the audio is still copied

<!-- rule: Z7-082 -->

- **WHEN** writing the text and copying the audio both fail
- **THEN** The first reason, with its path, is reported; a failed text does not stop the audio copy.

#### Scenario: The full path of the saved text is shown

<!-- rule: K3-203 -->

- **WHEN** The text of a file was saved
- **THEN** The line gives the full path of the text file, at the place in the sentence where the app language puts it.
- **NEVER** The user cannot find the text, or the path is missing in one language.

### Requirement: The page always shows what happens to a file and how it ended

While a file is read and transcribed, and after it ended, the Files page SHALL show its real state: reading, progress, text, error or stopped. This also holds when the page was left and opened again.

#### Scenario: While a file is being read there is no percentage

<!-- rule: Z5-225 -->

- **WHEN** a picked file is still being read
- **THEN** The page says that it reads the file and shows no percentage; that comes with the transcription.
- **NEVER** It seems to hang at 0 %.

#### Scenario: Progress shows time done, whole length and percentage

<!-- rule: Z5-224 -->

- **WHEN** a file is being transcribed
- **THEN** The bar and the line show seconds done, seconds in all and the percentage; 0 % while the length is unknown.
- **NEVER** "NaN %".

#### Scenario: Times are shown as 1:05 or 1:02:05

<!-- rule: Z8-273 -->

- **WHEN** a time or length is shown on the Files page or in the Order files window
- **THEN** It is rounded to full seconds, never below 0; seconds always have two digits, hours appear only from one hour on, and minutes then have two digits too: 75.4 s is 1:15, 65 s is 1:05, 3725 s is 1:02:05.
- **NEVER** 1:5 for one minute and five seconds.

#### Scenario: A page opened again shows the running or last file

<!-- rule: Z7-107 -->

- **WHEN** the Files page is opened again while a file runs or after it ended
- **THEN** It shows that job; before the first job since Handy started it shows none.
- **NEVER** The job seems lost, can no longer be stopped, or is started twice.

#### Scenario: A newer event is never covered by an older answer

<!-- rule: H1-072 -->

- **WHEN** a job event arrives while the page still asks for the current job
- **THEN** The newer event wins.
- **NEVER** An old state is drawn over the new one.

#### Scenario: The state of a job is kept before it is announced

<!-- rule: Z7-075 -->

- **WHEN** the state of a file job changes
- **THEN** It is kept first and then sent as the event file-job, so a page opened later reads the same state.
- **NEVER** An event tells of a state that a query does not know yet.

#### Scenario: A file without speech says so and offers no Copy

<!-- rule: Z5-227 -->

- **WHEN** a finished file had no speech
- **THEN** The page says that no speech was found and offers no Copy button.
- **NEVER** An empty box that looks like an error.

#### Scenario: A failed file shows its name and the reason

<!-- rule: Z5-230 -->

- **WHEN** a file could not be transcribed
- **THEN** File name and reason are shown until the next file.

#### Scenario: A stopped file is not shown as an error

<!-- rule: Z5-231 -->

- **WHEN** a file was stopped by the user
- **THEN** The page says so, not as an error.

#### Scenario: During and after a batch its own result is shown

<!-- rule: Z5-223 -->

- **WHEN** a batch runs or has just ended
- **THEN** Its own result is shown instead of the single-file one.

#### Scenario: The files of a batch are not shown a second time as single files

<!-- rule: G-522 -->

- **WHEN** a job of a batch reports its state
- **THEN** It is shown in the batch only, not also as a single file.

#### Scenario: A path without a file name is shown whole

<!-- rule: Z7-076 -->

- **WHEN** a path has no last part
- **THEN** The whole path is shown as the name.

#### Scenario: A finished file shows its whole text, and Copy text copies all of it

<!-- rule: M1-023 -->

- **WHEN** A single file was transcribed and speech was found in it
- **THEN** The page says that the file is transcribed and shows its whole text in a box that can be scrolled. The text can be marked, and Copy text copies all of it.
- **NEVER** Only the beginning of a long text can be read or copied.

### Requirement: Stop ends the file at work and nothing else

The Stop button SHALL end the running file as soon as the reading or the piece in progress is done and, in a batch, keep the files after it from starting. It never affects a file that is started later.

#### Scenario: Stop ends a single file after the piece in progress

<!-- rule: Z5-226 -->

- **WHEN** Stop is pressed while one file is read or transcribed
- **THEN** The job ends as soon as the reading or the piece in progress is done, and no text is saved or listed.

#### Scenario: Stop without a named job stops the running file

<!-- rule: Z7-108 -->

- **WHEN** Handy is asked to stop without the number of a job
- **THEN** The file being read or transcribed is stopped; when none runs, nothing is remembered for a later file.

#### Scenario: A late Stop does not hit the next file

<!-- rule: Z7-109 -->

- **WHEN** a Stop that names its job arrives after that file ended
- **THEN** It has no effect on the next file.
- **NEVER** The next file is stopped at once.

#### Scenario: Stop in a batch keeps the finished texts

<!-- rule: G-097 -->

- **WHEN** Stop is pressed during a batch
- **THEN** No further file starts; finished files keep their text.

#### Scenario: Stop in a batch also ends the file at work

<!-- rule: Z2-133 -->

- **WHEN** Stop is pressed during a batch
- **THEN** The file being transcribed ends after its piece in progress; it is not read to its end.
- **NEVER** Only the files after it are left out.

#### Scenario: Stop during the start of a file still counts

<!-- rule: Z2-124 -->

- **WHEN** Stop was pressed while a file of a batch was being started
- **THEN** This file is stopped as soon as it has a job number.
- **NEVER** It runs to its end after the Stop.

#### Scenario: A stopped file ends the batch

<!-- rule: Z2-126 -->

- **WHEN** the running file of a batch ends as stopped
- **THEN** The batch ends there.
- **NEVER** The next file starts after a cancel.

#### Scenario: Stop can be pressed once and not while the result is being saved

<!-- rule: G-238 -->

- **WHEN** Stop was pressed in a batch, or its result is being saved
- **THEN** Stop cannot be pressed again.

### Requirement: Transcribed files are listed with their texts until the user removes them

The text of every transcribed file SHALL be added to a list on the Files page that is stored on disk, so it is there again after a restart. Removing an entry removes only this entry, never a file on disk.

#### Scenario: The list is kept in transcribed_files.json in the data folder

<!-- rule: D-228 -->

- **WHEN** A file is transcribed
- **THEN** The list is kept in transcribed_files.json in the data folder.

#### Scenario: A crash while the list is saved leaves the old list whole

<!-- rule: F-366 -->

- **WHEN** the list of transcribed files is saved, even if Handy ends in the middle
- **THEN** The new list is written aside and moved into place when it is complete; until then the old list stays whole.
- **NEVER** A crash empties the list.

#### Scenario: A finished file is in the list at once

<!-- rule: Z5-232 -->

- **WHEN** the Files page is opened, or a file is done
- **THEN** The list of transcribed files is read again and holds the new one.
- **NEVER** The new text is only there after leaving the page.

#### Scenario: The list is read whole and starts with the newest

<!-- rule: Z7-116 -->

- **WHEN** the page reads the list of transcribed files while one is being added
- **THEN** It waits and gets the whole list, newest first.

#### Scenario: Removing an entry takes away only that entry

<!-- rule: Z5-233 -->

- **WHEN** Remove from the list is pressed on a transcribed file
- **THEN** Only that entry leaves the list, at once.
- **NEVER** Another entry goes.

#### Scenario: The saved text and the audio copy stay when an entry is removed

<!-- rule: D-235 -->

- **WHEN** An entry is removed from the Files list
- **THEN** Its saved text and audio copy stay on disk.
- **NEVER** Files deleted.

#### Scenario: An entry that cannot be removed stays listed with the reason

<!-- rule: Z5-234 -->

- **WHEN** an entry cannot be deleted
- **THEN** The reason is shown and the entry is still listed.

#### Scenario: An empty list says that nothing was transcribed yet

<!-- rule: Z5-235 -->

- **WHEN** no file was transcribed yet
- **THEN** The list says so.

#### Scenario: Each entry shows name, date, length and model

<!-- rule: M1-024 -->

- **WHEN** The list of transcribed files is shown
- **THEN** Each entry shows the name of the file and below it the date and time of the transcription, the length of the recording and the model that read it. The full path of the recording appears when the pointer rests on the name.
- **NEVER** Two recordings of the same name from different folders cannot be told apart.

#### Scenario: Copy in the list takes the whole text of an entry

<!-- rule: M1-025 -->

- **WHEN** Copy is pressed on an entry in the list of transcribed files
- **THEN** The whole text of this entry is copied, also while only its first lines are shown. An entry without speech has no Copy button.
- **NEVER** Only the lines in view are copied.

#### Scenario: Show in folder opens the folder with the saved text marked

<!-- rule: M1-026 -->

- **WHEN** Show in folder is pressed on an entry in the list of transcribed files
- **THEN** The file manager opens the folder of the saved text with the text file marked. An entry whose text was not saved does not have this button.
- **NEVER** The button stands beside a text that was never saved.

#### Scenario: Texts over 280 characters are folded to three lines

<!-- rule: M1-027 -->

- **WHEN** A text in the list of transcribed files has more than 280 characters
- **THEN** At most its first three lines are shown; Show all opens the whole text and Show less folds it again.
- **NEVER** One long text pushes the other entries out of sight.

### Requirement: Several files are put in order before they are transcribed

When more than one file is picked, Handy SHALL list them, oldest first, and let the user change the order, add and remove files. Nothing is transcribed before the user presses Transcribe.

#### Scenario: Files are ordered from oldest to newest

<!-- rule: G-234 -->

- **WHEN** files are ordered by date and some have none
- **THEN** Oldest first, those without a date last, equal ones by name.

#### Scenario: The earlier of created and changed counts as the date of a recording

<!-- rule: Z7-100 -->

- **WHEN** the order window reads the date of a recording
- **THEN** It takes the earlier of created and changed; with only one of them that one.
- **NEVER** On Windows, a copied recording sorts by the day it was copied.

#### Scenario: Files Handy cannot read are left out of the list

<!-- rule: Z2-113 -->

- **WHEN** files are picked for a batch and one is of a type Handy cannot read
- **THEN** It is left out and the others are listed in the default order.
- **NEVER** The whole choice is refused.

#### Scenario: The same file counts once

<!-- rule: G-235 -->

- **WHEN** the same file is dropped twice on Windows with other capital letters
- **THEN** It counts once.

#### Scenario: Files dropped anywhere join the open list

<!-- rule: G-523 -->

- **WHEN** files are dropped anywhere on the page while the order list is open
- **THEN** They join the list.

#### Scenario: Added files come last and the order made by hand stays

<!-- rule: Z2-115 -->

- **WHEN** files are added to the open list
- **THEN** They come at the end; the order made by hand stays.
- **NEVER** The list is sorted again.

#### Scenario: A file dragged by its handle moves past the middle of a row

<!-- rule: H2-047 -->

- **WHEN** a file is dragged by its handle in the order window
- **THEN** It moves as soon as the pointer passes the middle of another row.
- **NEVER** The window takes the movement for files dropped from outside.

#### Scenario: Only the handle starts a move

<!-- rule: K2-128 -->

- **WHEN** a file is taken by its grip in the order window
- **THEN** Only the grip starts the move and the row is marked in the accent colour until it is let go.
- **NEVER** A click on the name or the play button moves the file.

#### Scenario: The arrows move a file by one place and stop at the ends

<!-- rule: Z8-220 -->

- **WHEN** a file is moved with the arrows
- **THEN** It changes places with its neighbour; past either end nothing happens.
- **NEVER** The order wraps around and the texts are joined wrongly.

#### Scenario: The first file has no way up and the last no way down

<!-- rule: G-240 -->

- **WHEN** the first file of the list is shown
- **THEN** It cannot be moved up; the last one cannot be moved down.

#### Scenario: Removing a file from the list leaves it on disk

<!-- rule: Z2-116 -->

- **WHEN** a file is taken out of the list before the start
- **THEN** Only this entry goes; the file on disk is not touched.

#### Scenario: An emptied list says so and stays open

<!-- rule: K2-127 -->

- **WHEN** every file was removed from the order window
- **THEN** The window stays open and says that no file is left.
- **NEVER** An empty window without a word.

#### Scenario: Transcribe is off without files or without a downloaded model

<!-- rule: G-241 -->

- **WHEN** the list is empty or the chosen model is not downloaded
- **THEN** The Transcribe button is off and the window says why.

#### Scenario: Closing the window drops the list and transcribes nothing

<!-- rule: Z2-117 -->

- **WHEN** the Order files window is closed without pressing Transcribe
- **THEN** The list is dropped and nothing is transcribed; an answer that comes late does not open it again.

#### Scenario: A click beside the order window works like Cancel

<!-- rule: K2-126 -->

- **WHEN** the user clicks beside the window that orders several files
- **THEN** It closes like Cancel: nothing is transcribed and a playing file stops; a click inside the window does not close it.
- **NEVER** A click inside the window throws the order away.

#### Scenario: Details that arrive too late change nothing

<!-- rule: G-095 -->

- **WHEN** file dates arrive after the user opened another batch or started this one
- **THEN** They are ignored.

### Requirement: Date and length help to recognise each file in the order window

The Order files window SHALL show name, date and length of each file, taken from the details of the file without unpacking its sound. A missing value is said in words and never keeps a file off the list.

#### Scenario: Details of many files come back in order without freezing the window

<!-- rule: Z7-102 -->

- **WHEN** several recordings are dropped
- **THEN** Name, date and length of each come back in the order given; this work runs beside the window and unpacks no sound.
- **NEVER** The window freezes while long files are read.

#### Scenario: An unknown date or length is said in words

<!-- rule: H2-048 -->

- **WHEN** the date or length of a file is unknown
- **THEN** The row says so in words.
- **NEVER** The file is not listed.

#### Scenario: Files are listed by name when their details cannot be asked for

<!-- rule: Z2-109 -->

- **WHEN** the request for the date and length of the chosen files fails
- **THEN** The files are listed all the same with their names, without date and length.
- **NEVER** The Order files window does not open.

#### Scenario: A date before 1970 counts as unknown

<!-- rule: Z7-099 -->

- **WHEN** one of the dates of a file is before 1970 or missing
- **THEN** That date is left out; when the file has no other date, the row says that the date is unknown.

#### Scenario: The length of a WAV comes from its header

<!-- rule: Z7-135 -->

- **WHEN** the length of a WAV file is shown
- **THEN** It is frames divided by sample rate from the header; a rate of 0 gives no length.

#### Scenario: The length of an Opus file comes from its pages

<!-- rule: Z7-136 -->

- **WHEN** the length of an Opus file is shown before it is transcribed
- **THEN** It is taken from the headers of its pages; a file without a readable page has no length and is still listed.

#### Scenario: The length of a video is that of its first sound track

<!-- rule: Z7-137 -->

- **WHEN** the length of a video or an M4A with cover picture is asked for
- **THEN** The first real sound track counts; without a frame count or rate there is no length.

### Requirement: A file can be listened to before it is put in place

The Order files window SHALL play one file at a time so the user can check what it is. The sound stops when its reason is gone, and a file that cannot be played is not treated as broken.

#### Scenario: The sound stops when the window closes or something else starts

<!-- rule: Z8-215 -->

- **WHEN** the window closes, Transcribe is pressed, the file that plays is removed, or another file is played
- **THEN** The sound stops and the file is let go.
- **NEVER** A file goes on playing with no way to stop it, or two files play at once.

#### Scenario: Pressing the button again stops, and the next press starts anew

<!-- rule: Z8-216 -->

- **WHEN** the button of the file that plays is pressed
- **THEN** It stops; a new press starts from the beginning, there is no pause.

#### Scenario: The button shows Play again after the end of a file

<!-- rule: Z8-217 -->

- **WHEN** a file was played to its end, or cannot start
- **THEN** Its button shows Play again; a file started meanwhile is not touched.

#### Scenario: A file that cannot be played can still be transcribed

<!-- rule: Z8-218 -->

- **WHEN** the window cannot play the format of a file
- **THEN** A message names the file and says that it can still be transcribed; it stays in the list.
- **NEVER** The user takes the file for broken and removes it.

#### Scenario: No error message comes after Stop was pressed

<!-- rule: Z8-219 -->

- **WHEN** a file reports an error after it was stopped
- **THEN** Nothing is shown.
- **NEVER** An error message after pressing Stop.

### Requirement: A batch works through its files one after another to a clear end

Handy SHALL transcribe the files of a batch one at a time in the shown order. A bad file does not stop the others, leaving the page does not stop the batch, and the batch always ends with a result.

#### Scenario: A batch uses the model and options shown on the page

<!-- rule: Z5-212 -->

- **WHEN** a batch is started
- **THEN** It uses the model shown on the page and the chosen save and combine options.
- **NEVER** The dictation model is used instead.

#### Scenario: The save question comes once for the whole batch

<!-- rule: G-246 -->

- **WHEN** Transcribe is pressed for a batch and the save choice is Ask every time
- **THEN** The question comes once, before the first file.

#### Scenario: Cancel in the save question brings the order list back

<!-- rule: G-524 -->

- **WHEN** the question where to save the batch is open
- **THEN** The order list is hidden behind it and comes back on Cancel.

#### Scenario: Transcribe does nothing without files or while a batch runs

<!-- rule: G-096 -->

- **WHEN** a batch is to be started with an empty list or while another one runs
- **THEN** Nothing starts.

#### Scenario: Only one file runs at a time, in the shown order

<!-- rule: Z2-122 -->

- **WHEN** the batch comes to a file
- **THEN** Files go one after another in the shown order, and only one is running.
- **NEVER** Two files at a time on one model.

#### Scenario: A batch goes on when another page is opened

<!-- rule: H2-056 -->

- **WHEN** another page is opened while a batch runs
- **THEN** The batch goes on and its progress is there when Files is opened again.
- **NEVER** Leaving the page stops or loses the batch.

#### Scenario: A file that cannot start is marked failed and the next one runs

<!-- rule: G-098 -->

- **WHEN** a file of a batch cannot start for a reason of its own, for example because it was moved or deleted
- **THEN** It is marked failed and the next one runs.
- **NEVER** One bad file stops the batch.

#### Scenario: A file that fails while it is transcribed does not stop the others

<!-- rule: Z2-125 -->

- **WHEN** a file fails while it is transcribed
- **THEN** Its row shows the reason and the next file starts.

#### Scenario: An update or another running file stops the whole batch

<!-- rule: G-094 -->

- **WHEN** a file of a batch is refused because an update is being installed or another file is already being transcribed
- **THEN** The whole batch stops and says why.
- **NEVER** Every following file is refused for the same reason.

#### Scenario: A batch that is refused at the start sends no file

<!-- rule: Z2-120 -->

- **WHEN** the backend refuses the batch (an update is being installed, another batch runs)
- **THEN** No file is sent, every row is marked cancelled and the reason is shown.

#### Scenario: A batch that had to stop gives a message with the reason

<!-- rule: Z5-213 -->

- **WHEN** the whole batch had to stop
- **THEN** A message gives the reason.

#### Scenario: The state and text of a file change only its own row

<!-- rule: Z2-110 -->

- **WHEN** a file of a batch changes its state or gets its text
- **THEN** Only its own row changes.
- **NEVER** A text lands on the row of another file.

#### Scenario: A very short file that ends at once does not hang the batch

<!-- rule: Z2-111 -->

- **WHEN** a file is finished before the batch starts to wait for it (very short file)
- **THEN** Its result is taken and the next file starts.
- **NEVER** The batch hangs.

#### Scenario: An end reported before the page listened is asked for

<!-- rule: Z2-112 -->

- **WHEN** the end of a file was reported before the page listened
- **THEN** The backend is asked for its last job and an ended one with this number counts.
- **NEVER** The batch waits for ever.

#### Scenario: Results of a former batch never count for the new one

<!-- rule: Z2-118 -->

- **WHEN** a new batch starts after an earlier one
- **THEN** Ends of old jobs are forgotten.
- **NEVER** A text of the former batch counts for a file of the new one.

#### Scenario: Late progress reports do not move the bar

<!-- rule: Z2-121 -->

- **WHEN** a progress report of a job arrives
- **THEN** It moves the bar only when it is of the file that runs now.
- **NEVER** The bar jumps back with a late report.

#### Scenario: Every batch ends with a result and no waiting row

<!-- rule: Z2-132 -->

- **WHEN** a batch ends in any way, also by an error
- **THEN** The page shows the result; no row is left as waiting or running.
- **NEVER** A spinner that never ends.

### Requirement: The result of a batch shows what was transcribed and what was not

During and after a batch the page SHALL show how far it is, how many files were transcribed, and for every file its text, its error or that it was not reached. A batch with a gap never looks complete.

#### Scenario: The running file is named with its place in the batch

<!-- rule: Z8-233 -->

- **WHEN** a batch runs
- **THEN** The line names the file and its place, counted from 1 (file 2 of 5).

#### Scenario: One bar shows the whole batch

<!-- rule: Z8-234 -->

- **WHEN** a batch runs
- **THEN** The bar shows the whole batch: finished files plus the part of the current one.
- **NEVER** The bar starts again for each file.

#### Scenario: A file whose length is not known yet counts as 0 %

<!-- rule: Z8-232 -->

- **WHEN** a file of the batch just started and its length is not known yet
- **THEN** Its share counts as 0 %.
- **NEVER** NaN in the bar.

#### Scenario: Time and percentage of the running file appear once it reports them

<!-- rule: Z8-235 -->

- **WHEN** the current file reports its progress
- **THEN** A line shows the time done, the length and the percentage; before that it is left out.

#### Scenario: The title counts the transcribed files

<!-- rule: Z8-238 -->

- **WHEN** a batch ended
- **THEN** The title says how many of all files were transcribed.

#### Scenario: A batch with a gap carries a warning sign

<!-- rule: Z8-237 -->

- **WHEN** a batch ended with a failed file, an error or Stop
- **THEN** It carries a warning sign; the green tick is only for a batch without any of these.
- **NEVER** A green tick over missing texts.

#### Scenario: A failed file shows its reason, one not reached says so

<!-- rule: H2-052 -->

- **WHEN** one file of a batch failed
- **THEN** Its card shows the reason; files that were not reached say "not transcribed".
- **NEVER** A failed file looks like a file without speech.

#### Scenario: Each file has its own card in the chosen order

<!-- rule: Z8-245 -->

- **WHEN** a batch ended
- **THEN** Each file has its own card in the chosen order, with its own text, its error, or "not transcribed".
- **NEVER** A failed file is not named.

#### Scenario: Files with the same name can be told apart

<!-- rule: K2-165 -->

- **WHEN** the result of several files is shown
- **THEN** Each file has its place in the list, its name and, when the mouse rests on it, its whole path; Copy is there only for a file that has text.
- **NEVER** Files with the same name in two folders cannot be told apart.

#### Scenario: The reason of an early end is shown above the finished texts

<!-- rule: Z8-241 -->

- **WHEN** an error ended the batch early
- **THEN** Its reason is shown and the texts done before stay below.
- **NEVER** The finished texts are lost.

#### Scenario: A batch stopped by the user is called cancelled

<!-- rule: G-239 -->

- **WHEN** a batch was cancelled by the user
- **THEN** The result says cancelled; when an error stopped it, that error is shown instead.

#### Scenario: The joined text is shown, or a line says that there was no speech

<!-- rule: Z8-242 -->

- **WHEN** every file of a batch was transcribed
- **THEN** The joined text is shown and can be marked; when no file held speech, a line says so.

#### Scenario: Copy all takes the joined text, and each file has its own Copy

<!-- rule: Z8-239 -->

- **WHEN** the joined text of a batch is shown
- **THEN** Copy all copies the joined text, and each file with text has its own Copy; without any text there is no Copy all.
- **NEVER** An empty clipboard.

#### Scenario: Long texts are folded to four lines

<!-- rule: Z8-246 -->

- **WHEN** the text of one file in the batch result is longer than 600 characters
- **THEN** Only its first four lines are shown, with Show all and Show less; Copy still takes the whole text.
- **NEVER** Long texts push the other files out of sight.

#### Scenario: Copy takes the whole text of a file, also while it is folded

<!-- rule: Z8-247 -->

- **WHEN** the text of one file is copied from the batch result
- **THEN** It is copied in full, without spaces and empty lines at its ends, also while it is folded.
- **NEVER** Only the visible lines are copied.

#### Scenario: Clear empties the page and leaves saved files on disk

<!-- rule: Z2-134 -->

- **WHEN** Clear is pressed on a batch result
- **THEN** Rows, joined text and messages are gone from the page; saved files stay on disk.

#### Scenario: Without a batch there is no result box

<!-- rule: Z8-236 -->

- **WHEN** no batch runs and none has ended
- **THEN** Nothing is shown.
- **NEVER** An empty result box.

### Requirement: The texts of a batch become one text in the chosen order

Handy SHALL join the texts of a batch in the order of the list, with the separator, numbers and file names the user chose, and save the joined text once. When Stop or an update ends a batch early, the finished texts are joined for copying but not saved as if the batch were complete.

#### Scenario: An empty line separates the parts by default

<!-- rule: G-236 -->

- **WHEN** several files are joined and no separator was chosen
- **THEN** An empty line is put between the parts.

#### Scenario: A divider line stands alone between the parts

<!-- rule: H2-060 -->

- **WHEN** the divider is chosen between the parts
- **THEN** A line with three dashes stands between them, with an empty line before and after.

#### Scenario: File names stand on their own line above each part

<!-- rule: H2-059 -->

- **WHEN** file names are switched on for a batch
- **THEN** Each part starts with its name on a line of its own, after its number if numbers are on.

#### Scenario: Files without text get no number

<!-- rule: G-237 -->

- **WHEN** one file of a batch gave no text
- **THEN** It is not numbered in the joined text.

#### Scenario: The options are kept for the next batch and after a restart

<!-- rule: Z5-214 -->

- **WHEN** the separator, the numbers or the file names are chosen in the Order files window
- **THEN** The choice is kept for the next batch and after a restart.

#### Scenario: Only the joined text is saved, not one file per recording

<!-- rule: Z2-123 -->

- **WHEN** a batch transcribes its files
- **THEN** No text file is written for a single file; only the joined text is saved, at the end.
- **NEVER** One .txt per file next to the joined one.

#### Scenario: The first file of the list gives the joined text its name and place

<!-- rule: Z2-128 -->

- **WHEN** the joined text of a batch is saved
- **THEN** It is named after the first file of the list as the user ordered it; when texts go next to the recording, it also goes into the folder of that file.

#### Scenario: The joined text is called "(combined)" and keeps dots in the name

<!-- rule: Z7-106 -->

- **WHEN** the joined text is saved and the name of the first file has a dot in it
- **THEN** It is called '&lt;name> (combined).txt' with the whole name, then '(combined) (2)'.
- **NEVER** meeting.2026 becomes meeting (combined).txt.

#### Scenario: A missing folder is made for the joined text

<!-- rule: Z7-104 -->

- **WHEN** the joined text of a batch goes to Handy's folder and that folder is missing
- **THEN** It is made; when that fails the save fails with the reason.

#### Scenario: A file that appears at the last moment is not overwritten

<!-- rule: D-234 -->

- **WHEN** a file with the name of the joined text appears just before it is saved
- **THEN** Saving fails with a reason and that file stays as it is.
- **NEVER** It is overwritten.

#### Scenario: The place of the saved joined text is shown

<!-- rule: Z8-243 -->

- **WHEN** the joined text was saved
- **THEN** The page says where; when it was not saved nothing claims it.

#### Scenario: A joined text that could not be saved stays on the page

<!-- rule: Z8-244 -->

- **WHEN** the joined text could not be saved
- **THEN** The reason is shown and the text stays on the page for copying.
- **NEVER** The user believes there is a file.

#### Scenario: The texts finished before an early end are joined for copying

<!-- rule: Z2-127 -->

- **WHEN** a batch ends early (Stop, or an update being installed) after some files were done
- **THEN** The texts of the finished files are joined and can be copied; the files that were not reached are marked as not transcribed.
- **NEVER** Finished work is thrown away.

#### Scenario: A batch that was broken off is not saved on its own

<!-- rule: G-099 -->

- **WHEN** a batch was stopped by the user or by an error
- **THEN** The joined text is not saved on its own; when every file was tried and only some failed, the text of the others is saved as chosen and the page names the failed ones.
- **NEVER** The text of a batch that was broken off is saved as if every file had been tried.

#### Scenario: Nothing is saved without a choice of the user

<!-- rule: G-100 -->

- **WHEN** a batch finished and its texts are not to be saved, or the question where to save them was not answered
- **THEN** No combined file is written.
- **NEVER** A file appears that the user did not ask for.

### Requirement: Updates and file work never cut each other off

An app update SHALL wait until the files and batches of the Files page and "Transcribe again" in History are finished and their text is safe, and no file or batch SHALL start while an update is being installed. A batch that no longer shows a sign of life cannot hold updates back for good.

#### Scenario: An update waits while a file is read or transcribed

<!-- rule: Z7-074 -->

- **WHEN** a file is being read or transcribed
- **THEN** An update waits; a finished, failed or cancelled job no longer holds it.
- **NEVER** An update throws away the text of a file.

#### Scenario: An update waits for Transcribe again in History

<!-- rule: Z7-072 -->

- **WHEN** 'Transcribe again' runs in History
- **THEN** An update waits and the second model slot is not emptied by the idle timer.
- **NEVER** An update throws away a text that is not saved yet.

#### Scenario: An update waits until the speakers of a take are in History

<!-- rule: Z7-073 -->

- **WHEN** the speakers of a take already pasted are still being worked out
- **THEN** An update waits until they are in History.
- **NEVER** The speaker text is lost by a restart.

#### Scenario: A batch is announced first, so no update comes between two files

<!-- rule: Z2-119 -->

- **WHEN** a batch starts
- **THEN** It is announced to the backend first, so no update is installed between two files.
- **NEVER** An update restarts Handy in the middle of a batch.

#### Scenario: No file starts while an update is being installed

<!-- rule: X-047 -->

- **WHEN** a file job is asked for while an update is being installed
- **THEN** It is refused with a reason to try again after the restart.
- **NEVER** The installer ends a running file job.

#### Scenario: No batch starts while an update is being installed

<!-- rule: Z7-110 -->

- **WHEN** a batch is started while an update is being installed
- **THEN** It is refused with that reason.

#### Scenario: The end of a batch frees updates and the memory of its model

<!-- rule: Z2-131 -->

- **WHEN** a batch ends in any way
- **THEN** Handy is told that the batch is over: updates may run again and the model of the batch may be unloaded; an error in this step does not disturb the result.
- **NEVER** Updates stay blocked or the model stays in memory.

#### Scenario: A batch without a sign of life for 60 s no longer holds updates

<!-- rule: F-370 -->

- **WHEN** The window of a batch is reloaded and the batch never ends
- **THEN** After 60 s without a sign of life updates are free again.
- **NEVER** No update until a restart.

#### Scenario: A second batch is refused while the first one is alive

<!-- rule: Z7-111 -->

- **WHEN** a second batch starts while the first one is alive
- **THEN** It is refused; a batch that has shown no sign of life for 60 s is taken over.

#### Scenario: Only the batch that is running can end itself

<!-- rule: Z7-113 -->

- **WHEN** the end of a batch is reported twice, or by an old window whose batch was taken over by another one
- **THEN** It is ignored: nothing changes for the new batch and no model is unloaded.
- **NEVER** The updater runs, or the model goes, in the middle of the new batch.

#### Scenario: Ending a batch does not take the model from a running piece

<!-- rule: Z7-115 -->

- **WHEN** a batch ends while one of its files still runs
- **THEN** The model stays until that file ends, which then releases it.
- **NEVER** The model is taken away under a running piece.

#### Scenario: Files and batches never share a number in one run

<!-- rule: Z7-112 -->

- **WHEN** batches and files get their numbers
- **THEN** Both come from one counter that starts at 1, so no number is used twice in a run and 0 means none.

#### Scenario: A clock set before 1970 does not end the app

<!-- rule: Z7-070 -->

- **WHEN** the clock of the PC stands before 1970
- **THEN** The batch time counts from 0 instead of ending the app.
