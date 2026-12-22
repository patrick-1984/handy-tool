# model-testing

## Purpose

Comparing AI models: one prompt goes to every model the user ticks, the answers stand side by side with tokens, cost and time, judge models can weigh them, and the result is a Markdown report. It works on the Model Testing page, over the local MCP server and from the command line. Which providers and keys exist belongs to llm-providers; counting the tokens of a text belongs to token-count.

## Requirements

### Requirement: Nothing runs and nothing costs money until the user has chosen

A model test SHALL start only when the user has written a prompt and ticked at least one model; the page SHALL open with nothing ticked.

#### Scenario: The page opens with no model ticked

<!-- rule: Z2-006 -->

- **WHEN** the Model Testing page is opened
- **THEN** No model is ticked for Run or Judge.
- **NEVER** A paid model is ready to run without the user's choice.

#### Scenario: Run needs a prompt and a ticked model

<!-- rule: G-410 -->

- **WHEN** There is no prompt, no model is ticked for Run, or a test is running
- **THEN** "Run test" cannot be pressed.

#### Scenario: Only models that can answer a chat are listed

<!-- rule: G-400 -->

- **WHEN** The list of testable models is shown
- **THEN** It holds the enabled providers only, without the local token counter and Apple Intelligence.

#### Scenario: Without a usable provider the page shows the way

<!-- rule: G-412 -->

- **WHEN** No usable provider is set up
- **THEN** A line says so and leads to the page where providers are set up.

#### Scenario: Rows carry the same numbers as the provider list

<!-- rule: Z2-014 -->

- **WHEN** the models are listed
- **THEN** Each row has the number the provider has in the full list of registered LLM providers (disabled ones are counted), its name and its model.
- **NEVER** The numbers do not match those in the settings.

#### Scenario: A known price is visible before the test starts

<!-- rule: Z2-037 -->

- **WHEN** a provider has a price for input or output
- **THEN** Its row shows both prices per million tokens before the test is started.

#### Scenario: An unknown price is not shown as free

<!-- rule: Z2-036 -->

- **WHEN** a provider has no price or both prices are 0
- **THEN** No price is shown in its row.
- **NEVER** "in $0 · out $0", as if it were known to be free.

#### Scenario: Run and Judge are ticked independently

<!-- rule: Z2-012 -->

- **WHEN** a Run or Judge box is pressed
- **THEN** The model is added at the end of that list, or taken out if it was in; the other list does not change.
- **NEVER** Run also ticks Judge.

#### Scenario: "Select all to run" ticks no judges

<!-- rule: Z2-066 -->

- **WHEN** "Select all to run" is pressed
- **THEN** Every listed model is ticked for Run; the judges do not change.
- **NEVER** All models become judges too.

#### Scenario: Clear removes all ticks and keeps the texts

<!-- rule: Z2-067 -->

- **WHEN** Clear is pressed
- **THEN** The ticks for Run and for Judge are all gone; prompts and results stay.

#### Scenario: A ticked provider that is removed or switched off goes from the lists

<!-- rule: Z2-013 -->

- **WHEN** A provider that is ticked is removed or switched off
- **THEN** It is no longer in the lists of the page; the page goes on working and the other ticks stay.
- **NEVER** The page stops drawing.

### Requirement: Models are asked side by side, those of one local loader in turn

Handy SHALL ask independent models at the same time and models that share one local loader one after the other, and SHALL limit how long and how much any of them may answer.

#### Scenario: Models of the same family take turns

<!-- rule: F-259 -->

- **WHEN** A run holds models with the same concurrency family that are set to "Run sequentially within family"
- **THEN** They are asked one after the other; all others are asked at the same time.
- **NEVER** One local loader gets two models at once.

#### Scenario: A disabled or deleted provider is not asked

<!-- rule: F-263 -->

- **WHEN** A disabled or deleted provider is in the run list
- **THEN** It is not asked.

#### Scenario: A local model may take 300 seconds, any other 120

<!-- rule: Z3-213 -->

- **WHEN** A model under test does not answer, or takes long to send its answer
- **THEN** Handy gives up after 300 s for a local model and after 120 s for every other, counted over the whole request, and after 10 s when no connection comes about; the other models go on.
- **NEVER** A slow local model is cut off after the limit for online models.

#### Scenario: Only addresses on this PC count as local

<!-- rule: Z3-212 -->

- **WHEN** A model under test has an address with 127.0.0.1, localhost or [::1]
- **THEN** It counts as local; every other address, also one in the home network, counts as cloud.

#### Scenario: An answer that is too large or never ends is cut off

<!-- rule: Z3-229 -->

- **WHEN** A provider sends a very large or never-ending answer to a test
- **THEN** Reading stops with an error at 10 MB or at the time limit.
- **NEVER** Memory fills up or the run never ends.

### Requirement: A model that fails is shown as failed, with the reason

When a provider refuses a request, cannot be reached or takes too long, its row SHALL say that it failed and why, and the other models SHALL go on.

#### Scenario: A refusal by an OpenAI-type server names code and reason

<!-- rule: Z3-226 -->

- **WHEN** An OpenAI-type server refuses a test request (wrong key, unknown model, no credit)
- **THEN** The row is marked failed with the HTTP code and the reason the server gave; a refusal that is not sent as JSON is shown as "Invalid response"; the other rows go on.
- **NEVER** The error page is shown as the answer.

#### Scenario: A refusal by Anthropic is no empty answer

<!-- rule: Z3-228 -->

- **WHEN** Anthropic refuses a test request
- **THEN** The row is marked failed with the HTTP code and the reason; a refusal that is not JSON is shown as an invalid response.
- **NEVER** The row shows an empty answer.

#### Scenario: A refusal by Gemini names code and reason

<!-- rule: K1-130 -->

- **WHEN** Gemini refuses a test request (wrong key, unknown model, limit reached)
- **THEN** The row is marked failed with the HTTP code and Google's reason, and a refusal that is not JSON is shown as an invalid response; the other rows go on.

#### Scenario: The reason is found wherever the provider puts it

<!-- rule: Z3-214 -->

- **WHEN** A provider refuses a test request
- **THEN** The row shows "HTTP &lt;code>:" and the reason, taken from error.message, from error as text, or from message; without any of them "unknown error".
- **NEVER** The reason is lost.

#### Scenario: An error inside a successful answer still counts as failed

<!-- rule: F-260 -->

- **WHEN** OpenRouter or another OpenAI-type server answers with code 200 but with an error inside
- **THEN** The row is marked failed with that error.
- **NEVER** An empty answer counts as good.

#### Scenario: A provider that cannot chat says so

<!-- rule: F-265 -->

- **WHEN** A provider of a kind that cannot chat is asked
- **THEN** Its row says that model testing is not supported for this kind.

#### Scenario: The reason of a failure is visible during the run

<!-- rule: Z2-011 -->

- **WHEN** a model fails during a test
- **THEN** Its line shows the reason; the other models go on.
- **NEVER** The reason is only in the log.

#### Scenario: When nothing can run, the reason is shown and no judge is asked

<!-- rule: Z2-047 -->

- **WHEN** the whole test cannot run
- **THEN** The reason is shown and no judge is asked.

#### Scenario: After a broken run the page can be used again

<!-- rule: Z2-051 -->

- **WHEN** the test call itself breaks
- **THEN** The reason is shown and Run can be pressed again.
- **NEVER** The page stays in the running state.

### Requirement: A run can be followed and cancelled at any time

The page SHALL show each model as done as soon as it has answered or failed, and all answers when the round is over. It SHALL be free again at once after Cancel; nothing that comes late SHALL mix into a newer run.

#### Scenario: Each model reports as soon as it is done

<!-- rule: Z2-010 -->

- **WHEN** An answer arrives during a test
- **THEN** A line is added at once with a tick or a cross, "model" or "judge" by the round that runs, the provider, the model, and the time or the error.
- **NEVER** The user waits for the whole round without a sign.

#### Scenario: Cancel frees the page at once

<!-- rule: Z2-052 -->

- **WHEN** Cancel is pressed during a test
- **THEN** The page is free at once and says Cancelled, without waiting for the request under way.

#### Scenario: Cancel stops the models still waiting

<!-- rule: Z2-053 -->

- **WHEN** Cancel is pressed during a test
- **THEN** No further model is asked; requests already sent are not called back.
- **NEVER** The rest of a one-by-one queue is still paid for.

#### Scenario: A late answer of an old run is thrown away

<!-- rule: G-405 -->

- **WHEN** A test was cancelled or a new one was started, and the answer of the old one arrives
- **THEN** It is thrown away.
- **NEVER** Old answers appear in the new run.

#### Scenario: Progress after a cancel is not listed

<!-- rule: G-402 -->

- **WHEN** progress arrives after a test was cancelled
- **THEN** It is not added to the activity list.

#### Scenario: A new run starts with an empty page

<!-- rule: Z2-046 -->

- **WHEN** A new test starts
- **THEN** The results, the report, the error and the activity list of the former test are cleared first.
- **NEVER** Old answers stand beside a new run.

#### Scenario: The activity list stays until the next run

<!-- rule: Z2-074 -->

- **WHEN** a test ended or was cancelled
- **THEN** Its activity list stays readable until the next test starts.

### Requirement: Every answer is shown with its tokens, cost and time

For each model the page and the report SHALL show the answer unchanged with input and output tokens, cost and time. Token counts the provider did not give, and a cost that cannot be worked out without them, SHALL be a dash, never a zero.

#### Scenario: An unknown token count is a dash

<!-- rule: Z2-001 -->

- **WHEN** A provider did not report how many tokens an answer used
- **THEN** The table and the report show a dash, in the window, over MCP and on the command line; known counts are shown with thousands separators.
- **NEVER** An unknown count is shown as 0, which looks like a measured value.

#### Scenario: An answer without usage numbers is still shown

<!-- rule: Z3-227 -->

- **WHEN** A server answers a test without usage numbers
- **THEN** The answer is shown, tokens and cost stay unknown.
- **NEVER** 0 tokens are shown.

#### Scenario: Times from one second on are shown in seconds

<!-- rule: Z2-002 -->

- **WHEN** The time of an answer is shown on the page or in a report
- **THEN** From 1000 ms on it is in seconds with one decimal (1.5s), below that in whole milliseconds (850ms).

#### Scenario: An unknown cost is a dash

<!-- rule: Z2-003 -->

- **WHEN** The cost of an answer cannot be known because the provider sent no token counts
- **THEN** A dash is shown in the table and in the report.
- **NEVER** $0.0000, as if the answer were free.

#### Scenario: An estimate carries a "~", a real charge does not

<!-- rule: Z2-004 -->

- **WHEN** The page or a report shows the cost of an answer
- **THEN** A cost worked out from the stored price has "~" in front; a cost told by the provider has not; both have four decimals.
- **NEVER** An estimate is shown as a real charge.

#### Scenario: Below each table stand the real waiting time and the total cost

<!-- rule: Z2-064 -->

- **WHEN** results are shown
- **THEN** Under each table are the time until the last model finished and the sum of the costs that are known.
- **NEVER** The sum of the single times shown as the round trip.

#### Scenario: Answers are shown as plain text

<!-- rule: Z2-065 -->

- **WHEN** the answers are shown
- **THEN** A good answer is shown as plain text with its line breaks; a failed one shows the error in its place.
- **NEVER** Text of a model is drawn as HTML.

#### Scenario: Verdicts come before the answers

<!-- rule: Z2-075 -->

- **WHEN** a judge round took place
- **THEN** The verdicts are shown above the answers of the models.

### Requirement: The cost is the real charge when OpenRouter tells it

Handy SHALL use the charge OpenRouter reports, and SHALL otherwise work the cost out from the tokens and the stored prices and mark it as an estimate.

#### Scenario: Real charge from OpenRouter, estimate for all others

<!-- rule: F-261 -->

- **WHEN** The cost of an answer is worked out
- **THEN** A charge reported by OpenRouter is used as it is and marked as real; otherwise the cost is the tokens times the stored prices, marked as an estimate.
- **NEVER** An estimate is shown as real, or the stored prices replace a reported charge.

#### Scenario: OpenRouter is asked for the real cost

<!-- rule: Z3-221 -->

- **WHEN** A test runs with an OpenRouter model
- **THEN** The real cost is asked for together with the answer; other servers do not get this field.
- **NEVER** The report shows only an estimate.

#### Scenario: An estimate counts input and output at their own prices

<!-- rule: Z3-241 -->

- **WHEN** The provider reports only tokens
- **THEN** Cost = input tokens times input price plus output tokens times output price, prices per million tokens, marked as an estimate.
- **NEVER** Input and output price are swapped, or the price is per thousand.

#### Scenario: Without both token counts there is no cost

<!-- rule: Z3-242 -->

- **WHEN** The provider reports no token numbers, or only one of the two
- **THEN** No cost is shown.
- **NEVER** The cost looks like 0.

#### Scenario: The cost of a Claude model is an estimate

<!-- rule: Z3-239 -->

- **WHEN** A Claude model was tested
- **THEN** Its cost is worked out from tokens and stored prices and marked as an estimate.
- **NEVER** It is shown as the real cost.

### Requirement: Prices are found by the model's name, never guessed

Handy SHALL fill in the price of a Gemini, Claude or OpenRouter model from OpenRouter's public price list when the name matches, first exactly and then by a similar spelling, and SHALL leave the price fields alone when nothing matches.

#### Scenario: An exact name wins over a similar one

<!-- rule: D-261 -->

- **WHEN** A price is looked up and an exact id exists
- **THEN** The exact one is used before any similar name.

#### Scenario: A date at the end of the name does not matter

<!-- rule: D-262 -->

- **WHEN** No exact name matches and the model's name ends with a date of eight digits, such as -20250101
- **THEN** It is matched without the date.

#### Scenario: Gemini models are found under google/

<!-- rule: K1-147 -->

- **WHEN** The price of a Gemini model is looked up over MCP or CLI
- **THEN** It is found under google/ in the price list, also when its name has a date at the end.

#### Scenario: An empty or unknown name has no price

<!-- rule: K1-148 -->

- **WHEN** The price of a provider without a model, or with a model that is not in the price list, is looked up over MCP or CLI
- **THEN** There is no price; an OpenRouter model is found by its own id.
- **NEVER** The first model of the price list is taken for an empty name.

#### Scenario: No match leaves the price fields as they are

<!-- rule: K4-149 -->

- **WHEN** The price list has no model that matches the chosen name
- **THEN** No price is filled in; the price fields keep what they held before.
- **NEVER** A price of 0 is written because the model is not in the list.

### Requirement: Judges weigh all good answers, and only those

Judge models SHALL get the user's judge prompt, the original prompt and every good answer in one message, and SHALL be asked only when there is something to judge.

#### Scenario: Without judge, judge prompt or good answer the round is left out

<!-- rule: G-406 -->

- **WHEN** No judge is ticked, the judge prompt is empty, or every model failed
- **THEN** The judge round is left out and costs nothing.

#### Scenario: One message holds the task, the prompt and all answers

<!-- rule: H6-056 -->

- **WHEN** A judge is asked, in the window, over MCP or from the command line
- **THEN** The judge prompt, the original prompt and all good answers, numbered, are in the one user message, the same text everywhere; the system message only says to be impartial, to consider every answer and to complete the task.
- **NEVER** A judge sees only the first answer, or the task stands only in the system message, which small local models ignore.

#### Scenario: Failed models are left out of the judging

<!-- rule: Z2-038 -->

- **WHEN** The judge round starts and some models failed
- **THEN** The judges get the good answers only, numbered from 1 without gaps, with the right count.
- **NEVER** An error text is judged as an answer.

#### Scenario: Each answer names its model

<!-- rule: Z2-039 -->

- **WHEN** answers are sent to a judge
- **THEN** Each one is in its own tag with number, provider and model, so the verdict can name it.

#### Scenario: A picture goes to the tested models only

<!-- rule: Z2-049 -->

- **WHEN** a picture is attached and a judge is ticked
- **THEN** The picture goes to the tested models only; the judges get text with the judge temperature and thinking.
- **NEVER** A judge without vision fails because of the picture.

#### Scenario: A failed judge round does not cost the answers

<!-- rule: Z2-050 -->

- **WHEN** the judge round fails as a whole
- **THEN** The answers of the models and their report stay; the reason is shown.
- **NEVER** Paid answers lost with the judge round.

### Requirement: Temperature and thinking are set apart for models and judges

The user SHALL be able to set temperature and thinking for the tested models and for the judges separately, and each choice SHALL reach the provider in the form that provider understands.

#### Scenario: Both start at 0.30 and thinking Auto

<!-- rule: H6-058 -->

- **WHEN** The page is opened, or a test is started from the command line or over MCP without these values
- **THEN** The temperature is 0.30 and thinking is Auto, set separately for models and judges.

#### Scenario: The temperature goes from 0 to 1 in steps of 0.05

<!-- rule: Z2-073 -->

- **WHEN** the temperature slider is moved
- **THEN** It goes from 0 to 1 in steps of 0.05.
- **NEVER** A value a provider refuses.

#### Scenario: The judges have a temperature of their own

<!-- rule: K1-094 -->

- **WHEN** The temperature in the Judge row is moved
- **THEN** It goes from 0 to 1 in steps of 0.05 and changes only the judges; the models keep their own value.

#### Scenario: The judges' values stand beside their controls

<!-- rule: K1-095 -->

- **WHEN** The Judge row is shown
- **THEN** The temperature stands beside the slider with two decimals, the same number as in the report, and thinking offers Auto, On and Off.

#### Scenario: Thinking for the judges does not change the models

<!-- rule: Z2-009 -->

- **WHEN** Thinking is set in the Judge row
- **THEN** It applies to the judges only; the models keep their own choice.
- **NEVER** The judge setting changes how the tested models answer.

#### Scenario: Auto leaves thinking to the model

<!-- rule: Z2-008 -->

- **WHEN** Thinking is Auto (the default), On or Off for the models
- **THEN** Auto sends nothing about thinking, so the model decides; On asks for it; Off asks for none (for Claude models Off is the same as Auto: nothing is sent).
- **NEVER** Auto sent as Off.

#### Scenario: On and Off are sent in the form the server knows

<!-- rule: H6-061 -->

- **WHEN** Thinking is switched on or off for a test with OpenRouter or another OpenAI-type server
- **THEN** OpenRouter gets "reasoning.enabled" with that value; FastFlowLM, LM Studio and other servers get "think" with that value; with Auto neither is sent.
- **NEVER** Thinking stays on and changes cost and time, or an unknown field makes a server refuse the request.

#### Scenario: OpenAI-type servers get the chosen temperature

<!-- rule: Z3-220 -->

- **WHEN** A test runs with an OpenAI-type provider
- **THEN** The chosen temperature and the chosen model are sent and the answer is asked in one piece.
- **NEVER** All models run with their own temperature.

### Requirement: Claude models are asked in the form their generation accepts

Claude models from 4.6 on and older ones take different parameters. Handy SHALL tell them apart by the two version numbers in the name and SHALL send each only what it accepts, so that a test does not fail with HTTP 400 because of a parameter.

#### Scenario: The temperature depends on the generation

<!-- rule: H6-062 -->

- **WHEN** A Claude model with both version numbers in its name, such as claude-haiku-4-5, is tested
- **THEN** From 4.6 on no temperature is sent, as those models refuse it; older ones get it, and with thinking on it is 1.
- **NEVER** A test fails with HTTP 400 because of a parameter.

#### Scenario: From 4.6 on thinking is "adaptive"

<!-- rule: Z3-235 -->

- **WHEN** A Claude model from 4.6 on is tested
- **THEN** Thinking is sent as "adaptive", and only when it is switched on; the temperature is never sent.
- **NEVER** The request is refused with 400.

#### Scenario: Models named "fable" are asked in the new form

<!-- rule: Z3-215 -->

- **WHEN** A Claude model with "fable" in its name is tested
- **THEN** It is asked with the new thinking form and without a temperature.
- **NEVER** The request is refused with 400.

#### Scenario: A name without a readable version counts as current

<!-- rule: Z3-217 -->

- **WHEN** A Claude model name has no version that can be read
- **THEN** It is treated as a current model.

#### Scenario: Older models think with a budget of 1024 tokens

<!-- rule: Z3-236 -->

- **WHEN** A Claude model whose name gives a version up to 4-5, such as claude-haiku-4-5, is tested with thinking on
- **THEN** A budget of 1024 tokens is sent and the temperature is set to 1, as this form needs.
- **NEVER** The request is refused.

#### Scenario: Older models without thinking get the chosen temperature

<!-- rule: Z3-237 -->

- **WHEN** A Claude model whose name gives a version up to 4-5, such as claude-haiku-4-5, is tested without thinking
- **THEN** The chosen temperature is sent.

#### Scenario: The system prompt has its own field

<!-- rule: Z3-234 -->

- **WHEN** A test with a Claude model has a system prompt
- **THEN** It is sent in the "system" field; an empty one is left out.
- **NEVER** It is sent as a message of the user.

#### Scenario: Only the text of an answer is shown

<!-- rule: Z3-238 -->

- **WHEN** A Claude answer has several parts (thinking, text)
- **THEN** All text parts are joined in order; other parts are left out.
- **NEVER** The thinking is shown as the answer, or only the first part.

### Requirement: Other providers get complete and correct requests

OpenAI-type servers and Gemini SHALL get the prompt, the system prompt and the key in the form they expect, and nothing that is empty.

#### Scenario: An empty system prompt is not sent

<!-- rule: Z3-218 -->

- **WHEN** A test has an empty system prompt
- **THEN** No system message is sent.
- **NEVER** An empty system message changes the answer or is refused.

#### Scenario: Gemini gets the system prompt as an instruction of its own

<!-- rule: K1-128 -->

- **WHEN** A test with a Gemini model has a system prompt
- **THEN** It is sent as system instruction, apart from the user's prompt; an empty one is left out.

#### Scenario: A server without a key gets no key header

<!-- rule: Z3-224 -->

- **WHEN** An OpenAI-type server is tested
- **THEN** A stored key is sent as Bearer without spaces around it; without a key no Authorization header is sent.

#### Scenario: Requests carry the name "Handy"

<!-- rule: Z3-225 -->

- **WHEN** A test request goes to OpenRouter or another OpenAI-type server
- **THEN** It carries the title "Handy", under which OpenRouter lists the use.

### Requirement: A picture can be tested along with the prompt

The user SHALL be able to attach one picture, and every tested model SHALL get it together with the prompt or be marked as failed; it SHALL never be left out silently.

#### Scenario: A picture is added by a click on the box

<!-- rule: K1-093 -->

- **WHEN** No picture is attached to a model test
- **THEN** A click on the box opens a file window, and one picture is taken from it.
- **NEVER** A dropped file opens in place of the app.

#### Scenario: A file that is not a picture is not taken

<!-- rule: G-408 -->

- **WHEN** A file that is not a picture is picked for the picture box
- **THEN** It is not taken.

#### Scenario: Pictures over 4 MB are refused with a message

<!-- rule: G-409 -->

- **WHEN** a picture over 4 MB is added
- **THEN** A message gives the limit and nothing is added.

#### Scenario: A removed picture can be chosen again

<!-- rule: Z2-071 -->

- **WHEN** a picture was removed and the same file is chosen again
- **THEN** It is attached again.
- **NEVER** The second choice does nothing.

#### Scenario: Remove takes the picture out of the next test

<!-- rule: Z2-072 -->

- **WHEN** Remove is pressed on the attached picture
- **THEN** The next test runs without a picture and the prompt counts as unsaved.

#### Scenario: Adding a picture does not change the saved prompt

<!-- rule: Z2-055 -->

- **WHEN** A picture is added while a saved prompt is loaded
- **THEN** It is attached and the prompt counts as unsaved; the saved prompt keeps what it had.

#### Scenario: OpenAI-type servers get text and picture together

<!-- rule: Z3-219 -->

- **WHEN** A picture is added to a test with an OpenAI-type provider
- **THEN** Text and picture are sent together in one user message, the picture as image_url.
- **NEVER** The picture is left out without a word.

#### Scenario: Claude gets the picture with its file type

<!-- rule: Z3-232 -->

- **WHEN** A picture is added to a test with a Claude model
- **THEN** It is sent as base64 with its own file type.

#### Scenario: Gemini gets the picture after the prompt

<!-- rule: K1-127 -->

- **WHEN** A picture is added to a test with a Gemini model
- **THEN** It is sent after the prompt in the same message, with its own file type; the chosen temperature is sent too.
- **NEVER** Gemini answers without having seen the picture.

#### Scenario: An unreadable picture makes the model fail

<!-- rule: Z3-231 -->

- **WHEN** A picture that cannot be read is sent to a Claude or Gemini model
- **THEN** The row fails with a text about the picture.
- **NEVER** The model answers without having seen the picture.

### Requirement: The report tells the whole test on one page

Every finished test SHALL give a Markdown report with the prompt, the figures, the settings and all answers. The window, MCP and the command line SHALL build it in the same form.

#### Scenario: The report holds everything needed to read the test

<!-- rule: H6-057 -->

- **WHEN** A report is made in the window, by MCP or by CLI
- **THEN** It has the prompt, a table with tokens, cost and time for each model, temperature and thinking, the judge panel if there was one, and all answers; a failed model is marked FAILED with its error.

#### Scenario: The question comes first, the answers last

<!-- rule: Z4-234 -->

- **WHEN** A model test runs over MCP or the command line and its report is made
- **THEN** It opens with the time, then the prompt in a code block, then the summary; the answers come last.
- **NEVER** The report does not say what was asked.

#### Scenario: The summary has one row per model with five columns

<!-- rule: Z4-230 -->

- **WHEN** A report is made
- **THEN** The summary table has the columns model, input tokens, output tokens, cost and time in this order, with one row for each model.
- **NEVER** The columns differ between the window, MCP and the command line.

#### Scenario: A failed model stays in the table, marked FAILED

<!-- rule: Z4-231 -->

- **WHEN** A report is made and one model gave an error
- **THEN** Its row stays in the summary table and is marked "— FAILED".
- **NEVER** The failed model is missing, or looks like one that gave an empty answer.

#### Scenario: Each model has a heading with its full answer

<!-- rule: Z4-232 -->

- **WHEN** A report lists the answers
- **THEN** Each model has a heading with provider and model, and under it its answer unchanged or its error, in the same order as in the summary table.
- **NEVER** An answer is shortened or stands under another model.

#### Scenario: A failed model shows its error in place of an answer

<!-- rule: Z4-233 -->

- **WHEN** A report lists the answers and a model failed
- **THEN** "**Error:**" and the reason stand in place of its answer, or "unknown" when there is no reason.
- **NEVER** An empty answer looks like a silent model.

#### Scenario: A judge round has its own part before the answers

<!-- rule: Z2-045 -->

- **WHEN** A report is made after a judge round
- **THEN** A "Judge Panel" with the judge prompt as a quote, a table, time and cost, the settings and the verdicts stands between the summary and the answers; without a judge round the part is missing.
- **NEVER** An empty judge part.

#### Scenario: The judges' time and cost are counted apart

<!-- rule: K1-092 -->

- **WHEN** A judge round took place and the report is made
- **THEN** The judge part has its own longest time and its own total cost in dollars with four decimals, apart from those of the tested models.
- **NEVER** The price of the judges is hidden in the sum of the models.

#### Scenario: Every line of the judge prompt is quoted

<!-- rule: Z4-238 -->

- **WHEN** A judge prompt with several lines is put into a report
- **THEN** Every line is quoted.
- **NEVER** From the second line on it reads as part of the report.

#### Scenario: The report names temperature and thinking

<!-- rule: Z4-236 -->

- **WHEN** A model test runs over MCP or the command line and its report is made
- **THEN** It names temperature and thinking of the models, and of the judges when there was a judge round.
- **NEVER** A result that nobody can repeat.

#### Scenario: MCP and command line always write 12,345

<!-- rule: Z4-227 -->

- **WHEN** A model test runs over MCP or the command line and the report names a token count of 1000 or more
- **THEN** The thousands are separated by commas (12,345); the window uses the separator of the system's language.

#### Scenario: The heading keeps the time of the test

<!-- rule: Z2-048 -->

- **WHEN** the report is looked at or saved later
- **THEN** Its heading has the time the models finished.
- **NEVER** The time of saving.

#### Scenario: Over MCP and the command line the time is that of this PC

<!-- rule: K3-172 -->

- **WHEN** A model test over MCP or CLI is done
- **THEN** The report carries the local date and time of this PC.

#### Scenario: Without a judge the report does not mention one

<!-- rule: K3-173 -->

- **WHEN** No judge was asked (none named, no judge prompt, or no good answer)
- **THEN** The report has no judge part and says nothing about a judge prompt.
- **NEVER** A report that shows a judge prompt without a verdict.

#### Scenario: Without a result there is no report

<!-- rule: Z2-043 -->

- **WHEN** there is no result yet
- **THEN** There is no report to copy or to save.

#### Scenario: The report can be selected but not edited

<!-- rule: Z2-076 -->

- **WHEN** the report is shown
- **THEN** It can be selected but not edited.

### Requirement: The report is saved where the user wants it

Save as SHALL propose a telling file name and Save SHALL write to the same file again; Handy SHALL remember a file only after it was really written.

#### Scenario: Save as proposes the Downloads folder

<!-- rule: Z2-061 -->

- **WHEN** Save as opens
- **THEN** It proposes the Downloads folder; when that is unknown only the file name is proposed and the window opens all the same.

#### Scenario: With a preset the file is named after it

<!-- rule: Z2-058 -->

- **WHEN** Save as is pressed while a preset is chosen
- **THEN** The suggested name starts with the first two words of the preset's name, or with "preset" when no Latin letter or digit is in it.

#### Scenario: Without a preset the file is named after the prompt

<!-- rule: Z2-059 -->

- **WHEN** Save as is pressed without a preset
- **THEN** The suggested name is "custom", the first two words of the prompt and the time; the words are left out when the prompt has no Latin letters or digits.
- **NEVER** "custom--" or an empty name.

#### Scenario: A suggested name has only safe characters

<!-- rule: Z2-056 -->

- **WHEN** a name for the report file is made from a preset or a prompt
- **THEN** It uses the first two words in lower case, only a-z and 0-9, joined by "-", at most 40 characters.
- **NEVER** A character Windows does not allow in a file name.

#### Scenario: A second report of the day gets a name of its own

<!-- rule: Z2-057 -->

- **WHEN** a report file is saved twice in a day
- **THEN** The suggested name ends with local date and time to the second (YYYYMMDD-HHMMSS), so the two differ.
- **NEVER** The second Save as suggests the name of the first.

#### Scenario: Closing the window without a choice changes nothing

<!-- rule: Z2-062 -->

- **WHEN** the Save as window is closed without a choice
- **THEN** Nothing is written and the remembered path stays.

#### Scenario: Save writes to the same file next time

<!-- rule: G-401 -->

- **WHEN** A report was saved to a file
- **THEN** Save writes to the same file next time, also after a restart or an update of Handy.

#### Scenario: Save replaces the file without asking

<!-- rule: Z2-063 -->

- **WHEN** Save is pressed after an earlier Save as
- **THEN** The shown report replaces the content of that file without a question.

#### Scenario: Before the first Save as, Save is off

<!-- rule: G-411 -->

- **WHEN** no report was saved yet
- **THEN** Save is off and its hint says to use Save as.

#### Scenario: A file that could not be written is not remembered

<!-- rule: Z2-060 -->

- **WHEN** the report cannot be written (read-only folder, missing drive)
- **THEN** The reason is shown and the path is not remembered for Save.
- **NEVER** Save points to a file that never was written.

### Requirement: Prompts can be kept in a library

Model prompts and judge prompts SHALL be kept in two lists that are stored at once; loading, editing or deleting one SHALL never change another or empty what the user has typed.

#### Scenario: Save adds the prompt as typed

<!-- rule: Z2-018 -->

- **WHEN** Save is pressed next to the model prompt and a name is given
- **THEN** A new library prompt has the text as typed and the attached picture; the prompts already saved stay.
- **NEVER** An existing prompt is overwritten.

#### Scenario: A judge prompt goes to the judge prompts

<!-- rule: Z2-019 -->

- **WHEN** Save is pressed next to the judge prompt and a name is given
- **THEN** The text is added to the judge prompts, not to the model prompts.

#### Scenario: The attached picture is saved with the prompt

<!-- rule: Z2-017 -->

- **WHEN** a prompt is saved while a picture is attached
- **THEN** The picture and its file name are saved with the prompt; without a known name it is called "image".

#### Scenario: The library is stored at once

<!-- rule: Z2-016 -->

- **WHEN** a prompt or a preset is saved or deleted
- **THEN** The library is stored in the settings at once and is there after a restart.
- **NEVER** A Save button elsewhere is needed.

#### Scenario: Two prompts may have the same name

<!-- rule: Z2-015 -->

- **WHEN** two prompts are saved under the same name
- **THEN** Both are kept with different ids and can be picked and deleted one by one.
- **NEVER** Deleting one deletes the other.

#### Scenario: Without text there is nothing to save

<!-- rule: K5-156 -->

- **WHEN** A prompt field has no text, also with a picture attached, or for a preset both prompts are empty
- **THEN** Save cannot be pressed; with a text (for a preset one filled prompt is enough) it opens the field for the name.
- **NEVER** Empty prompts fill the library.

#### Scenario: A prompt needs a name

<!-- rule: G-413 -->

- **WHEN** a prompt is saved without a name
- **THEN** Nothing is saved and the name field stays open.

#### Scenario: Escape closes the name field without saving

<!-- rule: G-414 -->

- **WHEN** Escape is pressed in the name field
- **THEN** The field closes and nothing is saved.

#### Scenario: Loading a prompt brings its own picture

<!-- rule: Z2-024 -->

- **WHEN** a saved model prompt is loaded
- **THEN** Its picture is attached; if it has none, the picture that was attached is removed.
- **NEVER** The picture of the former prompt is sent with the new one.

#### Scenario: Loading a judge prompt leaves the model prompt alone

<!-- rule: Z2-025 -->

- **WHEN** a saved judge prompt is loaded
- **THEN** The judge field shows its text; the model prompt and the picture stay.

#### Scenario: An unknown entry does not empty the fields

<!-- rule: Z2-028 -->

- **WHEN** a picker reports a prompt or preset that does not exist (nothing chosen)
- **THEN** The fields keep their texts.
- **NEVER** The typed prompt is emptied.

#### Scenario: The picker shows which prompts have a picture

<!-- rule: Z2-069 -->

- **WHEN** a saved model prompt has a picture
- **THEN** The picker shows a picture sign and the file name after the prompt's name.

#### Scenario: Editing a loaded prompt leaves the saved one unchanged

<!-- rule: G-404 -->

- **WHEN** A loaded prompt is edited
- **THEN** Its picker and the preset picker show nothing chosen; the saved prompt is unchanged, and saving adds a new one.

#### Scenario: Deleting a prompt leaves the presets alone

<!-- rule: Z2-032 -->

- **WHEN** the bin next to a chosen model prompt is pressed
- **THEN** Only this prompt is deleted, at once and without a question; presets that used it stay.
- **NEVER** A preset disappears with its prompt.

#### Scenario: The text of a deleted prompt stays in the field

<!-- rule: Z2-033 -->

- **WHEN** the loaded model prompt was deleted
- **THEN** Its text and picture stay in the fields as an unsaved prompt.
- **NEVER** The field is emptied.

#### Scenario: Deleting a judge prompt keeps its text in the field

<!-- rule: Z2-034 -->

- **WHEN** the bin next to a chosen judge prompt is pressed
- **THEN** Only this judge prompt is deleted; its text stays in the field as an unsaved prompt.

### Requirement: A preset keeps a model prompt and a judge prompt together

A preset SHALL bring back both prompts with one choice, SHALL use the library prompts it points to, and SHALL go on working when they are deleted.

#### Scenario: A preset loads its prompt with the picture

<!-- rule: Z2-029 -->

- **WHEN** a preset is picked and its library prompt still exists
- **THEN** That prompt with its picture is loaded and shown as chosen in the prompt picker.

#### Scenario: A preset uses the library prompt already loaded

<!-- rule: Z2-020 -->

- **WHEN** a preset is saved while an unchanged library prompt is loaded
- **THEN** The preset points to that prompt.
- **NEVER** A second copy of the same prompt appears in the list.

#### Scenario: A prompt that is not in the library is stored with the preset

<!-- rule: G-403 -->

- **WHEN** A preset is saved with a prompt that is not in the library
- **THEN** The prompt is added to the library too, under the name of the preset.

#### Scenario: A preset may have only one of the two prompts

<!-- rule: Z2-021 -->

- **WHEN** a preset is saved with only one of the two prompts filled in
- **THEN** Only the filled one is added to the library; the preset is saved without the other.
- **NEVER** An empty prompt in the pickers.

#### Scenario: A preset works on after its prompt was deleted

<!-- rule: Z2-022 -->

- **WHEN** A preset is saved
- **THEN** The texts of both prompts are stored in the preset too, so that it still works after a prompt was deleted; the picture is kept only with the library prompt.

#### Scenario: A preset without a judge prompt empties that field

<!-- rule: Z2-031 -->

- **WHEN** a preset is picked whose judge prompt was deleted, or that has none
- **THEN** The text kept in the preset is loaded; if there is none the judge field is emptied.
- **NEVER** The judge prompt of the former preset stays.

#### Scenario: A saved preset is shown as chosen

<!-- rule: Z2-023 -->

- **WHEN** a preset was saved
- **THEN** The preset and its two prompts are shown as chosen.

#### Scenario: Choosing another model prompt ends the preset

<!-- rule: Z2-026 -->

- **WHEN** a model prompt is picked while a preset is chosen
- **THEN** The prompt is loaded, no preset is shown as chosen, and the judge prompt stays.
- **NEVER** The picker names a preset whose prompt is not the one in the field.

#### Scenario: Choosing another judge prompt ends the preset

<!-- rule: Z2-027 -->

- **WHEN** a judge prompt is picked while a preset is chosen
- **THEN** The judge prompt is loaded, no preset is shown as chosen, and the model prompt stays.

#### Scenario: Deleting a preset keeps its prompts

<!-- rule: Z2-035 -->

- **WHEN** the bin next to a chosen preset is pressed
- **THEN** Only the preset is deleted; its two prompts stay in the library and in the fields.
- **NEVER** The prompts of a preset are deleted with it.

### Requirement: Presets work over MCP and the command line too

A test started over MCP or the command line SHALL be able to name a saved preset and SHALL NOT send anything when that preset does not exist.

#### Scenario: A preset is found by id or name

<!-- rule: K3-171 -->

- **WHEN** A model test over MCP or the command line names a preset
- **THEN** It is found by its id, or by its name; for the letters A to Z it does not matter whether they are small or capital.

#### Scenario: An unknown preset stops the test before anything is sent

<!-- rule: D-409 -->

- **WHEN** A model test names a preset that does not exist
- **THEN** An error is returned and nothing is sent to a provider.

#### Scenario: A preset whose prompt was deleted uses its own copy

<!-- rule: D-410 -->

- **WHEN** A preset points to a library prompt that was deleted, or was saved before there was a library
- **THEN** The text kept in the preset is used.
- **NEVER** An empty prompt is sent.
