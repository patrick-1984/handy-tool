# speaker-diarization

## Purpose

Handy can tell who said what in a recording and write it as lettered paragraphs ("A: ...", "B: ...") next to the plain text. It does this on this PC with an optional speakers model, or with the user's own speech server. This capability covers the choice between the two, the download of the model, how turns are found and written, and what happens when speakers cannot be found. The server connection itself belongs to stt-server; showing, copying and combining the texts belongs to history-library.

## Requirements

### Requirement: Speakers are looked for only when the user switches it on

Handy SHALL leave speakers alone until the user asks for them, and SHALL let a switch for them be used only when it can work: the speakers model is on this PC and the switch it depends on is on.

#### Scenario: Nothing chosen yet: both switches are off and the source is Automatic

<!-- rule: K4-115 -->

- **WHEN** Nothing was chosen yet on the Speakers page, on a fresh install or after an update
- **THEN** Finding the speakers after each take is off, pasting the text with speakers is off, and the source for "Transcribe again with speakers" is Automatic.
- **NEVER** Every take takes longer after an update.

#### Scenario: Without the speakers model the after-take switch cannot be used

<!-- rule: G-380 -->

- **WHEN** the speakers model is not on the PC
- **THEN** The switch "Find the speakers after each take" cannot be used.

#### Scenario: With the after-take switch off the paste switch cannot be used

<!-- rule: G-381 -->

- **WHEN** "Find the speakers after each take" is off, or the speakers model is not on the PC
- **THEN** The switch "Paste the text with speakers" cannot be used.

#### Scenario: Changing one of the two switches leaves the other alone

<!-- rule: Z4-060 -->

- **WHEN** "Paste the text with speakers" is changed
- **THEN** Only that switch changes; "Find the speakers after each take" stays as it is, and the other way round.
- **NEVER** The two switches are mixed up.

#### Scenario: The user picks Automatic, This PC or STT server for a second transcription

<!-- rule: K4-117 -->

- **WHEN** The user chooses where "Transcribe again with speakers" tells the speakers apart
- **THEN** Automatic, this PC, or the STT server can be chosen; the choice is stored at once.

#### Scenario: The chosen source is stored and respected

<!-- rule: Z4-058 -->

- **WHEN** The source for "Transcribe again with speakers" is set to Automatic, This PC or STT server
- **THEN** That source is stored as "auto", "local" or "stt_server".
- **NEVER** "Transcribe again with speakers" sends a recording to a server although This PC was chosen.

#### Scenario: An unknown source is refused

<!-- rule: D-059 -->

- **WHEN** An unknown speakers source is sent
- **THEN** An error is returned and nothing is stored.

#### Scenario: A switch value other than true or false is refused

<!-- rule: Z4-059 -->

- **WHEN** A speakers switch is sent with a value other than "true" or "false"
- **THEN** An error names the value and the switch stays.

#### Scenario: An unknown speakers setting is refused

<!-- rule: Z4-061 -->

- **WHEN** An unknown speakers setting name is sent
- **THEN** An error is returned and nothing is stored.

### Requirement: The text with speakers can be pasted, and the plain text is pasted when there is none

With both "Find the speakers after each take" and "Paste the text with speakers" on, Handy SHALL look for the speakers on this PC before it pastes. When that is not possible, finds a single voice or fails, Handy SHALL paste the plain text.

#### Scenario: Switches off: the plain text is pasted without a wait

<!-- rule: Z6-265 -->

- **WHEN** "Find the speakers after each take" or "Paste the text with speakers" is off
- **THEN** The plain text is pasted at once, without waiting for speakers from this PC.
- **NEVER** A take waits for speakers nobody asked to paste.

#### Scenario: Finding the speakers fails: the plain text is pasted and the user is told

<!-- rule: T-163 -->

- **WHEN** Finding the speakers on this PC before the paste fails
- **THEN** The plain text is pasted and the user is told.
- **NEVER** Nothing is pasted.

#### Scenario: An online dictation model: no speakers on this PC, and no second upload for them

<!-- rule: Z6-268 -->

- **WHEN** The dictation model is an online one and the text with speakers found on this PC is to be pasted
- **THEN** Speakers are not looked for on this PC, the plain text is pasted, and nothing is sent because of this switch.
- **NEVER** The whole take is uploaded a second time because of a switch that is about this PC.

#### Scenario: Model not on the PC: plain text at once, no download, no error

<!-- rule: Z6-267 -->

- **WHEN** The text with speakers is to be pasted and the speakers model is not on the PC
- **THEN** The plain text is pasted without a wait.
- **NEVER** A download starts in the middle of a take, or an error.

#### Scenario: Only one voice: the plain text is pasted without names or a warning

<!-- rule: Z6-271 -->

- **WHEN** only one voice is found before the paste
- **THEN** The plain text is pasted, without speaker names and without a warning.

#### Scenario: A take without text is not searched for speakers

<!-- rule: Z6-266 -->

- **WHEN** the take gave no text
- **THEN** No speakers are looked for.

#### Scenario: The pill shows that the work goes on

<!-- rule: Z6-269 -->

- **WHEN** speakers are looked for before the paste
- **THEN** The recording pill shows that Handy is processing.
- **NEVER** The percentage of the text stays at 100% while the user waits.

#### Scenario: A take no longer in memory is read back from its recording

<!-- rule: Z6-270 -->

- **WHEN** The speakers are looked for before the paste and the audio of the take is no longer in memory
- **THEN** The saved recording of the take is read for the speakers.
- **NEVER** A long take gets no speakers.

#### Scenario: The text with speakers is converted and post-processed like any other

<!-- rule: M4-009 -->

- **WHEN** The text with speakers is the one that will be pasted
- **THEN** It is changed to the chosen Chinese variant, and post-processed when the take was started with post-processing, just like a text without speakers.

#### Scenario: History keeps the plain text beside the pasted text with speakers

<!-- rule: M4-010 -->

- **WHEN** A take was pasted as the text with speakers
- **THEN** Its History entry still holds the plain text as the transcript, and the text with speakers beside it.
- **NEVER** The plain text is lost because the other one was pasted.

### Requirement: Speakers found after the paste are added to the take in History

With "Find the speakers after each take" on, Handy SHALL deliver the text first, look for the speakers on this PC in the background and add them to the History row of that take only. The text of the take SHALL stay whatever happens.

#### Scenario: The background search runs only for a saved, spoken, finished take

<!-- rule: K2-028 -->

- **WHEN** Speakers after each take are on and the text with speakers is not to be pasted
- **THEN** They are looked for in the background only when the recording of the take was saved, the take has text and was not cancelled while it was being transcribed, the speakers model is on the PC, and the speech server is not already asked for the speakers of this take.
- **NEVER** The same take is worked through twice, or a take without text or recording is worked on.

#### Scenario: An online dictation model: the search on this PC is skipped

<!-- rule: T-162 -->

- **WHEN** Speakers after each take are on and the dictation model of the take is an online one or is not downloaded
- **THEN** The search for speakers on this PC is skipped; the text is pasted and saved as usual.
- **NEVER** The recording is uploaded because of this switch.

#### Scenario: A failed search leaves the text alone and says where to try again

<!-- rule: F-103 -->

- **WHEN** The speakers are looked for on this PC after a take was pasted, and the speakers model or the transcription of a turn fails
- **THEN** The pasted text and the History row stay as they are, and a warning says that the speakers could not be found and how to try again (History, "Transcribe again with speakers").
- **NEVER** The text of the take is lost, or the failure is known only to the log.

#### Scenario: A late result is dropped when the row changed meanwhile

<!-- rule: D-173 -->

- **WHEN** The speakers of a take are found, but the text of its History row was changed meanwhile or the row already has a text with speakers
- **THEN** The late text with speakers is not stored.
- **NEVER** A row shows the speakers of an older text.

#### Scenario: A History from an older version can hold texts with speakers after the update

<!-- rule: D-122 -->

- **WHEN** A History database from before this feature is opened
- **THEN** Its rows get room for a text with speakers and keep everything they have.

### Requirement: Speakers from the speech server never cost the user the text

For a take made with the user's own speech server and speakers on, Handy SHALL ask the server for the speakers of the whole take. A slow, late or failed answer SHALL leave the plain text of the take in place.

#### Scenario: The plain text is pasted at once and the speakers follow in History

<!-- rule: T-086 -->

- **WHEN** A take was made with the speech server and speakers on, its text is complete, and the plain text is what gets pasted
- **THEN** The paste does not wait; the speakers are asked for afterwards and added to the History row of the take.

#### Scenario: A gap, no text, or speakers to paste: the whole take is sent once more

<!-- rule: T-084 -->

- **WHEN** A speech server take with speakers, transcribed in pieces, has a gap, gave no text, or is to be pasted with speakers
- **THEN** The whole take is sent once more in one request, which also asks for the speakers.

#### Scenario: No answer in time: the text of the pieces is delivered

<!-- rule: K2-018 -->

- **WHEN** The request for the whole take gets no answer within 125 s plus the length of the take
- **THEN** It is given up, the plain text of the pieces is delivered, and a late answer is not used for this take.
- **NEVER** The text that is there is not pasted, or a late answer lands in the next take.

#### Scenario: A take read in one go without speakers in the answer: plain text

<!-- rule: K2-023 -->

- **WHEN** A speech server take was sent in one go, the text with speakers is to be pasted, and the server gave none
- **THEN** The plain text is pasted.
- **NEVER** An empty paste.

#### Scenario: A failed later request leaves text and History as they are

<!-- rule: K2-020 -->

- **WHEN** the later request for the speakers of a speech server take fails
- **THEN** The pasted text and the History row stay as they are and a message says that the speakers could not be found.
- **NEVER** The user waits for speakers that never come.

#### Scenario: An update waits until the speakers of a pasted take are settled

<!-- rule: K2-019 -->

- **WHEN** A take was pasted and its speakers are still being asked for or looked for
- **THEN** An update waits until that has ended, whatever the result.
- **NEVER** The restart of an update throws the speakers away, or a failed request blocks updates for good.

#### Scenario: A new take starts without the speakers of an earlier one

<!-- rule: Z2-184 -->

- **WHEN** a new take starts
- **THEN** Speaker text left over from an earlier take is dropped.
- **NEVER** It is pasted or saved with the new take.

#### Scenario: One voice leaves no text with speakers; two or more are kept for their take only

<!-- rule: Z2-185 -->

- **WHEN** The result of a speech server take has arrived
- **THEN** With one voice no text with speakers is kept; with two or more it is kept for this take alone.
- **NEVER** The text with speakers of an earlier try or of another take is used.

### Requirement: A recording in History can be transcribed again with speakers

"Transcribe again with speakers" SHALL read the whole recording again and replace the text of its History row as a whole. When it is refused or fails, the row SHALL keep what it had.

#### Scenario: Text, model name and speakers of the row change together

<!-- rule: Z7-130 -->

- **WHEN** "Transcribe again with speakers" has succeeded for a recording
- **THEN** The text, the model name and the text with speakers of the row change together; with one voice the old text with speakers is removed.
- **NEVER** A new text stands beside an old text with speakers.

#### Scenario: A recording in several files is read as one; an unreadable one ends the job

<!-- rule: Z7-127 -->

- **WHEN** The recording of the row consists of several files on disk
- **THEN** All files are read in order as one recording; if one cannot be read, the job ends and the row stays as it was.

#### Scenario: Only one voice: a message says so and the plain text is renewed

<!-- rule: G-228 -->

- **WHEN** "Transcribe again with speakers" finds only one voice
- **THEN** A message says that only one voice was heard; the plain text of the row is updated.

#### Scenario: The model of the row names the dictation model and the speakers on this PC

<!-- rule: Z7-129 -->

- **WHEN** A recording was transcribed again with speakers on this PC
- **THEN** The model shown in its History row is "&lt;dictation model> + speakers (this PC)".

#### Scenario: A second job is refused while one recording is transcribed again

<!-- rule: X-064 -->

- **WHEN** A recording is to be transcribed again, with or without speakers, while another one still is
- **THEN** It is refused with the reason that another recording is being transcribed.

#### Scenario: Refused while an update is being installed

<!-- rule: Z7-126 -->

- **WHEN** "Transcribe again with speakers" is started while an update is being installed
- **THEN** It is refused with that reason, and nothing stays locked: a later try is possible.

#### Scenario: A row deleted before the start ends the job with that reason

<!-- rule: Z7-124 -->

- **WHEN** a row is deleted before 'Transcribe again with speakers' starts
- **THEN** It stops with that reason.

#### Scenario: The speech server way is refused for the same reasons

<!-- rule: K5-092 -->

- **WHEN** "Transcribe again with speakers" is to use the speech server while another recording is transcribed again or an update is being installed, or the row was deleted meanwhile
- **THEN** It is refused with a reason that names the cause, and the recording keeps its text; when the other recording is done or the update did not take place, a new try is possible.
- **NEVER** Two requests write one row, or an update ends Handy in the middle of the request.

#### Scenario: A model loaded only for this job is unloaded again

<!-- rule: Z7-128 -->

- **WHEN** "Transcribe again with speakers" on this PC ends, well or badly
- **THEN** The speakers model is dropped from memory; a speech model that was loaded beside the dictation model only for this job is unloaded, unless a batch or a watched folder still needs it.

### Requirement: A recording goes to the speech server only when the chosen source allows it

For "Transcribe again with speakers", Handy SHALL never send a recording away when "This PC" is chosen, SHALL use this PC under "Automatic" whenever it can do the work and the speech server only otherwise, and SHALL use the server when "STT server" is chosen.

#### Scenario: "This PC" without the speakers model: refused, never sent to the server

<!-- rule: Z7-117 -->

- **WHEN** The source is This PC and the speakers model is not on the PC, even when a speech server is set
- **THEN** The request is refused with the code LOCAL_SPEAKERS_NOT_DOWNLOADED.
- **NEVER** The recording goes to the server although This PC was chosen.

#### Scenario: "This PC" with an online or missing dictation model: refused before reading

<!-- rule: Z7-118 -->

- **WHEN** The source is This PC and the dictation model is an online one or is not downloaded
- **THEN** The request is refused with the code LOCAL_SPEAKERS_NEEDS_LOCAL_MODEL before any file is read.

#### Scenario: An online dictation model is refused again at the moment of use

<!-- rule: F-155 -->

- **WHEN** "Transcribe again with speakers" starts on this PC and the dictation model was changed to an online one after the first check
- **THEN** The job is refused before any turn is transcribed; once a job has started with a model on this PC, a later change of the dictation model does not touch it, and it sends nothing away.
- **NEVER** This job sends the recording to an online service.

#### Scenario: Automatic uses this PC first, then the speech server

<!-- rule: H6-046 -->

- **WHEN** The source is Automatic (the default)
- **THEN** This PC tells the speakers apart when the speakers model and a local dictation model are on it, also when a speech server is set; otherwise the speech server is used when its address is set.
- **NEVER** A recording is sent to a server while this PC could do the work.

#### Scenario: Automatic turns to the server when this PC cannot do it

<!-- rule: Z7-120 -->

- **WHEN** The source is Automatic, this PC cannot tell the speakers apart and a speech server address is set
- **THEN** The speech server does it.

#### Scenario: "STT server" uses the server even when this PC could do it

<!-- rule: Z7-123 -->

- **WHEN** The source is STT server
- **THEN** The server is used even when the speakers model is on this PC.

### Requirement: What is missing is named before a recording is sent

When "Transcribe again with speakers" cannot run because something is not set up, Handy SHALL refuse before it sends the recording, SHALL name what is missing and SHALL offer the page where it can be fixed.

#### Scenario: The message names what is missing and opens the right page

<!-- rule: H6-047 -->

- **WHEN** "Transcribe again with speakers" cannot run because neither way is set up, the speakers model is missing, a dictation model on this PC is needed, the server address or its model with speakers is missing, or the server does not answer
- **THEN** The recording is not sent; the message names what is missing and has a button to the Speakers page or the STT server page.

#### Scenario: Automatic with nothing set up says that speakers are not set up

<!-- rule: X-063 -->

- **WHEN** The source is Automatic, the speakers model is not on the PC and no speech server is set
- **THEN** The code SPEAKERS_NOT_SET comes back, and the message says that the speakers model or a speech server is needed.

#### Scenario: Only a local dictation model is missing: the message says exactly that

<!-- rule: Z7-121 -->

- **WHEN** The source is Automatic, no speech server is set, the speakers model is on the PC, but the dictation model is an online one or not downloaded
- **THEN** The message says that a dictation model on this PC is needed.
- **NEVER** The message says that nothing is set up.

#### Scenario: A missing speakers model is reported, never downloaded unasked

<!-- rule: H2-001 -->

- **WHEN** "Transcribe again with speakers" is to run on this PC and the speakers model is not there
- **THEN** It is refused with the code LOCAL_SPEAKERS_NOT_DOWNLOADED; History turns the code into a message with a button to the Speakers page.
- **NEVER** A download of 492 MB starts without being asked for.

#### Scenario: No server address: refused without a request

<!-- rule: K5-091 -->

- **WHEN** "Transcribe again with speakers" is to use the speech server and no address is set
- **THEN** The code STT_SERVER_NOT_SET comes back, no request is made, and the message leads to the STT server page.
- **NEVER** A request without an address ends in a technical error text.

#### Scenario: The server lacks the chosen model: refused before the upload

<!-- rule: F-154 -->

- **WHEN** "Transcribe again with speakers" uses the speech server and the server's model list lacks the chosen model with speakers
- **THEN** It stops before the upload with a message that names the chosen model and the models the server has.
- **NEVER** A long upload fails at its end.

#### Scenario: A server that lists no models is trusted

<!-- rule: H5-035 -->

- **WHEN** "Transcribe again with speakers" uses a speech server that answers but lists no models
- **THEN** The server is trusted and the recording is sent; only a server with a list must name the chosen model.
- **NEVER** A server without a model list can never be used.

### Requirement: The text with speakers reads like a conversation

Handy SHALL write a recording with two or more voices as one paragraph for each turn, each with the speaker in front: a letter when the speakers were found on this PC, the name the server gives when the speech server found them. The plain text without these names SHALL be kept beside it.

#### Scenario: Speakers are A, B, C, D in the order they first speak

<!-- rule: X-068 -->

- **WHEN** Two or more voices are found on this PC
- **THEN** They are called A, B, C and D in the order of their first words, not by the numbers the model gives them.
- **NEVER** The first voice is called C.

#### Scenario: Each turn is a paragraph "A: text", and the plain text has the same words

<!-- rule: Z7-182 -->

- **WHEN** A recording was split by speakers on this PC and has two or more voices
- **THEN** Each turn is one paragraph such as "A: text", with an empty line between turns and the letters given in the order the speakers first speak; the plain text has the same words without letters. With one voice there is no text with speakers.

#### Scenario: Only one voice: plain text, no letters

<!-- rule: X-067 -->

- **WHEN** only one voice is found
- **THEN** The result is the plain text; no text with speakers is made.
- **NEVER** Every line of a single speaker starts with "A:".

#### Scenario: Following turns of the same voice are one paragraph

<!-- rule: X-065 -->

- **WHEN** The same voice has several turns in a row, for example because the turn between them had no words
- **THEN** They become one paragraph, joined with a space.
- **NEVER** The same speaker gets two paragraphs in a row.

#### Scenario: A turn without words leaves no line and no speaker

<!-- rule: Z7-178 -->

- **WHEN** A turn gives no words, for example a breath or a noise
- **THEN** It is left out and does not count as a speaker.
- **NEVER** An empty "B:" line appears in the text.

#### Scenario: At most four voices are told apart

<!-- rule: X-071 -->

- **WHEN** More than four people speak in a recording that is split on this PC
- **THEN** At most four voices are told apart.

### Requirement: Speaker labels are told from ordinary words

At the start of a paragraph with speakers, Handy SHALL take one capital letter with up to two digits, or a numbered speaker name, before a colon as a label, SHALL never change such a label, and SHALL not take an ordinary word for one.

#### Scenario: "A:" and "B2:" are speakers, "Note:" is not

<!-- rule: Z2-190 -->

- **WHEN** A paragraph in the speech server's answer with speakers starts with a word and a colon
- **THEN** One capital letter with at most two digits, such as "A:" or "B2:", counts as a speaker; "Note:" and "ABCD:" do not.
- **NEVER** An ordinary word before a colon is cut off the text.

#### Scenario: "Speaker 1:" and "SPEAKER_02:" are speakers, "Speaker:" alone is not

<!-- rule: Z2-191 -->

- **WHEN** a paragraph starts with "Speaker 1:", "SPEAKER_02:" or "speaker-3:"
- **THEN** It counts as a speaker, in capitals or not, with one to three digits.
- **NEVER** "Speaker:" alone counts as one.

#### Scenario: Custom words correct what was said, never the label

<!-- rule: Z2-195 -->

- **WHEN** custom words are applied to a text with speakers
- **THEN** Only the spoken words are corrected; the labels and the paragraphs stay.
- **NEVER** The label "A" is changed into a custom word.

#### Scenario: A paragraph without a label is corrected as a whole

<!-- rule: Z2-196 -->

- **WHEN** a paragraph of the speaker text has no label
- **THEN** The custom words are applied to all of it.

### Requirement: Every word belongs to one speaker, or the job fails

On this PC, Handy SHALL find the turns first and transcribe each turn on its own with the dictation model. If a turn cannot be read, the whole job SHALL fail and the old text SHALL stay.

#### Scenario: Each turn is cut out and transcribed on its own

<!-- rule: H2-004 -->

- **WHEN** the turns of a recording are known
- **THEN** Each turn is cut out of the recording and transcribed on its own with the dictation model, so each word belongs to one speaker.
- **NEVER** The whole text is transcribed once and split by guessing.

#### Scenario: One turn fails: the job ends with that error and the old text stays

<!-- rule: Z7-177 -->

- **WHEN** One turn of a recording cannot be transcribed
- **THEN** The whole job ends with that error and the History row keeps its text.
- **NEVER** A conversation with a missing answer is given as complete.

#### Scenario: A turn past the end is cut there, an empty one is left out

<!-- rule: Z7-176 -->

- **WHEN** a speaker turn reaches past the end of the recording or is empty
- **THEN** It is cut at the end; an empty turn is left out.
- **NEVER** Handy ends because of a stretch of sound that does not exist.

#### Scenario: A speakers model that cannot be loaded or fails ends the job with a reason

<!-- rule: Z7-174 -->

- **WHEN** the speakers model cannot be loaded or fails
- **THEN** The job ends with a reason that says whether loading or running the model failed.
- **NEVER** The text is stored as if one person had spoken, without a word about the failure.

### Requirement: Finding speakers leaves room for dictation

While speakers are found on this PC, Handy SHALL limit the processor and memory it uses, so that dictation goes on beside it.

#### Scenario: Half of the processor threads, at most four, one recording at a time

<!-- rule: Z7-172 -->

- **WHEN** Speakers are found on this PC
- **THEN** Half of the processor's threads are used, at least 1 and at most 4 (2 when their number is unknown), for one recording at a time.
- **NEVER** Dictation stutters because all cores are taken.

#### Scenario: A second recording waits, so the model is in memory only once

<!-- rule: Z7-173 -->

- **WHEN** Two recordings need their speakers at the same time
- **THEN** The second one waits until the first has its turns; the model takes about 1 GB while it runs, is in memory once and is freed before the turns are transcribed.
- **NEVER** Two copies of the model fill the memory.

#### Scenario: The speakers model is freed before the turns are transcribed

<!-- rule: H2-003 -->

- **WHEN** the speakers were found and the turns are to be transcribed
- **THEN** The speakers model is freed first, then the dictation model reads the turns.
- **NEVER** The speakers model stays in memory for the whole job.

### Requirement: The speakers model is an optional, verified download

Handy SHALL download the speakers model only when asked, SHALL use only the complete and verified file, and SHALL continue a broken download where that is safe. It SHALL delete the model only after a yes.

#### Scenario: One file of 492 MB at a fixed version, checked by its SHA-256

<!-- rule: H6-042 -->

- **WHEN** The speakers model is downloaded
- **THEN** It is one file of 492 MB from Hugging Face at a fixed revision, and its SHA-256 must match.
- **NEVER** A changed file from the same address is accepted.

#### Scenario: A file that does not match its checksum is deleted and reported

<!-- rule: F-235 -->

- **WHEN** The downloaded speakers model does not match its checksum
- **THEN** It is deleted, and the error says so and asks to try again.

#### Scenario: The full-precision file is used, not the smaller one of older versions

<!-- rule: H2-008 -->

- **WHEN** the speakers model is downloaded
- **THEN** It is the full-precision file (492 MB); the smaller int8 file of versions 2.5.0 and 2.5.1 cannot run in Handy.
- **NEVER** The int8 file is offered again because it is smaller.

#### Scenario: The model lies in the data folder, or beside a portable copy

<!-- rule: Z7-169 -->

- **WHEN** the speakers model is stored
- **THEN** It lies in the folder models/sortformer-4spk-v2.1 of the data folder; a portable copy keeps it in its own data folder.
- **NEVER** An update looks elsewhere and downloads 492 MB again.

#### Scenario: A file of the wrong size does not count as downloaded

<!-- rule: D-308 -->

- **WHEN** The speaker model file has the wrong size
- **THEN** It does not count as downloaded.

#### Scenario: A second download is refused while one runs

<!-- rule: H2-009 -->

- **WHEN** Download is asked for again while the speakers model is downloading
- **THEN** It is refused and the running download goes on.
- **NEVER** Two downloads write into one file.

#### Scenario: The server sends the whole file again: the part starts from zero

<!-- rule: H2-012 -->

- **WHEN** A stopped download is started again and the server sends the whole file instead of the rest
- **THEN** The part on the PC is emptied and the file is written from its start; only a server that sends the rest continues it.
- **NEVER** New data is put behind the old part, so that the file never matches its checksum.

#### Scenario: A part that already has the full size does not block the next try

<!-- rule: F-236 -->

- **WHEN** A download starts and the part on the PC already has the full size
- **THEN** The download still ends with a complete and verified model.
- **NEVER** It asks for data past the end of the file and fails for ever.

#### Scenario: A silent server ends the download with a reason; the part stays

<!-- rule: H5-034 -->

- **WHEN** The server does not answer the request within 30 s, or sends no data for 60 s during the download
- **THEN** The download ends with that reason; a part that is already on the PC stays, and the next try goes on from there.
- **NEVER** The page shows a download that never starts or never ends.

#### Scenario: Cancel works at once, even while no data comes

<!-- rule: Z7-170 -->

- **WHEN** Cancel is pressed while the speakers model is still being loaded from the internet, also while no data comes
- **THEN** The download ends within about 0.2 s and the part file stays for the next try.
- **NEVER** Cancel waits for the next data or for the limit of 60 s.

#### Scenario: The model cannot be deleted while it downloads

<!-- rule: D-428 -->

- **WHEN** The speaker model is deleted while it downloads
- **THEN** It is refused.

#### Scenario: The model cannot be deleted while it is in use

<!-- rule: F-237 -->

- **WHEN** The speakers model is deleted while it tells speakers apart
- **THEN** It is refused with the reason that the model is in use.
- **NEVER** The window freezes, or a running job is broken.

#### Scenario: Deleting the model waits for a yes

<!-- rule: N-005 -->

- **WHEN** Delete is chosen for the speakers model
- **THEN** Handy asks first, and deletes the model only when the answer is yes.
- **NEVER** The model is deleted while the question is still open, or after No or a closed question.

#### Scenario: Unusable model files of versions 2.5.0 and 2.5.1 are removed

<!-- rule: D-306 -->

- **WHEN** The state of the speakers model is read and the int8 file of version 2.5.0 or 2.5.1, or its unfinished download, is still on disk
- **THEN** Exactly these files are deleted from the folder of the speakers model.
- **NEVER** Unused files fill the disk.

### Requirement: The Speakers page shows the real state of the model

The Speakers page SHALL always show whether the speakers model is missing, downloading or ready, with the actions that fit, and SHALL say why an action failed.

#### Scenario: Download, progress with Cancel, or Delete, depending on the state

<!-- rule: G-379 -->

- **WHEN** The Speakers page is open
- **THEN** While the model downloads, progress and Cancel are shown; when it is on the PC, Delete; otherwise Download with its size.

#### Scenario: A download already running is shown at once

<!-- rule: K4-113 -->

- **WHEN** The Speakers page is open, or opened, while the speakers model downloads
- **THEN** State and progress of the download are shown at once and follow every report.
- **NEVER** A running download looks as if it had not been started.

#### Scenario: Every change of the download reaches the open page

<!-- rule: K6-071 -->

- **WHEN** The download of the speakers model makes progress, ends or is cancelled, or the model is deleted
- **THEN** The new state is sent to the window as the event "local-speakers-status", with the same content as the answer to a direct question; the Speakers page shows it without being opened again.
- **NEVER** The page stands at "downloading" for ever.

#### Scenario: A failed download or deletion gives its reason; a cancelled one gives none

<!-- rule: K6-072 -->

- **WHEN** Downloading or deleting the speakers model fails
- **THEN** A message shows the reason and Handy goes on; a download the user cancelled shows no message.
- **NEVER** The button does nothing and nobody learns why.

#### Scenario: The percentage is a whole number from 0 to 100

<!-- rule: K4-114 -->

- **WHEN** The speakers model downloads
- **THEN** The percentage is the loaded part of the whole size, in whole numbers, never over 100, and 0 while the size is not known.
- **NEVER** The bar runs beyond its end or shows "NaN%".

#### Scenario: The offer names the size and links to the licence

<!-- rule: K4-116 -->

- **WHEN** The Speakers page offers the model for download
- **THEN** It names the size in MB (492) and has a link that opens its licence in the browser.
- **NEVER** The user downloads half a gigabyte without knowing it.

### Requirement: The turns cover the whole recording

Handy SHALL split a recording into turns that follow each other without a gap from its start to its end, so that every sound is transcribed exactly once.

#### Scenario: A pause between two speakers is cut in its middle

<!-- rule: Z8-135 -->

- **WHEN** there is a pause between two speakers
- **THEN** The pause is cut in its middle: one turn ends there and the next begins, so the turns cover the recording from its start to its end without a gap.
- **NEVER** A word in the pause belongs to no turn and is missing from the text.

#### Scenario: The last turn reaches to the end of the recording

<!-- rule: X-073 -->

- **WHEN** the last voice ends before the recording does
- **THEN** Its turn reaches to the end of the recording.
- **NEVER** The last quiet words are left out.

#### Scenario: No speech found: the whole recording is one turn

<!-- rule: Z8-134 -->

- **WHEN** The speakers model hears no speech in the whole recording
- **THEN** The whole recording is transcribed as one turn of one speaker.
- **NEVER** The text is empty because the speakers model heard nobody.

#### Scenario: Two people at once: the more likely voice gets the moment

<!-- rule: Z8-132 -->

- **WHEN** Two people speak at the same time
- **THEN** Each 80 ms go to the voice that is more likely there.
- **NEVER** The same words appear twice or not at all.

#### Scenario: Turns under 0.8 s are joined, the shortest first

<!-- rule: Z8-137 -->

- **WHEN** a turn is shorter than 0.8 s
- **THEN** It is joined to a turn next to it, the shortest turn first, until no such turn is left or only one turn exists.
- **NEVER** Very short turns are sent to the speech model, which invents words for them.

#### Scenario: A short turn joins the one before it; the first joins the next

<!-- rule: Z8-138 -->

- **WHEN** A turn shorter than 0.8 s is joined
- **THEN** It goes to the turn before it; the very first one goes to the turn after it. The turns still cover the whole recording.
- **NEVER** Speech between two turns is left out.

#### Scenario: Two turns of one speaker become one when the short turn between them goes

<!-- rule: Z8-139 -->

- **WHEN** a short turn between two turns of the same speaker was joined
- **THEN** The two become one turn.
- **NEVER** The same speaker has two turns in a row.

#### Scenario: A speaker who goes on after a pause keeps the same turn

<!-- rule: Z8-133 -->

- **WHEN** a speaker goes on after a pause and nobody else spoke
- **THEN** It stays one turn.
- **NEVER** The text is cut into many paragraphs of the same speaker.

#### Scenario: The stretches of all speakers are put in order of their start

<!-- rule: Z8-131 -->

- **WHEN** the stretches of all speakers are handed on
- **THEN** They are ordered by their start.

### Requirement: Coughs, clicks and short pauses do not change the speaker

Before it makes turns, Handy SHALL smooth the values of the speakers model and SHALL drop or join stretches that are too short to be a speaker change.

#### Scenario: Values are smoothed first, then become stretches, then turns

<!-- rule: Z7-175 -->

- **WHEN** the model has judged who speaks when
- **THEN** The values are smoothed first, then cut into stretches of speech for each speaker, then into turns up to the end of the recording.

#### Scenario: A spike in the values of one speaker is smoothed away

<!-- rule: Z8-124 -->

- **WHEN** The values that say how likely each speaker is are smoothed
- **THEN** Each value becomes the median of 11 values (0.88 s: itself, 5 before and 5 after), for each speaker alone; a single spike goes.
- **NEVER** A cough makes a new speaker.

#### Scenario: At the start and end only the values that exist are smoothed

<!-- rule: Z8-125 -->

- **WHEN** The first and last values of a recording are smoothed
- **THEN** The median is taken over the frames that exist; with an even number the two in the middle are averaged.
- **NEVER** Zeros from outside the recording hide speech at the very start or end.

#### Scenario: A stretch starts at 0.641 and ends below 0.561

<!-- rule: Z8-126 -->

- **WHEN** A speaker becomes more or less likely
- **THEN** A stretch begins when the chance reaches 0.641 and ends only when it falls below 0.561; it is then made 0.229 s longer in front and 0.079 s longer at the end.
- **NEVER** One limit for both makes the speaker flicker on and off.

#### Scenario: A speaker still talking at the end keeps the stretch to the end

<!-- rule: Z8-127 -->

- **WHEN** somebody still speaks when the recording ends
- **THEN** The stretch goes to the end of the recording.
- **NEVER** The last speaker is dropped.

#### Scenario: Stretches are widened so that first syllables are not cut

<!-- rule: Z8-128 -->

- **WHEN** a stretch of speech was found
- **THEN** It is widened by 0.229 s before (never before the start) and 0.079 s after.
- **NEVER** First syllables are cut or given to the speaker before.

#### Scenario: A stretch under 0.511 s is dropped

<!-- rule: Z8-129 -->

- **WHEN** A stretch of one voice is still shorter than 0.511 s after it was widened
- **THEN** It is dropped.
- **NEVER** A click counts as a speaker.

#### Scenario: A gap under 0.296 s between two stretches of one speaker is closed

<!-- rule: Z8-130 -->

- **WHEN** The gap between two stretches of the same speaker is shorter than 0.296 s after both were widened
- **THEN** Both stretches become one.

### Requirement: A voice keeps its letter through a long recording

Handy SHALL carry a bounded memory of the voices from piece to piece of a recording, so that a person keeps the same letter and the memory does not grow with the length of the recording.

#### Scenario: Each piece is analysed with the voices heard before

<!-- rule: Z8-121 -->

- **WHEN** the next piece of a recording is analysed
- **THEN** The model gets the voices remembered from earlier pieces, so a person keeps the same letter.
- **NEVER** Each 10 s piece names its speakers anew.

#### Scenario: Pieces of 9.92 s, a queue of 124 and a memory of 188 frames

<!-- rule: H2-019 -->

- **WHEN** A recording goes through the speakers model
- **THEN** It is read in pieces of 9.92 s, with a queue of 124 frames and a memory of 188 frames of 80 ms carried between them, the schedule the model was checked with.
- **NEVER** Other sizes are used, which make speakers change their letter.

#### Scenario: A full queue moves its oldest 124 frames into the memory of voices

<!-- rule: Z8-105 -->

- **WHEN** more than 124 frames wait in the queue
- **THEN** The oldest 124 move on into the memory of voices; the memory holds 188 frames at most.
- **NEVER** The memory grows with the length of the recording.

#### Scenario: The memory keeps the 188 most telling frames, shared by four speakers

<!-- rule: H2-021 -->

- **WHEN** the memory of voices holds more than 188 frames
- **THEN** It is cut to the 188 most telling frames, shared between the four speakers, with 3 silence places for each.
- **NEVER** The memory grows with the length of the recording, or one speaker who talks much pushes the others out.

#### Scenario: Speaker values are renewed until the memory is first shortened

<!-- rule: Z8-104 -->

- **WHEN** the memory of earlier voices was not yet shortened
- **THEN** Its speaker values are taken fresh from every pass; after the first shortening they stay with their rows.
- **NEVER** Speakers change their letter during a long recording.

#### Scenario: Only frames in which a speaker is more than 50% likely stand for that speaker

<!-- rule: Z8-110 -->

- **WHEN** frames are picked for the memory of a speaker
- **THEN** Only frames in which that speaker is more than 50 % likely can be picked.
- **NEVER** Silence or another voice stands for a speaker.

#### Scenario: Frames with two voices are left out when a speaker has enough clear ones

<!-- rule: Z8-111 -->

- **WHEN** a speaker has at least 22 frames with a clear voice
- **THEN** The unclear ones (two voices at once) are left out; with fewer they are kept.

#### Scenario: A speaker who spoke little keeps a share of the memory

<!-- rule: Z8-113 -->

- **WHEN** the memory is shortened and one speaker spoke little
- **THEN** The best 33 frames of each speaker get a strong and the best 66 a weak extra, so each speaker keeps a share.
- **NEVER** A speaker who was quiet for a while comes back as a new one.

#### Scenario: New frames get a small advantage

<!-- rule: Z8-112 -->

- **WHEN** the memory is shortened and new frames just came in
- **THEN** The new ones (past row 188) get a small extra, 0.05.

#### Scenario: The same recording gives the same speakers each time

<!-- rule: Z8-114 -->

- **WHEN** the same recording is analysed twice
- **THEN** Equal scores are ordered by time, then by speaker, so the speakers come out the same.
- **NEVER** Speakers differ from run to run.

#### Scenario: The shortened memory is in the order the model expects

<!-- rule: Z8-115 -->

- **WHEN** the shortened memory is written
- **THEN** It is ordered by speaker, then by time, unusable places last.
- **NEVER** The model gets its memory in an order it was not made for.

#### Scenario: A place without a usable frame is filled with silence

<!-- rule: Z8-116 -->

- **WHEN** a place in the memory has no usable frame
- **THEN** It is filled with the picture of silence and the value nobody speaks.

#### Scenario: Frames without a speaker teach how silence looks in this recording

<!-- rule: Z8-106 -->

- **WHEN** Frames in which nobody speaks (the chances of all four speakers together are below 0.2) leave the queue
- **THEN** They are averaged into the picture of silence for this recording.
- **NEVER** Speech is mixed into the picture of silence.

#### Scenario: A piece without silence leaves the picture of silence as it was

<!-- rule: Z8-107 -->

- **WHEN** a piece holds no silent frame
- **THEN** The picture of silence stays as it was.
- **NEVER** A division by zero spoils all later speaker values.

### Requirement: A recording is analysed to its end, and a bad model answer never ends Handy

Handy SHALL analyse every recording from its first to its last sound. A model file or answer that is not as expected SHALL end the job with a reason or count as silence, and SHALL never end Handy.

#### Scenario: The whole recording is read in pieces of 9.92 s

<!-- rule: Z8-119 -->

- **WHEN** A recording is analysed for speakers
- **THEN** It is worked through in pieces of 9.92 s from start to end; the last one is filled up to that length.
- **NEVER** The end of a recording has no speakers.

#### Scenario: The filling of the last piece never counts as speech

<!-- rule: H2-020 -->

- **WHEN** The last piece of a recording is shorter than 9.92 s
- **THEN** It is filled with zeros for the model, and only its real sound counts: one answer for every 80 ms, a started one included.
- **NEVER** Speech is found after the end of the recording, or the last words have no speaker.

#### Scenario: Only the answers that belong to the new piece are taken

<!-- rule: Z8-103 -->

- **WHEN** A piece of 9.92 s was analysed
- **THEN** Its answers are the rows after those of the memory and the queue, and only as many as the piece has frames.
- **NEVER** The last short piece adds invented frames, or answers of older sound are used.

#### Scenario: Missing rows in the answer count as nobody speaking

<!-- rule: Z8-108 -->

- **WHEN** The model gives fewer rows than expected and a row past the end is needed
- **THEN** That row counts as nobody speaking.
- **NEVER** Handy ends because it reads past the end of the answer.

#### Scenario: Fewer voice frames than asked for: only the existing ones are used

<!-- rule: Z8-102 -->

- **WHEN** the model gives fewer frames than were asked for
- **THEN** Only the frames that are there are used.
- **NEVER** Handy crashes at the end of a recording.

#### Scenario: A model file that cannot be read as a model ends the job with the reason

<!-- rule: Z8-118 -->

- **WHEN** The file of the speakers model is there but cannot be read as a model
- **THEN** Loading fails with the reason and the job ends.
- **NEVER** Handy crashes, or a text is saved as if speakers had been found.

#### Scenario: A model without the expected output ends the job with a reason

<!-- rule: Z8-122 -->

- **WHEN** The speakers model does not give the expected output
- **THEN** The job ends with the reason "the model gave no speaker predictions" or "the model gave no embeddings".
- **NEVER** Handy crashes.

#### Scenario: The model runs with the number of threads it was given

<!-- rule: Z8-117 -->

- **WHEN** the speakers model is loaded
- **THEN** It uses the number of threads it was given, never fewer than one.

### Requirement: Sound is prepared exactly as the speakers model was trained

Before the speakers model hears a recording, Handy SHALL turn the sound into the pitch bands the model was trained on, with the same result for a part as for the whole recording. Any other preparation makes the model mix up voices.

#### Scenario: 128 pitch bands every 10 ms, not evened out

<!-- rule: H2-014 -->

- **WHEN** sound is prepared for the speakers model
- **THEN** It gets 128 mel bands every 10 ms made exactly as the model was trained: pre-emphasis 0.97, 25 ms symmetric Hann window in a 512-point FFT, Slaney filters 0 to 8 kHz, natural logarithm, no normalisation.
- **NEVER** The preparation made for Parakeet, which evens out each band, is used in its place.

#### Scenario: The bands follow the Slaney scale

<!-- rule: Z4-258 -->

- **WHEN** The sound is split into pitch bands
- **THEN** The Slaney scale is used: even steps of 66.7 Hz up to 1000 Hz, then logarithmic (factor 6.4 in 27 steps).
- **NEVER** The other common scale (HTK), with which the model mixes up voices.

#### Scenario: Each band is weighted by its width

<!-- rule: H2-018 -->

- **WHEN** The filters for the pitch bands are built
- **THEN** Each is divided by its width, on the Slaney scale that is linear below 1 kHz.
- **NEVER** The HTK scale is used.

#### Scenario: A 1 kHz tone lands in the band around 1 kHz

<!-- rule: Z4-259 -->

- **WHEN** The borders of the pitch bands are calculated
- **THEN** The way back from the scale to a frequency uses the same scale, so a 1 kHz tone lands in the band around 1 kHz.
- **NEVER** Bands are shifted against the ones the model learned.

#### Scenario: High tones are raised first

<!-- rule: Z4-262 -->

- **WHEN** The sound is prepared for the speakers model
- **THEN** High tones are raised first: each value minus 0.97 of the one before.
- **NEVER** The model gets sound it was not trained on.

#### Scenario: Digital silence gives ln(2^-24), never an endless value

<!-- rule: H2-016 -->

- **WHEN** A frame is digital silence
- **THEN** Its bands have the value ln(2^-24), and the bands are not evened out.
- **NEVER** An endless value reaches the model and makes the whole result empty.

#### Scenario: One frame every 10 ms, centred on its time

<!-- rule: H2-015 -->

- **WHEN** the number of 10 ms frames of a recording is needed
- **THEN** It is samples / 160 + 1, as the frames are centred on their time.
- **NEVER** The last frame is missing and times shift.

#### Scenario: A part gives the same frames as the whole recording

<!-- rule: H2-017 -->

- **WHEN** A long recording is prepared part by part
- **THEN** Each part gives the same frames as the whole recording would, every 10 ms and centred on their time, and nothing past its end.
- **NEVER** Voices are cut or doubled at the borders of the parts, or all frames of an hour are in memory at once.

#### Scenario: Nothing is made up past the end of the recording

<!-- rule: Z4-260 -->

- **WHEN** More frames are asked for than the recording has
- **THEN** Only the existing ones are given.
- **NEVER** Made-up silence at the end counts as sound, or Handy ends.

#### Scenario: Sound beyond the start or end counts as silence

<!-- rule: Z4-261 -->

- **WHEN** A frame reaches over the start or the end of the recording
- **THEN** The part outside counts as silence.
- **NEVER** The first or last word is not looked at.
