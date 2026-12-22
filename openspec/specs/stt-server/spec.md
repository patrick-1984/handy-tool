# stt-server

## Purpose

Dictation through a speech-to-text server of the user's own, on this PC or in the network, that speaks the OpenAI transcription API: its address, key and models, the request Handy sends, the answer with or without speakers, what is pasted, and the test. Speaker recognition on this PC and speakers in History belong to speaker-diarization, public services to online-engines, and backup models to transcription-failover.

## Requirements

### Requirement: A recording goes to the user's server as a standard request

Handy SHALL send a recording, or a piece of it, to the server as an upload in the form of the OpenAI transcription API, with only the fields that are set, so that ordinary compatible servers accept it.

#### Scenario: The sound goes to the server as one upload

<!-- rule: H6-037 -->

- **WHEN** A take, or a piece of it, is sent to the user's own speech server
- **THEN** It goes to &lt;address>/audio/transcriptions as one multipart request with an Ogg/Opus file; a slash at the end of the address does no harm.

#### Scenario: The recording has the file name and type servers expect

<!-- rule: Z2-186 -->

- **WHEN** a take is sent to the user's STT server
- **THEN** The recording goes as the form field "file" with the name audio.ogg and the type audio/ogg.
- **NEVER** A server that looks at the file name refuses it.

#### Scenario: Spaces or a slash at the end of the address do no harm

<!-- rule: H5-020 -->

- **WHEN** the server address is entered with spaces or with "/" at the end
- **THEN** The request goes to the same place as without them.
- **NEVER** An address with a double slash gives 404.

#### Scenario: The key is sent only when there is one

<!-- rule: H6-038 -->

- **WHEN** Handy asks the server for a transcription or for its models
- **THEN** A stored key is sent as a bearer key; without a key no Authorization header is sent, so a server without sign-in works.
- **NEVER** An empty bearer key is sent and the server refuses it.

#### Scenario: Without a chosen model the server takes its own

<!-- rule: Z2-187 -->

- **WHEN** no model is chosen for the STT server
- **THEN** No "model" field is sent, so the server takes its own.
- **NEVER** An empty model name, which servers refuse.

#### Scenario: The language Auto is left to the server

<!-- rule: Z2-188 -->

- **WHEN** The spoken language is Auto, or there are no custom words
- **THEN** The field language, or the field prompt, is left out of the request; with Auto the server finds out the language itself.
- **NEVER** A made-up or empty language is sent, which makes some models translate.

#### Scenario: Custom words are sent as vocabulary

<!-- rule: Z2-189 -->

- **WHEN** A recording is sent and there are custom words
- **THEN** They go along in the field prompt, separated by commas.

### Requirement: A server that is missing, slow or wrong gives a clear reason

When the server has no address, does not answer in time or answers with something that is not JSON, the request SHALL fail with a reason instead of waiting without end or delivering wrong text.

#### Scenario: Without an address the message says where to set it

<!-- rule: Z6-050 -->

- **WHEN** The STT server is to be made ready for dictation, or a recording is to be sent to it, and its address is empty or blank
- **THEN** It fails with a text that says to set the address in Advanced settings > STT server.
- **NEVER** The model shows as ready.

#### Scenario: A transcription may take 120 seconds plus the length of the recording

<!-- rule: F-147 -->

- **WHEN** A recording is sent to the server
- **THEN** Handy waits at most 120 s plus the length of the recording, then the request fails with a reason.

#### Scenario: A web page as an answer is a failure

<!-- rule: F-148 -->

- **WHEN** The address answers without an error code, but with a web page or other text that is not JSON
- **THEN** The request fails and the reason says that the answer is not JSON.
- **NEVER** HTML is pasted.

#### Scenario: The question for the models ends after 15 seconds

<!-- rule: F-153 -->

- **WHEN** The server is asked for its models
- **THEN** It ends after 15 s.

### Requirement: Speakers are asked for only when one request holds the whole recording

Handy SHALL use the server's model with speakers only for whole recordings, when the user switched speakers on or asks for them in History. Pieces and files SHALL get plain text, because speaker letters of single pieces do not fit together.

#### Scenario: Whole recordings use the model with speakers, pieces and files the plain one

<!-- rule: H5-019 -->

- **WHEN** Speakers are switched on for the server
- **THEN** A whole take, and a recording transcribed again from History, goes to the model with speakers; a piece of a take, a picked file and a watched folder always use the plain model.
- **NEVER** A piece or a file comes back with speaker letters that do not fit the other pieces.

#### Scenario: Speakers nobody asked for are not kept

<!-- rule: K3-013 -->

- **WHEN** Plain text was asked for and the server answers with a list of segments with speakers
- **THEN** Only the plain text of the answer is used; no text with speakers is kept.
- **NEVER** A piece of a take or a file is stored with speakers of its own.

#### Scenario: Transcribe again uses the settings of now

<!-- rule: K3-014 -->

- **WHEN** Transcribe again is used on a recording with the speech server
- **THEN** The settings of now count (address, key, model, speakers, language), and with speakers on the text with speakers comes from the same request.
- **NEVER** The settings of the first take are used, or the speakers are missing.

#### Scenario: Progress is estimated separately with and without speakers

<!-- rule: K3-031 -->

- **WHEN** Takes are read by the speech server, some with speakers and some without
- **THEN** Their times are kept apart, so the percentage of a plain take is not slowed by takes with speakers.
- **NEVER** The percentage is far off after speakers are switched on or off.

#### Scenario: Speakers are off in a new installation

<!-- rule: H6-040 -->

- **WHEN** Handy runs for the first time
- **THEN** Speakers are off and the plain text is pasted.

### Requirement: An answer with speakers becomes plain text and a text with speakers

Handy SHALL read the two usual ways in which servers name speakers, SHALL keep the plain text free of the speaker labels it finds, and SHALL keep a text with speakers only when there are two or more, for the take it belongs to.

#### Scenario: Segments with speakers become one paragraph per turn

<!-- rule: F-149 -->

- **WHEN** Speakers were asked for and the server returns segments with two or more speakers
- **THEN** The text with speakers has one paragraph for each turn, with the speaker in front; the plain text is the text of the answer, or the words of the segments when the answer has none.

#### Scenario: Labelled paragraphs become plain text and a text with speakers

<!-- rule: K4-144 -->

- **WHEN** Speakers were asked for, the answer is one text without a list of segments, every paragraph starts with a speaker label such as "A:" or "Speaker 1:", and there are two or more speakers
- **THEN** The plain text is the words without the labels, as one running text; the text with speakers keeps every paragraph with its label.
- **NEVER** The labels stand in the plain text.

#### Scenario: With one voice there is only the plain text

<!-- rule: E-004 -->

- **WHEN** Speakers were asked for, the answer is one text without a list of segments, and every paragraph has the same speaker label, also when there is only one paragraph
- **THEN** The label is removed and the plain words are delivered, without a separate text with speakers.
- **NEVER** A take by one voice is pasted with "A:" in front.

#### Scenario: An ordinary word before a colon is not a speaker

<!-- rule: F-151 -->

- **WHEN** A paragraph starts with a word and a colon, such as "Note: ...", or speakers were not asked for
- **THEN** No label is taken off; the whole text counts as spoken words.
- **NEVER** An ordinary word before a colon becomes a speaker.

#### Scenario: Speakers named by numbers count too

<!-- rule: H5-022 -->

- **WHEN** the server names the speakers of its segments with numbers instead of words
- **THEN** The numbers count as speakers in the same way.
- **NEVER** All turns are put together as one voice.

#### Scenario: Text and speakers of one request belong together

<!-- rule: T-482 -->

- **WHEN** a take is sent to the server whole, with speakers on
- **THEN** The plain text and the text with speakers come from the same answer.

#### Scenario: The speakers stay with their take

<!-- rule: F-146 -->

- **WHEN** The text with speakers of a take is kept until the take is delivered
- **THEN** Only that take can fetch it.
- **NEVER** The speakers of one take appear on another.

#### Scenario: No speakers is remembered as no speakers

<!-- rule: K3-032 -->

- **WHEN** A take read by the speech server has only one voice or no labels
- **THEN** That is kept as "no speakers" for this take.
- **NEVER** The speakers of an earlier take are stored with it.

#### Scenario: Custom words and fillers are treated as with every engine

<!-- rule: K3-012 -->

- **WHEN** The speech server answers with a text
- **THEN** Custom words are corrected first, then fillers and stock sounds are removed, as with an engine on this PC, in the text with speakers too; labels such as "A" or "Speaker 1" stay as they are.
- **NEVER** Takes read by the server keep wrong names and fillers.

### Requirement: The user chooses which text is pasted and what stands around it

For takes read by the server, Handy SHALL paste the plain text or the text with speakers, as the user chose, and SHALL put the prefix and suffix set for exactly that text around it.

#### Scenario: The chosen text is pasted from the next take on

<!-- rule: Z4-054 -->

- **WHEN** What to paste from the server is set to "text" or "speakers"
- **THEN** That version is pasted from the next take on; when there is no text with speakers (one voice, or speakers off), the plain text is pasted.

#### Scenario: Plain text gets its own prefix and suffix

<!-- rule: Z4-043 -->

- **WHEN** A take from the STT server is pasted as plain text
- **THEN** The prefix and suffix set for the server's plain text are added; the general prefix and suffix go around them.
- **NEVER** The prefix or suffix set for the text with speakers is added.

#### Scenario: The text with speakers gets its own prefix and suffix

<!-- rule: Z4-042 -->

- **WHEN** A take from the STT server is pasted with speakers
- **THEN** The prefix and suffix set for the text with speakers are added, with their own switches and new-line choices; the general prefix and suffix go around them.
- **NEVER** The prefix or suffix set for the plain text is added.

#### Scenario: The new-line choice belongs to one text only

<!-- rule: Z4-044 -->

- **WHEN** The new-line switch of prefix or suffix is off for one of the two server texts
- **THEN** That prefix or suffix stays on the same line; the other text keeps its own choice.
- **NEVER** One switch changes both texts.

#### Scenario: Spaces in a prefix or suffix are kept

<!-- rule: Z4-056 -->

- **WHEN** A prefix or suffix for one of the two server texts is entered with spaces at its ends
- **THEN** It is stored exactly as typed.
- **NEVER** The space between prefix and text is cut off.

### Requirement: The server can be tried before anything is saved

The STT server page SHALL test the address and key as they are typed, SHALL show whether the server answers and which models it has, and SHALL clear the old result as soon as a new test starts.

#### Scenario: Test uses what is typed now

<!-- rule: Z7-208 -->

- **WHEN** Test is pressed after a new address or key was typed
- **THEN** The typed address and key are tried, not the stored ones, while the window stays usable.

#### Scenario: Test is off without an address and while a test runs

<!-- rule: G-373 -->

- **WHEN** the address is empty or a test runs
- **THEN** Test cannot be pressed; what is typed now is tested, also before it is saved.

#### Scenario: Without an address no request goes out

<!-- rule: Z7-207 -->

- **WHEN** A test is asked for without a server address
- **THEN** The answer is 'Enter the server address first' and no request goes out.

#### Scenario: A new test replaces the old result

<!-- rule: Z3-316 -->

- **WHEN** Test is pressed for the speech server
- **THEN** The page shows that a test runs, then its result or the reason of the error.
- **NEVER** An old result looks like the new one.

#### Scenario: The result names the models or the reason

<!-- rule: K4-105 -->

- **WHEN** The test of the speech server succeeds, or fails
- **THEN** The page says how many models the server has and, if it tells, what runs behind them; after a failure the reason, broken into lines so that a long address stays readable.

#### Scenario: After a good test the models can be chosen at once

<!-- rule: Z3-317 -->

- **WHEN** The speech server answers the test
- **THEN** Its models can be chosen at once.

#### Scenario: After a failed test old models are no longer offered

<!-- rule: Z3-318 -->

- **WHEN** The test of the speech server fails
- **THEN** The models of the last good test are taken away and the reason is shown.
- **NEVER** Models of another server are offered.

#### Scenario: A saved server is asked for its models when the page opens

<!-- rule: G-372 -->

- **WHEN** the page opens with a saved server address
- **THEN** The server is asked for its models at once; without an address nothing is sent.

#### Scenario: What runs behind the models is shown when the server says it

<!-- rule: Z2-194 -->

- **WHEN** the server says what runs behind its models
- **THEN** It is shown as "asr: ... · diarization: ..."; nothing is shown when it does not say.

#### Scenario: An incomplete model list does not break the page

<!-- rule: Z2-193 -->

- **WHEN** the server's model list has no "data" list
- **THEN** The list is empty and nothing breaks; an entry without an id is left out, one without a description stays.

### Requirement: A model can be chosen with or without the server's list

The user SHALL be able to pick the models from the list of the server, and to type their names when no list is known. A stored choice SHALL stay visible in both cases.

#### Scenario: Without a list the model name is typed

<!-- rule: G-370 -->

- **WHEN** the server's model list is not known (not tested, not reachable, or it lists none)
- **THEN** The model name can be typed; with a list it is chosen from it.
- **NEVER** No way to set a model while the server is off.

#### Scenario: A stored model that is not in the list stays shown

<!-- rule: G-371 -->

- **WHEN** the stored model is not in the server's list
- **THEN** It stays shown as the choice.

#### Scenario: A picked model is stored at once

<!-- rule: K4-104 -->

- **WHEN** A model of the speech server is picked from the list
- **THEN** It is stored at once; the field cannot be used while it is being stored.

### Requirement: The page offers the server for dictation only with an address

The STT server page SHALL offer the server as the dictation model only when an address is saved, SHALL say when it is already in use, and SHALL show the speaker settings only when speakers are on.

#### Scenario: Without a saved address the page does not offer the server

<!-- rule: G-375 -->

- **WHEN** no server address is saved
- **THEN** The button on this page that makes the server the dictation model cannot be pressed.

#### Scenario: The page says when the server is already in use

<!-- rule: G-374 -->

- **WHEN** the server is already the dictation model
- **THEN** The page says so instead of offering Use.

#### Scenario: Speaker settings appear only with speakers on

<!-- rule: G-376 -->

- **WHEN** telling speakers apart on the server is off
- **THEN** Its model and the choice of what is pasted are hidden.

### Requirement: Server settings are stored one by one and exactly

A setting of the STT server page SHALL be stored without changing any other. Addresses, keys and model names SHALL be stored without spaces around them, and an unknown setting or value SHALL be refused with an error.

#### Scenario: A typed value is stored when the field is left

<!-- rule: K4-103 -->

- **WHEN** An address, key or model name is typed for the speech server
- **THEN** It is stored when the field is left, and only if it differs; the key is shown as dots.
- **NEVER** Every letter is stored and starts a request, or the key is readable on a shared screen.

#### Scenario: A field shows a value that was changed elsewhere

<!-- rule: K4-102 -->

- **WHEN** A text field of the page is open and its stored value changes elsewhere
- **THEN** The field shows the new stored value.
- **NEVER** The page shows an address that is not used.

#### Scenario: Spaces around the address are removed

<!-- rule: Z4-049 -->

- **WHEN** The server address is entered with spaces around it
- **THEN** It is stored without them.
- **NEVER** Every request fails because of a pasted space.

#### Scenario: Spaces and line ends around the key are removed

<!-- rule: Z4-050 -->

- **WHEN** The server key is entered with spaces or a line end around it
- **THEN** It is stored without them.
- **NEVER** The server refuses the key.

#### Scenario: The model for plain text has its own field

<!-- rule: Z4-051 -->

- **WHEN** The model name for plain text is entered
- **THEN** It is stored without spaces around it, apart from the speakers model.
- **NEVER** The speakers model is changed instead.

#### Scenario: The model for speakers has its own field

<!-- rule: Z4-052 -->

- **WHEN** The model name for speakers is entered
- **THEN** It is stored without spaces around it in its own field.
- **NEVER** The plain model is changed instead.

#### Scenario: The speaker switch changes only itself

<!-- rule: Z4-053 -->

- **WHEN** Speakers are switched on or off for the STT server
- **THEN** Only that switch changes; both model names stay.

#### Scenario: Each prefix and suffix setting changes only itself

<!-- rule: Z4-057 -->

- **WHEN** One of the twelve prefix and suffix settings of the server page is changed
- **THEN** Only the named one changes: plain or speakers, prefix or suffix, switch, text or new line.
- **NEVER** Another of the twelve is changed.

#### Scenario: A switch accepts only true or false

<!-- rule: Z4-048 -->

- **WHEN** A switch of the STT server page is sent with a value other than exactly "true" or "false"
- **THEN** An error names the value and the switch stays as it was.
- **NEVER** "yes" or an empty value counts as off.

#### Scenario: An unknown choice of what to paste is refused

<!-- rule: Z4-055 -->

- **WHEN** What to paste is sent as another word
- **THEN** An error names it and the old choice stays.
- **NEVER** The choice falls back to a default without a word.

#### Scenario: An unknown setting name is refused

<!-- rule: D-058 -->

- **WHEN** An unknown STT server field name is sent
- **THEN** An error is returned and nothing is stored.
