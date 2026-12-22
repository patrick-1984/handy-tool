# transcription-failover

## Purpose

What happens when the model chosen for dictation cannot transcribe a take: up to two backup models take over in the order the user set, and the user is told once. Choosing and loading the dictation model belongs to engine-selection; sending failed pieces again and reporting missing text belong to take-transcription; the addresses and keys of online services belong to online-engines and stt-server.

## Requirements

### Requirement: A backup model takes over when the chosen model fails

When the request to the chosen model, or its work on a take or a piece of it, ends with an error, Handy SHALL let the backup models that can be used read it in the user's order; a reading made only for the live text gets no backup. A backup that fails on any part of what it was given SHALL count as failed, and the next one gets its turn.

#### Scenario: After one failure the rest of the take goes straight to the backup

<!-- rule: T-489 -->

- **WHEN** The chosen model failed once in a take or did not answer the check
- **THEN** The pieces that follow in this take go to the backup at once, without asking the chosen model first; only the second try after the stop asks it again.
- **NEVER** Every piece waits for the dead model first.

#### Scenario: Every model fails: the take fails with the last reason

<!-- rule: T-493 -->

- **WHEN** The chosen model and all backup models fail, and neither another piece nor the live text gives any text
- **THEN** The take fails with the reason of the last model that was tried.
- **NEVER** An empty text is delivered as if the take had worked.

#### Scenario: One piece fails while a backup reads the take: no text with a hole

<!-- rule: Z7-092 -->

- **WHEN** One piece fails while a backup model reads a take
- **THEN** The attempt of that backup counts as failed; the pieces before it are not delivered as the text.
- **NEVER** The pieces that were read before the failure are delivered as if they were the whole text.

#### Scenario: A local backup starts although the take already holds the engine

<!-- rule: Z7-084 -->

- **WHEN** A backup model takes over while the take already holds the engine, which does one job at a time
- **THEN** The backup works within the same turn and the take goes on.
- **NEVER** The take waits for itself and hangs for ever.

#### Scenario: A model loaded only as a backup leaves memory again

<!-- rule: Z7-094 -->

- **WHEN** A backup attempt ends, well or badly, and a model on this PC was loaded only for it
- **THEN** That model leaves memory again, unless the watched folders use it or a batch of files is running.
- **NEVER** A second model stays in memory after one failed take.

#### Scenario: Files, watched folders and History never go to a backup model

<!-- rule: M4-020 -->

- **WHEN** The model fails while it reads a file on the Files page, a recording in a watched folder, or an entry that History transcribes again
- **THEN** No backup model is asked: the backup models are for dictation only, and the work ends with the reason of the failure.
- **NEVER** A file goes to an online service that was picked only as a backup for dictation.

#### Scenario: An online backup gets the sound as a whole, a local one in pieces

<!-- rule: M4-021 -->

- **WHEN** A backup model takes over from the chosen one
- **THEN** An online backup is handed all the sound it takes over at once, not cut at pauses; a backup on this PC or on the NPU reads it in pieces cut at its pauses.

### Requirement: Without a chosen backup no other model is asked

Backup models SHALL be off until the user picks them, so that a recording never goes to a service the user did not choose.

#### Scenario: Fresh install: a failing model sends nothing anywhere else

<!-- rule: K6-169 -->

- **WHEN** a fresh install; the chosen model fails
- **THEN** No other model is asked, so no recording goes to an online service that the user did not choose; the take fails with its reason.
- **NEVER** Sound leaves the PC to a service the user never picked.

#### Scenario: No backup set: the error of the chosen model is the error of the take

<!-- rule: T-488 -->

- **WHEN** No backup model is set
- **THEN** The chosen model is used, and its error is the error of the take.

#### Scenario: No backup set: the server is not checked at the start of a take

<!-- rule: F-112 -->

- **WHEN** A take starts and no backup model is set
- **THEN** The server of the chosen model is not checked beforehand.
- **NEVER** Network traffic nobody asked for.

### Requirement: The user picks up to two backup models in order

On the Models page, under "If your dictation model fails", the user SHALL be able to choose a second and a third model, which are saved in the order in which they are tried.

#### Scenario: At most two backups are saved, in order, without a gap or a repeat

<!-- rule: K2-166 -->

- **WHEN** a second or third model is chosen for the case that the dictation model fails
- **THEN** At most two are saved, in the order in which they are tried and without a gap; the one chosen in one list is not offered in the other.
- **NEVER** The same model is tried twice, or an empty entry stops the search.

#### Scenario: The lists offer usable models, but not the one in use

<!-- rule: G-251 -->

- **WHEN** A backup model is chosen
- **THEN** The models on this PC and the online engines are offered, without the model in use; an online engine is offered even before its address or key is filled in, and is skipped until then.
- **NEVER** A model that is not downloaded is offered.

#### Scenario: The third model is offered only after a second one is set

<!-- rule: G-253 -->

- **WHEN** no second model is chosen
- **THEN** The list for the third model is not shown.

#### Scenario: Setting the second model to None clears the third one too

<!-- rule: G-252 -->

- **WHEN** the second model is set to None
- **THEN** The third model is cleared too.
- **NEVER** A third model is saved without a second one.

#### Scenario: More than two backups are refused

<!-- rule: F-104 -->

- **WHEN** More than two different models are sent as backups
- **THEN** The setting is refused with "At most 2 fallback models" and the saved list stays as it was.

#### Scenario: An unknown model is refused as a backup

<!-- rule: F-105 -->

- **WHEN** A model that Handy does not know is sent as a backup
- **THEN** The setting is refused with an error that names it, and the saved list stays as it was.

### Requirement: Only backups that can work are tried

Before a backup is asked, Handy SHALL leave out every entry that is empty, repeated, not on the PC, not set up or the dictation model itself, so that the next backup gets its turn.

#### Scenario: A backup counts only when its files or its address and key are there

<!-- rule: Z8-271 -->

- **WHEN** A backup model is considered for a take
- **THEN** It counts only if Handy knows it and its files are on the PC or, for an online engine, the address and key that it needs are filled in; otherwise it is skipped.
- **NEVER** A take is sent to a backup that is not downloaded or not set up.

#### Scenario: The dictation model, repeats and empty entries are skipped

<!-- rule: T-378 -->

- **WHEN** The list of backups holds the dictation model, the same model twice or an empty entry
- **THEN** Those entries are skipped, like models that cannot be used, and at most two backups are tried.
- **NEVER** The engine that just failed is asked a second time.

#### Scenario: A backup that vanished from the PC gives way to the next one

<!-- rule: Z7-090 -->

- **WHEN** A backup model is no longer on the PC at the moment it is asked
- **THEN** That attempt fails with the name of the model and the next backup is tried.

### Requirement: A dead server is noticed while the take is still being recorded

When backups are set and the chosen model is the own API, OpenRouter or the own speech server, Handy SHALL check that server in the background at the start of the take, without delaying the recording.

#### Scenario: The server is checked in the background for at most 3 seconds

<!-- rule: T-486 -->

- **WHEN** A take starts with the own API, OpenRouter or the own speech server as the chosen model, and at least one backup is set
- **THEN** The model list of that server is asked for in the background, and Handy waits at most 3 s for the answer.
- **NEVER** The start of the take or its text waits for the check.

#### Scenario: Any answer below 500 counts as reachable

<!-- rule: F-110 -->

- **WHEN** The server answers the check with an error such as 401 or 404
- **THEN** It counts as reachable, like with every code below 500; only a 5xx code or no answer at all counts as down.
- **NEVER** A server that lacks this one page is called dead.

### Requirement: A failure counts for one take only

Handy SHALL forget at the start of every take that a model failed before, so that the user's own choice is always tried again.

#### Scenario: The next take starts with the chosen model again

<!-- rule: T-490 -->

- **WHEN** A new take starts after a take in which the chosen model failed or was marked as down
- **THEN** The chosen model is tried first again, unless it does not answer the check of the new take.
- **NEVER** One failure moves all later takes to the backup.

#### Scenario: A late failure of an old take does not touch the new one

<!-- rule: T-380 -->

- **WHEN** A late piece of an old take reports a failure while a new take runs
- **THEN** The new take keeps its own model.
- **NEVER** A new take starts on the backup without a reason.

#### Scenario: Failed pieces ask the chosen model again after the stop

<!-- rule: F-090 -->

- **WHEN** Pieces that failed during the recording are sent again after the stop
- **THEN** The dictation model is asked first again, although it was marked as down in this take.

#### Scenario: The speech server gets the whole take although a piece failed there

<!-- rule: T-492 -->

- **WHEN** The own speech server failed for a piece or did not answer the check, and the whole recording is then sent to it in one request, for example to tell speakers apart
- **THEN** That request is sent all the same, as it can use another model of the server; the backups follow only if it fails too.

### Requirement: The user learns which model did the work

When a backup transcribed a take or a part of it, Handy SHALL say so once with the reason, and History SHALL name that backup model.

#### Scenario: A message names the backup that took over

<!-- rule: G-013 -->

- **WHEN** a backup model took over a dictation
- **THEN** An information message names it.
- **NEVER** The switch happens with no message.

#### Scenario: The message gives the reason and stays for 8 seconds

<!-- rule: K4-099 -->

- **WHEN** A backup model took over a take
- **THEN** The message also gives the reason why the first model failed and stays for 8 s.
- **NEVER** The user cannot find out why his model was not used.

#### Scenario: One message for each take, not for each piece

<!-- rule: T-381 -->

- **WHEN** One or more pieces of a take go over to a backup
- **THEN** The user is told once in that take.
- **NEVER** A message for every piece.

#### Scenario: History names the backup model with the word fallback

<!-- rule: T-491 -->

- **WHEN** A backup transcribed the take or a part of it
- **THEN** History shows the name of that model followed by the word "fallback".
- **NEVER** History names only the chosen model, which failed.

#### Scenario: A model that is no longer listed is named by its id

<!-- rule: Z3-272 -->

- **WHEN** The message about a backup names the two models
- **THEN** The names from the model list are shown; for a model no longer listed its id.
- **NEVER** An empty name.
