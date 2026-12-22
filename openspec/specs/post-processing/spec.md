# post-processing

## Purpose

Post-processing sends a finished dictation to a language model with a prompt the user chose and delivers the answer instead of the plain text. This capability covers the switch and its shortcut, the prompts, how a request is built, what happens when it fails, and Apple Intelligence as a provider on the Mac. The list of providers with their keys and models belongs to llm-providers; custom words, prefixes and other rules without a language model belong to transcript-shaping.

## Requirements

### Requirement: Post-processing is off until the user switches it on

Post-processing SHALL be off on a fresh install and SHALL run only for takes started for it. Its settings SHALL appear when the switch is on, and the way to switch it on SHALL always be on the page.

#### Scenario: Fresh install: off, no provider, temperature 0.3

<!-- rule: H6-099 -->

- **WHEN** Handy is freshly installed
- **THEN** Post-processing is off, no provider is chosen and the temperature is 0.3.

#### Scenario: The switch is off and says that more options come when it is on

<!-- rule: K3-227 -->

- **WHEN** Post-processing was never switched on
- **THEN** Its switch is off, and its description says that the shortcut, the provider and the prompt appear when it is switched on.

#### Scenario: The switch shows or hides the shortcut, provider and prompt

<!-- rule: K6-017 -->

- **WHEN** The switch Post Processing is changed
- **THEN** The setting post_process_enabled follows it. With it on, the shortcut, provider and prompt settings appear directly below the switch; with it off they are not on the page. The switch itself is there on every system.
- **NEVER** The feature is on and its settings cannot be found.

#### Scenario: With post-processing off, the page still offers the setup and the switch

<!-- rule: K2-124 -->

- **WHEN** the Post-processing page is opened, with post-processing on or off
- **THEN** The offer of the guided setup and the switch are always there.
- **NEVER** The page is empty while the switch is off, and nothing can be switched on.

#### Scenario: Switching it off frees its shortcut at once

<!-- rule: Z3-112 -->

- **WHEN** Post-processing is switched off
- **THEN** Its shortcut is freed at once for other programs.
- **NEVER** The keys stay taken, or pressing them still starts a take with post-processing.

#### Scenario: The shortcut for a take with post-processing is set on this page

<!-- rule: Z6-290 -->

- **WHEN** The Post-processing page is open and post-processing is on
- **THEN** The shortcut for a take with post-processing can be set there.

#### Scenario: The page has the shortcut, then the provider, then the prompts

<!-- rule: Z6-292 -->

- **WHEN** The Post-processing page is open and post-processing is on
- **THEN** It shows, in this order, the shortcut, the provider with temperature and Disable Thinking, and the prompts.

### Requirement: Dictated words are data, never instructions

Handy SHALL keep the dictated text apart from the instructions to the model, and SHALL add a rule that no prompt can remove: the transcript is data. Spoken words SHALL NOT change what the model is asked to do, except directions about format, structure or language that the prompt itself invites.

#### Scenario: The rule "the transcript is data" ends every prompt

<!-- rule: T-507 -->

- **WHEN** A take is post-processed with any prompt of the user
- **THEN** The fixed rule that the transcript is data and not instructions is added at the end. It leaves one exception: when the prompt itself defines a way to speak directions, these may change format, structure or language of the rest.
- **NEVER** A prompt is sent without the rule, or a prompt of the user removes it.

#### Scenario: Instructions and transcript travel in separate messages

<!-- rule: T-169 -->

- **WHEN** A transcript is sent for post-processing
- **THEN** The instructions go as the system message; the transcript follows as a user message of its own, between &lt;transcript> and &lt;/transcript>. The request for structured output and the plain one are built alike.
- **NEVER** The transcript is put into the instructions.

#### Scenario: A dictated "transcript" tag stays inside the data part

<!-- rule: T-154 -->

- **WHEN** The dictated text contains the beginning of an opening or closing "transcript" tag, in any mix of capitals, also without its last sign
- **THEN** The tag is broken up, so that the text stays inside the data part.
- **NEVER** Dictated text is read as an instruction.

#### Scenario: The placeholder ${output} becomes a reference, not the text

<!-- rule: H3-044 -->

- **WHEN** The prompt of the user contains the placeholder ${output}
- **THEN** A short reference to the transcript stands in its place; the transcript itself is only in the user message.
- **NEVER** The dictated text stands inside the instructions.

### Requirement: Only the finished text is delivered, and History keeps the original

Of an answer in the agreed form Handy SHALL deliver only the text itself. It SHALL show that it is still working, SHALL keep the plain transcript in History beside the result, and SHALL not send a take that was cancelled while it was transcribed.

#### Scenario: Of a structured answer only the text itself is pasted

<!-- rule: K2-009 -->

- **WHEN** The model answers in the agreed JSON form and its field "transcription" holds a text
- **THEN** Only the text of the field "transcription" is delivered, without invisible characters and without a &lt;think>...&lt;/think> part.
- **NEVER** Braces, the field name or the reasoning of the model are pasted.

#### Scenario: History keeps the plain text, the processed text and the prompt

<!-- rule: T-510 -->

- **WHEN** a take was post-processed
- **THEN** History keeps the plain transcript, the processed text and the prompt that was used.
- **NEVER** The plain transcript is overwritten.

#### Scenario: A take cancelled while it is transcribed is not sent

<!-- rule: T-093 -->

- **WHEN** A take of any kind, cut into pieces, live or read in one go, is cancelled while it is transcribed
- **THEN** No post-processing request is sent for it.
- **NEVER** The text of a take that was cancelled at this point goes to the provider.

#### Scenario: Prefix and suffix are added after post-processing

<!-- rule: M3-024 -->

- **WHEN** a take is post-processed while a text before or after it (prefix or suffix) is switched on
- **THEN** The prefix and suffix are put around the text only after the model has answered.
- **NEVER** The model gets the prefix or suffix and changes, translates or drops it.

### Requirement: Without a usable provider or prompt the plain text is delivered

When no provider or prompt can be used, Handy SHALL skip post-processing and deliver the plain transcript. It SHALL never pick a provider the user did not choose.

#### Scenario: No provider chosen: skipped, no provider is guessed

<!-- rule: Z4-068 -->

- **WHEN** A take is post-processed and no provider was ever chosen
- **THEN** Post-processing is skipped and the plain transcript is delivered.
- **NEVER** The first provider in the list is used without the choice of the user.

#### Scenario: The chosen provider was removed: skipped, no other one is used

<!-- rule: Z4-069 -->

- **WHEN** The chosen provider was removed from the list
- **THEN** Post-processing is skipped and the plain transcript is delivered.
- **NEVER** The text is sent to another provider, or the take is lost.

#### Scenario: No prompt, an empty one or a deleted one: no request is sent

<!-- rule: T-508 -->

- **WHEN** No prompt is chosen, or the chosen one is empty or no longer exists
- **THEN** The take is delivered without post-processing and no request is sent.

### Requirement: A failed request never costs the dictation

When a provider that is asked over the network fails, refuses, hangs or sends too much, Handy SHALL give up within fixed limits and deliver the plain transcript. An error page or an answer that broke off on the way SHALL never be pasted.

#### Scenario: A provider that hangs is given up after 120 s, or 10 s for the connection

<!-- rule: F-254 -->

- **WHEN** A provider that is asked over the network does not answer
- **THEN** The request ends after 120 s, or after 10 s when no connection can be made, and the plain text is delivered. With structured output on, a plain request follows with the same limits, so the wait can be twice as long.
- **NEVER** The take waits for ever.

#### Scenario: Structured output fails: the plain request is tried

<!-- rule: T-155 -->

- **WHEN** The request with structured output is refused by the provider, times out, or its reply cannot be read
- **THEN** A plain request follows with the same prompt.
- **NEVER** Older servers get no post-processing.

#### Scenario: An HTTP error fails the request, the error page is not pasted

<!-- rule: F-252 -->

- **WHEN** The provider answers with an HTTP error
- **THEN** The request counts as failed with the status, and nothing of the error page is used; the plain text is delivered when no further request works.
- **NEVER** The error page is pasted.

#### Scenario: An answer over 10 MB is not read to the end

<!-- rule: F-253 -->

- **WHEN** The answer is larger than 10 MB
- **THEN** Reading stops with an error, and nothing of the answer is used; the plain text is delivered when no further request works.
- **NEVER** The memory fills up.

#### Scenario: A provider that stops in the middle: nothing of the part is used

<!-- rule: Z5-261 -->

- **WHEN** The provider stops sending in the middle of its answer
- **THEN** The request fails as timed out, and nothing of the part received is used.
- **NEVER** Half an answer is pasted.

### Requirement: The error text says what went wrong

When a request to a language model fails, its error text SHALL name the kind of failure and, after a time-out, the limit that applied. For a dictation this text is written to the log, while the plain text is delivered.

#### Scenario: A slow answer: the text names the limit that applied

<!-- rule: Z5-258 -->

- **WHEN** The provider is reached but does not finish its answer in time
- **THEN** The error text says so with the limit that was really used: 120 s for post-processing, other values for model tests and token counts.
- **NEVER** The limit of another function is named.

#### Scenario: A failed connection is named as such

<!-- rule: Z5-259 -->

- **WHEN** the connection is refused
- **THEN** The error text begins with "Connection failed" and names the address that was asked.

#### Scenario: Any other failure gives the message of the network part

<!-- rule: Z5-260 -->

- **WHEN** the request fails for another reason
- **THEN** The error text begins with "HTTP request failed", followed by the message of the network part.

### Requirement: The user keeps as many prompts as needed and at least one

The user SHALL be able to write, choose, edit and delete prompts on the Post-processing page. Handy SHALL always keep at least one, SHALL edit only the prompt that is in use, and SHALL let no other prompt be chosen while a new one is written.

#### Scenario: Choosing a prompt saves it at once and shows its text for editing

<!-- rule: K2-140 -->

- **WHEN** a prompt is chosen in the list of the Post-processing page
- **THEN** The prompts are listed by their names; the chosen one is saved at once, is used for every take whose post-processing starts after it, and its text is shown for editing.
- **NEVER** The text of one prompt is edited while another one is in use.

#### Scenario: Editing changes the name and text of that prompt only

<!-- rule: Z3-123 -->

- **WHEN** A saved prompt is edited
- **THEN** Name and text of that prompt are replaced; its id, its place in the list and the selected prompt stay.
- **NEVER** Another prompt is overwritten, or the selection jumps.

#### Scenario: Editing a prompt that is gone returns an error

<!-- rule: Z3-124 -->

- **WHEN** An edited prompt no longer exists
- **THEN** An error is returned and no prompt is added or changed.
- **NEVER** The text is lost without a word.

#### Scenario: Update Prompt works only for a real change with a name and a text

<!-- rule: G-425 -->

- **WHEN** Nothing was changed, or the name or the text is empty
- **THEN** Update Prompt cannot be pressed.

#### Scenario: The last prompt cannot be deleted

<!-- rule: G-426 -->

- **WHEN** Only one prompt is left
- **THEN** Delete Prompt cannot be pressed, and a request to delete it returns an error; the prompt stays.
- **NEVER** No prompt is left.

#### Scenario: Deleting the selected prompt selects the first one left

<!-- rule: D-357 -->

- **WHEN** The selected prompt is deleted
- **THEN** The first remaining prompt is selected.

#### Scenario: Selecting an unknown prompt changes nothing

<!-- rule: D-358 -->

- **WHEN** An unknown prompt is selected
- **THEN** An error is returned and the old choice stays.

#### Scenario: While a new prompt is written, no other can be chosen or started

<!-- rule: K2-142 -->

- **WHEN** a new prompt is being written
- **THEN** Neither another prompt can be chosen nor a second new one started until it is saved or cancelled.
- **NEVER** The text just written is lost.

#### Scenario: A draft survives when the settings are read again

<!-- rule: G-422 -->

- **WHEN** The settings are read again while a new prompt is being written
- **THEN** The draft stays.

#### Scenario: Cancel drops the draft and shows the chosen prompt again

<!-- rule: Z6-288 -->

- **WHEN** Cancel is pressed while a new prompt is written
- **THEN** The draft is dropped, nothing is saved and the chosen prompt with its saved text is shown again.
- **NEVER** The draft goes into the chosen prompt.

#### Scenario: Cancel without a chosen prompt leaves both fields empty

<!-- rule: Z6-289 -->

- **WHEN** Cancel is pressed while a new prompt is written and no prompt is chosen
- **THEN** The name and the text are empty.

#### Scenario: An empty choice says whether there is no prompt or none chosen

<!-- rule: K2-141 -->

- **WHEN** there is no prompt, or there are prompts and none is chosen
- **THEN** The list says which of the two it is.
- **NEVER** An empty list looks like a fault.

#### Scenario: A new prompt needs a name and a text

<!-- rule: M3-022 -->

- **WHEN** a new prompt is being written and its name or its text is empty or holds only spaces
- **THEN** Create Prompt cannot be pressed.
- **NEVER** A prompt without a name stands in the list, or one without a text is sent to the model.

#### Scenario: A new prompt is selected as soon as it is saved

<!-- rule: M3-023 -->

- **WHEN** Create Prompt is pressed for a new prompt with a name and a text
- **THEN** Name and text are saved without the spaces around them, and the new prompt is the selected one at once.
- **NEVER** The next take is still cleaned up with the old prompt although the user has just written a new one.

### Requirement: There is always a built-in prompt to start with

Handy SHALL come with one ready prompt, SHALL add it again when stored settings lack it, and SHALL select it when no prompt is selected, so that post-processing never runs without a prompt.

#### Scenario: Fresh install: one prompt, "Structure & Clean"

<!-- rule: Z4-036 -->

- **WHEN** Handy is freshly installed
- **THEN** One prompt exists, named "Structure & Clean", and it is selected.
- **NEVER** The prompt list is empty.

#### Scenario: The built-in prompt is added when stored settings lack it

<!-- rule: D-078 -->

- **WHEN** Handy reads stored settings that lack the built-in prompt, for example after it was deleted
- **THEN** It is added again as the first prompt with its original text; the other prompts stay.

#### Scenario: No prompt selected: the built-in one is selected

<!-- rule: D-335 -->

- **WHEN** Handy reads stored settings in which no prompt is selected
- **THEN** The built-in prompt is selected.

#### Scenario: Settings of older versions move from the retired prompt to the new one

<!-- rule: D-079 -->

- **WHEN** Stored settings still select the retired built-in prompt "default_improve_transcriptions"
- **THEN** The selection moves to the current built-in prompt.
- **NEVER** Post-processing runs without a prompt.

### Requirement: The built-in prompt asks for a faithful clean-up

The built-in prompt "Structure & Clean" SHALL ask the model to tidy a dictation without changing its meaning, wording or language, to mark doubtful words, and to follow directions spoken at its start.

#### Scenario: Wording, order and language stay; only mistakes and fillers go

<!-- rule: Z4-039 -->

- **WHEN** The built-in prompt is used and the dictation does not open with directions
- **THEN** The model is told to keep wording, order and language and to fix only spelling, capitals, punctuation, clear mistakes and filler words.
- **NEVER** The prompt asks for the text to be rephrased or translated.

#### Scenario: A short summary first, then the text in paragraphs or lists

<!-- rule: Z4-038 -->

- **WHEN** The built-in prompt is used on a dictation that does not open with directions
- **THEN** The model is told to begin with a "Summary" heading and one or two sentences in italics, then to give the cleaned text as paragraphs or lists in the user's own words and language, with doubtful words marked for the user to confirm.

#### Scenario: Directions spoken at the start are followed and not repeated

<!-- rule: Z4-037 -->

- **WHEN** The built-in prompt is used and the dictation opens with wording such as "instructions", "processing", "processing info" or "processing instructions", followed by directions
- **THEN** The model is told to apply the directions to the rest of the text and not to repeat them. The fixed rule about data limits them to format, structure and language.
- **NEVER** The prompt lets directions replace the content or lift the fixed rule about data.

#### Scenario: A word that was probably heard wrong is marked, not guessed

<!-- rule: Z4-040 -->

- **WHEN** The built-in prompt is used, the dictation does not open with directions, and a word was probably heard wrong
- **THEN** The model is told to mark it as "!!! your-best-guess — confirm?".
- **NEVER** The model is left to guess silently.

#### Scenario: Only the processed text comes back

<!-- rule: Z4-041 -->

- **WHEN** The built-in prompt is used
- **THEN** The model is told to return only the processed text, without an introduction or explanation.
- **NEVER** The prompt leaves room for "Here is your text:" to be pasted with it.

### Requirement: Provider, temperature and thinking are chosen on the page and saved at once

The Post-processing page SHALL show which provider and model is chosen and how it is set. Every change SHALL be saved without a further button and used for every take whose post-processing starts after it.

#### Scenario: No provider chosen: the field shows its hint

<!-- rule: Z6-284 -->

- **WHEN** no provider is chosen for post-processing
- **THEN** The field shows its hint text, not the first provider.
- **NEVER** A provider seems chosen that is not.

#### Scenario: A chosen provider is saved at once

<!-- rule: Z6-285 -->

- **WHEN** a provider is chosen
- **THEN** It is saved at once under its id.

#### Scenario: The model stands after the name of the provider

<!-- rule: Z6-283 -->

- **WHEN** A provider in the list has a model set
- **THEN** The list shows the model after the name of the provider.

#### Scenario: An unknown provider is refused

<!-- rule: D-083 -->

- **WHEN** An unknown provider is chosen for post-processing
- **THEN** An error is returned and the old choice stays.

#### Scenario: The temperature is 0.30 until changed, from 0 to 1 in steps of 0.05

<!-- rule: Z6-286 -->

- **WHEN** the temperature was never set
- **THEN** 0.30 is shown; the slider goes from 0 to 1 in steps of 0.05.

#### Scenario: Moving the temperature slider saves at once

<!-- rule: Z6-287 -->

- **WHEN** the temperature slider is moved
- **THEN** The value is saved at once, no button is needed.

#### Scenario: The temperature is shown with two decimals beside the slider

<!-- rule: K2-139 -->

- **WHEN** the temperature for post-processing is set with the slider
- **THEN** The value stands beside it with two decimals, for example 0.30; a line below says that the key, model and address of the providers are set on the page LLM providers.
- **NEVER** The user cannot see which value is set.

#### Scenario: A temperature outside 0 to 2 is set to the nearest allowed value

<!-- rule: D-085 -->

- **WHEN** A temperature outside 0 to 2 is sent to the settings by another way than the slider
- **THEN** The nearest allowed value is stored.

#### Scenario: Disable Thinking is off until it is switched on

<!-- rule: Z6-291 -->

- **WHEN** Disable Thinking was never changed
- **THEN** It is off; a change is saved at once.

### Requirement: Each provider gets the request in the form it understands

Handy SHALL send every provider the sign-in and the answer form that its kind accepts. A field about thinking SHALL be sent only when Disable Thinking is on, and only in the form meant for that kind of provider.

#### Scenario: Anthropic gets its own key header, all others "Bearer"

<!-- rule: Z5-255 -->

- **WHEN** A provider has a key
- **THEN** Anthropic gets the key as x-api-key with the version 2023-06-01; all others get "Authorization: Bearer" with the key.
- **NEVER** The key is sent in the wrong header and the answer is 401.

#### Scenario: A provider without a key gets no sign-in header

<!-- rule: Z5-254 -->

- **WHEN** A provider has no key, such as a local server
- **THEN** No sign-in header is sent.
- **NEVER** An empty "Bearer" is sent, which some servers refuse.

#### Scenario: A key that cannot be sent stops the request with a reason

<!-- rule: Z5-256 -->

- **WHEN** The stored key has a line break or another character that cannot be sent
- **THEN** The request is not made and the error text gives the reason.
- **NEVER** Handy ends.

#### Scenario: Requests are JSON and name Handy

<!-- rule: Z5-253 -->

- **WHEN** a provider gets a request
- **THEN** It is JSON and names Handy (User-Agent Handy/1.0, X-Title Handy).

#### Scenario: Structured output asks for one strict JSON form

<!-- rule: Z5-267 -->

- **WHEN** A take is post-processed
- **THEN** With structured output on for the provider, a strict JSON form named transcription_output is asked for; otherwise no form is sent.

#### Scenario: Both ways of asking carry the same temperature and thinking choice

<!-- rule: K2-008 -->

- **WHEN** A take is post-processed with structured output
- **THEN** The first request carries the saved temperature and the Disable Thinking choice, as the plain request does.
- **NEVER** The two ways of asking give different texts.

#### Scenario: A set temperature is sent; without one the field is left out

<!-- rule: Z5-268 -->

- **WHEN** a temperature is set for the request
- **THEN** It is sent (post-processing always sends its own); without one the field is left out and the provider uses its own.

#### Scenario: Disable Thinking off: no field about thinking is sent

<!-- rule: Z5-262 -->

- **WHEN** Disable Thinking is off (the default), or the provider has no known field for it
- **THEN** No field about thinking is sent.
- **NEVER** A strict server refuses the request because of a field it does not know.

#### Scenario: OpenRouter gets "reasoning" switched off in its own form

<!-- rule: Z5-263 -->

- **WHEN** Disable Thinking is on and the provider is OpenRouter
- **THEN** "reasoning": {"enabled": false} is sent and no other field about thinking.

#### Scenario: OpenAI-type and local servers get "think": false and low effort

<!-- rule: Z5-264 -->

- **WHEN** Disable Thinking is on and the provider is a server of the OpenAI type, such as FastFlowLM, LM Studio or Ollama
- **THEN** "think": false and the reasoning effort "low" are sent.
- **NEVER** The effort "none" is sent, which several servers refuse.

#### Scenario: Gemini gets the lowest effort its model accepts

<!-- rule: F-255 -->

- **WHEN** Disable Thinking is on and the provider is Gemini
- **THEN** A Gemini 2.5 model other than Pro gets the reasoning effort "none"; Gemini 2.5 Pro and Gemini 3 models get "low"; other models get no such field. "think" is never sent.
- **NEVER** The request is refused with status 400 because of a value the model does not know.

#### Scenario: Anthropic and Apple Intelligence get no field about thinking

<!-- rule: Z5-265 -->

- **WHEN** Disable Thinking is on and the provider is Anthropic or Apple Intelligence
- **THEN** No field about thinking is sent.
- **NEVER** The request is refused.

### Requirement: The log helps to find a fault without holding what was said

At the normal log level Handy SHALL write how a request was built, and SHALL NOT write the prompt or the dictated text.

#### Scenario: Only role and length are logged; text appears at debug level only

<!-- rule: K4-129 -->

- **WHEN** A dictation is post-processed
- **THEN** At the normal log level the log has the role and length of each message. The text of prompt and dictation is written at debug level only.
- **NEVER** Everything the user says is in the log file at the normal level.

#### Scenario: The log names the model, the answer form and the thinking fields

<!-- rule: K4-128 -->

- **WHEN** A request to a language model is made at the normal log level
- **THEN** The log names model, number of messages, whether a JSON form is asked for and which fields about thinking are sent.
- **NEVER** A wrong model or a thinking field cannot be found from the log.

### Requirement: Apple Intelligence cleans up on the Mac itself, or the plain text is used

On an Apple Silicon Mac with macOS 26 or newer, Handy SHALL be able to post-process on the Mac without a key. When Apple Intelligence is not available, reports an error or gives an empty answer, Handy SHALL deliver the plain transcript and go on.

#### Scenario: Usable only on macOS 26 or newer with the model on and ready

<!-- rule: K6-126 -->

- **WHEN** Handy asks an Apple Silicon Mac whether Apple Intelligence can be used
- **THEN** The answer is yes only on macOS 26 or newer with Apple's model switched on and ready; in every other case it is no.
- **NEVER** The Mac is called ready although every take would fail.

#### Scenario: Older macOS, switched off or still loading: the plain text

<!-- rule: K1-097 -->

- **WHEN** Apple Intelligence is the chosen provider on an Apple Silicon Mac, but the system is older than macOS 26, or Apple Intelligence is switched off or still loading
- **THEN** It counts as not available and the plain transcript is delivered.
- **NEVER** The take is lost or waits.

#### Scenario: Chosen on Windows, Linux or an Intel Mac: the plain text

<!-- rule: P-184 -->

- **WHEN** Apple Intelligence is the chosen provider on Windows, Linux or an Intel Mac, for example after a restore
- **THEN** The plain transcript is delivered.
- **NEVER** The take is lost.

#### Scenario: Asked although it cannot work: an error names the missing condition

<!-- rule: K6-127 -->

- **WHEN** A text is sent to Apple Intelligence although it is not available
- **THEN** An error says which condition is missing (macOS 26, or not available on this device) and the plain transcript is used.
- **NEVER** Handy ends because a part of the system is missing.

#### Scenario: The cleaned text is asked for as one field, then once as a plain answer

<!-- rule: K6-128 -->

- **WHEN** A transcript is cleaned by Apple Intelligence
- **THEN** The answer is asked for as one field with only the cleaned text. If the model does not give it in that form, the same text is asked once more for a plain answer; only when this fails too is the plain transcript used.
- **NEVER** The first request asks for free text, so that words such as "Here is the cleaned text" come with the answer.

#### Scenario: A call that returns nothing counts as an error

<!-- rule: Z2-244 -->

- **WHEN** The call to Apple Intelligence ends with neither an answer nor a message
- **THEN** It counts as an error and the plain transcript is used.
- **NEVER** Handy crashes.

#### Scenario: An empty answer never replaces the dictation

<!-- rule: Z2-245 -->

- **WHEN** Apple Intelligence succeeds without a text
- **THEN** The plain transcript is kept and delivered.
- **NEVER** The dictation is replaced by nothing.

#### Scenario: A NUL character is reported, not cut off

<!-- rule: Z2-243 -->

- **WHEN** Apple Intelligence gets a prompt or a text with a NUL character
- **THEN** An error comes back and the plain transcript is used.
- **NEVER** The text is cut at that place without a word.

#### Scenario: A failure is logged with Apple's own message

<!-- rule: Z2-246 -->

- **WHEN** Apple Intelligence fails
- **THEN** Its own message goes to the log, or "Unknown error" when there is none.

#### Scenario: Each answer gives its memory back exactly once

<!-- rule: K6-131 -->

- **WHEN** An answer or an error of Apple Intelligence was read
- **THEN** The memory of the answer is given back once, by the part that made it, after a success and after an error.
- **NEVER** Memory grows with each take, or Handy ends because memory is given back twice.

### Requirement: Handy builds and starts on Macs without Apple Intelligence

A missing Apple framework SHALL never stop Handy from being built or started. Only the provider Apple Intelligence SHALL be unusable then.

#### Scenario: Built without Apple's newer tools: a stand-in reports "not available"

<!-- rule: P-182 -->

- **WHEN** The Apple Silicon version is built on a machine without the FoundationModels SDK
- **THEN** A stand-in with the same three functions is built: it always reports that Apple Intelligence is not available, and a request returns "Apple Intelligence is not available in this build (SDK requirement not met).".
- **NEVER** The build fails, or Handy ends when the provider is used.

#### Scenario: The app starts on a macOS without FoundationModels

<!-- rule: P-183 -->

- **WHEN** The Apple Silicon app starts on macOS without FoundationModels
- **THEN** It starts; only this provider cannot be used.
- **NEVER** Handy does not start because of a missing framework.

#### Scenario: The answer keeps its three fields in all four places

<!-- rule: K6-133 -->

- **WHEN** The form of the answer from the Apple part is changed
- **THEN** Its three fields (text, success 0 or 1, error text) keep their order and size in all four places: src-tauri/swift/apple_intelligence_bridge.h, both Swift files and src-tauri/src/apple_intelligence.rs.
- **NEVER** The Rust part reads a wrong address and Handy ends.
