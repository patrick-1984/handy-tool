# npu-engine-flm

## Purpose

Speech recognition on the NPU of the PC with FastFlowLM (FLM), a program the user installs: Handy finds it, starts and watches one FLM server on this PC, sends it takes and files, frees the NPU when it is idle and cleans up after a crash. Windows and Linux only. How a model is chosen or unloaded in general belongs to engine-selection, what happens to a take whose engine fails to transcription-failover.

## Requirements

### Requirement: FLM is offered only where it is installed

Handy SHALL look for the FLM program in its usual places without starting it, and SHALL offer the FLM model only on Windows and Linux and only when the program was found.

#### Scenario: FLM is looked for once per run, without starting it

<!-- rule: P-031 -->

- **WHEN** The list of models is built, also many times
- **THEN** Handy looks for the FLM program file once per run and never starts it for that; FLM installed later is found after a restart of Handy.
- **NEVER** FLM is started only to find out whether it is there.

#### Scenario: The program on PATH comes first

<!-- rule: Z6-150 -->

- **WHEN** FLM is on PATH and also in an install folder
- **THEN** The one on PATH is used.

#### Scenario: The usual Windows folders are searched in a fixed order

<!-- rule: Z6-151 -->

- **WHEN** Handy looks for FLM on Windows
- **THEN** PATH comes first, then AppData\Local\flm and .flm in the user's folder, then C:\Program Files\flm and C:\Program Files (x86)\flm.
- **NEVER** FLM installed in its usual place is reported as missing.

#### Scenario: The usual Linux folders are searched

<!-- rule: Z6-152 -->

- **WHEN** On Linux, FLM is not on PATH
- **THEN** It is looked for in ~/.local/bin, /usr/local/bin and /usr/bin.

#### Scenario: A folder with the name of the program does not count

<!-- rule: Z6-153 -->

- **WHEN** a folder has the name of the FLM program
- **THEN** It is not taken for the program.

#### Scenario: Without FLM the model is not offered

<!-- rule: Z6-154 -->

- **WHEN** FLM is found nowhere
- **THEN** The FLM model is not offered, and the log says that FLM was not found.

#### Scenario: Choosing FLM without the program fails with a clear text

<!-- rule: Z6-161 -->

- **WHEN** FLM is chosen and not installed
- **THEN** The load fails with "FLM not found on this system"; this does not start the 60 s pause.

#### Scenario: macOS has no FLM model

<!-- rule: P-032 -->

- **WHEN** Handy runs on macOS
- **THEN** FLM is reported as not installed and its model is not offered.
- **NEVER** An FLM model can be selected on macOS.

#### Scenario: The macOS build works without the FLM part

<!-- rule: K6-073 -->

- **WHEN** Handy is built for macOS
- **THEN** The part for FastFlowLM is left out completely and the program builds and works without it; Windows and Linux have it.
- **NEVER** The macOS build fails because another part still asks for it.

### Requirement: One FLM server runs, for this PC only

Handy SHALL start FLM as a hidden server that only this PC can reach, SHALL clear left-over servers of its own before each start so that one server does all the work, and SHALL end the server when its model is unloaded.

#### Scenario: The server starts with a fixed command and listens on this PC only

<!-- rule: Z6-163 -->

- **WHEN** Handy starts the NPU server
- **THEN** The command is "flm serve --port 52625 --host 127.0.0.1 --asr 1", without a model name.
- **NEVER** The server can be reached from other PCs, or a model name is given and FLM refuses it.

#### Scenario: Left-over servers are ended before each start

<!-- rule: Z6-162 -->

- **WHEN** the NPU server is about to start
- **THEN** left-over servers of Handy are ended first, each time.
- **NEVER** Two servers want the same port and the NPU.

#### Scenario: No console window appears

<!-- rule: P-030 -->

- **WHEN** Handy starts a helper program for FLM on Windows: the server itself, or the clean-up at the start of Handy and before each server start
- **THEN** No console window is shown.
- **NEVER** A black window flashes and takes focus.

#### Scenario: The server ends together with Handy on Windows

<!-- rule: F-160 -->

- **WHEN** Handy ends in any way on Windows, also by a crash
- **THEN** Windows ends the NPU server with it.
- **NEVER** A left-over server keeps the NPU and the port.

#### Scenario: The server starts even when Windows cannot tie it to Handy

<!-- rule: Z6-165 -->

- **WHEN** Windows cannot tie the server to Handy (job object fails)
- **THEN** The server starts all the same; the clean-up at the next start of Handy ends it if it was left over.
- **NEVER** The NPU model cannot be used.

#### Scenario: Unloading the model ends the server and frees the port

<!-- rule: Z6-177 -->

- **WHEN** The FLM model is unloaded
- **THEN** Handy ends the server and waits until it is gone, so the port is free for the next one.

#### Scenario: The output of the server is always read

<!-- rule: Z6-166 -->

- **WHEN** the NPU server writes output
- **THEN** All of it is read for as long as the server runs, so the server never has to wait.
- **NEVER** The server hangs because nobody reads its output.

#### Scenario: The normal output is kept in memory only during the start

<!-- rule: Z6-176 -->

- **WHEN** The start of the server has succeeded or failed
- **THEN** The normal output of the server is no longer kept in memory, but it is still read.
- **NEVER** The start-up output kept for the check grows as long as the server runs.

### Requirement: The NPU model counts as ready only when its speech model works

FLM answers before its speech model is loaded. Handy SHALL wait for the server and then watch it for a failure of the speech model, and SHALL call the model ready only when none was reported.

#### Scenario: The server is asked for its models until it answers

<!-- rule: Z6-168 -->

- **WHEN** Handy waits for the NPU server
- **THEN** It asks /v1/models every 0.5 s.
- **NEVER** It asks /health, which newer FLM versions do not have, and never sees it ready.

#### Scenario: Ready means 8 seconds without a reported failure

<!-- rule: Z6-175 -->

- **WHEN** The server answers for the first time
- **THEN** Its output is watched for up to 8 s for a sign that the speech model failed; without one the FLM model counts as ready.
- **NEVER** Ready is said before the speech model had time to fail.

#### Scenario: A failed speech model fails the start

<!-- rule: Z6-173 -->

- **WHEN** The server answers, and its output then says that the speech model did not load
- **THEN** The server is ended, the start fails with that reason and the 60 s pause begins.
- **NEVER** The model shows as ready and every take stays empty.

#### Scenario: The NPU is blamed only when the server says so

<!-- rule: F-159 -->

- **WHEN** The speech model did not load
- **THEN** The message names the NPU, and other programs that may hold it, only when the server reported that the NPU refused; otherwise it speaks of the speech model in general.

#### Scenario: A start is given up after 5 minutes

<!-- rule: Z6-169 -->

- **WHEN** For 5 minutes every question to the starting NPU server is refused or answered with an error; the time is long because FLM first downloads a missing model
- **THEN** It is ended, the 60 s pause begins and the message has the errors of the server.
- **NEVER** A half-started server keeps the NPU.

#### Scenario: A server that ends during the start is noticed at once

<!-- rule: Z6-171 -->

- **WHEN** the NPU server ends while Handy waits for it
- **THEN** The start fails at once with its exit status and errors.
- **NEVER** Handy waits the full 5 minutes.

#### Scenario: A server that ends while its speech model loads fails the start

<!-- rule: Z6-174 -->

- **WHEN** the server ends while its speech model loads
- **THEN** The start fails, with the speech-model reason when there is one, else with status and errors.

#### Scenario: The real reason is waited for and shown

<!-- rule: H3-033 -->

- **WHEN** The NPU server ends or runs out of time during its start
- **THEN** Its last output is waited for up to half a second; when it says that the speech model failed, that reason is shown instead of the general one.
- **NEVER** Only "not ready" or "ended" is shown although the server named the reason.

### Requirement: A server that cannot start does not hold up every take

For 60 seconds after a failed start Handy SHALL fail the next tries at once with a reason instead of waiting again, and SHALL NOT go on with another model without a word.

#### Scenario: A new try within 60 seconds fails at once

<!-- rule: Z6-160 -->

- **WHEN** The NPU server is needed less than 60 s after a failed start
- **THEN** No new start is tried: the choice of the model or a picked file fails at once with a text that says so and names what to check, and a take fails at once too instead of waiting.
- **NEVER** Every take waits for a server that cannot start.

#### Scenario: A program that cannot be started is reported and starts the pause

<!-- rule: Z6-164 -->

- **WHEN** the FLM program cannot be started
- **THEN** The reason is in the log and in the message, and the 60 s pause begins.
- **NEVER** Each take waits for it again.

#### Scenario: After a failed start no other model takes over silently

<!-- rule: Z6-046 -->

- **WHEN** FLM is chosen and its server cannot start
- **THEN** No model counts as loaded, so the next take tries FLM again or fails with a reason.
- **NEVER** The model chosen before goes on without a word.

#### Scenario: A server blocked by Windows is not started again before a restart

<!-- rule: F-162 -->

- **WHEN** Windows application control refuses to start FLM
- **THEN** That reason is shown, FLM is no longer offered and no new start is tried until Handy restarts.
- **NEVER** A start attempt for each take.

#### Scenario: The block by Windows is explained in words

<!-- rule: K6-067 -->

- **WHEN** Loading the model or reading a take fails with the reason that Windows application control blocks FLM
- **THEN** The user reads, in the message of the take or in the model display of the footer, that Windows blocked FLM and that another model must be chosen, also when the internal code stands inside a longer text; any other error keeps its own text.
- **NEVER** The raw code flm_windows_application_control_blocked is shown to the user.

#### Scenario: The errors of the server are named when a start fails

<!-- rule: Z6-167 -->

- **WHEN** the NPU server writes errors
- **THEN** They are read all the time, and a failed start names them in the log and in its message.

### Requirement: One server serves dictation and files and can be repaired by choosing it again

Dictation, picked files and watched folders SHALL share one FLM server. When it has died, Handy SHALL say so or start it again, and choosing the FLM model again SHALL bring it back without a restart of Handy.

#### Scenario: A running server is used again

<!-- rule: F-397 -->

- **WHEN** The NPU model is chosen while its server is already running
- **THEN** That server is used.
- **NEVER** A second one fails on the port.

#### Scenario: Choosing FLM again starts a dead server and leaves a healthy one alone

<!-- rule: H3-031 -->

- **WHEN** The NPU model that is already chosen is chosen again
- **THEN** A dead server is started again; a healthy one is left alone.
- **NEVER** The user must restart Handy to get the NPU back.

#### Scenario: The old server is cleared before a new one starts

<!-- rule: Z6-045 -->

- **WHEN** The NPU server has died, or must be started again, and FLM is chosen again
- **THEN** What is left of the old one is stopped and cleared first, then a new one starts.
- **NEVER** Two servers fight for one port, or choosing FLM again does not repair it.

#### Scenario: A server that died between takes does not make Handy wait

<!-- rule: T-377 -->

- **WHEN** The FLM program has died since the last use
- **THEN** The next dictation fails with the reason; a file or a watched folder starts the server again.
- **NEVER** A take waits for a server that is gone.

#### Scenario: A take without a server says what to do

<!-- rule: K3-029 -->

- **WHEN** FLM is the chosen model but has no server when a take is to be read
- **THEN** The request fails with the text that the server is not running and that the model should be chosen again, so a backup model can step in; without one the audio of the take stays in History.
- **NEVER** An empty text counts as a good result.

#### Scenario: A server that has ended never counts as running

<!-- rule: Z6-178 -->

- **WHEN** Handy checks the server before it loads the model or reads a file with it
- **THEN** Only a process that has not ended counts as running; when that cannot be found out, it counts as ended.
- **NEVER** An ended server is kept, so choosing the model again does not repair it.

### Requirement: FLM gets the recording in the form it understands, and an empty answer is a failure

Handy SHALL send FLM the recording in the form it understands, and SHALL treat an empty answer as a failure with a reason, so that a backup model can step in.

#### Scenario: An empty answer fails the take

<!-- rule: F-165 -->

- **WHEN** The NPU server answers with an empty body or with the word null
- **THEN** The take fails with the reason that the speech model is not loaded, so a backup model can step in.
- **NEVER** Such an answer counts as a take in which nothing was said.

#### Scenario: The recording is sent as a WAV file

<!-- rule: Z6-179 -->

- **WHEN** a take goes to FLM
- **THEN** It is sent as a 16 kHz mono 16-bit WAV file.

#### Scenario: Samples that are too loud are cut to full scale

<!-- rule: Z6-180 -->

- **WHEN** a sample is louder than full scale
- **THEN** It is cut to full scale.
- **NEVER** It wraps round and gives a loud crack.

#### Scenario: The request has the parts FLM expects

<!-- rule: Z6-181 -->

- **WHEN** audio is sent to FLM
- **THEN** The parts are file "audio.wav", model and, when a language is chosen, language, separated as the Content-Type header says.
- **NEVER** FLM refuses the request.

#### Scenario: Without a file name in the model entry whisper-v3:turbo is used

<!-- rule: Z6-024 -->

- **WHEN** The entry of the FLM model names no model file, for dictation or for files
- **THEN** whisper-v3:turbo is used.

### Requirement: The NPU is freed when it is idle, never under a running request

The setting "Unload model after" SHALL also end an FLM server that nobody uses any more, and SHALL never end one that is reading a take or a file.

#### Scenario: Unloading during a request is refused

<!-- rule: T-376 -->

- **WHEN** The FLM model is to be unloaded while the server reads a take or a file
- **THEN** The server stays, and the text "FLM is transcribing right now - try again in a moment" says why; an automatic unload is tried again later.
- **NEVER** The running take is cut or fails.

#### Scenario: A server used only for files is ended when idle

<!-- rule: Z6-032 -->

- **WHEN** An FLM server that dictation does not hold is unused for longer than "Unload model after"
- **THEN** It is ended at the next check, which runs every 10 s; with the choice Immediately that is the first check after its last use.
- **NEVER** The NPU stays taken after the last file.

#### Scenario: With Never the server keeps running

<!-- rule: Z6-031 -->

- **WHEN** "Unload model after" is Never
- **THEN** An FLM server that only files used keeps running.

#### Scenario: A request that starts at the last moment keeps the server

<!-- rule: Z6-033 -->

- **WHEN** A file starts using FLM while Handy is about to end the idle server
- **THEN** Handy looks once more before it ends the server, and leaves it running.
- **NEVER** The server is stopped under a new request.

#### Scenario: While dictation holds FLM only its own unload rule counts

<!-- rule: Z6-034 -->

- **WHEN** dictation itself holds FLM
- **THEN** The idle check for files leaves the server alone; it ends only when the dictation model is unloaded.
- **NEVER** The dictation model is shown as loaded with no server behind it.

#### Scenario: After the idle end the next file starts a new server

<!-- rule: Z6-340 -->

- **WHEN** the FLM server started for files is stopped as idle
- **THEN** The process is ended and cleared, so the next file starts a new one.
- **NEVER** The next file talks to a server that is gone.

#### Scenario: Loading FLM for dictation restarts its idle time

<!-- rule: Z6-047 -->

- **WHEN** FLM was loaded or taken over for dictation
- **THEN** Its idle time counts from now.
- **NEVER** A server just loaded is stopped by the idle check.

### Requirement: Left-over servers of Handy are ended, and only those

When a crash left an FLM server of Handy running, Handy SHALL end it at the next start and before each new server. It SHALL recognise its own servers by the exact command line and SHALL never end an FLM server that was started with another command line.

#### Scenario: A server left by a crash is ended at the next start

<!-- rule: P-028 -->

- **WHEN** Handy starts after a crash that left its own FLM server running
- **THEN** That server (exact Handy command line) is stopped before anything uses the NPU.
- **NEVER** An FLM server that was started with another command line is stopped.

#### Scenario: Only the exact command line of Handy is ended

<!-- rule: F-161 -->

- **WHEN** A left-over server of an earlier run is cleaned up
- **THEN** Only an FLM process whose command line is exactly the one Handy uses is ended.
- **NEVER** A server started with any other command line, for example on another port, is ended.

#### Scenario: All left-over servers are ended, not only the first

<!-- rule: Z6-358 -->

- **WHEN** On Windows, several old NPU servers of Handy are left
- **THEN** All of them are ended, not only the first.
- **NEVER** The NPU and the port stay taken.

#### Scenario: On Windows the clean-up waits until they are gone

<!-- rule: Z6-155 -->

- **WHEN** On Windows, old NPU servers of Handy are ended
- **THEN** The clean-up waits up to 3 s until they are gone; when one survives, the log has a warning.
- **NEVER** The new server starts while an old one is still about to end.

#### Scenario: On Linux the server is asked first, then killed

<!-- rule: Z6-158 -->

- **WHEN** On Linux, an old NPU server of Handy is found
- **THEN** It is asked to end; when it is still there after 3 s it is killed and looked for once more, and a survivor is a warning in the log. Only the exact command line of Handy matches.
- **NEVER** A server started with another command line is ended, or an old server that ignores the request keeps the port.

#### Scenario: A survivor does not stop the new start

<!-- rule: Z6-157 -->

- **WHEN** an old server survives the clean-up or the search fails
- **THEN** A warning is logged and the start goes on.

#### Scenario: Without a list of processes nothing is ended

<!-- rule: Z6-357 -->

- **WHEN** Windows does not give the list of running programs
- **THEN** The clean-up ends with a warning and ends nothing.
- **NEVER** Processes are ended by guess.

#### Scenario: On Linux without pgrep or pkill the clean-up is skipped

<!-- rule: Z6-159 -->

- **WHEN** On Linux, the commands pgrep or pkill are missing
- **THEN** The clean-up is given up with a warning.

### Requirement: The clean-up never blocks Handy

The search for left-over servers SHALL have a fixed time limit. When it fails, hangs or cannot start, Handy SHALL go on, and the log SHALL say what happened.

#### Scenario: A clean-up that hangs is ended after 8 seconds

<!-- rule: P-029 -->

- **WHEN** The search for left-over servers hangs
- **THEN** It is killed after 8 s and start-up goes on.
- **NEVER** Start-up blocks for good.

#### Scenario: After the time limit at most half a second is added

<!-- rule: Z6-148 -->

- **WHEN** the clean-up was killed after its 8 s
- **THEN** Handy waits at most 0.5 s more for it to end.
- **NEVER** The limit turns into endless waiting.

#### Scenario: A clean-up that cannot start is skipped

<!-- rule: Z6-146 -->

- **WHEN** the clean-up program (PowerShell or sh) cannot be started
- **THEN** The clean-up is skipped with a warning and Handy goes on.
- **NEVER** Handy or the NPU server does not start.

#### Scenario: A clean-up whose state is unknown is ended first

<!-- rule: Z6-149 -->

- **WHEN** the state of the clean-up cannot be read
- **THEN** It is killed before going on.
- **NEVER** It still runs later and ends the new NPU server.

#### Scenario: The log tells a finished clean-up from a failed one

<!-- rule: Z6-147 -->

- **WHEN** The clean-up ends by itself
- **THEN** It counts as completed only when nothing was left over; otherwise, or when it ended without a result, the log has a warning.
- **NEVER** A failed clean-up is logged as completed.

#### Scenario: A time-out is logged as a time-out

<!-- rule: Z6-356 -->

- **WHEN** the clean-up did not end in 8 s
- **THEN** This is logged as a time-out, apart from "could not run" and "wait failed".
