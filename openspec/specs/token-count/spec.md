# token-count

## Purpose

The Token Count page and the counting behind it: how many tokens a text has, counted on this PC or by a provider's own service, for one counter or for all of them side by side. Setting up providers, keys and addresses belongs to llm-providers, comparing the answers and prices of models to model-testing, and the server that offers the built-in counters to scripts to local-mcp-server.

## Requirements

### Requirement: Three counters work on this PC without a network

Handy SHALL always offer three built-in counters that need no provider, no key and no network, so that a text can be counted without leaving the PC.

#### Scenario: The page opens with three built-in counters, cl100k chosen

<!-- rule: Z5-129 -->

- **WHEN** the Token Count page is opened
- **THEN** Three counters without network are offered, and cl100k is the chosen one.

#### Scenario: OpenAI tokens are counted without sending the text anywhere

<!-- rule: Z3-198 -->

- **WHEN** Tokens are counted with cl100k, o200k or the estimate, or with the provider "OpenAI (local tiktoken)"
- **THEN** The count is made on this PC; the text is not sent anywhere.
- **NEVER** Private text goes to a server.

#### Scenario: cl100k and o200k use the real tokenizer

<!-- rule: Z8-250 -->

- **WHEN** tokens are counted with cl100k_base or o200k_base
- **THEN** The real tokenizer is used, without a network call; a control word such as <|endoftext|> in the text counts as one token.
- **NEVER** A guess, or the text leaves the PC.

#### Scenario: The estimate is 1.3 tokens per word, rounded up

<!-- rule: Z8-251 -->

- **WHEN** tokens are counted with "estimate"
- **THEN** It is the number of words times 1.3, rounded up; an empty text gives 0.

#### Scenario: An unknown tokenizer name is an error, not another count

<!-- rule: Z8-252 -->

- **WHEN** A tokenizer that Handy does not have is named, through the local server or the command line
- **THEN** The answer is the error "Unknown tokenizer: name".
- **NEVER** A number from another tokenizer.

#### Scenario: The offline OpenAI provider falls back to o200k

<!-- rule: F-268 -->

- **WHEN** The provider "OpenAI (local tiktoken)" is set to a model name other than cl100k_base
- **THEN** It counts with o200k_base.

#### Scenario: The offline OpenAI provider offers its two encodings

<!-- rule: Z3-203 -->

- **WHEN** The model list of the provider "OpenAI (local tiktoken)" is opened
- **THEN** The two encodings o200k_base and cl100k_base are offered, without a network request.

#### Scenario: Without any provider the page still counts

<!-- rule: Z5-158 -->

- **WHEN** no provider is set up
- **THEN** A line says so and leads to the providers page; the built-in counters still work.

### Requirement: One press counts the text in the box

Pressing a counter SHALL count the text in the box at once and show tokens, characters and words of exactly that text, together with the counter that was used.

#### Scenario: Pressing a counter chooses it and counts at once

<!-- rule: Z5-133 -->

- **WHEN** a counter chip is pressed
- **THEN** It is chosen and counts at once; the line below names what counts.
- **NEVER** A second button must be pressed.

#### Scenario: The page names provider, model and address of the count

<!-- rule: Z5-160 -->

- **WHEN** a provider is the chosen counter
- **THEN** The line names provider, model and address, so the user sees where the text went.

#### Scenario: Tokens, characters and words stand side by side

<!-- rule: Z5-168 -->

- **WHEN** one counter has counted
- **THEN** Tokens, characters and words are shown side by side, with separators for thousands.

#### Scenario: Words are the pieces between any white space

<!-- rule: Z5-131 -->

- **WHEN** a text has line breaks and double spaces
- **THEN** Words are the pieces between any white space; empty ones do not count.

#### Scenario: The old number goes before a new count starts

<!-- rule: Z5-134 -->

- **WHEN** a new count starts
- **THEN** The old number and the old error go away first.
- **NEVER** The old number stands beside a new error.

#### Scenario: Editing the text later does not change a finished result

<!-- rule: Z5-136 -->

- **WHEN** One counter has counted and the text in the box is changed afterwards
- **THEN** The result keeps the characters and words of the text that was counted.
- **NEVER** New character count beside the old tokens.

#### Scenario: No text, no count

<!-- rule: G-415 -->

- **WHEN** The box is empty or holds only spaces, or a count is already running
- **THEN** No count starts.

#### Scenario: Nothing else can be started while a count runs

<!-- rule: Z5-132 -->

- **WHEN** a count runs
- **THEN** No second count and no file can be started.
- **NEVER** Two answers mix.

#### Scenario: All counters are free again after a count, also after an error

<!-- rule: Z5-139 -->

- **WHEN** a count ended, also with an error
- **THEN** All counters can be pressed again.
- **NEVER** The page stays blocked.

### Requirement: The counters show whether they can be used

Every built-in counter and every provider SHALL have its own button on the page, whose look tells whether it is chosen, working or switched off.

#### Scenario: Only the counter pressed last is marked

<!-- rule: Z5-154 -->

- **WHEN** a counter was pressed last
- **THEN** Only its chip is marked.

#### Scenario: The working counter pulses until its answer is there

<!-- rule: Z5-155 -->

- **WHEN** A single counter was pressed and its count is running
- **THEN** Its chip pulses until the answer is there.

#### Scenario: A provider that is switched off looks switched off

<!-- rule: Z5-153 -->

- **WHEN** a provider is switched off
- **THEN** Its chip looks switched off.

#### Scenario: A provider that is switched off cannot be pressed and says why

<!-- rule: G-418 -->

- **WHEN** a provider is switched off
- **THEN** Its chip is shown but cannot be pressed, and its hint says why.

#### Scenario: Configure providers opens the page with the providers

<!-- rule: Z5-157 -->

- **WHEN** Configure providers is pressed
- **THEN** The LLM providers page opens.

#### Scenario: Pointing at a provider shows its model and address before the press

<!-- rule: M4-017 -->

- **WHEN** The pointer rests on the button of a provider that is switched on
- **THEN** A hint shows the provider's model and its address, or "local" when it has none, before anything is sent.
- **NEVER** The user learns only afterwards where the text went.

### Requirement: A text file can be opened for counting

The user SHALL be able to load a file of up to 10 MB into the box, look at its text and then decide which counter reads it.

#### Scenario: One file of any kind can be picked

<!-- rule: Z5-144 -->

- **WHEN** Open file is pressed
- **THEN** One file of any kind can be picked.

#### Scenario: The text of the file can be edited before it is counted

<!-- rule: Z5-147 -->

- **WHEN** a file was read
- **THEN** Its text is in the box, can be edited, and nothing is counted yet.

#### Scenario: Only the name of the file is shown, not its folder

<!-- rule: Z5-148 -->

- **WHEN** a file was opened
- **THEN** Only its name is shown, without the folder.

#### Scenario: Editing the text removes the note about the file

<!-- rule: Z5-156 -->

- **WHEN** the text in the box is edited after a file was opened
- **THEN** The "Loaded: name" note goes.
- **NEVER** Changed text still passes for the file.

#### Scenario: Closing the file window changes nothing

<!-- rule: Z5-145 -->

- **WHEN** the file window is closed without a choice
- **THEN** Text, name and result stay as they were.

#### Scenario: A file over 10 MB is refused with the limit

<!-- rule: F-269 -->

- **WHEN** A file over 10 MB is opened for counting
- **THEN** It is refused with the limit.
- **NEVER** The window freezes.

#### Scenario: A file that cannot be read leaves the box as it was

<!-- rule: Z5-146 -->

- **WHEN** the picked file is too large or cannot be read
- **THEN** The reason is shown and the text in the box stays.
- **NEVER** The box is emptied.

#### Scenario: A file that is not clean UTF-8 is still opened

<!-- rule: M4-016 -->

- **WHEN** A file is opened whose text is not clean UTF-8, for example one from an old editor
- **THEN** Its text is still loaded into the box; each part that cannot be read shows as a replacement sign.
- **NEVER** An error instead of the text.

### Requirement: Providers count in the cheapest way they offer

Handy SHALL ask each provider for a count through its own counting address or, where there is none, through requests that generate at most one token each; what an OpenAI-type server adds to the text SHALL not be counted.

#### Scenario: Anthropic and Gemini use their own free counting address

<!-- rule: Z3-201 -->

- **WHEN** Tokens are counted with Anthropic or Gemini
- **THEN** Each is asked through its own free count endpoint.
- **NEVER** The text is sent to a paid chat request.

#### Scenario: Anthropic is asked for a count, not for an answer

<!-- rule: Z3-186 -->

- **WHEN** Tokens are counted with an Anthropic provider
- **THEN** Its own count endpoint /v1/messages/count_tokens is asked with the chosen model and the text as one user message; no answer is generated.
- **NEVER** A paid answer is generated for a count.

#### Scenario: Spaces around an Anthropic key do no harm

<!-- rule: Z3-187 -->

- **WHEN** An Anthropic key was stored with spaces or a line end around it
- **THEN** The key is sent without them, in x-api-key, with version 2023-06-01.
- **NEVER** The request is refused although the key is right.

#### Scenario: OpenRouter is counted like every OpenAI-type server

<!-- rule: Z3-199 -->

- **WHEN** Tokens are counted with OpenRouter or another OpenAI-type server
- **THEN** Both are asked in the same way (one-token request).
- **NEVER** OpenRouter shows "not supported".

#### Scenario: The plain completions address comes before the chat address

<!-- rule: K1-110 -->

- **WHEN** Tokens are counted with a server that has no counting address of its own (such as FastFlowLM, LM Studio or OpenRouter)
- **THEN** The plain /completions address is asked first and the chat address only if that fails; a text of one token gives 1.
- **NEVER** The words that the server adds itself are counted as the user's.

#### Scenario: The completions request generates at most one token

<!-- rule: Z3-191 -->

- **WHEN** Tokens are counted with an OpenAI-type server through /completions
- **THEN** The text is sent as the prompt and at most one token is generated.
- **NEVER** A long answer is generated.

#### Scenario: The chat request generates at most one token

<!-- rule: Z3-190 -->

- **WHEN** Tokens are counted with an OpenAI-type server through its chat address
- **THEN** One user message is sent to /chat/completions with max_tokens 1 and no streaming.
- **NEVER** A long answer is generated.

#### Scenario: What the server adds to every prompt is taken off

<!-- rule: F-266 -->

- **WHEN** Tokens are counted with an OpenAI-type server, which adds its own words to every prompt
- **THEN** Handy also asks for the count of a text of one token and takes that fixed part off, so that a text of one token gives 1.
- **NEVER** The words that the server adds are counted as the user's.

#### Scenario: A server without a key gets no key header

<!-- rule: Z3-192 -->

- **WHEN** An OpenAI-type server without a key is used
- **THEN** No Authorization header is sent; with a key it is sent as Bearer, without spaces around it.
- **NEVER** A local server refuses an empty key.

### Requirement: Count with all compares every counter

"Count with all" SHALL count the same text with the three built-in counters and with every provider that is switched on, and SHALL show the counts that came side by side in one table; counters that failed SHALL be listed apart from it.

#### Scenario: The built-in counters come first, then the providers

<!-- rule: H6-064 -->

- **WHEN** "Count with all" is pressed
- **THEN** The three counters on this PC come first (cl100k, o200k, estimate by words), then every provider that is switched on.

#### Scenario: The user chooses between one after the other and all at once

<!-- rule: Z5-141 -->

- **WHEN** Count with all, or the parallel one, is pressed
- **THEN** "Count with all" asks one provider after the other, "Count with all (parallel)" asks all of them at once.
- **NEVER** The run one after the other makes a local server load two models at once.

#### Scenario: One after the other follows the order of the providers

<!-- rule: H6-065 -->

- **WHEN** "Count with all" one after the other
- **THEN** One provider is asked at a time, in the order of the provider list, so a local server never has to serve two models at once.

#### Scenario: All at once shows each row as soon as it is ready

<!-- rule: H6-066 -->

- **WHEN** "Count with all (parallel)" is pressed
- **THEN** All providers are asked at once and each row appears as soon as it is ready.

#### Scenario: A new run starts with an empty table

<!-- rule: Z5-140 -->

- **WHEN** Count with all is started again
- **THEN** The table starts empty and the list of failed ones is closed.
- **NEVER** Old and new rows mix.

#### Scenario: The total counts only counters that are asked

<!-- rule: Z5-130 -->

- **WHEN** Count with all is shown as "3/7"
- **THEN** The total is the three built-in counters plus the providers that are switched on.
- **NEVER** switched-off providers are counted and the figure never fills.

#### Scenario: The button counts up with every answer

<!-- rule: Z5-159 -->

- **WHEN** Count with all runs
- **THEN** The button counts up with every answer.

#### Scenario: Rows stand in the order in which the answers came

<!-- rule: Z5-161 -->

- **WHEN** answers of Count with all arrive
- **THEN** Rows stand in the order in which the answers came; failed ones are not among them.

#### Scenario: Differences are measured from the smallest exact count

<!-- rule: G-417 -->

- **WHEN** the difference between counters is shown
- **THEN** The smallest exact count is the base; the estimate is the base only when no exact counter answered.

#### Scenario: The smallest count shows a dash as its difference

<!-- rule: Z5-150 -->

- **WHEN** a row has the smallest exact count, or no base is known
- **THEN** Its difference is a dash.

#### Scenario: Times read as milliseconds or as seconds

<!-- rule: Z5-152 -->

- **WHEN** a count took less than a second, or longer
- **THEN** It reads "850 ms" or "2.3 s".

#### Scenario: The summary comes only at the end of the run

<!-- rule: Z5-167 -->

- **WHEN** Count with all still runs
- **THEN** The summary comes only at its end.

### Requirement: Count with all can be stopped

While "Count with all" runs, the user SHALL be able to cancel it and keep the results that are already there.

#### Scenario: Cancel is offered and the results so far stay

<!-- rule: G-420 -->

- **WHEN** Count with all runs
- **THEN** Cancel is shown; the results so far stay in the table.

#### Scenario: Cancel asks no further provider and drops open answers

<!-- rule: Z5-143 -->

- **WHEN** Cancel is pressed during "Count with all"
- **THEN** In the run one after the other no further provider is asked; in the parallel run, where all requests are already out, answers that are still open are dropped.
- **NEVER** Further providers are asked although the run was cancelled.

#### Scenario: A result that comes after the end is not added

<!-- rule: G-416 -->

- **WHEN** a result arrives after Count with all ended
- **THEN** It is not added to the table.

### Requirement: A failed count never looks like a number

When a counter cannot count, Handy SHALL show the reason in its place, never 0 tokens, and SHALL let the other counters go on.

#### Scenario: The page shows the provider's own reason

<!-- rule: Z5-137 -->

- **WHEN** A provider refuses the count and gives a reason
- **THEN** Its own reason is shown.

#### Scenario: Anthropic refuses: HTTP code and reason are shown

<!-- rule: Z3-188 -->

- **WHEN** Anthropic answers a count with an error status and its reason as JSON
- **THEN** The error reads "HTTP &lt;code>: " followed by the text of the provider.
- **NEVER** A count of 0 or an empty row.

#### Scenario: An OpenAI-type server refuses: HTTP code and reason are shown

<!-- rule: Z3-194 -->

- **WHEN** An OpenAI-type server refuses a count request and gives its reason as JSON
- **THEN** The error shown has the HTTP code and the reason of the server; an answer that is not JSON is shown as an invalid response.
- **NEVER** The refusal is shown as a missing field.

#### Scenario: Errors read the same whatever form the provider uses

<!-- rule: Z3-197 -->

- **WHEN** A provider gives its error as an object with a message or as a plain text field
- **THEN** The error shown is "HTTP &lt;code>: &lt;text>"; without any text it says "unknown error".
- **NEVER** The reason is lost.

#### Scenario: Anthropic answers without a number

<!-- rule: Z3-189 -->

- **WHEN** The answer to a count has no number
- **THEN** The error says that input_tokens is missing.
- **NEVER** 0 tokens are shown.

#### Scenario: Gemini refuses or answers without a number

<!-- rule: K1-109 -->

- **WHEN** Gemini refuses a token count (wrong key, unknown model) or answers without a number
- **THEN** The error shows the HTTP code with Google's reason, or says that totalTokens is missing; the other counters are not affected.
- **NEVER** 0 tokens are shown for a failed count.

#### Scenario: An OpenAI-type server gives no usage numbers

<!-- rule: Z3-196 -->

- **WHEN** An OpenAI-type server gives no usage numbers, neither at its completions address nor at its chat address
- **THEN** The count fails with an error that names the missing usage.prompt_tokens.
- **NEVER** 0 tokens are shown.

#### Scenario: An error inside a successful answer still counts as an error

<!-- rule: Z3-195 -->

- **WHEN** A server (such as FastFlowLM) answers 200 with an error inside
- **THEN** That answer counts as a failure, not as a number of tokens; "error": null is not an error.
- **NEVER** A wrong count is shown.

#### Scenario: Both ways of asking fail: both reasons are shown

<!-- rule: F-267 -->

- **WHEN** An OpenAI-type server fails at its completions address and at its chat address
- **THEN** Both reasons are shown.

#### Scenario: A provider without a way to count says so

<!-- rule: Z3-200 -->

- **WHEN** A provider kind without a way to count is used (such as Apple Intelligence)
- **THEN** Its error names the kind that cannot count; the other counters are not affected.

#### Scenario: A deleted provider is named in the error

<!-- rule: Z3-185 -->

- **WHEN** A provider that was deleted is asked for a count or its models
- **THEN** The error names the unknown provider id.

#### Scenario: A built-in counter fails: the reason is shown

<!-- rule: Z5-138 -->

- **WHEN** a built-in counter fails
- **THEN** The reason is shown.

#### Scenario: The count breaks off: the page shows the error

<!-- rule: Z5-169 -->

- **WHEN** the count command itself breaks off
- **THEN** The error is shown on the page.
- **NEVER** The page only stops.

#### Scenario: A failing built-in counter does not stop the run

<!-- rule: K1-111 -->

- **WHEN** A counter that is built in fails during 'Count with all'
- **THEN** Its result is the error, and all other counters still run.

#### Scenario: Every result names provider, model and time

<!-- rule: Z3-202 -->

- **WHEN** A provider's count ends, well or with an error
- **THEN** The result holds provider, model and the time it took, with the number of tokens or the reason of the failure.
- **NEVER** A failed count ends the whole "Count with all".

#### Scenario: Failed providers are listed behind a link

<!-- rule: Z5-163 -->

- **WHEN** some providers failed in Count with all
- **THEN** A link shows how many; on click each is listed with its own reason.
- **NEVER** A failure is not visible at all.

### Requirement: Slow or broken servers do not block the page

Every request for a count or a model list SHALL end by itself, within a time limit and a size limit, with an error that can be shown.

#### Scenario: No answer: each request ends after 30 or 15 seconds

<!-- rule: Z3-183 -->

- **WHEN** A provider is asked for a token count or for its models and does not answer
- **THEN** Each request ends with an error: at the latest after 30 s for a provider on this PC and after 15 s for every other one; for a count, an OpenAI-type server is then asked once more at its chat address, with the same limit.
- **NEVER** The page waits without end, or a model on this PC that is still loading is given up too early.

#### Scenario: Only addresses of this PC get the longer time

<!-- rule: Z3-182 -->

- **WHEN** A provider address holds 127.0.0.1, localhost or [::1]
- **THEN** It counts as local and gets the longer time limit; a server elsewhere in the home or office network counts as cloud.

#### Scenario: An endless answer is cut off

<!-- rule: Z3-193 -->

- **WHEN** A server sends a very large or never-ending answer to a count
- **THEN** Reading stops with an error at 10 MB or at the time limit.
- **NEVER** Memory fills up.

#### Scenario: A web page instead of a model list is an error

<!-- rule: K1-113 -->

- **WHEN** The model list is asked for at an address that answers with a web page or other text instead of JSON
- **THEN** Loading the list fails, with a reason that begins with "Invalid response" in the Post-processing setup and for scripts; the name of the model can still be typed.
