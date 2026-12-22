# local-mcp-server

## Purpose

The optional server that Handy runs on this PC so that agents (over MCP, the Model Context Protocol) and scripts can use its tools: who may call it, which tools exist and what they answer. The commands of the handy program itself are in cli-and-external-control; how providers, model tests and token counts work inside the app is described in their own capabilities.

## Requirements

### Requirement: The local server is off until the user switches it on

Handy SHALL open no port for MCP clients and the command line while the local server is switched off, which is the default. Switched on, it SHALL use port 8765, which the documents name, until another one is chosen. When that port cannot be opened, the server SHALL stay stopped.

#### Scenario: A fresh install has no server

<!-- rule: D-025 -->

- **WHEN** Fresh install
- **THEN** The localhost server is off.
- **NEVER** A listening port without the user asking.

#### Scenario: Switched off, the server does not start with Handy

<!-- rule: P-038 -->

- **WHEN** Start-up with the local server switched off
- **THEN** The local server is not started and no port is opened for it.
- **NEVER** A port listens for MCP clients or the command line without the consent of the user.

#### Scenario: The default port is 8765

<!-- rule: Z4-013 -->

- **WHEN** The local server is switched on and no port was ever chosen
- **THEN** It listens on port 8765.
- **NEVER** Another port than the one the documents and saved client setups name.

#### Scenario: The switch and a new port take effect at once, without a restart

<!-- rule: M3-009 -->

- **WHEN** the local server is switched on or off on the MCP & CLI page, or another free port is chosen while it runs
- **THEN** The server starts, stops or moves to the new port at once, and handy-mcp.json follows; Handy is not restarted.
- **NEVER** The old port still answers after the change, or the new one answers only after a restart.

#### Scenario: Only ports from 1024 to 65535 are accepted

<!-- rule: M3-010 -->

- **WHEN** a port below 1024 or above 65535 is entered on the MCP & CLI page
- **THEN** The port is not used: the stored port stays, and a running server goes on at its old port; only 1024 to 65535 are accepted.
- **NEVER** The running server stops because of a mistyped port.

### Requirement: Only programs on this PC that know the token can use the server

The server SHALL listen on this PC only and SHALL refuse every call without the current access token, apart from a plain sign of life.

#### Scenario: The server cannot be reached from the network

<!-- rule: D-253 -->

- **WHEN** The local server is on
- **THEN** It listens on 127.0.0.1 only, so only programs on this PC can reach it.
- **NEVER** Other PCs in the network can call it.

#### Scenario: A token exists before the server runs

<!-- rule: F-275 -->

- **WHEN** The server is switched on, or Handy starts with it on, and no token is saved yet
- **THEN** A random token is made and saved before the server starts.
- **NEVER** The server runs without a token or with an empty one.

#### Scenario: A call without the right token gets 401

<!-- rule: D-257 -->

- **WHEN** A request has no token or a wrong one
- **THEN** It gets HTTP 401 and nothing runs; only GET /health answers without a token.
- **NEVER** Any web page or program can type or read History.

#### Scenario: The sign of life tells nothing about the user

<!-- rule: F-274 -->

- **WHEN** /health is asked without a token
- **THEN** It answers that the server runs and the version of Handy, without any data of the user.

#### Scenario: A new token ends the old one at once

<!-- rule: D-408 -->

- **WHEN** A new token is made
- **THEN** The old one stops working at once.

### Requirement: Provider lists show no stored key

Handy SHALL accept the key of a language model provider over the server. When it shows providers, it SHALL leave the key out and SHALL only say whether one is stored.

#### Scenario: A provider list tells only whether a key is stored

<!-- rule: D-258 -->

- **WHEN** Providers are listed over MCP or the command line
- **THEN** The field api_key is empty, and has_api_key says whether a key is stored.
- **NEVER** A key is returned.

#### Scenario: A new key is stored and left out of the answer

<!-- rule: F-288 -->

- **WHEN** A key is set over MCP
- **THEN** The key is stored, and the answer shows the provider without it.

### Requirement: Scripts find the running server by its discovery file

While the server runs, a file named handy-mcp.json SHALL tell the command line its port and token, and SHALL be removed when the server is switched off or Handy is quit.

#### Scenario: The file is removed when the server stops

<!-- rule: F-278 -->

- **WHEN** The local server is stopped, or Handy is quit
- **THEN** The server stops listening and handy-mcp.json is removed.
- **NEVER** A leftover file sends the command line to a dead port.

#### Scenario: A portable copy keeps the file in its own folder

<!-- rule: D-256 -->

- **WHEN** Handy runs portable
- **THEN** App and command line of that copy both use the handy-mcp.json in the data folder of the portable copy.

### Requirement: MCP clients get answers that follow the protocol

The address /mcp SHALL behave as an MCP client expects: it tells its version and tools, answers each request with its id, stays silent on notifications, and reports the failure of a tool in a form that a model can read.

#### Scenario: A client that connects learns name, version and abilities

<!-- rule: K5-148 -->

- **WHEN** an MCP client connects (initialize)
- **THEN** The server gives its name 'handy', the version of the running app, and says that it has tools, nothing else.
- **NEVER** The client asks for things the server does not have, or shows an old version.

#### Scenario: A client can list and call every tool

<!-- rule: K5-149 -->

- **WHEN** an MCP client asks for the tools (tools/list) and calls one
- **THEN** It gets all tools with their fields; a call that works gives the result as readable JSON text and isError = false.
- **NEVER** An agent finds no tools, or takes a result for an error.

#### Scenario: A failed tool gives a readable result, not a protocol error

<!-- rule: F-285 -->

- **WHEN** A tool fails on /mcp
- **THEN** The result has isError and the reason as text.
- **NEVER** A JSON-RPC error the model cannot read.

#### Scenario: One message gets one answer

<!-- rule: Z4-247 -->

- **WHEN** One message with an id is posted to /mcp
- **THEN** HTTP 200 and one answer object, not an array.
- **NEVER** A client that sent one message gets a list.

#### Scenario: Several messages get their answers in order

<!-- rule: Z4-245 -->

- **WHEN** A client posts several messages in one array to /mcp
- **THEN** They run one after the other and the answers come back in one array in the same order.
- **NEVER** Only the first message is answered.

#### Scenario: A notification gets no answer

<!-- rule: F-283 -->

- **WHEN** A JSON-RPC message has no id
- **THEN** It gets 202 and no body.
- **NEVER** An answer to a notification.

#### Scenario: Notifications alone get an empty 202

<!-- rule: Z4-246 -->

- **WHEN** An array holds only notifications (messages without an id)
- **THEN** HTTP 202 with an empty body.
- **NEVER** An empty array, which a client cannot match to anything.

#### Scenario: Text that is not JSON gets HTTP 400

<!-- rule: Z4-244 -->

- **WHEN** A client posts text that is not JSON to /mcp
- **THEN** It gets HTTP 400 with the JSON-RPC error -32700 and the id null; no tool runs.
- **NEVER** HTTP 200, or a closed connection without an answer.

#### Scenario: An unknown method gets error -32601

<!-- rule: F-286 -->

- **WHEN** An unknown JSON-RPC method is called
- **THEN** Error -32601.

### Requirement: Command line calls and the stdio bridge give clear results

A script SHALL be able to tell success from failure in each answer and SHALL not have to wait until the model test of another program is done. The stdio bridge SHALL write nothing to the output but answers.

#### Scenario: A failed tool call says ok = false with the reason

<!-- rule: F-281 -->

- **WHEN** A tool fails on /cli
- **THEN** HTTP 200 with ok = false and the reason.

#### Scenario: An unknown tool is named in the error

<!-- rule: F-295 -->

- **WHEN** A tool that does not exist is called
- **THEN** An error with the name.

#### Scenario: A long model test does not block other calls

<!-- rule: F-279 -->

- **WHEN** A model test over MCP takes minutes
- **THEN** Other requests are still answered.

#### Scenario: A lost app gives an error with the id of the request

<!-- rule: P-099 -->

- **WHEN** The app has gone, or does not answer, during an MCP session over handy mcp --stdio
- **THEN** The client gets a JSON-RPC error with the id of its request: as soon as the connection fails when the app has gone, after 15 minutes at the latest when it does not answer.
- **NEVER** The client waits for good.

#### Scenario: An address that does not exist gets 404 with a JSON error

<!-- rule: M3-011 -->

- **WHEN** a program with the right token calls something else than GET /health, POST /mcp or a tool under POST /cli/
- **THEN** It gets HTTP 404 with the JSON text {"error":"not found"}, and nothing is done.
- **NEVER** A mistyped address gets an answer that looks like success.

### Requirement: Agents can paste text, count tokens and see what a take is doing

The tools for text and dictation SHALL act like the matching functions of the app and SHALL leave takes and Jumper slots alone. A call that cannot work SHALL be refused with the reason.

#### Scenario: Text from an agent goes to the window in front

<!-- rule: F-292 -->

- **WHEN** An agent asks to type a text (keyboard_type)
- **THEN** It is put into the window in front with the paste method set in the app, without a jump to a slot; the submit key is pressed only if Auto Submit is switched on; when the keys cannot be sent, an error is returned.
- **NEVER** A submit or a jump that was meant for a take is used for this text.

#### Scenario: Typing without a text is refused

<!-- rule: Z2-143 -->

- **WHEN** keyboard_type is called without a text
- **THEN** It answers "text is required" and nothing is pasted.

#### Scenario: The state of a take is one of three words

<!-- rule: Z2-144 -->

- **WHEN** a script asks for transcription_status
- **THEN** The word is recording, processing or idle and matches the take at that moment.
- **NEVER** Another word, on which scripts that wait would hang.

#### Scenario: Counting no text gives 0 tokens

<!-- rule: Z2-141 -->

- **WHEN** token_count is called without a text
- **THEN** The answer is 0 tokens and no error.

#### Scenario: The default tokenizer is cl100k_base

<!-- rule: Z2-142 -->

- **WHEN** token_count is called without a tokenizer
- **THEN** Cl100k_base counts; an unknown name gives an error with that name.

### Requirement: Jumper slots can be listed and cleared by their number

A script SHALL see every Jumper slot under its own number, without window titles or texts, and SHALL never clear a slot that it did not name.

#### Scenario: Every slot has a row, empty ones too

<!-- rule: Z2-145 -->

- **WHEN** a script lists the Jumper slots
- **THEN** Every slot has a row with its number, empty ones say occupied false; a filled one gives the app and the kind of field, no window title and no text.
- **NEVER** Empty slots are missing and the numbers shift.

#### Scenario: Clearing without a slot number clears nothing

<!-- rule: Z2-146 -->

- **WHEN** jump_slot_clear is called without a slot, or with text or a negative number
- **THEN** It answers "slot is required" and no slot is cleared.
- **NEVER** Slot 0 is cleared.

#### Scenario: A slot number above 10 is refused

<!-- rule: F-290 -->

- **WHEN** jump_slot_clear is called with a slot number above 10
- **THEN** It is refused, and the answer names the allowed numbers 0 to 10.

### Requirement: History can be read from outside in small portions

The History tools SHALL list the newest takes first with a short beginning of each text, and SHALL give a whole take only when asked for it by its id.

#### Scenario: The newest takes come first

<!-- rule: Z2-150 -->

- **WHEN** history_list is called
- **THEN** The newest takes come first, each with id, title, time, the saved mark and the start of its text.

#### Scenario: A list has 50 rows and short snippets by default

<!-- rule: F-293 -->

- **WHEN** History is listed without a limit
- **THEN** 50 rows with a snippet of at most 160 characters.
- **NEVER** The whole History in one answer.

#### Scenario: One take comes with its text and the path of its recording

<!-- rule: Z2-152 -->

- **WHEN** history_get finds the take
- **THEN** The answer has the whole row and the full path of its recording as audio_path.

#### Scenario: A call without an id is refused

<!-- rule: Z2-151 -->

- **WHEN** history_get is called without a number
- **THEN** It answers "id is required".
- **NEVER** Some other take is returned.

#### Scenario: An unknown id gives an error

<!-- rule: F-294 -->

- **WHEN** A History id does not exist
- **THEN** An error, not an empty row.

### Requirement: Folder watching can be checked and switched from outside

The tools for watched folders SHALL change folder watching only on a clear yes or no, and the change SHALL count as if the user had made it in the app.

#### Scenario: Switching from outside works like the switch in the app

<!-- rule: Z2-149 -->

- **WHEN** folder watching is switched by MCP or CLI
- **THEN** It is stored like the switch in the app, and the watcher follows without a restart.

#### Scenario: A call without true or false changes nothing

<!-- rule: Z2-148 -->

- **WHEN** translator_set_enabled is called without true or false
- **THEN** It answers "enabled is required" and the setting stays.
- **NEVER** Watching is switched off by a wrong call.

#### Scenario: An early question for the state gets a readable error

<!-- rule: Z2-147 -->

- **WHEN** translator_status is asked before the folder watcher exists
- **THEN** A readable error.

### Requirement: Providers can be looked up and changed from outside

The provider tools SHALL ask a provider for its models at that moment. When a model is changed, they SHALL look up its price, without replacing a price that is held fixed or given in the call.

#### Scenario: A model list is asked for one named provider

<!-- rule: Z2-153 -->

- **WHEN** list_provider_models is called without a provider
- **THEN** An error, and no request goes out; with one, the list is asked from the provider at that moment.

#### Scenario: A changed model gets its price filled in

<!-- rule: Z2-162 -->

- **WHEN** the model of a Gemini, Anthropic or OpenRouter provider is changed over MCP or CLI
- **THEN** Its price is looked up and filled in when one is found, unless the price is held fixed or given in the call; other kinds keep theirs.
- **NEVER** A price that is held fixed or given in the call is replaced.

### Requirement: A model test from outside runs like one on the page

A model test over MCP or the command line SHALL use the same prompts, defaults and rules as the Model Testing page, so that both give comparable results.

#### Scenario: A given prompt wins over the preset

<!-- rule: Z2-163 -->

- **WHEN** a model test gives a preset and a prompt of its own
- **THEN** The given prompt is used and the preset fills only what is missing; without any prompt there is an error.

#### Scenario: A provider for a test is found by its id first

<!-- rule: Z2-137 -->

- **WHEN** A model test names a provider for the models or the judges
- **THEN** An exact id is tried first.
- **NEVER** A provider that is named like the id of another one is taken.

#### Scenario: A provider for a test can be given by its name

<!-- rule: Z2-138 -->

- **WHEN** A model test gives a provider by its name
- **THEN** Capitals do not matter; with two of the same name the first in the list is used.

#### Scenario: The judge prompt in the library is used

<!-- rule: Z2-139 -->

- **WHEN** a model test uses a preset whose judge prompt is still in the library
- **THEN** The text in the library is sent.
- **NEVER** An older copy kept in the preset.

#### Scenario: A deleted judge prompt is taken from the preset

<!-- rule: Z2-140 -->

- **WHEN** a model test uses a preset whose judge prompt was deleted, or that is from before the library
- **THEN** The judge text kept in the preset is sent.
- **NEVER** The judge round is left out without a word.

#### Scenario: Thinking is on, off or left to the model

<!-- rule: Z2-136 -->

- **WHEN** a model test over MCP or CLI gives a thinking value
- **THEN** "on" asks for it, "off" asks for none; "auto", nothing or any other word leaves it to the model.

#### Scenario: No judge is asked when every answer failed

<!-- rule: F-297 -->

- **WHEN** All answers of a test failed
- **THEN** No judge is asked.
- **NEVER** A paid judge call about nothing.

#### Scenario: The answer holds the report and the single results of models and judges

<!-- rule: M3-012 -->

- **WHEN** a model test over MCP or the command line has ended
- **THEN** The answer holds the whole report as Markdown text (report), the single results of the models (model_run) and those of the judges (judge_run, which is null when no judge was asked).
- **NEVER** A script has to pick the numbers out of the text of the report.

#### Scenario: With save_path the report is also written to that file

<!-- rule: M3-013 -->

- **WHEN** a model test over MCP or the command line names a file in save_path
- **THEN** The same Markdown report is also written to that file, and the answer gives its path back as saved_path; without save_path no file is written.
- **NEVER** A file appears that nobody asked for.

#### Scenario: Without a known provider the test is refused before anything is sent

<!-- rule: M3-014 -->

- **WHEN** a model test over MCP or the command line names no provider for the models, or only names and ids that do not exist
- **THEN** It ends with the error "no matching run providers", which says that providers are chosen by id or name; nothing is sent to a model.
- **NEVER** An empty report comes back as if the test had run, or other models are asked and cost money.

### Requirement: Prompts and presets saved from outside are kept beside the old ones

Saving over MCP or the command line SHALL add an entry and return its id, SHALL never replace an entry, and SHALL not undo a change that another call made at the same time.

#### Scenario: The library is listed with ids, texts and pictures

<!-- rule: Z2-154 -->

- **WHEN** list_library is called
- **THEN** Model prompts, judge prompts and presets come with their ids and texts, pictures included.

#### Scenario: Saving adds an entry and returns its id

<!-- rule: Z2-157 -->

- **WHEN** a prompt or a preset is saved over MCP or CLI
- **THEN** The answer has the id of the new entry; nothing saved before is replaced, also under the same name.

#### Scenario: A judge prompt is saved without a picture

<!-- rule: Z2-158 -->

- **WHEN** save_judge_prompt is called
- **THEN** The text is added to the judge prompts, without a picture.

#### Scenario: A preset saves its two prompts too

<!-- rule: Z2-159 -->

- **WHEN** save_preset is called
- **THEN** Both prompts are added to the library under the preset's name and the preset points to them, so the page can load them.
- **NEVER** A preset whose prompts cannot be picked on the page.

#### Scenario: A saved entry counts at once

<!-- rule: Z2-160 -->

- **WHEN** a prompt or preset is saved over MCP or CLI
- **THEN** It is part of the settings of the running app before the tool answers, and the settings file follows about a tenth of a second later.
- **NEVER** The tool reports success for an entry the app does not have.

#### Scenario: Two calls at the same time are both stored

<!-- rule: Z2-135 -->

- **WHEN** Two tool calls change settings at the same time
- **THEN** They are done one after the other and both changes are stored.
- **NEVER** One call undoes the other.

### Requirement: The MCP & CLI page sets up clients without surprises

When it is opened, the page SHALL show whether the server really runs, on which port and with which token. The token field SHALL show the token only after Show is pressed. The page SHALL say why the command line tool could not be installed.

#### Scenario: The page explains the server and has all its settings

<!-- rule: K2-122 -->

- **WHEN** the page MCP & CLI is opened
- **THEN** It explains what the server is for and has its switch, port and token.

#### Scenario: A server that could not start is shown as stopped

<!-- rule: Z4-239 -->

- **WHEN** The page is opened while the local server is switched on but could not start, for example because its port is taken
- **THEN** The switch and the port are shown as they are set, and the line under the switch says that the server does not run.
- **NEVER** "Running" is shown only because the switch is on, and the user looks for the fault in the client.

#### Scenario: The port field shows the stored port

<!-- rule: K3-178 -->

- **WHEN** The page of the local server opens
- **THEN** The port field holds the stored port.
- **NEVER** 8765 is shown although another port is set, and is stored when the field is left.

#### Scenario: The token field is masked until Show is pressed

<!-- rule: G-171 -->

- **WHEN** the page opens
- **THEN** The token field shows dots until Show is pressed, and dots again after Hide.

#### Scenario: The token in use can be copied

<!-- rule: Z4-240 -->

- **WHEN** A client is set up on the page of the local server
- **THEN** The page gets the token of the server in use, so it can be copied.
- **NEVER** An old token is copied after a new one was made.

#### Scenario: Regenerate makes a new token at once

<!-- rule: Z7-288 -->

- **WHEN** Regenerate is pressed
- **THEN** A new token is made at once and the ready-made lines for clients use it; the buttons are blocked meanwhile.

#### Scenario: Installed is shown only when the file is there

<!-- rule: Z4-241 -->

- **WHEN** The page of the local server or the CLI part is open
- **THEN** It shows as installed only when the file is really at its place, and names that place.
- **NEVER** Installed is remembered although the file was deleted.

#### Scenario: After the installation the path appears

<!-- rule: Z7-290 -->

- **WHEN** the command line tool was installed
- **THEN** The page reads the state again, so its path and 'Reinstall CLI' appear.

#### Scenario: An installed tool can be installed again

<!-- rule: G-173 -->

- **WHEN** the command line tool is already installed
- **THEN** The button says Reinstall and its path is shown.

#### Scenario: A failed installation says why

<!-- rule: Z7-289 -->

- **WHEN** the command line tool cannot be installed
- **THEN** The reason is shown and the state is read again all the same.
- **NEVER** The button stays blocked.
