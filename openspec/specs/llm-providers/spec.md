# llm-providers

## Purpose

The one list of language model providers that Handy Tool keeps for post-processing, token counting and model testing: name, address, API key, model, group and prices of each entry, the model lists that providers offer, and the price look-up. What the models are then used for belongs to post-processing, token-count and model-testing; the speech engines have their own settings under online-engines; the server and the commands that also reach this list belong to local-mcp-server and cli-and-external-control.

## Requirements

### Requirement: One provider list serves every feature

Handy SHALL keep a single list of language model providers that post-processing, token counting and model testing share. A new installation starts with ready-made entries, and every online provider among them starts switched off.

#### Scenario: The LLM providers page holds the list that all three features use

<!-- rule: K2-121 -->

- **WHEN** the page LLM providers is opened
- **THEN** It holds the one list that post-processing, token count and model testing all use.
- **NEVER** Providers must be entered several times.

#### Scenario: A new installation has eleven entries without keys and only local ones switched on

<!-- rule: H6-096 -->

- **WHEN** Fresh install
- **THEN** Eleven provider entries are there without keys (twelve on Apple Silicon); only the token counter on this PC, FLM service 1 and LM Studio 1 are switched on.
- **NEVER** An online provider switched on by itself.

#### Scenario: Entries are numbered #1, #2 and so on in their stored order

<!-- rule: Z7-286 -->

- **WHEN** the page is open
- **THEN** Providers are shown in the order of the settings with #1, #2 and so on.

#### Scenario: The kind of a provider is written beside its name

<!-- rule: K2-098 -->

- **WHEN** the LLM providers page is open
- **THEN** Each provider names its kind (for example Anthropic, Gemini, OpenAI-compatible, OpenRouter, local counter) beside its own name.
- **NEVER** Two providers with the same name cannot be told apart.

#### Scenario: The tick beside the number switches a provider on or off at once

<!-- rule: K2-097 -->

- **WHEN** the tick beside the number of a provider is set or taken away
- **THEN** The provider is switched on or off and this is saved at once; an entry from older settings without a stored on/off value counts as on.
- **NEVER** The change waits until another field is left.

#### Scenario: The page opens empty while the settings are still loading

<!-- rule: Z7-283 -->

- **WHEN** the settings are not loaded yet
- **THEN** The page shows no provider and does not fail.

#### Scenario: An entry named Custom takes any OpenAI-compatible server

<!-- rule: M3-007 -->

- **WHEN** the user wants to use a server that has no entry of its own but speaks the OpenAI chat interface
- **THEN** The list has an entry named "Custom" for it, as the last one; its address can be changed and starts as http://localhost:11434/v1, and the entry is off until the user switches it on.
- **NEVER** A server of the user's own cannot be used because Handy does not know its name.

#### Scenario: Three OpenRouter entries let one test compare three models

<!-- rule: M3-008 -->

- **WHEN** the user wants to compare several OpenRouter models on a new installation
- **THEN** Three entries are ready for it, "OpenRouter 1", "OpenRouter 2" and "OpenRouter 3", each with a key, a model and prices of its own, so one model test can ask three models.
- **NEVER** The model of one entry has to be changed between two tests to compare two models.

### Requirement: API keys are hidden on the page and in answers about a provider

The API key of a provider SHALL be shown as dots in its field on the page. An outside program that lists or changes a provider SHALL get back only whether a key is stored, and a change that names no key SHALL keep the stored one.

#### Scenario: A key on the LLM providers page is shown as dots only

<!-- rule: K2-099 -->

- **WHEN** the API key of a provider is typed or shown on the LLM providers page
- **THEN** Only dots are visible; the key is saved when the field is left.
- **NEVER** A key can be read over the shoulder or in a screen share.

#### Scenario: MCP and CLI answers say only whether a key is stored

<!-- rule: K3-170 -->

- **WHEN** A provider is changed or listed through MCP or the command line, also when the call sets a new key
- **THEN** The answer shows the provider with an empty key and a yes or no that tells whether one is stored.
- **NEVER** The stored key comes back in an answer.

#### Scenario: A change by MCP or CLI without a key keeps the stored key

<!-- rule: D-260 -->

- **WHEN** A provider is changed by MCP or CLI without a key in the call
- **THEN** The stored key stays.

#### Scenario: The token counter on this PC asks for no key

<!-- rule: K2-100 -->

- **WHEN** the provider is the token counter on this PC
- **THEN** It has no key field, as it uses no network.
- **NEVER** The user looks for a key that is not needed.

### Requirement: Editing one provider changes only that provider

A change on the LLM providers page SHALL be saved when the field is left or the choice is made. It changes only the provider it was made for; apart from the prices that come with a new model, the other fields of this provider stay as they are.

#### Scenario: The other providers on the page, their order and their keys stay as they are

<!-- rule: Z7-284 -->

- **WHEN** one provider is changed on the LLM providers page
- **THEN** Only this one changes in the list the page shows; order, numbers and all others stay.
- **NEVER** Another provider on the page loses its key.

#### Scenario: Leaving a field saves what was typed, and nothing if nothing changed

<!-- rule: Z7-281 -->

- **WHEN** a field is left without a change
- **THEN** Nothing is saved; a changed name, address, key or group is saved as typed when the field is left.

#### Scenario: The address is shown only where it can be changed

<!-- rule: G-182 -->

- **WHEN** a provider has no address that can be changed (the token counter on this PC and Apple Intelligence)
- **THEN** Its address field is not shown.

#### Scenario: The token counter on this PC offers exactly two encodings

<!-- rule: K2-101 -->

- **WHEN** a model is chosen for the token counter on this PC
- **THEN** Exactly two are offered, o200k_base and cl100k_base, and the choice is saved at once.
- **NEVER** A free name that the counter does not know.

#### Scenario: The page follows when a looked-up price or fresh settings arrive

<!-- rule: K2-096 -->

- **WHEN** the provider data in the window changes while the LLM providers page is open, for example because a looked-up price arrives or the settings are read again
- **THEN** Name, address, key, model, group and prices on the page show the new values.
- **NEVER** A field keeps the old text and writes it back when it is left.

#### Scenario: Each provider can be set to take turns within a family

<!-- rule: M3-006 -->

- **WHEN** the LLM providers page is open
- **THEN** Each provider has the tick "Run sequentially within family", which is saved at once, and a field for a family name of the user's choice, which is saved when the field is left; only the token counter on this PC has neither.
- **NEVER** Two models of one local program are asked at the same time because the user cannot put them into one family.

### Requirement: Outside programs change only what they name

When a provider is changed through MCP or the command line, Handy SHALL change the fields that the call names and keep all others; only a new model name also brings its known prices. The answer comes after the change is stored.

#### Scenario: A call with one field leaves name, address, key, model and prices alone

<!-- rule: K3-168 -->

- **WHEN** A client changes only one field of a provider (on or off, one at a time, group, hold the price)
- **THEN** Only that field changes; name, address, key, model and prices stay.
- **NEVER** A call without a field empties it.

#### Scenario: The change is stored before the answer is given

<!-- rule: K3-169 -->

- **WHEN** A provider was changed through MCP or the command line
- **THEN** It is stored before the answer is given, so the next question for the provider list already gets the new values.
- **NEVER** The answer reports a change that was not stored.

#### Scenario: Sending the same model name again does not touch the prices

<!-- rule: K3-167 -->

- **WHEN** A client sends the model name a provider already has
- **THEN** It does not count as a change: the price is not looked up again.
- **NEVER** A price the user typed is replaced although nothing changed.

#### Scenario: An unknown provider id gives an error and stores nothing

<!-- rule: D-411 -->

- **WHEN** A provider that does not exist is changed by MCP or CLI
- **THEN** An error is returned and nothing is stored.

### Requirement: Model lists come from the provider itself

The model field SHALL offer the models that its provider reports, ask for them only when the field is entered or Refresh is pressed, and say so when they cannot be loaded.

#### Scenario: The list is loaded when the field is first entered, not when the page opens

<!-- rule: Z3-299 -->

- **WHEN** A model field is entered for the first time
- **THEN** The model list is loaded then, not when the page opens; no second request while one runs.
- **NEVER** A provider is asked although the user never opens the field.

#### Scenario: OpenRouter, LM Studio and own addresses are asked at &lt;address>/models

<!-- rule: Z3-206 -->

- **WHEN** The model list of any other provider is opened (OpenRouter, LM Studio, own address)
- **THEN** &lt;address>/models is asked, with the key only if one is stored.
- **NEVER** A provider without a key gets no list.

#### Scenario: Anthropic models are asked at /v1/models with the x-api-key header

<!-- rule: Z3-204 -->

- **WHEN** The model list of an Anthropic provider is opened
- **THEN** It is asked at /v1/models with the key in x-api-key and the ids are listed.

#### Scenario: Gemini models are listed without "models/" in front

<!-- rule: Z3-205 -->

- **WHEN** The model list of Gemini is opened
- **THEN** The names are shown without "models/" in front, in the form in which they are stored and used.
- **NEVER** A chosen model leads to an address with models/models/.

#### Scenario: A list that failed to load says so and is asked for again next time

<!-- rule: Z3-294 -->

- **WHEN** The provider's model list cannot be loaded when the field is entered
- **THEN** The field says so, keeps the typed name and asks again the next time it is entered.
- **NEVER** An empty list looks like "no models".

#### Scenario: One line tells that the list is loading or could not be loaded

<!-- rule: K5-100 -->

- **WHEN** the list of models is loading or cannot be loaded, and the field is open
- **THEN** One line says 'loading', or that the list could not be loaded, in place of the models.
- **NEVER** An old list is shown as if it were the current one.

#### Scenario: Refresh is blocked while a list is loading

<!-- rule: K5-099 -->

- **WHEN** the model list is being loaded
- **THEN** Refresh cannot be pressed.
- **NEVER** Several requests at once.

#### Scenario: Refresh asks the provider again although a list is there

<!-- rule: M3-004 -->

- **WHEN** Refresh beside a model field is pressed, also when a list is already loaded
- **THEN** The provider is asked for its models again, and the field offers the new list from then on.
- **NEVER** A model that the provider added meanwhile stays out of the list until the page is opened again.

### Requirement: The model field accepts any name

The user SHALL be able to type any model name, listed or not, or pick one from the list with one click. The field SHALL save a typed name without the spaces around it, and a listed name as it stands, for the provider it belongs to.

#### Scenario: A typed name is saved without surrounding spaces even if it is not listed

<!-- rule: Z3-300 -->

- **WHEN** A model name was typed and the field is left
- **THEN** It is saved without spaces around it, also when it is not in the list.
- **NEVER** A model that is not listed cannot be used.

#### Scenario: A click on a listed model always counts

<!-- rule: Z3-301 -->

- **WHEN** A model in the open list is clicked
- **THEN** The clicked model is saved, not the text typed to find it, and the list closes; leaving the field closes the list only after 150 ms, so a click always arrives first.
- **NEVER** The list closes before the click reaches it.

#### Scenario: Opening a field with a saved name does not filter the list by that name

<!-- rule: G-348 -->

- **WHEN** a model field with a saved name is opened
- **THEN** The list is not filtered until the user types; at most 60 models are shown at a time and typing narrows them down.
- **NEVER** Only the saved model is listed.

#### Scenario: Entering the field marks the old name so the first key replaces it

<!-- rule: Z3-298 -->

- **WHEN** A model field with a name is entered
- **THEN** The name is marked, so the first key replaces it.
- **NEVER** The new name is added to the old one.

#### Scenario: Leaving the field without a change saves nothing

<!-- rule: Z3-296 -->

- **WHEN** A model field is left without a change
- **THEN** Nothing is saved.
- **NEVER** Each click into the field writes the settings.

#### Scenario: Going back into the field at once keeps the list open

<!-- rule: Z3-297 -->

- **WHEN** A model field is left and entered again at once
- **THEN** The list stays open.
- **NEVER** It closes under the mouse.

#### Scenario: The field follows when the stored model changes elsewhere

<!-- rule: K5-098 -->

- **WHEN** the model that the window has stored for the field changes from elsewhere, for example because the settings were read again
- **THEN** The field shows the new one at once.
- **NEVER** The field keeps the old name, and leaving it stores that name again.

#### Scenario: A name that matches no listed model gets one line that says so

<!-- rule: M3-005 -->

- **WHEN** the model list is loaded and the typed name matches none of the models in it
- **THEN** One line in place of the list says that no model matches and that a name of one's own can be typed; the typed name can be saved as it is.
- **NEVER** An empty box looks as if the list was not loaded or the name was not allowed.

### Requirement: Prices are filled in unless the user asked to keep them

Handy SHALL store one input price and one output price for each provider in dollars per million tokens and fill them in by itself where public prices are known. Choosing a model starts no look-up for a provider whose prices the user has asked to keep.

#### Scenario: Input and output price are entered separately in dollars per million tokens

<!-- rule: K2-102 -->

- **WHEN** prices are typed for a provider
- **THEN** There is one price for input and one for output, each for a million tokens in dollars; each is saved when its field is left.
- **NEVER** The two prices are mixed up, or saved half typed.

#### Scenario: An empty, negative or unreadable price is saved as 0

<!-- rule: Z7-282 -->

- **WHEN** a price on the LLM providers page is left empty, negative or is no number
- **THEN** 0 is saved.
- **NEVER** A negative price lowers the cost of a test.

#### Scenario: "Persist" is offered for Gemini, Anthropic and OpenRouter and is off at first

<!-- rule: K2-103 -->

- **WHEN** a provider of a kind whose prices Handy looks up (Gemini, Anthropic, OpenRouter) is shown
- **THEN** A tick named "Persist" is offered that keeps the user's own prices; it is off until the user sets it, and other kinds of provider do not have it.
- **NEVER** A price is replaced at the next model change although the tick is set.

#### Scenario: Kept prices survive the choice of another model

<!-- rule: G-183 -->

- **WHEN** a model is chosen for a provider whose tick "Persist" is already set
- **THEN** No price is looked up and both prices stay as they are.

#### Scenario: Without a model name no price is filled in

<!-- rule: D-438 -->

- **WHEN** No model is typed
- **THEN** No price is filled in.

#### Scenario: The window and the command line match a model to the price list in the same way

<!-- rule: D-437 -->

- **WHEN** A price is looked up in the window
- **THEN** Exact id first, then the name without dots, dashes and date - the same order as over MCP and the command line.
- **NEVER** The window takes the price of another model than the command line does from the same list.

#### Scenario: An Anthropic model id is matched to its OpenRouter name

<!-- rule: F-300 -->

- **WHEN** The price of an Anthropic model is looked up by its own id
- **THEN** It is matched to its OpenRouter name.

### Requirement: The price list is kept for a day and works offline

The window SHALL use a loaded price list for 24 hours before it asks the network again, and SHALL keep working with the last known list when the network is not available.

#### Scenario: A price list younger than 24 hours is used without asking the network

<!-- rule: D-263 -->

- **WHEN** Prices are needed and the list was loaded less than 24 hours ago
- **THEN** The copy stored in the window is used and nothing is fetched; an older copy is used only when a new one cannot be loaded.
- **NEVER** Every model change loads the whole price list again.

#### Scenario: Offline the old price list is used instead of empty prices

<!-- rule: D-264 -->

- **WHEN** The price list cannot be loaded and an old one exists
- **THEN** The old list is used.
- **NEVER** Prices emptied while offline.

#### Scenario: A damaged or blocked stored list is simply loaded again

<!-- rule: Z8-282 -->

- **WHEN** the stored price list is missing, is no valid JSON, or the storage is blocked
- **THEN** It counts as no list and the prices are loaded again.
- **NEVER** An error stops the filling in of prices.

### Requirement: Provider entries survive updates of Handy

After an update Handy SHALL keep the keys, addresses, models and groups of the stored providers, add built-in entries that are missing, and correct only the technical properties of the built-in entries.

#### Scenario: Providers from old settings named token_count_providers are taken over

<!-- rule: D-019 -->

- **WHEN** Old settings hold providers under "token_count_providers"
- **THEN** They load as the provider list.
- **NEVER** Providers and their keys lost.

#### Scenario: A built-in provider gets the kind of the new version and keeps key and model

<!-- rule: D-076 -->

- **WHEN** A stored built-in provider has another kind than this version
- **THEN** Kind and capability flags follow the app; key, address and models stay.
- **NEVER** Key or model lost.

#### Scenario: Support for structured output follows the new version

<!-- rule: D-334 -->

- **WHEN** A new version knows that a built-in provider can (or cannot) give structured output
- **THEN** The stored entry follows the app.

#### Scenario: A missing group is filled in and the user's own group stays

<!-- rule: D-077 -->

- **WHEN** A stored built-in provider has no concurrency group
- **THEN** It gets the default group with its choice for one at a time; a group the user set stays.

### Requirement: A time-out says where it happened

When a post-processing request runs out of time, the reason that Handy writes to its log SHALL tell whether the provider could not be reached or did not finish its answer.

#### Scenario: The message names the phase and the number of seconds

<!-- rule: H3-043 -->

- **WHEN** A post-processing request to a language model runs out of time
- **THEN** The reason in the log says either that the provider could not be reached within 10 seconds or that it did not finish within the time allowed for this request, with the number of seconds.
- **NEVER** The log only says that the operation timed out.
