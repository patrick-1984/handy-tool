# take-transcription

## Purpose

Turns the recording of a take into its text. It covers reading a take in pieces while the user still speaks, waiting for all of them after stop, a second try for failed online pieces, saying what is missing, the choice between Live and Post-Recording, the progress figure, and how the speech engines on the PC are used. The words shown during a take belong to live-text, the choice of the model to engine-selection, and pasting to text-delivery.

## Requirements

### Requirement: Longer takes are read in pieces while the user speaks

When a take is not live and crash-safe recording is on, Handy SHALL cut a longer take into pieces, at pauses where there are any, and read them in the background during the recording, so that little is left to do at the stop. When OpenRouter or NVIDIA is the dictation model as the take starts, no sound is sent before the stop. The pieces SHALL keep their order and never mix with another take.

#### Scenario: The reading does not wait for the ten-minute files

<!-- rule: T-203 -->

- **WHEN** a take is recorded in pieces
- **THEN** The pieces to be read and the files kept for crash safety are cut independently of each other.
- **NEVER** The first words are read only when a ten-minute file is full, so that shorter takes have to wait for the stop.

#### Scenario: Less than 10 seconds of speech are not cut

<!-- rule: T-202 -->

- **WHEN** less than 10 s of speech were collected since the last cut and the take still runs
- **THEN** No piece is cut, whatever the pause.

#### Scenario: From 10 to 20 seconds only a clear pause cuts

<!-- rule: T-201 -->

- **WHEN** 10 to 20 s of speech were collected
- **THEN** Only a clear pause, about 0.7 s after the last sound of the voice, ends the piece.
- **NEVER** A piece is cut in mid-word.

#### Scenario: From 20 seconds on the first pause cuts

<!-- rule: T-200 -->

- **WHEN** 20 s of speech were collected
- **THEN** The first pause, about half a second, ends the piece.

#### Scenario: After 45 seconds without a pause the piece is cut anyway

<!-- rule: T-199 -->

- **WHEN** someone speaks for 45 s without any pause
- **THEN** The piece is cut there and transcribed.

#### Scenario: At stop the rest becomes the last piece

<!-- rule: T-204 -->

- **WHEN** a take that is read in pieces stops
- **THEN** The speech that was kept since the last cut, if there is any, becomes the last piece, without waiting for a pause.
- **NEVER** This speech is left unread because no pause followed it.

#### Scenario: A piece is counted before anyone works on it

<!-- rule: T-065 -->

- **WHEN** a piece of the take closes
- **THEN** It gets its place in the text and is counted before the work on it starts.
- **NEVER** Stop finishes before a piece that was still being handed over.

#### Scenario: Pieces that are ready together are read one at a time

<!-- rule: T-066 -->

- **WHEN** several pieces are ready at once
- **THEN** They are read one at a time.
- **NEVER** A piece fails because another piece is being read.

#### Scenario: Nothing of the take before gets into a new take

<!-- rule: K2-001 -->

- **WHEN** a take in pieces starts right after a take that had failed pieces
- **THEN** It starts empty: no text, no failed piece, no missing piece and no error of the earlier take is in it.
- **NEVER** Text or an error message of the take before shows up in the new take.

#### Scenario: After the end of a take its pieces go nowhere

<!-- rule: Z6-143 -->

- **WHEN** a take in pieces ended or was cancelled
- **THEN** No more of its pieces are passed on.
- **NEVER** Pieces of the next take land in the old one.

#### Scenario: The waiting pieces of a take that is thrown away are skipped

<!-- rule: T-067 -->

- **WHEN** a take is cancelled and thrown away while some of its pieces still wait for the engine
- **THEN** Those pieces are skipped without using the engine.
- **NEVER** An old take delays the new one.

#### Scenario: Without crash-safe recording the take is read in one go after the stop

<!-- rule: M4-013 -->

- **WHEN** Crash-safe recording is off and the take is not a live one
- **THEN** The whole take is read in one go after the stop.
- **NEVER** Pieces are read in the background while the user speaks.

### Requirement: After stop Handy waits for the whole text

When a take that is read in pieces stops, Handy SHALL wait for the pieces that are still being read and join all of them in the order they were spoken. This wait ends after 15 minutes at the latest; then the text that is there is delivered.

#### Scenario: Stop waits for every piece, at most 15 minutes

<!-- rule: T-080 -->

- **WHEN** a take in pieces stops while pieces are still being read
- **THEN** It waits for every piece, at most 15 minutes; after that the text that is there is delivered and the rest is reported as missing.
- **NEVER** A fixed short wait saves an empty transcript, or a take is stuck in "Transcribing" for ever.

#### Scenario: The take goes on as soon as the last piece is read

<!-- rule: T-173 -->

- **WHEN** the last piece of a take is ready
- **THEN** The take goes on within 20 ms.

#### Scenario: The audio of the pieces is joined in order

<!-- rule: T-087 -->

- **WHEN** the audio of the whole take is put together from its pieces
- **THEN** The pieces are joined in order and freed as they are used.

#### Scenario: A take waits for a file piece that is being read

<!-- rule: K2-021 -->

- **WHEN** a take is read in one go at stop while the engine still reads a piece for something else (a watched folder file)
- **THEN** The take waits until that piece is done and is then read.
- **NEVER** The take fails with "engine busy" or falls back to the preview text.

#### Scenario: OpenRouter gets the whole take after the stop

<!-- rule: T-081 -->

- **WHEN** a take with OpenRouter as the dictation model has stopped
- **THEN** Its whole audio is sent only then; when that fails and backup models are set up, they are tried one after the other.
- **NEVER** Sound goes to OpenRouter while the user still speaks.

### Requirement: Failed online pieces get a second try

When a piece of a take got no text because the request to API Transcription or to the user's own STT server failed and no backup model could read it, Handy SHALL keep its audio and send it once more after the stop, for a limited time, unless the take was cancelled or the wait for the pieces hit its 15-minute limit. A piece whose second try works SHALL not be reported as missing.

#### Scenario: A piece that failed is remembered by its number

<!-- rule: T-069 -->

- **WHEN** a piece that is read during the recording cannot be transcribed, neither by the dictation model nor by a backup model
- **THEN** Its number is noted as failed; a piece without speech is not a failure.
- **NEVER** A failed piece counts as silence.

#### Scenario: The audio of an online piece is kept until it has its text

<!-- rule: T-068 -->

- **WHEN** a piece is sent to API Transcription or the STT server during the recording
- **THEN** Its audio stays in memory until the request succeeded, and is kept for a second try when it failed; with speakers told apart it is kept until the take ends.

#### Scenario: Only the failed pieces are sent again, once

<!-- rule: T-082 -->

- **WHEN** pieces sent to API Transcription or the STT server failed and the take was not cancelled
- **THEN** Exactly those pieces are sent once more after stop, first to the chosen engine.
- **NEVER** Pieces that have their text are sent again in this round, or the gap stays without a word.

#### Scenario: The second try has a time limit

<!-- rule: T-083 -->

- **WHEN** failed pieces are sent again after stop
- **THEN** The take goes on after 60 s plus the length of these pieces at the latest.
- **NEVER** A dead server holds the take back.

#### Scenario: A piece that fails twice does not hold up the others

<!-- rule: K2-015 -->

- **WHEN** a piece fails on the second try as well
- **THEN** The pieces after it are still tried, and only this one is reported as missing.
- **NEVER** One bad piece keeps the later ones out of the text.

#### Scenario: After the 15-minute limit there is no second try

<!-- rule: K2-013 -->

- **WHEN** a take ended by the 15 minute limit, with pieces still in work
- **THEN** No failed piece is sent a second time; what is missing is reported.
- **NEVER** The take waits again behind the piece that never answers.

#### Scenario: All failed pieces recovered: the take is complete

<!-- rule: K2-017 -->

- **WHEN** pieces failed while recording, but every one got its text on the second try
- **THEN** The take counts as complete: no failure and no missing piece is reported.
- **NEVER** A warning about a take that is complete.

#### Scenario: With speakers, the text of the whole take fills the gaps

<!-- rule: F-099 -->

- **WHEN** speakers are told apart by the STT server, pieces of the take still have no text, and the whole take was read in one request
- **THEN** The text of that request replaces the text with gaps.

### Requirement: Missing pieces are reported and the recording is kept

When pieces of a take that was not cancelled failed or have no result, Handy SHALL deliver the text it has and say how many pieces are missing; when there is no text at all because the engine failed, it says why. The recording SHALL be saved to History, where it can be transcribed again for as long as the History rules keep it.

#### Scenario: A piece without a result counts as missing, a silent one does not

<!-- rule: T-088 -->

- **WHEN** the text of a take in pieces is put together
- **THEN** Pieces without a result and failed pieces are counted as missing; a piece that was read without an error and gave no words is not.
- **NEVER** A failed or unfinished piece is left out of the count.

#### Scenario: Some pieces are missing: the text comes with a warning

<!-- rule: T-092 -->

- **WHEN** a take that was not cancelled has text, but some of its pieces could not be read
- **THEN** The text is delivered, and a warning says how many pieces are missing and that the recording is in History.
- **NEVER** A text with gaps looks complete.

#### Scenario: No text at all: the reason is shown

<!-- rule: F-086 -->

- **WHEN** the engine failed and a take has no text at all
- **THEN** The event transcription-failed is sent, the reason is shown, and the audio stays in History.
- **NEVER** A recording gives no text without a word, or leaves a silent empty row.

#### Scenario: A take read in one go or live that fails says why

<!-- rule: T-139 -->

- **WHEN** a take that is read in one go, or a live take without any live text, cannot be transcribed
- **THEN** The reason is shown.

#### Scenario: Its recording is saved, however short it is

<!-- rule: T-138 -->

- **WHEN** a take that is read in one go, or a live take without any live text, cannot be transcribed
- **THEN** Its audio is saved to History however short it is, unless it holds nothing but digital silence, and Handy waits until the saving is done.
- **NEVER** The recording is thrown away because the take was short.

#### Scenario: An error of a local engine is not an empty text

<!-- rule: K3-045 -->

- **WHEN** Parakeet, Moonshine or SenseVoice gives an error while it reads a take or a piece
- **THEN** The reading counts as failed, with the name of the engine and its reason, and not as silence; the model stays loaded.
- **NEVER** An empty text counts as a good result.

#### Scenario: A model that takes too long to load ends the reading with a reason

<!-- rule: F-195 -->

- **WHEN** The audio is ready and the model of the take is still being loaded in the background
- **THEN** The reading waits at most 60 s for it, then it fails with a reason.
- **NEVER** It hangs for ever.

#### Scenario: Without a loaded model the take fails and is kept

<!-- rule: F-196 -->

- **WHEN** No model is loaded when the audio is ready, and no backup model steps in
- **THEN** A take read in one go fails with that reason and the audio stays in History.

### Requirement: A take is never read by a wrong model

Handy SHALL read a take with the model the user chose, or with a backup model the user set up when the chosen one fails. It loads the chosen model when another one is in memory, and fails with a clear message rather than using a wrong one.

#### Scenario: Another model is in memory: the chosen one is loaded

<!-- rule: H3-023 -->

- **WHEN** A take starts and another model than the chosen one is loaded
- **THEN** The chosen model is loaded in the background.
- **NEVER** The take is transcribed with the wrong model because "something is loaded".

#### Scenario: The wrong model is loaded: the job fails with both names

<!-- rule: F-191 -->

- **WHEN** The loaded model is not the one a job expects
- **THEN** The job fails with both names.
- **NEVER** Text from the wrong model.

#### Scenario: A model loaded during a job stays

<!-- rule: F-201 -->

- **WHEN** Another model was loaded while a job had the engine
- **THEN** The new engine stays; the old one is dropped.
- **NEVER** The old model comes back.

#### Scenario: The FLM server stays until its request is done

<!-- rule: T-480 -->

- **WHEN** a take is read by FLM while the model is to be unloaded
- **THEN** The server stays until the request is done.
- **NEVER** The take fails because the server was stopped.

### Requirement: The engine hears the whole ending and its text is cleaned up

Before a dictation model that runs inside Handy reads a take, Handy SHALL add 1 s of silence behind the audio, so that the engine can hear the last word to its end. The language stays open when it is to be detected. Custom Words and the removal of filler words SHALL be applied to the text of every engine, except for preview words that are delivered because the last reading failed.

#### Scenario: One second of silence is added for engines on the PC

<!-- rule: T-347 -->

- **WHEN** the dictation model runs inside Handy (Whisper, Parakeet, Moonshine, SenseVoice) and reads a take or a piece
- **THEN** 1 s of silence is added at the end.
- **NEVER** The audio of a take or a piece reaches such an engine without this silence behind it.

#### Scenario: The added silence does not change the audio before it

<!-- rule: T-246 -->

- **WHEN** silence is added to the end of audio for an engine
- **THEN** The audio before it is unchanged.

#### Scenario: Custom Words come first, then the clean-up

<!-- rule: T-370 -->

- **WHEN** an engine returns text
- **THEN** Custom Words are applied first, then filler words such as uh are removed and stuttered repeats are joined.

#### Scenario: A stock phrase from real speech is pasted

<!-- rule: T-102 -->

- **WHEN** Whisper returns a stock phrase such as "Thank you." for a take with 1.1 s of speech or more
- **THEN** It is treated as real speech and pasted.

#### Scenario: Other local engines may say thank you at any length

<!-- rule: T-103 -->

- **WHEN** a short stock phrase such as "Thank you." comes from Parakeet, Moonshine or SenseVoice
- **THEN** It is pasted like any text.

#### Scenario: Whisper leaves out remarks about sounds

<!-- rule: K6-148 -->

- **WHEN** Whisper hears music, laughing or noise in a take
- **THEN** Signs and remarks that are not speech, such as [Music] or a note sign, are held back.
- **NEVER** Remarks the user never said are pasted.

#### Scenario: A broken character does not spoil the take

<!-- rule: K6-149 -->

- **WHEN** Whisper ends a segment in the middle of a character (Chinese, Japanese, emoji)
- **THEN** Only that character is replaced by a sign; the rest of the take is delivered.
- **NEVER** The whole take fails with an error about the text.

#### Scenario: SenseVoice writes digits and punctuation

<!-- rule: K3-048 -->

- **WHEN** SenseVoice reads a take
- **THEN** Numbers come as digits and the text has punctuation.
- **NEVER** Spoken numbers are written out and sentences run together.

#### Scenario: Whisper compares three possible texts

<!-- rule: K6-150 -->

- **WHEN** Whisper transcribes with any setting
- **THEN** It follows three possible texts at once and takes the best one.
- **NEVER** An update of the speech library goes back to the simple way and the text gets worse without notice.

### Requirement: Each kind of shortcut has its own Transcription Mode

Handy SHALL let the user choose Live or Post-Recording separately for the normal shortcuts and for push-to-talk. A choice for one never changes the other.

#### Scenario: After a fresh install push-to-talk is live, normal takes are not

<!-- rule: H6-072 -->

- **WHEN** Handy was freshly installed
- **THEN** The normal shortcut works as Post-Recording and push-to-talk as Live.

#### Scenario: The mode of normal takes is stored for them alone

<!-- rule: K6-001 -->

- **WHEN** the user picks Live or Post-Recording under General > Transcription > Transcription Mode
- **THEN** The setting transcription_mode becomes "live" or "post_recording" and is saved at once, for the shortcuts that start and stop with a press only; the row is there on Windows, macOS and Linux.
- **NEVER** The two modes are swapped, or push-to-talk changes.

#### Scenario: The mode of push-to-talk is stored for it alone

<!-- rule: K6-002 -->

- **WHEN** the user picks Live or Post-Recording under General > Transcription > Transcription Mode (PTT)
- **THEN** The setting transcription_mode_ptt becomes "live" or "post_recording" and is saved at once, for push-to-talk only; the row is there on Windows, macOS and Linux.
- **NEVER** Normal takes change.

#### Scenario: Push-to-talk stands on Live until it is changed

<!-- rule: K1-152 -->

- **WHEN** The transcription mode for push-to-talk is shown and was never changed
- **THEN** It has its own choice between live and after the recording, apart from the one for the normal shortcut, and stands on live.
- **NEVER** Changing one of the two also changes the other.

#### Scenario: An unknown mode for normal takes becomes Post-Recording

<!-- rule: Z3-116 -->

- **WHEN** An unknown mode is sent for normal takes
- **THEN** A warning is logged and "post_recording" is stored, the default.

#### Scenario: An unknown mode for push-to-talk becomes Live

<!-- rule: Z3-118 -->

- **WHEN** An unknown mode is sent for push-to-talk
- **THEN** A warning is logged and "live" is stored, the default of push-to-talk.
- **NEVER** The default of normal takes is used.

### Requirement: The progress figure follows the speed of this PC

While a take is transcribed, Handy SHALL show a percentage that is based on how fast this model was before and on what the engine reports itself. When the work takes longer than expected, the figure slows down instead of reaching 100 % before the text is there.

#### Scenario: No 100 % while something is still to come

<!-- rule: K2-012 -->

- **WHEN** all pieces of a take are read, but one failed, or the speaker text is pasted and still has to come, or the take was cancelled
- **THEN** The pill does not show 100 % yet.
- **NEVER** The pill says it is done and then keeps the user waiting.

#### Scenario: The second round for failed pieces starts its own count

<!-- rule: K2-014 -->

- **WHEN** failed pieces are sent a second time after the stop
- **THEN** The pill goes back to "Transcribing" without a figure and counts this second round from the beginning.
- **NEVER** The pill stands at 100 % while Handy still works.

#### Scenario: Longer than expected: the figure slows down but moves on

<!-- rule: K3-002 -->

- **WHEN** A take runs longer than its estimate
- **THEN** The percentage follows the estimate up to 70 %, then slows down smoothly and keeps creeping without reaching 100 % (about 90 % at the estimated time).
- **NEVER** The percentage stops at 99 % or shows 100 % before the text is there.

#### Scenario: Long takes are not promised too early

<!-- rule: K3-001 -->

- **WHEN** A model was timed only with short clips (5 s took 0.7 s) and a much longer clip (20 s) is estimated
- **THEN** The estimate grows faster than the length: more than 4 times the time of the 5 s clip.
- **NEVER** A long take is promised far too early and the percentage stands still near the end.

#### Scenario: Whisper's own progress leads the figure

<!-- rule: K3-044 -->

- **WHEN** Whisper reads a take
- **THEN** Its own percentage is taken over as soon as it reports one: the shown figure is never lower than it.
- **NEVER** The figure stays behind what is really done.

#### Scenario: Whisper reports its progress while it reads

<!-- rule: K6-147 -->

- **WHEN** Whisper transcribes a take or a file
- **THEN** Its progress from 0 to 100 can be read by the pill at any time; without a listener nothing changes.
- **NEVER** The percent figure for Whisper stays at 0 until the text is there.

#### Scenario: Failed readings do not count for later estimates

<!-- rule: K3-049 -->

- **WHEN** A model on this PC gives an error while it reads
- **THEN** The time of that call is not kept; only a success counts for later estimates.
- **NEVER** An error after 0.1 s makes the next percentage race to the end.

#### Scenario: The last 64 timings of a model are kept

<!-- rule: K3-003 -->

- **WHEN** A model has 64 kept timings and one more call of 2 s or longer succeeds
- **THEN** The oldest timing goes, the new one is added at the end: never more than 64 for one model.
- **NEVER** The estimate follows the speed of an old setup for ever, or the file grows without end.

#### Scenario: Timings that arrive together are all kept

<!-- rule: K3-004 -->

- **WHEN** A take, a file and a folder job finish at almost the same time
- **THEN** Each success writes the timings of all models known at that moment, one write after the other.
- **NEVER** An older copy overwrites a newer one and a timing is lost.

#### Scenario: The timings file is never half written

<!-- rule: F-209 -->

- **WHEN** the timings of the models are saved
- **THEN** They are written to a second file first, which then takes the place of the old one.
- **NEVER** The file is left half written.

### Requirement: Whisper works on PCs without a usable graphics driver

On Windows, Handy SHALL start and transcribe with Whisper on the processor when there is no Vulkan driver, when the driver is too old, or when it fails at its start.

#### Scenario: No Vulkan driver: Whisper uses the processor

<!-- rule: P-177 -->

- **WHEN** A Whisper model is loaded on a Windows PC without a Vulkan driver
- **THEN** Vulkan counts as missing and Whisper runs on the CPU.
- **NEVER** Handy crashes at the first Vulkan call.

#### Scenario: A driver with Vulkan 1.0 or 1.1 only: Whisper uses the processor

<!-- rule: P-178 -->

- **WHEN** The driver supports only Vulkan 1.0 or 1.1
- **THEN** Whisper runs on the CPU.
- **NEVER** Handy is ended by the driver.

#### Scenario: A driver that fails at its start does not end Handy

<!-- rule: P-179 -->

- **WHEN** the Vulkan driver fails with an error while it starts
- **THEN** Handy counts no graphics card and Whisper runs on the processor.
- **NEVER** The error ends the app.

#### Scenario: The program needs the Vulkan library only when it is used

<!-- rule: P-176 -->

- **WHEN** the Windows program is built
- **THEN** The Vulkan library is linked so that it is loaded only on its first use, together with the helper this needs.
- **NEVER** The build fails, or the first use of Vulkan ends the program.

### Requirement: One version of the speech library for all engines

A build of Handy SHALL contain the library that runs the local ONNX models exactly once and in a fixed version, so that all of these models load.

#### Scenario: Updating the libraries keeps this version fixed

<!-- rule: K6-097 -->

- **WHEN** the libraries of Handy are updated
- **THEN** The ort library, which runs Parakeet, Moonshine, SenseVoice, the speech detection and the speakers model, is there once and at exactly version 2.0.0-rc.10.
- **NEVER** Two versions of the library in one program: the build fails or the models do not load.
