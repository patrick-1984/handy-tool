# cli-and-external-control

## Purpose

Lets scripts, window managers and other programs use Handy without its window: switches and Unix signals that steer takes in the running app, commands of handy that print a result, the stdio bridge for MCP clients, and the copy of handy on the PATH. The server that answers the commands and its tools belong to local-mcp-server; what a take does after it was started belongs to take-lifecycle; starting hidden or without a tray icon belongs to install-and-startup.

## Requirements

### Requirement: Command line switches and signals control the running app

A second start of Handy with --toggle-transcription, --toggle-post-process or --cancel, or a Unix signal, SHALL start, finish or cancel a take in the app that is already running. No second app opens and the window in front keeps the focus.

#### Scenario: --toggle-transcription starts or finishes a take in the running app

<!-- rule: P-011 -->

- **WHEN** handy --toggle-transcription is started while Handy runs
- **THEN** The running app starts or stops a Transcribe take and the second process exits.
- **NEVER** A second app instance runs, or the main window comes to the front and takes focus.

#### Scenario: --toggle-post-process does the same with post-processing

<!-- rule: P-012 -->

- **WHEN** handy --toggle-post-process is started while Handy runs
- **THEN** The running app starts or stops a take with post-processing.
- **NEVER** A plain take without post-processing starts.

#### Scenario: --cancel follows the same rules as the Cancel shortcut

<!-- rule: P-013 -->

- **WHEN** handy --cancel is started while a take runs
- **THEN** The running take is cancelled by the same rules as the Cancel shortcut.
- **NEVER** The argument opens the window or does nothing.

#### Scenario: SIGUSR2 toggles a take on Linux and macOS

<!-- rule: P-016 -->

- **WHEN** SIGUSR2 reaches the running app on Linux or macOS
- **THEN** A Transcribe take is toggled, as with the CLI flag.
- **NEVER** The default signal action ends the process.

#### Scenario: SIGUSR1 toggles a take with post-processing on Linux and macOS

<!-- rule: P-017 -->

- **WHEN** SIGUSR1 reaches the running app on Linux or macOS
- **THEN** A take with post-processing is toggled.
- **NEVER** The two signals are swapped.

#### Scenario: A press from outside cannot start a push-to-talk take

<!-- rule: P-019 -->

- **WHEN** a switch, a signal or another call from outside asks for the push-to-talk shortcut
- **THEN** It is refused, because no key release would ever end the take.
- **NEVER** An endless recording.

#### Scenario: Handy is not running: the switch only starts it, and no take begins

<!-- rule: M1-013 -->

- **WHEN** handy is started with --toggle-transcription, --toggle-post-process or --cancel while Handy is not running
- **THEN** Handy starts as it always does and no take begins; these three switches only steer an app that is already running.
- **NEVER** A recording begins by itself while Handy is still starting.

### Requirement: Names of commands and switches stay stable for scripts

Scripts SHALL be able to rely on the names of the commands, options and switches of handy. A new version may add names but does not rename or drop one.

#### Scenario: The ten commands and six switches stay available

<!-- rule: H6-103 -->

- **WHEN** Scripts use the command line
- **THEN** Ten commands stay: model-test, token-count, type, history-list, history-get, providers-list, providers-set, providers-models, mcp and install-cli; and six switches: --start-hidden, --no-tray, --toggle-transcription, --toggle-post-process, --cancel, --debug.
- **NEVER** A renamed or dropped command.

#### Scenario: The options of model-test keep their names with hyphens

<!-- rule: X-079 -->

- **WHEN** a script calls handy model-test with --prompt-file, --judge-prompt, --judge-prompt-file, --model-temp, --model-thinking, --judge-temp or --judge-thinking
- **THEN** Each option is accepted with exactly this name, hyphens included.
- **NEVER** A renamed option breaks saved scripts.

### Requirement: A command works in the terminal without opening the app

handy with a command SHALL run without a window, show its result as text and end. It acts as a client of the running app and never becomes a second app.

#### Scenario: A command ends before any window, tray icon or shortcut exists

<!-- rule: P-002 -->

- **WHEN** handy is started with a command (model-test, history-list, mcp and so on)
- **THEN** The command runs without a window and the process ends with its exit code, before any window, tray icon or shortcut is created.
- **NEVER** A second app window or tray icon appears for a command.

#### Scenario: In a Windows terminal the output appears in that terminal

<!-- rule: P-092 -->

- **WHEN** handy with a command runs in a Windows terminal and its output is not redirected
- **THEN** The output is written to that terminal although handy.exe is a program with windows.
- **NEVER** The command seems to give no output at all.

#### Scenario: Without a Windows terminal the result goes to the standard output

<!-- rule: Z8-141 -->

- **WHEN** a command runs on Windows where there is no terminal (started by a program that has none), or on Linux or macOS
- **THEN** The result goes to the standard output, where the calling program can read it.
- **NEVER** The calling program gets nothing.

### Requirement: Exit code and message tell a script whether a command worked

A script SHALL be able to tell from the exit code alone whether the app carried out a command, and a command that was understood but failed SHALL print the reason.

#### Scenario: The exit code is 0 for success and 1 for a failure

<!-- rule: Z8-151 -->

- **WHEN** a CLI command ends
- **THEN** The exit code is 0 when it worked and 1 when it did not; a mistyped command or option ends with 2.
- **NEVER** A script cannot see a failure.

#### Scenario: A refusal by the app is printed and ends with code 1

<!-- rule: F-306 -->

- **WHEN** the app answers a command with an error
- **THEN** The command prints "error:" and the reason, and ends with code 1.
- **NEVER** Exit code 0 for a failure.

#### Scenario: A text file that cannot be read stops the command

<!-- rule: Z8-146 -->

- **WHEN** the file named with --file, --prompt-file or --judge-prompt-file cannot be read
- **THEN** The command ends with code 1 and names file and reason.
- **NEVER** An empty text is counted, typed or tested.

### Requirement: Commands find the running app and start it hidden when needed

A command SHALL reach the running app on this computer by itself. If Handy is not running, it is started without a window; if its local server is switched off or does not answer, the command ends with a clear message instead of hanging.

#### Scenario: Handy is started hidden and the command waits for it

<!-- rule: F-304 -->

- **WHEN** a command that needs the app runs while Handy is not running and its local server is switched on
- **THEN** Handy is started hidden, and the command waits up to about 20 seconds and goes on as soon as the server answers.
- **NEVER** The main window pops up during a script.

#### Scenario: A command gives up when the started app does not answer

<!-- rule: P-095 -->

- **WHEN** The started app does not answer
- **THEN** The command gives up after about 20 seconds with an error and exit code 1.
- **NEVER** The command hangs.

#### Scenario: A switched-off server is named at once, without starting Handy

<!-- rule: F-303 -->

- **WHEN** a command runs while Handy's settings say that its local server is off
- **THEN** It ends at once with exit code 1 and says where to switch the server on (Advanced, MCP & CLI).
- **NEVER** It starts the app and waits 20 seconds for nothing.

#### Scenario: A missing or damaged connection file counts as Handy not running

<!-- rule: Z8-142 -->

- **WHEN** the file in which the app leaves its port and token is missing, unreadable, not valid, or lacks one of the two
- **THEN** It is not used and the command goes on as if Handy was not running.
- **NEVER** The command ends with a file error, or calls the app without a token.

#### Scenario: A leftover connection file does not block a command

<!-- rule: Z8-144 -->

- **WHEN** the CLI checks whether Handy answers
- **THEN** It asks the health address on 127.0.0.1 and waits 0.8 s at most; only a good answer counts.
- **NEVER** A leftover file of a crashed Handy blocks the command.

#### Scenario: A long command may take up to 15 minutes

<!-- rule: F-305 -->

- **WHEN** a command takes long, for example a large model test
- **THEN** It waits up to 15 minutes for the answer of the app.
- **NEVER** It gives up earlier while the app still works on a paid test.

### Requirement: Text can be counted and typed from the command line

handy token-count and handy type SHALL take their text from the command line or from a file, and answer with nothing more than a script needs.

#### Scenario: token-count prints the number alone

<!-- rule: Z8-155 -->

- **WHEN** handy token-count works
- **THEN** It prints the number alone, so a script can use it.
- **NEVER** Words or JSON around the number.

#### Scenario: token-count uses cl100k_base unless told otherwise

<!-- rule: H6-104 -->

- **WHEN** "handy token-count" is run without a tokenizer
- **THEN** Cl100k_base is used.

#### Scenario: token-count without a text ends with an error

<!-- rule: Z8-154 -->

- **WHEN** handy token-count gets neither a text nor a file
- **THEN** It ends with "provide text or --file" and code 1.

#### Scenario: A text on the command line wins over a file

<!-- rule: Z8-145 -->

- **WHEN** a text is given both on the command line and as a file
- **THEN** The one on the command line is used and the file is not read.

#### Scenario: type puts the text into the window in front

<!-- rule: Z8-156 -->

- **WHEN** handy type is run with a text or a file, and a paste method is chosen in the settings
- **THEN** The running Handy puts the text into the window in front with the paste method and auto-submit set for normal takes; then "typed" is printed.
- **NEVER** "typed" although the app reported an error.

### Requirement: History and LLM providers can be read and changed from the command line

Scripts SHALL get history entries and providers as JSON and SHALL be able to change single values of a provider. Values that are not named stay as they are, and an API key is never printed.

#### Scenario: history-list gives 50 entries unless --limit says otherwise

<!-- rule: Z8-157 -->

- **WHEN** handy history-list is run without --limit
- **THEN** The newest 50 entries are listed; with --limit at most as many as that number says.

#### Scenario: Lists are printed as readable JSON

<!-- rule: Z8-158 -->

- **WHEN** history or providers are listed with the CLI
- **THEN** The answer of the app is printed whole, as indented JSON; for each history entry it holds id, title, time, the saved mark and the first 160 characters of the text.
- **NEVER** The command shortens or rewords the answer.

#### Scenario: history-get prints one entry in full

<!-- rule: Z8-159 -->

- **WHEN** handy history-get --id is run
- **THEN** That one entry is printed in full; an unknown id is an error with code 1.

#### Scenario: providers-models asks the provider for its models of today

<!-- rule: Z8-160 -->

- **WHEN** handy providers-models --id is run
- **THEN** The models that provider offers now are asked for and printed.

#### Scenario: providers-set changes only the values that are given

<!-- rule: Z8-161 -->

- **WHEN** handy providers-set is run with some of its options
- **THEN** Only the options given are sent and everything else of the provider stays; with a new model of a Gemini, Anthropic or OpenRouter provider its price is filled in when it can be looked up, unless a cost is given too or the price is set to stay (--persist-price).
- **NEVER** A missing option empties the key, the name or the price.

#### Scenario: An API key can be set but is never printed

<!-- rule: Z8-162 -->

- **WHEN** handy providers-set gets an API key
- **THEN** The key is sent to the running app only, and what is printed is the answer of the app without the key.
- **NEVER** The key shows in the terminal.

#### Scenario: Costs are given in US dollars per million tokens

<!-- rule: Z8-163 -->

- **WHEN** handy providers-set gets --cost-input or --cost-output
- **THEN** They are stored as US dollars per million tokens for input and output.
- **NEVER** Both prices swapped.

### Requirement: Models can be compared from the command line as on the Model testing page

handy model-test SHALL run a prompt against the chosen models and, only if asked, judges, with the same defaults as the app, and give the report as text, as a file or as JSON. An input that cannot be read stops it before any model is paid for.

#### Scenario: Names of models and judges are split at commas

<!-- rule: Z8-164 -->

- **WHEN** handy model-test gets --run (or --judge) with several names
- **THEN** They are split at commas, without spaces around them and without empty ones.
- **NEVER** A name with a space in front is not found.

#### Scenario: Temperature and thinking are always sent, also as defaults

<!-- rule: Z8-165 -->

- **WHEN** handy model-test is run
- **THEN** Temperature and thinking of the tested models and of the judges are always sent, also when they are the defaults (0.3 and auto).
- **NEVER** The CLI tests with other values than the page.

#### Scenario: Without --judge no judge is asked

<!-- rule: Z8-166 -->

- **WHEN** handy model-test is run without --judge
- **THEN** No judge is asked for.
- **NEVER** Judges cost money without being asked for.

#### Scenario: A preset gives the prompt unless one is given

<!-- rule: Z8-167 -->

- **WHEN** handy model-test is run with a preset and without a prompt
- **THEN** No prompt is sent, so the one of the preset is used; a prompt or prompt file that is given is sent.
- **NEVER** The preset is overwritten by an empty prompt.

#### Scenario: The picture itself is sent, not its path

<!-- rule: Z8-168 -->

- **WHEN** handy model-test gets --image
- **THEN** The picture itself goes with the request, not its path.

#### Scenario: The type of a picture comes from its file ending

<!-- rule: Z8-148 -->

- **WHEN** an image is sent with a model test
- **THEN** Its kind comes from the file ending: png, jpg/jpeg, gif, webp, in small or capital letters.
- **NEVER** PNG is sent as something else and the provider refuses it.

#### Scenario: A picture with an unknown ending is sent as unnamed data

<!-- rule: Z8-149 -->

- **WHEN** the image has another ending or none
- **THEN** It is still sent, as unnamed data.

#### Scenario: A picture that cannot be read stops the test before it costs money

<!-- rule: Z8-147 -->

- **WHEN** the image for a model test cannot be read
- **THEN** The command ends with code 1 and names the file; no model is asked.
- **NEVER** The test runs and costs money without the image.

#### Scenario: --out writes the report to a file and says where

<!-- rule: Z8-170 -->

- **WHEN** handy model-test is run with --out and without --json
- **THEN** The Markdown report is written to that file (an old one is replaced) and "Report written to ..." is printed in place of the report.
- **NEVER** The report goes to the terminal only, although a file was asked for.

#### Scenario: --json prints the whole result with every model and judge

<!-- rule: M1-014 -->

- **WHEN** handy model-test is run with --json
- **THEN** The whole result is printed as indented JSON in place of the report: the text of the report, and for each tested model and each judge the answer or the error, the tokens, the cost in US dollars where it is known, and the time.
- **NEVER** A script has to pick the answers out of the text of the report.

### Requirement: MCP clients reach the app through handy mcp --stdio

handy mcp --stdio SHALL pass the messages of an MCP client to the running app and the answers back, one message per line, with nothing else on the output, and SHALL answer a request that does not reach the app with an error.

#### Scenario: The bridge uses the pipes of the client, not a terminal

<!-- rule: Z8-150 -->

- **WHEN** handy mcp --stdio is started by an MCP client
- **THEN** It uses the pipes it was given and does not attach to a console.
- **NEVER** The client gets no answers.

#### Scenario: A notification gives no output

<!-- rule: F-309 -->

- **WHEN** A notification passes the stdio bridge
- **THEN** Nothing is written to stdout.
- **NEVER** An empty line breaks the client.

#### Scenario: handy mcp without --stdio explains the right command

<!-- rule: F-307 -->

- **WHEN** "handy mcp" is run without --stdio
- **THEN** It explains the right command and ends with 1.

#### Scenario: App not reachable: code 1, and the reason goes to the error output

<!-- rule: M1-015 -->

- **WHEN** handy mcp --stdio cannot find or start the app, or the local server of Handy is switched off
- **THEN** It ends with code 1 and writes the reason to the error output; the standard output, which carries the messages for the client, stays empty.
- **NEVER** A plain sentence stands among the JSON messages, and the client cannot read them.

### Requirement: The handy command is on the PATH only when the user asks for it

Handy SHALL place a copy of its command line tool in the user's own program folder only on request, and SHALL never leave a half-written one there. A portable copy that keeps its data beside itself SHALL refuse the request.

#### Scenario: Install CLI shows the place of the command or the reason of a failure

<!-- rule: Z4-242 -->

- **WHEN** "Install CLI" is pressed in the settings
- **THEN** The command line tool is copied to its place and the page gets that place, or the reason why not.
- **NEVER** The page says installed after a failed copy.

#### Scenario: On Windows the copy goes to the WindowsApps folder of the user

<!-- rule: P-085 -->

- **WHEN** Handy installs its command-line copy on Windows
- **THEN** handy.exe is in the user's WindowsApps folder, which is on PATH.
- **NEVER** Handy is not found in a new terminal.

#### Scenario: On Linux and macOS the copy goes to ~/.local/bin

<!-- rule: P-086 -->

- **WHEN** Handy installs its command-line copy on Linux or macOS
- **THEN** Handy is in ~/.local/bin.
- **NEVER** A write to a system folder.

#### Scenario: Without a request nothing is put on the PATH

<!-- rule: D-218 -->

- **WHEN** Handy starts and no command-line copy was installed
- **THEN** None is installed.
- **NEVER** A command on the path the user did not ask for.

#### Scenario: The old copy works until the new one is complete

<!-- rule: P-088 -->

- **WHEN** the command line copy is refreshed
- **THEN** The new file is written under another name and then swapped in; until then the old copy works.
- **NEVER** A half-written handy.exe on PATH.

#### Scenario: A portable Handy refuses to install the command

<!-- rule: D-216 -->

- **WHEN** "Install CLI" is asked in a portable copy that keeps its data beside itself
- **THEN** It is refused with a reason.
- **NEVER** Files written outside the portable folder.

#### Scenario: After an update the installed command is renewed at the start of Handy

<!-- rule: M1-016 -->

- **WHEN** An installed Handy starts, its command was put on the PATH earlier, and that copy has another size than the program that runs now, as after an update
- **THEN** The copy is replaced by the program that runs now. A copy of the same size stays as it is.
- **NEVER** The user has to press Install CLI again after an update.

#### Scenario: An installed copy is renewed when the app was updated

<!-- rule: M2-019 -->

- **WHEN** The installed app starts, a command line copy was installed earlier, and its size differs from that of the program, as after an update
- **THEN** The copy is replaced by the version that is starting; a copy of the same size is left alone.
- **NEVER** After an update a terminal still runs the old version of the command.

#### Scenario: A portable copy does not touch the command of an installed Handy

<!-- rule: M2-020 -->

- **WHEN** A portable copy that keeps its data beside itself starts on a PC where the command line copy of an installed Handy is present
- **THEN** The command line copy is left exactly as it is, also when it is of another version.
- **NEVER** A copy on a stick replaces the command of the installed app.
