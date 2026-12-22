# engine-selection

## Purpose

Decides which speech model reads the dictation, brings it into memory in time and takes it out again when it is not used. It covers choosing a model, loading, unloading, the graphics card for Whisper and what the footer says about the model. Downloading models and the model list belong to model-library, the online servers and FLM to their own capabilities, and the reading of a take to take-transcription.

## Requirements

### Requirement: A chosen model is kept only when it can be used

When the user chooses a dictation model, Handy SHALL store a model from this PC only after it was loaded, and an online or FLM model at once, so that it can be set up afterwards. The late preparation of an online or FLM model SHALL not undo a choice that was made after it.

#### Scenario: A model that is not downloaded cannot be chosen

<!-- rule: D-363 -->

- **WHEN** A model that is not on disk is chosen
- **THEN** An error is returned and the old model stays.

#### Scenario: A local model that does not load leaves the old choice in place

<!-- rule: D-365 -->

- **WHEN** A local model is chosen and cannot be loaded
- **THEN** The old choice stays stored.
- **NEVER** A model that does not work is tried at every take.

#### Scenario: An online or FLM model can be chosen before it is set up

<!-- rule: H3-030 -->

- **WHEN** an online or FLM model is chosen, also when it is not set up yet
- **THEN** The choice is stored at once and the model is prepared in the background; a failure there does not undo the choice.
- **NEVER** A model has to be set up before it can be chosen, while its set-up is only offered once it is chosen.

#### Scenario: Two quick choices: the last one counts

<!-- rule: F-192 -->

- **WHEN** another model is chosen while an online or FLM model chosen before is still being prepared
- **THEN** The last choice stays stored; a preparation that a newer online or FLM choice overtook is skipped.
- **NEVER** The late answer of the first model undoes the newer choice.

#### Scenario: Choosing the model in use again loads nothing

<!-- rule: H3-029 -->

- **WHEN** The local model that is already chosen and loaded is chosen again
- **THEN** Nothing is loaded again.
- **NEVER** A reload of some seconds for no reason.

#### Scenario: A refused choice: the page still names the model in use

<!-- rule: Z5-180 -->

- **WHEN** a model is picked and is refused or cannot be loaded
- **THEN** The model used before stays shown as the chosen one.
- **NEVER** The page names a model that is not in use.

#### Scenario: A failed switch in the footer shows an error

<!-- rule: G-530 -->

- **WHEN** a model picked in the footer is refused or cannot be loaded
- **THEN** The footer shows an error and the earlier model stays the chosen one.

#### Scenario: A model that was chosen successfully ends the first run

<!-- rule: Z5-181 -->

- **WHEN** a model was picked with success
- **THEN** It is the shown model and the first run is over.

#### Scenario: The footer lists the models that can be chosen

<!-- rule: G-265 -->

- **WHEN** the footer's model list is opened
- **THEN** It lists every downloaded model and the online models, these also before they are set up; without any model a line says so.

#### Scenario: API Transcription without an address does not count as usable

<!-- rule: F-212 -->

- **WHEN** Handy checks whether API Transcription can be used and no address is set
- **THEN** It counts as not usable, although the model list marks it as downloaded.

#### Scenario: OpenRouter without an address or a key does not count as usable

<!-- rule: F-213 -->

- **WHEN** Handy checks whether OpenRouter can be used and its address or key is missing
- **THEN** It counts as not usable.

#### Scenario: The page reads list and model again after every change

<!-- rule: Z5-207 -->

- **WHEN** a model is loaded, taken out of memory or deleted anywhere in Handy
- **THEN** List and chosen model are read again.
- **NEVER** The page names another model than the chosen one.

#### Scenario: If the choice cannot be read, the known name stays

<!-- rule: Z5-177 -->

- **WHEN** the chosen model cannot be read
- **THEN** The name known before stays on the page.
- **NEVER** The app shows that no model is chosen.

#### Scenario: An online or FLM model never becomes the dictation model by itself

<!-- rule: M1-022 -->

- **WHEN** Handy starts and no dictation model is chosen
- **THEN** Only a model that is downloaded on this PC is taken by itself; when there is none, the choice stays empty. An online engine, the own speech server or the FLM model is never taken by itself, even if it is set up.
- **NEVER** An online service or the FLM model becomes the dictation model although the user did not choose it.

### Requirement: The model is ready without delaying the recording

Handy SHALL open the microphone first and load the model in the background. A take waits for its model for a limited time. When there is none and no backup model can read the take, it SHALL fail with a reason while the recording stays in History.

#### Scenario: The microphone opens first, the model loads meanwhile

<!-- rule: T-055 -->

- **WHEN** a take starts and the model is not loaded
- **THEN** The model starts loading in the background, after the microphone was started.
- **NEVER** Loading the model delays the first recorded word.

#### Scenario: A busy engine does not delay the start of a take

<!-- rule: T-357 -->

- **WHEN** a take starts while the engine is busy
- **THEN** The check whether the model is loaded does not wait.
- **NEVER** The microphone opens late.

#### Scenario: The model left memory at the last moment: a clear error

<!-- rule: K3-040 -->

- **WHEN** The model left memory between the check and the reading of a take, and no backup model can read it
- **THEN** The take fails with a text that points to the model settings; the audio stays in History.
- **NEVER** A crash, or an empty text as a result.

#### Scenario: API Transcription without an address sends nothing

<!-- rule: T-364 -->

- **WHEN** API Transcription is the dictation model and no URL is set
- **THEN** Loading fails with a reason that says that the URL is not set and where to set it, and nothing is sent.
- **NEVER** A request goes to a default server.

#### Scenario: A model that is not on this PC is not loaded

<!-- rule: F-194 -->

- **WHEN** A model that is not downloaded is loaded
- **THEN** Loading fails with "Model not downloaded", and the event model-state-changed says loading_failed.

#### Scenario: Online and FLM models need no model file

<!-- rule: Z6-037 -->

- **WHEN** FLM or an online engine is loaded
- **THEN** No model file is looked for.
- **NEVER** Loading fails because there is no file for it.

#### Scenario: Two loads at the same time run one after the other

<!-- rule: Z6-035 -->

- **WHEN** two places load a model at the same time
- **THEN** The loads run one after the other.
- **NEVER** Two FLM servers fight for one port, or two engines load at once.

#### Scenario: An online model that is ready is not loaded again

<!-- rule: K3-026 -->

- **WHEN** an online engine (API, NVIDIA, OpenRouter, STT server) that is loaded already is to be loaded again, on any system
- **THEN** Nothing is loaded and no request is sent; the footer shows no loading.
- **NEVER** A take waits for a needless load.

### Requirement: Loading reports how it went

When the dictation model is loaded, Handy SHALL tell the pages of the app that the load starts, and then that the model is ready or, when its engine cannot be started, why. It SHALL use the smaller int8 files of a model when they are there.

#### Scenario: The start of a load is reported first

<!-- rule: Z6-036 -->

- **WHEN** a load of the dictation model begins, also one that then fails
- **THEN** A model-state-changed event "loading_started" with the model id is sent first.

#### Scenario: Ready is reported only when a take can use the model

<!-- rule: Z6-053 -->

- **WHEN** a model was loaded
- **THEN** The event "loading_completed" with id and name is sent after the engine is in place.
- **NEVER** The page says ready before a take can use it.

#### Scenario: Whisper that cannot be loaded reports model and reason

<!-- rule: Z6-039 -->

- **WHEN** Whisper cannot be loaded, also not on the second try
- **THEN** The load fails, a "loading_failed" event carries model name and reason.
- **NEVER** A success event for a model that is not there.

#### Scenario: Parakeet, Moonshine or SenseVoice that cannot be read report why

<!-- rule: Z6-041 -->

- **WHEN** a local model (Parakeet, Moonshine, SenseVoice) cannot be read
- **THEN** The load fails with engine, model and reason, and a "loading_failed" event is sent.
- **NEVER** The footer shows loading for good.

#### Scenario: Streaming Moonshine that cannot be loaded reports why

<!-- rule: Z6-341 -->

- **WHEN** a streaming Moonshine model cannot be loaded
- **THEN** The load fails with "moonshine streaming", model and reason, and the "loading_failed" event.

#### Scenario: Parakeet uses the int8 files when both kinds are there

<!-- rule: Z6-040 -->

- **WHEN** a Parakeet model with int8 and full files is loaded for dictation
- **THEN** The int8 files are used; a model that has only full files loads with those.
- **NEVER** A full-precision model is refused.

#### Scenario: SenseVoice uses the int8 file when it is there

<!-- rule: Z6-043 -->

- **WHEN** SenseVoice is loaded
- **THEN** The int8 file is used when it is there, otherwise the full one.

#### Scenario: Moonshine is read as the Base model

<!-- rule: Z6-042 -->

- **WHEN** the Moonshine model is loaded
- **THEN** It is read as the Base variant.

### Requirement: A model change never gives wrong text

When another model is loaded while a take is on its way, Handy SHALL never read the take with a model it was not meant for: the piece being read is finished by the model that began it, a later piece that finds another model SHALL fail with a clear reason, and the newly loaded model SHALL stay in place.

#### Scenario: Another model was loaded meanwhile: the take fails, the model stays

<!-- rule: K3-041 -->

- **WHEN** a take or one of its pieces asks for one model but another one is loaded
- **THEN** It fails with both names and asks to try again; the loaded model stays ready.
- **NEVER** A take is read by the wrong model without a word, or the loaded model is thrown away with the refused take.

#### Scenario: The old model stays until the new one is loaded

<!-- rule: Z6-051 -->

- **WHEN** a new model is being loaded
- **THEN** The old one is replaced only once the new one is ready; when the load fails, the earlier model stays in memory. FLM is the exception: when its server cannot be started, no model is in memory afterwards.
- **NEVER** A failed load of another model than FLM leaves no engine where one worked.

#### Scenario: Engine and model name change in one step

<!-- rule: Z6-052 -->

- **WHEN** a new model takes the place of the old one while a take still works with the old one
- **THEN** The engine, the name of its model and its version count change in one step.
- **NEVER** A take reads the new id with the old engine.

### Requirement: Idle models leave the memory, models in use stay

Handy SHALL take a model out of memory when it was not used for the chosen time; with "Never" it stays. This timer SHALL not take the model away from a take that is read live or in pieces, or from a folder job that runs, and a model that only a file job uses SHALL stay until the job is done.

#### Scenario: The time runs out during a live take or a take in pieces: the model stays

<!-- rule: T-481 -->

- **WHEN** the unload time runs out during a take, live or in pieces, or while a file of a folder job is read
- **THEN** The model stays loaded.
- **NEVER** The unload timer takes the model away from such a take or file.

#### Scenario: After the chosen time without use the model is unloaded

<!-- rule: T-358 -->

- **WHEN** a model was not used for longer than the time in "Unload Model"
- **THEN** It leaves the memory at the next check; the check runs every 10 s and ends when Handy ends.
- **NEVER** The model stays in memory for good, or is unloaded in the middle of a take that is read live or in pieces.

#### Scenario: Immediately: a take in pieces keeps the model until its last piece

<!-- rule: T-089 -->

- **WHEN** "Unload Model" is set to Immediately and a take is read in several pieces
- **THEN** The model stays until the take has all its text and is unloaded then.
- **NEVER** The model is unloaded between two pieces.

#### Scenario: Immediately: a take read in one go frees the model after its last reading

<!-- rule: K2-022 -->

- **WHEN** "Unload Model" is set to Immediately, and a live take or a take read in one go has its text or failed
- **THEN** The model leaves the memory now, not before the last reading of the take.
- **NEVER** The model is gone when the last reading starts, and the live preview is pasted instead.

#### Scenario: The model for files is not unloaded between two pieces

<!-- rule: T-360 -->

- **WHEN** a file or folder job runs with a model of its own
- **THEN** That model is not unloaded between the pieces of the file.

#### Scenario: The model for folders has an unload time of its own

<!-- rule: K3-006 -->

- **WHEN** "Unload Model" is Never for dictation, while the model for watched folders has an unload time of its own
- **THEN** The dictation model stays; the folder model is still checked and unloaded after its own time.
- **NEVER** The folder model stays in memory because dictation never unloads.

#### Scenario: A clock that is set back does not unload the model early

<!-- rule: K3-008 -->

- **WHEN** The clock of the PC is set back while the folder model is loaded
- **THEN** The idle time counts as 0: the model stays loaded (at the latest until the clock has passed the old time again plus the idle time).
- **NEVER** The model is unloaded at once or the check crashes.

#### Scenario: Unloading FLM also ends its server

<!-- rule: K3-009 -->

- **WHEN** FLM is the dictation model and is unloaded, from the tray or because it was not used
- **THEN** Its server process is ended as well; after a change to another model the server ends once it was unused for the unload time, and with Never it is kept until Handy ends.
- **NEVER** The model counts as unloaded while its server still keeps the NPU and port 52625.

#### Scenario: Immediately: the FLM server stops once the text is there

<!-- rule: K3-028 -->

- **WHEN** "Unload Model" is set to Immediately, FLM is the dictation model and a take was read
- **THEN** The server is stopped right after the text is there, unless a take with more pieces, a file or a folder job still needs it.
- **NEVER** The NPU stays taken after the last take.

#### Scenario: An FLM unload that had to wait is made up for

<!-- rule: K3-007 -->

- **WHEN** unload is "Immediately", FLM is the dictation model, and its unload had to wait because a file was using the server
- **THEN** The model is unloaded once, at the next 10 s check after the file is done and while no take or folder job runs.
- **NEVER** The NPU server runs on until the next take, or is stopped under the file.

#### Scenario: Unloading an online engine only removes its mark

<!-- rule: K3-010 -->

- **WHEN** an online engine (API, NVIDIA, OpenRouter, STT server) is unloaded
- **THEN** Only the "loaded" mark goes; no request is sent and no process is ended.

#### Scenario: The idle check goes on after a background load

<!-- rule: Z6-086 -->

- **WHEN** a model was loaded in the background and that work ends
- **THEN** The idle check goes on.
- **NEVER** Models are never unloaded again in that session.

### Requirement: The user decides how long a model stays loaded

Handy SHALL offer unload times from at once to never and a time of the user's own, keep to the chosen time, and treat a missing or impossible time in a safe way.

#### Scenario: After a fresh install the model stays loaded

<!-- rule: H6-073 -->

- **WHEN** Handy was freshly installed
- **THEN** The model stays in memory until Handy ends; Custom starts at 300 seconds.

#### Scenario: The page offers fixed times and a time of one's own

<!-- rule: H6-074 -->

- **WHEN** The unload time is chosen
- **THEN** Never, Immediately, 2, 5, 10 and 15 minutes, 1 hour and Custom are offered; 5 seconds is offered only in debug mode.

#### Scenario: 2, 5, 10 or 15 minutes mean minutes without use

<!-- rule: Z4-031 -->

- **WHEN** Unload time 2, 5, 10 or 15 minutes is chosen, for the dictation or the watched-folder model
- **THEN** The model is unloaded after that many minutes without use, at the next check at most about 10 s later.
- **NEVER** It is unloaded earlier than chosen, so the next take has to load it again.

#### Scenario: 1 hour means 60 minutes without use

<!-- rule: Z4-032 -->

- **WHEN** Unload time "1 hour" is chosen
- **THEN** The model is unloaded after 60 minutes without use, at the next check.
- **NEVER** It is unloaded after 1 minute.

#### Scenario: Custom asks for a number and a unit

<!-- rule: G-336 -->

- **WHEN** Custom is chosen for unloading the model
- **THEN** A number and a unit can be entered; at least 1.

#### Scenario: A time in minutes or hours is stored in seconds

<!-- rule: Z6-330 -->

- **WHEN** an own time is entered in seconds, minutes or hours
- **THEN** It is saved in seconds when the field is left.

#### Scenario: A new unit alone is saved at once

<!-- rule: Z6-331 -->

- **WHEN** only the unit is changed
- **THEN** The number is saved with the new unit at once.
- **NEVER** The old unit is saved.

#### Scenario: An empty or impossible number becomes 1

<!-- rule: Z6-329 -->

- **WHEN** an own time is empty, 0, negative or not a number
- **THEN** 1 is used; part numbers are cut off.
- **NEVER** The model is unloaded at once or never.

#### Scenario: Custom without a number means 300 seconds

<!-- rule: Z4-012 -->

- **WHEN** The unload time "custom" is chosen and no duration was ever entered, for the dictation model or for the watched-folder model
- **THEN** The model is unloaded after 300 seconds without use.
- **NEVER** It is unloaded after 1 second or never.

#### Scenario: A stored time of 0 counts as 1 second

<!-- rule: D-043 -->

- **WHEN** the unload time is Custom and 0 is stored as its duration
- **THEN** It counts as 1 second.
- **NEVER** The model is unloaded at once or never.

#### Scenario: A time of 0 is stored as 1 second

<!-- rule: D-099 -->

- **WHEN** A custom unload time of 0 is sent
- **THEN** 1 second is stored.

#### Scenario: The page shows a choice only once it is saved

<!-- rule: Z6-327 -->

- **WHEN** another time is chosen under "Unload Model"
- **THEN** It is saved first and only then shown.
- **NEVER** A choice is shown that was not saved.

#### Scenario: If saving fails, the earlier choice stays on the page

<!-- rule: Z6-328 -->

- **WHEN** saving the time under "Unload Model" fails
- **THEN** The earlier choice stays on the page.

### Requirement: Whisper runs on the graphics card the user chose

Handy SHALL load Whisper on the chosen graphics card, on the processor when the user chose CPU Only, and on an automatic choice when the chosen card is gone or does not work, so that dictation keeps working.

#### Scenario: The choice starts as Auto

<!-- rule: K6-165 -->

- **WHEN** Handy was freshly installed, or its settings hold no choice of graphics card
- **THEN** The choice is Auto (stored as -1); 0 and higher are the number of a card.
- **NEVER** A PC with two graphics cards is tied to the first one without the user knowing.

#### Scenario: Auto leaves the choice to the speech library

<!-- rule: T-365 -->

- **WHEN** the graphics card setting is Auto
- **THEN** The speech library uses its own default: the first card it finds, or the processor when there is none.

#### Scenario: CPU Only never uses a graphics card

<!-- rule: T-366 -->

- **WHEN** the graphics card setting is CPU Only
- **THEN** The model runs without the graphics card.

#### Scenario: The model runs on the card with the chosen number

<!-- rule: K6-144 -->

- **WHEN** a graphics card is chosen for Whisper and the model is loaded
- **THEN** Whisper runs on the card with that number; without a choice it takes number 0, the first card the graphics driver reports.
- **NEVER** The choice is stored and shown, but the model runs on another card.

#### Scenario: A card that is gone: Auto is used and logged

<!-- rule: T-367 -->

- **WHEN** Whisper is to be loaded for dictation and the stored card number does not exist any more, for example because the card was removed
- **THEN** This is found before the load, Auto is used, and the log names the stored number and how many cards there are.
- **NEVER** The model does not load, or Whisper runs on the processor and nobody learns why it is slow.

#### Scenario: The chosen card does not work: one more try with Auto

<!-- rule: T-368 -->

- **WHEN** Whisper cannot be loaded on the graphics card the user chose
- **THEN** It is tried once more with Auto before the load counts as failed, and the log says so.
- **NEVER** Dictation has no model although another card would do.

#### Scenario: CPU Only or Auto that fails is not tried again

<!-- rule: K3-025 -->

- **WHEN** CPU Only or Auto is chosen and Whisper cannot be loaded
- **THEN** It fails at once with the model and the reason; there is no second try on the graphics card.
- **NEVER** The graphics card is used although the user switched it off.

#### Scenario: A model for files that cannot be loaded leaves dictation alone

<!-- rule: K3-054 -->

- **WHEN** Whisper cannot be loaded for files or folders, also not on the second try
- **THEN** The job fails with the model and the reason of the last try; the dictation model is not touched.
- **NEVER** The job waits for ever, or dictation loses its model.

#### Scenario: Check, load and second try are not interrupted

<!-- rule: Z6-038 -->

- **WHEN** Whisper is loaded for dictation
- **THEN** Checking the chosen card, the load and the second try use the graphics driver without a break.
- **NEVER** Reading the list of cards in between disturbs the load.

#### Scenario: Another card counts from the next time Whisper is loaded

<!-- rule: M1-021 -->

- **WHEN** Another graphics card, Auto or CPU Only is chosen while a Whisper model is loaded
- **THEN** The choice is stored at once and counts from the next time Whisper is loaded; the model that is loaded goes on where it is.
- **NEVER** The change takes the model away from a take that is running.

### Requirement: The list of graphics cards is safe to open

Where a graphics card can be chosen, Handy SHALL list every card with the number the model is loaded with. Reading the list never disturbs a model at work and takes no graphics memory.

#### Scenario: The choice is shown only on Windows and only for Whisper

<!-- rule: G-327 -->

- **WHEN** the General page is open and the chosen model is not Whisper, or the system is not Windows
- **THEN** The graphics card choice is not shown.
- **NEVER** A choice is offered that has no effect.

#### Scenario: The list names Auto, CPU Only and every card

<!-- rule: K4-121 -->

- **WHEN** The graphics card list is opened
- **THEN** It has Auto, CPU Only and then every card with its number, name and memory in whole GB; a card whose memory is not known is shown without it.
- **NEVER** Two equal cards cannot be told apart.

#### Scenario: A card chosen before is shown by its name

<!-- rule: H3-049 -->

- **WHEN** The page opens, a graphics card was chosen before and it is still in the PC
- **THEN** The list is read at once, so the name of that card is shown.
- **NEVER** An empty field or a bare number until the list is opened.

#### Scenario: The list is read again each time it is opened

<!-- rule: G-485 -->

- **WHEN** a device or graphics card list is opened
- **THEN** It is read again.
- **NEVER** A device plugged in since is missing.

#### Scenario: Number, name and memory of each card belong together

<!-- rule: K6-145 -->

- **WHEN** the graphics cards are listed on Windows or Linux
- **THEN** Each has its number, its name and its whole and free memory in MB; the number is the one the model is loaded with.
- **NEVER** The name of one card stands beside the number of another.

#### Scenario: On macOS there are no cards to choose

<!-- rule: K6-146 -->

- **WHEN** the graphics cards are listed on macOS
- **THEN** The list is empty, because Whisper uses Metal there, and nothing about Vulkan is needed to build or run.
- **NEVER** The macOS build asks for Vulkan.

#### Scenario: Reading the list starts no card

<!-- rule: K6-142 -->

- **WHEN** the list of graphics cards is read for the settings
- **THEN** Only names and memory sizes are read; no card is started and no memory on it is taken.
- **NEVER** Opening the settings page takes graphics memory.

#### Scenario: Loading, reading and listing take turns on the graphics card

<!-- rule: Z6-018 -->

- **WHEN** loading a Whisper model, reading with Whisper and the list of cards need the graphics card at the same time
- **THEN** They run strictly one after the other, for dictation and for files alike; the list waits until the card is free.
- **NEVER** Two of them are inside the graphics driver at the same time and Handy crashes.

#### Scenario: Two requests for the list both get the whole list

<!-- rule: K6-140 -->

- **WHEN** the list of graphics cards is asked for twice at the same time
- **THEN** The second request waits for the first; both get the full list.
- **NEVER** Half a list, or the program ends in the graphics driver.

### Requirement: The footer tells the state of the model

The footer of the main window SHALL name the dictation model and say whether it is ready, loading, not loaded or broken, or that models are being downloaded or unpacked, so that the user knows it before speaking.

#### Scenario: A model that is not in memory is shown as unloaded

<!-- rule: G-264 -->

- **WHEN** the chosen model is not in memory
- **THEN** The footer says unloaded, not ready.

#### Scenario: Unloading shows in the footer at once

<!-- rule: K4-092 -->

- **WHEN** The dictation model is taken out of memory (idle time over, unload in the tray)
- **THEN** The footer says at once that it is unloaded, and an earlier error text goes.
- **NEVER** The footer says Ready while the next take has to load the model first.

#### Scenario: A newly clicked model is named at once

<!-- rule: Z6-318 -->

- **WHEN** another model was clicked and still loads
- **THEN** The footer names the new one at once.

#### Scenario: A loading model is named with the word loading

<!-- rule: Z6-320 -->

- **WHEN** a model is loading
- **THEN** The footer names it and says that it is loading.

#### Scenario: A failed load shows an error in the footer

<!-- rule: Z6-321 -->

- **WHEN** the last load failed
- **THEN** The footer shows an error text in place of the model name: the reason, or a general text.
- **NEVER** The old name is shown as if all were well.

#### Scenario: Late messages about a model that was left are ignored

<!-- rule: G-261 -->

- **WHEN** the user has picked another model, it is not ready yet, and an event of the earlier model still arrives
- **THEN** The footer ignores it.

#### Scenario: The clicked model stays named when another one fails

<!-- rule: K4-093 -->

- **WHEN** A model that was just downloaded cannot be loaded, and the user has clicked another one meanwhile
- **THEN** The footer keeps naming the model the user clicked.
- **NEVER** The footer falls back to the old name while the clicked model loads.

#### Scenario: Unpacking is named before downloads and the model

<!-- rule: Z6-314 -->

- **WHEN** models are being unpacked
- **THEN** The footer says so before any download and before the model name; one with its name, several with their number.

#### Scenario: A download shows its percentage, several their number

<!-- rule: Z6-316 -->

- **WHEN** models are being downloaded
- **THEN** The footer shows the percentage of one, or the number of several.

#### Scenario: The percentage stays between 0 and 100

<!-- rule: Z6-317 -->

- **WHEN** a download reports a figure under 0 or over 100
- **THEN** 0 to 100% is shown, in whole numbers.

#### Scenario: The state sign shows unpacking, then download, then model

<!-- rule: Z6-323 -->

- **WHEN** unpacking, a download and a model state exist at once
- **THEN** The state sign shows unpacking first, then the download, then the model.
- **NEVER** "ready" while the download still runs.

#### Scenario: The far end says Ready or that the model loads

<!-- rule: K4-095 -->

- **WHEN** The dictation model is loaded or loads while no model is downloaded, or a model is being unpacked
- **THEN** The far end of the footer says Ready with a tick, or shows a turning sign and that it loads.

#### Scenario: The far end says when the model does not work

<!-- rule: K4-096 -->

- **WHEN** The last load of the dictation model failed, or it is not loaded
- **THEN** The far end of the footer has a warning sign with "error", or says that it is not loaded; with no model chosen or a download running nothing stands there.
- **NEVER** A model that does not work looks ready.

#### Scenario: No model chosen: the footer asks for a download

<!-- rule: Z6-322 -->

- **WHEN** no model is chosen
- **THEN** The footer says that one must be downloaded.

#### Scenario: A model that is not in the list gets a general name

<!-- rule: Z6-319 -->

- **WHEN** the model in use is not in the model list
- **THEN** A general text is shown instead of a name.

#### Scenario: Unpacking an unknown model shows a general text

<!-- rule: Z6-315 -->

- **WHEN** the model being unpacked is not in the list
- **THEN** A general text stands in for its name.
- **NEVER** An empty name.

#### Scenario: Without a working model the icon is red

<!-- rule: G-531 -->

- **WHEN** no model is chosen or the model failed
- **THEN** The footer's icon is red.

#### Scenario: The icon pulses while the model is being prepared

<!-- rule: K3-222 -->

- **WHEN** The model in the footer loads, downloads or is unpacked
- **THEN** Its icon pulses in the accent colour and is calm once it is done.
- **NEVER** The user speaks before the model is ready without a sign.

#### Scenario: The arrow shows whether the list is open

<!-- rule: K3-223 -->

- **WHEN** The model list in the footer is open or closed
- **THEN** The arrow points down while it is open and up while it is closed.

#### Scenario: A click elsewhere closes the list and changes nothing

<!-- rule: K4-094 -->

- **WHEN** The model list in the footer is open and the user clicks anywhere else
- **THEN** The list closes and the model stays.
