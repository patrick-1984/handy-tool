# online-engines

## Purpose

Dictation through hosted services: an OpenAI-compatible API server, NVIDIA and OpenRouter. This capability covers their addresses, keys, models, request formats, limits, messages and cost. Choosing the dictation model, backup models, the user's own STT server, proxies and the providers for language models belong to their own capabilities.

## Requirements

### Requirement: Speech and keys go only to the service the user chose

Handy SHALL send speech and a key only to the online service that is chosen for that work, be it as dictation model, as backup model, for files or for speakers, and SHALL keep the key out of logs and messages. When OpenRouter or NVIDIA is the dictation model as a take starts, it SHALL get no sound before the take was stopped.

#### Scenario: Sound for NVIDIA goes to NVIDIA with the NVIDIA key

<!-- rule: K3-033 -->

- **WHEN** Sound is transcribed with the NVIDIA model
- **THEN** It goes to the address of NVIDIA with the NVIDIA key and function, never to the address of the API engine.
- **NEVER** Speech and a key go to the wrong company.

#### Scenario: OpenRouter and NVIDIA get nothing before the stop

<!-- rule: T-063 -->

- **WHEN** The dictation model is OpenRouter or NVIDIA
- **THEN** Nothing is sent while the take is being recorded; the recorded pieces are kept on this PC until the stop, and OpenRouter then gets the whole take, not piece by piece.
- **NEVER** Sound is uploaded while the user is still speaking.

#### Scenario: A redirect from NVIDIA is not followed

<!-- rule: F-140 -->

- **WHEN** The NVIDIA address answers with a redirect
- **THEN** It is not followed.
- **NEVER** The key is sent to another host.

#### Scenario: The NVIDIA key stays out of the log

<!-- rule: F-141 -->

- **WHEN** A request to NVIDIA is built
- **THEN** The key is marked as secret for the network library, so the library does not print it.
- **NEVER** The key stands in a log.

#### Scenario: An OpenRouter error names address and code, not the key

<!-- rule: F-132 -->

- **WHEN** OpenRouter answers with an HTTP error
- **THEN** The reason has the address and the code, and the key does not appear.

#### Scenario: The API server is asked at its address plus /audio/transcriptions

<!-- rule: M3-019 -->

- **WHEN** a take goes to the OpenAI-compatible server, whose address was entered with or without a slash at its end, for example http://localhost:8000/v1 or http://localhost:8000/v1/
- **THEN** It is sent to the same place in both cases: the address followed by /audio/transcriptions, here http://localhost:8000/v1/audio/transcriptions.
- **NEVER** A slash too many makes every take fail.

#### Scenario: An API server without a key or a model name works too

<!-- rule: M3-020 -->

- **WHEN** a take goes to the OpenAI-compatible server and no key or no model name is entered
- **THEN** The request simply leaves out what is empty: no Authorization header without a key, no model field without a model name; a key that is entered goes as "Authorization: Bearer" followed by the key.
- **NEVER** A server that needs no key or has only one model refuses the take because of an empty value.

### Requirement: An online engine that is not set up is refused before anything is sent

Handy SHALL NOT load an online engine while a value it cannot work without is missing, SHALL send nothing in that state, and the load error SHALL say what is needed and where it is set.

#### Scenario: NVIDIA without a key or with a bad Function ID does not load

<!-- rule: Z6-048 -->

- **WHEN** NVIDIA is chosen and its key is empty or its Function ID is not a UUID
- **THEN** The model does not load; the message names the field and the place to set it (Advanced settings > Transcription providers > NVIDIA).
- **NEVER** Sound is sent, or the model shows as ready.

#### Scenario: OpenRouter without address or key does not load

<!-- rule: Z6-049 -->

- **WHEN** OpenRouter transcription is chosen with an empty or blank address or key
- **THEN** The load fails with a text that points to Advanced > Providers.
- **NEVER** The model shows as ready.

#### Scenario: OpenRouter without address or key fails before a request

<!-- rule: K3-036 -->

- **WHEN** OpenRouter is loaded, or is used for a file, and its address or key is empty
- **THEN** The transcription fails before any request, with the message that both are set in Advanced > Providers.
- **NEVER** Speech is sent without a key, or to an empty address.

### Requirement: The text stays in the language that was spoken

Handy SHALL let the service detect the language when the language is Auto, SHALL name a language only when the user chose one, and SHALL never ask OpenRouter for a translation.

#### Scenario: Auto sends no language to an API server

<!-- rule: F-124 -->

- **WHEN** Language is "auto"
- **THEN** No language field is sent, the server detects it.
- **NEVER** "en" is sent and Whisper translates.

#### Scenario: OpenRouter detects the language on Auto

<!-- rule: K3-038 -->

- **WHEN** OpenRouter reads a take over the speech-to-text route
- **THEN** With Auto the language field is left out and the service finds the language; a chosen language is sent.
- **NEVER** Speech in another language is turned into English.

#### Scenario: Translate to English has no effect on an OpenRouter take

<!-- rule: K3-039 -->

- **WHEN** "Translate to English" is on and OpenRouter reads a take
- **THEN** The text stays in the spoken language, on the speech-to-text route and on the chat route.
- **NEVER** Handy asks OpenRouter for English text although it lists this model as one that cannot translate.

### Requirement: A server that cannot translate still returns the take

When an OpenAI-compatible server has no translations address, Handy SHALL transcribe the take in the spoken language, SHALL remember that server for this run and SHALL tell the user once.

#### Scenario: No translations address: the take is transcribed instead

<!-- rule: F-118 -->

- **WHEN** Translate to English is on and the server has no translations address (404)
- **THEN** The take is transcribed in the spoken language instead.
- **NEVER** The take is lost.

#### Scenario: Only a real 404 means that a server cannot translate

<!-- rule: F-117 -->

- **WHEN** A translation request fails
- **THEN** Only a real 404 counts as "this server cannot translate".
- **NEVER** A 500 or a refused connection switches translation off.

#### Scenario: A 404 inside a longer error message is recognised

<!-- rule: Z5-279 -->

- **WHEN** The 404 answer of the server arrives wrapped in a longer error message
- **THEN** It still counts as "this server cannot translate".

#### Scenario: A server known to lack translations is not asked again

<!-- rule: F-119 -->

- **WHEN** A server is known to lack translations
- **THEN** It is not asked for them again in this run.

#### Scenario: The memory is kept for each server address

<!-- rule: Z5-278 -->

- **WHEN** two API servers are used and one cannot translate
- **THEN** Only that address is remembered, the other is still asked.

#### Scenario: At most 16 such servers are remembered

<!-- rule: F-120 -->

- **WHEN** Many servers lack translations
- **THEN** At most 16 are remembered; the oldest is forgotten first.

#### Scenario: The user is told once for each server

<!-- rule: F-121 -->

- **WHEN** The same server cannot translate, take after take
- **THEN** The user is told once.

#### Scenario: NVIDIA is not blamed for another server

<!-- rule: K3-034 -->

- **WHEN** The API server could not translate earlier and the next take is read by NVIDIA
- **THEN** No "cannot translate" message comes with the NVIDIA take; it comes with a take of the API engine.
- **NEVER** NVIDIA is blamed for another server.

### Requirement: Sound reaches the service complete and in a format it reads

Handy SHALL send every recorded sample of a take in a valid sound format, with its real speed and length, and SHALL hold samples that are too loud at the limit.

#### Scenario: WAV requests are 16-bit, one channel, 16 kHz

<!-- rule: Z5-282 -->

- **WHEN** a take goes to an API server, to FLM or as WAV to OpenRouter
- **THEN** It is a normal WAV: 16 bit, one channel, 16 000 samples a second, with the right sizes in its head.
- **NEVER** The server refuses the file or hears it at the wrong speed.

#### Scenario: Loud parts are cut at the maximum

<!-- rule: Z5-283 -->

- **WHEN** A take sent as WAV is louder than full scale
- **THEN** Loud parts are cut at the maximum.
- **NEVER** They jump to the opposite sign and crackle.

#### Scenario: The OpenRouter speech-to-text route always gets WAV

<!-- rule: E-001 -->

- **WHEN** A take goes to OpenRouter over the speech-to-text route, whatever audio format is set (Opus is the default)
- **THEN** WAV is sent; the chosen format counts only on the chat route.
- **NEVER** Opus reaches the speech-to-text route, where Whisper rejects it.

#### Scenario: Opus requests have the quality of a stored take

<!-- rule: Z1-149 -->

- **WHEN** Sound is sent as Ogg/Opus (OpenRouter chat route or the user's own STT server)
- **THEN** It has the same quality as a stored take (mono, 24 kbit/s).

#### Scenario: The last fraction of an Opus request is kept

<!-- rule: Z1-150 -->

- **WHEN** Sound sent as Opus does not end on a full block of 20 ms
- **THEN** The rest is filled with silence and sent, and the length in the file is the real one.
- **NEVER** The last piece of a word is left out.

#### Scenario: An empty take packs into a valid empty Opus file

<!-- rule: Z1-151 -->

- **WHEN** No sound at all is packed for sending
- **THEN** A valid empty file with an end mark comes out.
- **NEVER** An error or a broken file.

#### Scenario: OpenRouter gets the sound as standard Base64

<!-- rule: Z1-190 -->

- **WHEN** Sound is put into a request to OpenRouter
- **THEN** It is written as standard Base64 with + and /.
- **NEVER** The form of Base64 for web addresses, with - and _, is used.

#### Scenario: Base64 text is padded to its full length

<!-- rule: Z1-191 -->

- **WHEN** The number of sound bytes in a request to OpenRouter cannot be divided by three
- **THEN** The Base64 text is filled up with one or two = signs.

### Requirement: OpenRouter takes use the chosen route and model

Handy SHALL ask OpenRouter over the route the user chose, the speech-to-text route or the chat route, SHALL use a working default model when none is named, and SHALL take the text from the place that route answers in.

#### Scenario: A fresh install only lacks the OpenRouter key

<!-- rule: H6-051 -->

- **WHEN** Fresh install; OpenRouter is chosen
- **THEN** Address https://openrouter.ai/api/v1, model openai/whisper-large-v3 and the speech-to-text route are filled in; only the key is missing.

#### Scenario: No model named: openai/whisper-large-v3 is asked

<!-- rule: K3-037 -->

- **WHEN** OpenRouter is the dictation model and no speech model is named
- **THEN** openai/whisper-large-v3 is asked; spaces around a typed name do not count.
- **NEVER** The take fails for a missing model name.

#### Scenario: Both routes are stored as chosen

<!-- rule: Z3-119 -->

- **WHEN** The OpenRouter route is chosen
- **THEN** "stt" (speech endpoint) and "chat" (chat models that take audio) are stored as that route.
- **NEVER** The model gets a request it cannot read.

#### Scenario: An unknown route name falls back to speech-to-text

<!-- rule: Z3-120 -->

- **WHEN** An unknown OpenRouter route is sent
- **THEN** A warning is logged and "stt" is stored.

#### Scenario: WAV and Opus are stored as chosen

<!-- rule: Z3-121 -->

- **WHEN** The audio format for OpenRouter is chosen
- **THEN** "wav" and "opus" are stored as that format.
- **NEVER** The two are swapped, so a model that needs WAV gets Opus.

#### Scenario: An unknown sound format falls back to Opus

<!-- rule: Z3-122 -->

- **WHEN** An unknown OpenRouter audio format is sent
- **THEN** A warning is logged and Opus is stored, the default.

#### Scenario: A chat request holds the instruction, then the sound

<!-- rule: Z1-186 -->

- **WHEN** A request for the chat route is built
- **THEN** One user message has the instruction first and the sound second, with its format.

#### Scenario: The chat model is told to write word for word

<!-- rule: Z1-185 -->

- **WHEN** A take goes over the OpenRouter chat route
- **THEN** The model is told to write down word for word, without comments, labels, times or quotation marks.

#### Scenario: The speech-to-text answer is read from its text field

<!-- rule: Z1-188 -->

- **WHEN** The speech-to-text route answers
- **THEN** The text comes from the field "text", without spaces at the ends; an answer without this field does not end Handy.

#### Scenario: The chat answer is read from the first choice

<!-- rule: Z1-189 -->

- **WHEN** The chat route answers
- **THEN** The text comes from the first answer, without spaces at the ends; an answer without it does not end Handy.

### Requirement: The real price of an OpenRouter take is recorded

Handy SHALL write the price that OpenRouter reports for a take to its History row, and SHALL never count the price of other work or invent one.

#### Scenario: The chat route is asked to report the real price

<!-- rule: Z1-187 -->

- **WHEN** A request for the chat route is built
- **THEN** It asks OpenRouter to report the real price.
- **NEVER** No cost in History for this route.

#### Scenario: The price of a take is the sum of its pieces

<!-- rule: Z1-182 -->

- **WHEN** The cost of a take is written to History
- **THEN** It is the sum of all pieces, and the counter is empty afterwards.
- **NEVER** The next take gets the cost of this one.

#### Scenario: No reported price is shown as unknown

<!-- rule: Z1-183 -->

- **WHEN** OpenRouter reported no cost for any piece of the take
- **THEN** The cost is "unknown" (empty).
- **NEVER** A cost of 0 dollars.

#### Scenario: A nonsensical price is ignored

<!-- rule: F-126 -->

- **WHEN** The reported cost is negative or not a number
- **THEN** It is ignored.
- **NEVER** A broken sum in the cost report.

#### Scenario: A file transcribed meanwhile adds nothing to the take

<!-- rule: F-127 -->

- **WHEN** A file is transcribed online during a dictation
- **THEN** Its cost is not added to the take.

### Requirement: Long sound for NVIDIA is cut at pauses and sent without a gap

Because the hosted model takes only short sound, Handy SHALL cut longer sound into pieces of at most 24 seconds, at the quietest moment, and SHALL send every sample exactly once and in order.

#### Scenario: A take of up to 24 s is sent in one piece

<!-- rule: Z3-252 -->

- **WHEN** A take of 24 s or less goes to NVIDIA
- **THEN** It is sent in one piece; an empty one gives no piece at all.
- **NEVER** A short take is cut.

#### Scenario: Speech without pauses is still cut at 24 s

<!-- rule: F-134 -->

- **WHEN** Speech without pauses goes to NVIDIA
- **THEN** Pieces are at most 24 s.
- **NEVER** A piece over the service limit.

#### Scenario: A cut lies at the quietest moment between 14 and 24 s

<!-- rule: Z3-253 -->

- **WHEN** A longer take is cut for NVIDIA
- **THEN** Each cut is at the quietest 20 ms between second 14 and 24 of the piece.
- **NEVER** A word is cut although there is a pause.

#### Scenario: Pieces follow each other without gap or overlap

<!-- rule: Z3-254 -->

- **WHEN** A longer take is cut for NVIDIA
- **THEN** The next piece starts exactly where the last one ended; every sample is sent once, in order.
- **NEVER** Words are lost or doubled at a cut.

#### Scenario: One second of silence follows each piece

<!-- rule: Z3-255 -->

- **WHEN** A piece is sent to NVIDIA
- **THEN** 1 s of silence follows it.
- **NEVER** The last word of a piece is missing.

#### Scenario: Pieces are plain 16-bit sound without a file header

<!-- rule: Z3-256 -->

- **WHEN** A piece is sent to NVIDIA
- **THEN** It is 16-bit little-endian sound without a file header; too loud samples are held at the limit.
- **NEVER** Loud speech turns into noise.

#### Scenario: A take without sound makes no request

<!-- rule: K1-161 -->

- **WHEN** A take without any sound is given to NVIDIA
- **THEN** The answer is an empty text and no request is made.

### Requirement: NVIDIA is told the chosen language in the form it expects

Handy SHALL send NVIDIA the regional code of the language the user chose, and SHALL ask it to detect the language only when the language is Auto.

#### Scenario: Auto is sent as multi

<!-- rule: F-135 -->

- **WHEN** Language is "auto" with NVIDIA
- **THEN** "multi" is sent.

#### Scenario: A two-letter language gets its usual region

<!-- rule: Z3-245 -->

- **WHEN** A dictation language is chosen and NVIDIA is used
- **THEN** It is sent with its usual region: en-US, pl-PL, de-DE, fr-FR, es-ES, it-IT, pt-BR, nl-NL, ja-JP, ko-KR, zh-CN (zh-TW for Traditional Chinese), ru-RU, uk-UA, cs-CZ, sk-SK, sv-SE, da-DK, fi-FI, nb-NO (for no and nb), tr-TR, hi-IN, el-GR, ro-RO, hu-HU, bg-BG, hr-HR, vi-VN, th-TH, id-ID, ms-MY, ta-IN, he-IL; a code outside this list is sent as it is.
- **NEVER** "multi" or the code of another language is sent although the user chose one language.

#### Scenario: Simplified and Traditional Chinese are told apart

<!-- rule: Z3-249 -->

- **WHEN** The dictation language is Chinese and NVIDIA is used
- **THEN** Simplified (zh, zh-Hans) is sent as zh-CN and Traditional (zh-Hant) as zh-TW.
- **NEVER** The text comes in the other script.

#### Scenario: Unknown and full codes are sent unchanged

<!-- rule: Z3-251 -->

- **WHEN** A language without an entry, or a full code such as fr-CA, is chosen and NVIDIA is used
- **THEN** It is sent as it is.
- **NEVER** It is replaced by "multi" or English.

#### Scenario: The language code is written into the request

<!-- rule: Z5-238 -->

- **WHEN** A language is chosen for NVIDIA
- **THEN** The code worked out for it, for example pl-PL, is written into the request unchanged.

### Requirement: NVIDIA needs only a key and names its model in History

Handy SHALL offer the hosted Whisper large-v3 as the default NVIDIA model, so that only a key is needed, and History SHALL show a readable model name.

#### Scenario: Whisper large-v3 is the default NVIDIA model

<!-- rule: K1-159 -->

- **WHEN** NVIDIA is set up for the first time and no Function ID was ever entered
- **THEN** The hosted Whisper large-v3, the first model of the list, is used (Function ID b702f636-f60c-4a3d-a6f4-f3568c13bd7d).
- **NEVER** NVIDIA cannot be chosen because of a missing Function ID, although a key was entered.

#### Scenario: History names the two offered models

<!-- rule: Z3-243 -->

- **WHEN** A take was transcribed with NVIDIA
- **THEN** History names the model: "Whisper large-v3" or "Parakeet 1.1B multilingual" for the two offered functions, also with other upper and lower case or spaces around the id.
- **NEVER** A long id is shown for a known model.

#### Scenario: History shows the id of a model the user typed

<!-- rule: Z3-244 -->

- **WHEN** A take was transcribed with a function id the user typed
- **THEN** History shows that id.
- **NEVER** It names a model that was not used.

#### Scenario: History knows every NVIDIA model that the page offers by name

<!-- rule: K1-160 -->

- **WHEN** One of the NVIDIA models that the settings page offers by name is used
- **THEN** History has a name for it too: the two lists hold the same ids.
- **NEVER** The page offers a model that History shows as a bare id.

### Requirement: Requests to NVIDIA follow its protocol exactly

Handy SHALL talk to NVIDIA over HTTP/2 with requests in exactly the form that the hosted speech service reads, and SHALL say so when a network does not allow that.

#### Scenario: NVIDIA is asked over HTTP/2, other services over HTTP/1.1

<!-- rule: K6-099 -->

- **WHEN** NVIDIA is used for transcription
- **THEN** The connection can speak HTTP/2, which this service needs; the other services keep HTTP/1.1.
- **NEVER** NVIDIA refuses every request.

#### Scenario: A proxy that forces HTTP/1.1 gives a clear error

<!-- rule: F-142 -->

- **WHEN** A proxy turns the connection into HTTP/1.1
- **THEN** The take fails and the message says that NVIDIA requires HTTP/2.
- **NEVER** A garbled answer.

#### Scenario: The request says what sound it holds and asks for one text

<!-- rule: H2-033 -->

- **WHEN** A take is sent to NVIDIA
- **THEN** The request announces 16 000 samples a second, 16 bit and one channel, asks for punctuation and for one version of the text, and holds the bare sound.
- **NEVER** A WAV header or another speed is sent, so that the service hears nonsense, or the text comes back without punctuation.

#### Scenario: Lengths above 127 bytes are written correctly

<!-- rule: Z5-236 -->

- **WHEN** A part of a request to NVIDIA is longer than 127 bytes, as the sound of every take is
- **THEN** Its length is written as a protobuf number of several bytes, the form the service reads.
- **NEVER** The service refuses every request.

#### Scenario: The request is framed as not compressed, with its exact length

<!-- rule: Z5-240 -->

- **WHEN** A request to NVIDIA is packed
- **THEN** Its gRPC frame is marked as not compressed and starts with the exact length of the content.

### Requirement: An answer from NVIDIA is used only when it is whole

Handy SHALL take text from an NVIDIA answer only when the answer is complete and reports success, and SHALL fail the take with a reason otherwise.

#### Scenario: The final gRPC status decides, not HTTP 200

<!-- rule: F-144 -->

- **WHEN** NVIDIA answers with HTTP 200
- **THEN** The final gRPC status decides: with 0 the text is used, with any other status the take fails with that status.
- **NEVER** An error is pasted as an empty text.

#### Scenario: The first version of each result is joined with a space

<!-- rule: H2-034 -->

- **WHEN** NVIDIA answers with several results
- **THEN** The first alternative of each result is used and they are joined by a space.
- **NEVER** Alternatives of the same words appear one after another.

#### Scenario: No speech is an empty text, not an error

<!-- rule: H2-035 -->

- **WHEN** NVIDIA answers with no result or an empty one
- **THEN** The text is empty and the request counts as successful.
- **NEVER** A silent take is shown as an error.

#### Scenario: An answer without a final status is a failure

<!-- rule: H2-039 -->

- **WHEN** The answer of NVIDIA has no final status, because a proxy dropped or cut its end
- **THEN** The take fails and the message says that grpc-status is missing.
- **NEVER** A cut-off text is taken as complete.

#### Scenario: A compressed, short or long answer is refused

<!-- rule: H2-036 -->

- **WHEN** NVIDIA sends a compressed answer, or one that is shorter or longer than announced
- **THEN** It is refused with a reason.
- **NEVER** Wrong bytes are read as text, or half a text is taken as the whole.

#### Scenario: An answer that ends inside a number is refused

<!-- rule: Z5-241 -->

- **WHEN** The answer of NVIDIA ends in the middle of a number
- **THEN** The take fails with a reason.
- **NEVER** A part of the text is taken as the whole.

#### Scenario: A field that claims to be too long is refused

<!-- rule: Z5-243 -->

- **WHEN** A field in the answer of NVIDIA claims to be longer than the rest of the answer
- **THEN** The answer is refused as cut off.
- **NEVER** Handy ends unexpectedly.

#### Scenario: An impossible field is refused

<!-- rule: Z5-244 -->

- **WHEN** The answer of NVIDIA has a field number 0 or a kind of field that Handy does not know
- **THEN** It is refused.
- **NEVER** The rest is read from the wrong place.

#### Scenario: New fields are skipped, impossible numbers are not

<!-- rule: H2-037 -->

- **WHEN** NVIDIA adds new fields to its answer, such as confidence or times, or sends a number that is too long
- **THEN** The new fields are skipped and the text is still read; a number that is too long makes the answer invalid.
- **NEVER** An update of the service breaks every take, or a wrong length is used.

#### Scenario: An answer above 8 MiB is not read to the end

<!-- rule: F-143 -->

- **WHEN** The answer of NVIDIA is larger than 8 MiB
- **THEN** Reading stops and the take fails with that reason.

#### Scenario: A web page in place of the answer is not used as text

<!-- rule: K1-162 -->

- **WHEN** Something other than NVIDIA answers with success, for example a filter that returns a web page
- **THEN** The take fails at once, without a second try, because the content is not the expected one or HTTP/2 is missing, and nothing of the answer is used as text.
- **NEVER** Parts of a web page are pasted as the dictation.

### Requirement: Online failures are tried again when that helps and are explained

Handy SHALL repeat a piece for NVIDIA when the failure can pass by itself, SHALL give NVIDIA and OpenRouter a fixed time to answer, and SHALL say in the message which service failed and why.

#### Scenario: A passing NVIDIA failure is tried three times

<!-- rule: F-137 -->

- **WHEN** A piece for NVIDIA fails for a passing reason (network, HTTP 429 or 5xx, or a passing gRPC status)
- **THEN** It is tried three times in all, with 1 s and 3 s between the tries.
- **NEVER** A refused key is tried again.

#### Scenario: Only passing gRPC statuses are tried again

<!-- rule: F-138 -->

- **WHEN** NVIDIA answers with a gRPC error
- **THEN** Only 4 (timeout), 8 (limit reached), 10 (aborted) and 14 (unavailable) are tried again.

#### Scenario: A short network break does not cost the take

<!-- rule: Z3-258 -->

- **WHEN** The connection to NVIDIA breaks or times out
- **THEN** The piece is tried again like other passing errors.
- **NEVER** One short network break costs the take.

#### Scenario: NVIDIA gets 15 s to connect and 120 s to answer

<!-- rule: H6-050 -->

- **WHEN** NVIDIA does not answer
- **THEN** Each try ends after 15 s without a connection and after 120 s in all.

#### Scenario: A timeout says to check the connection

<!-- rule: Z3-257 -->

- **WHEN** NVIDIA does not answer in time
- **THEN** The error says that the request timed out and to check the connection.

#### Scenario: A refused key and a timeout are named in words

<!-- rule: H2-038 -->

- **WHEN** NVIDIA answers with status 7 or 16 (key refused) or 4 (time limit)
- **THEN** For 7 and 16 the message says to check the key and the access to the function; for 4 it says that the request timed out.
- **NEVER** Only a bare number is shown.

#### Scenario: Error texts from NVIDIA are readable

<!-- rule: Z5-246 -->

- **WHEN** NVIDIA sends an error text with %20 and the like
- **THEN** It is shown as normal text; a plus sign and a lone percent sign stay as they are.
- **NEVER** "key%20refused" is shown to the user.

#### Scenario: A damaged error text is still shown

<!-- rule: Z5-247 -->

- **WHEN** The error text of NVIDIA has broken characters
- **THEN** It is shown with placeholders.
- **NEVER** A second error hides the first.

#### Scenario: An error without a text names its status number

<!-- rule: Z5-249 -->

- **WHEN** NVIDIA gives an error status without a text
- **THEN** The message says that there are no details, with the status number.

#### Scenario: An unreachable API server is named with the cause

<!-- rule: Z5-281 -->

- **WHEN** the API server cannot be reached
- **THEN** The message names the address and the cause.

#### Scenario: OpenRouter is given up after 120 s

<!-- rule: F-125 -->

- **WHEN** OpenRouter does not answer
- **THEN** The request ends after 120 s with an error.

#### Scenario: HTTP 401 or 403 from NVIDIA: no second try, and the message names the key

<!-- rule: M3-021 -->

- **WHEN** NVIDIA answers a request with HTTP 401 or 403
- **THEN** The request ends at once without another try, and the message says that the key was refused and that the key and the access to the function should be checked.
- **NEVER** The user waits through more tries that cannot work, or gets only a number.

### Requirement: Text from online engines is finished like local text

Handy SHALL apply the user's custom words and the removal of fillers to online takes just as it does to takes read on this PC.

#### Scenario: Custom words and filler removal apply to online takes

<!-- rule: K3-035 -->

- **WHEN** A take was read by the API engine, NVIDIA or OpenRouter
- **THEN** Custom Words are corrected, then fillers are removed; with the unload time "Immediately" the engine is unloaded afterwards.
- **NEVER** Online takes keep wrong names and fillers that local takes do not have.

### Requirement: Addresses and keys are easy to enter and hard to see

The page of the transcription providers SHALL store an address, key or model once, when its field is left, SHALL hide keys, and SHALL always show the values that are in use.

#### Scenario: One card for each service, costs under OpenRouter

<!-- rule: K2-120 -->

- **WHEN** the page of the transcription providers is opened
- **THEN** It has three cards in this order: OpenAI-compatible server, NVIDIA, OpenRouter; the cost report stands under OpenRouter in tables of its own.
- **NEVER** Costs are shown at the wrong service.

#### Scenario: The API address is saved when its field is left

<!-- rule: G-359 -->

- **WHEN** the address of an OpenAI-compatible server is typed
- **THEN** It is saved when the field is left.

#### Scenario: The API key is shown as dots

<!-- rule: K2-136 -->

- **WHEN** the key of the OpenAI-compatible server is typed or shown
- **THEN** Only dots are visible.
- **NEVER** A key can be read over the shoulder or in a screen share.

#### Scenario: The API key is saved only when it changed

<!-- rule: K2-137 -->

- **WHEN** the key field of the OpenAI-compatible server is left
- **THEN** The key is saved if it was changed; without a change nothing is written.
- **NEVER** The next take goes out with the old key.

#### Scenario: The API model name is saved as typed

<!-- rule: K2-138 -->

- **WHEN** the model name of the OpenAI-compatible server is typed
- **THEN** It is saved as typed when the field is left and changed, and the next take asks for this model.
- **NEVER** Every letter is saved, or the name is lost.

#### Scenario: API fields follow changes made elsewhere

<!-- rule: K2-135 -->

- **WHEN** address, key or model of the OpenAI-compatible server is changed elsewhere (a guided setup, a reset) while the page is open
- **THEN** The fields show the new values.
- **NEVER** An old value stays in the field and is written back when it is left.

#### Scenario: The NVIDIA key is hidden and not auto-filled

<!-- rule: Z1-225 -->

- **WHEN** The NVIDIA key is shown on the page
- **THEN** Its characters are hidden and the web view does not offer to fill it in.
- **NEVER** The key can be read on a shared screen.

#### Scenario: The NVIDIA key is saved when its field is left

<!-- rule: Z1-226 -->

- **WHEN** The NVIDIA key is typed
- **THEN** It is saved when the field is left, and only if it changed; an empty field removes the key.
- **NEVER** A save at every letter.

#### Scenario: NVIDIA fields follow changes made elsewhere

<!-- rule: Z1-222 -->

- **WHEN** The NVIDIA key or Function ID changes elsewhere while the page is open (settings loaded, restore, other client)
- **THEN** The field shows the new value.
- **NEVER** The old value is shown and written back.

#### Scenario: The OpenRouter key is saved once

<!-- rule: X-076 -->

- **WHEN** the OpenRouter speech key is typed
- **THEN** It is stored once, when the field is left.
- **NEVER** Each letter is stored and the field loses the focus.

#### Scenario: OpenRouter fields never store half typed values

<!-- rule: K5-122 -->

- **WHEN** address, key or model for OpenRouter is typed, or changed elsewhere
- **THEN** Nothing is stored while typing; a value changed elsewhere (restore, reset) appears in the field.
- **NEVER** A half typed key is sent, or the field shows a value that is no longer in use.

#### Scenario: The OpenRouter model name forgives spaces and empty input

<!-- rule: K5-123 -->

- **WHEN** a model name for OpenRouter is typed and the field is left
- **THEN** It is stored once; spaces at its ends do no harm, and an empty name means openai/whisper-large-v3.
- **NEVER** A pasted name with a space makes every take fail.

#### Scenario: The OpenRouter defaults are speech-to-text and Opus

<!-- rule: K5-121 -->

- **WHEN** No route and no sound format for OpenRouter were ever chosen
- **THEN** The page shows the speech-to-text route and Opus, the defaults the app uses; on this route WAV is sent whatever the format says.
- **NEVER** The page shows another route than the one the sound takes.

### Requirement: An NVIDIA model is chosen by name or by its own ID

The NVIDIA card SHALL offer the known models by name and SHALL accept the Function ID of any other compatible model, without ever losing the ID in use.

#### Scenario: Choosing a known model saves its ID at once

<!-- rule: Z1-227 -->

- **WHEN** A known NVIDIA model is chosen
- **THEN** Its Function ID is saved at once.
- **NEVER** It is saved only after another click.

#### Scenario: A saved ID shows the name of its model

<!-- rule: Z1-224 -->

- **WHEN** The page opens with a saved Function ID
- **THEN** A known ID shows the name of its model, whatever the case and spaces; any other or no ID shows Custom.

#### Scenario: The ID field is there only for Custom

<!-- rule: G-337 -->

- **WHEN** a known NVIDIA model is chosen
- **THEN** The Function ID field is hidden; for Custom it is shown.

#### Scenario: Custom keeps the ID in use until another is typed

<!-- rule: Z1-228 -->

- **WHEN** Custom is chosen in the NVIDIA model list
- **THEN** The ID field opens with the Function ID in use, and that ID stays in use until another one is typed.
- **NEVER** The ID is emptied and the next take fails.

#### Scenario: The list stays on Custom while the user types

<!-- rule: Z1-223 -->

- **WHEN** Custom is chosen while the saved ID is that of a known model
- **THEN** The list stays on Custom and the ID field is open for typing.
- **NEVER** The list jumps back to the known model.

#### Scenario: An own Function ID is saved when its field is left

<!-- rule: Z1-229 -->

- **WHEN** An own Function ID is typed
- **THEN** It is saved when the field is left, and only if it changed.

### Requirement: Older OpenRouter settings are taken over once

When settings come from a version in which OpenRouter speech used a language model provider, Handy SHALL copy address and key to the OpenRouter speech settings one time and SHALL never overwrite later changes.

#### Scenario: Address and key are copied, the provider stays

<!-- rule: D-072 -->

- **WHEN** Old settings used a provider entry for OpenRouter speech
- **THEN** The address and key of that entry are copied to the OpenRouter speech fields, so it works without typing the key again; the provider entry stays.
- **NEVER** The provider is deleted, the key is lost, or it is asked for again after an update.

#### Scenario: The old provider reference is read once

<!-- rule: D-020 -->

- **WHEN** Old settings point OpenRouter speech at a provider by id
- **THEN** The reference is read once for the migration and never written again.

#### Scenario: No old address: the default address is used

<!-- rule: D-331 -->

- **WHEN** The migration runs and there is no old address
- **THEN** The default OpenRouter address is used.

#### Scenario: No old model: the default model is filled in

<!-- rule: D-333 -->

- **WHEN** No OpenRouter speech model is stored at the migration
- **THEN** The default model is filled in.

#### Scenario: A later start changes nothing

<!-- rule: D-071 -->

- **WHEN** The one-time online-engine migration already ran
- **THEN** Nothing is changed.
- **NEVER** Values the user edited later overwritten by old ones.

#### Scenario: A fresh install has nothing to take over

<!-- rule: D-074 -->

- **WHEN** Fresh install
- **THEN** The online-engine migration is marked done and does nothing.
