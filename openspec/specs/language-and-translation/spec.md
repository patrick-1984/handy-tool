# language-and-translation

## Purpose

Lets the user say which language is spoken, or leave that to the model, and have speech written in English when the model can translate. It covers the language list, what each engine is told about the language, the two Chinese scripts and Translate to English. The language of the app's own texts belongs to the app language settings, and rewriting a text with a language model to post-processing.

## Requirements

### Requirement: The spoken language is found automatically unless one is chosen

Handy SHALL start with automatic detection, and with it SHALL name no language to any engine, because a guessed language makes some models translate the speech instead of writing it down.

#### Scenario: After a fresh install the language is detected

<!-- rule: K6-168 -->

- **WHEN** Handy was freshly installed and no single language was picked in the first setup
- **THEN** The spoken language is recognised automatically; no language of the system or of the app is put in its place.
- **NEVER** German speech is read as English because the app is in English.

#### Scenario: Automatic means that no language is sent

<!-- rule: D-054 -->

- **WHEN** the spoken language is set to Auto
- **THEN** No language is sent to the engine.
- **NEVER** "en" is sent for Auto, so that speech in another language is translated.

#### Scenario: Whisper finds the language of a take by itself

<!-- rule: K3-042 -->

- **WHEN** Whisper reads a take with a chosen language, or with Auto-detect
- **THEN** The chosen language is given to the engine; with Auto-detect no language is given, and Whisper finds it.
- **NEVER** Whisper writes speech in another language as English.

#### Scenario: Whisper treats files in the same way

<!-- rule: Z6-058 -->

- **WHEN** a file is read by Whisper
- **THEN** The chosen language is given to the engine; with Auto-detect none is given.

#### Scenario: FLM gets no language field with Auto-detect

<!-- rule: Z6-182 -->

- **WHEN** a take goes to FLM with Auto-detect
- **THEN** The language field is left out.
- **NEVER** An empty or guessed language is sent.

#### Scenario: Files read by FLM follow the same choice

<!-- rule: Z6-339 -->

- **WHEN** a file is read by FLM with a language chosen
- **THEN** That language is sent; with Auto-detect none is sent.
- **NEVER** A file comes back in English although another language is spoken.

### Requirement: A chosen language reaches the engine in a form it knows

Handy SHALL pass the chosen language to Whisper, FLM and SenseVoice in the code each of them understands, and SenseVoice SHALL find the language itself when it cannot be told the chosen one.

#### Scenario: Both Chinese scripts are sent as Chinese

<!-- rule: D-055 -->

- **WHEN** Simplified or Traditional Chinese is the chosen language and Whisper or FLM reads the sound
- **THEN** The engine gets the code "zh"; the text of a take is put into the chosen script afterwards.

#### Scenario: SenseVoice is told Chinese for a take

<!-- rule: K3-046 -->

- **WHEN** SenseVoice is the dictation model and Chinese (simplified, traditional or plain) is chosen
- **THEN** Chinese is given to the engine.
- **NEVER** The engine guesses the language of a short take.

#### Scenario: SenseVoice detects a language it cannot be told

<!-- rule: K3-047 -->

- **WHEN** SenseVoice is the dictation model and a language it does not know is chosen
- **THEN** It finds the language itself; English, Japanese, Korean and Cantonese are given to it when chosen.
- **NEVER** The take fails for an unknown language.

#### Scenario: SenseVoice is told its five languages for a file

<!-- rule: Z6-061 -->

- **WHEN** a file is read by SenseVoice with Chinese (any of the three codes), English, Japanese, Korean or Cantonese chosen
- **THEN** That language is given to the engine.

#### Scenario: A file in another language is detected by SenseVoice

<!-- rule: Z6-062 -->

- **WHEN** a file is read by SenseVoice with another language chosen
- **THEN** The engine finds the language itself.
- **NEVER** The file fails for an unknown language.

### Requirement: The language list fits the chosen model and shows the choice

The language list SHALL offer automatic detection and the languages the chosen model knows, SHALL always show the current choice, and SHALL save a new choice at once for the next take.

#### Scenario: All languages: automatic first, then the common ones

<!-- rule: K6-066 -->

- **WHEN** the list of dictation languages is opened for a model that knows them all
- **THEN** Automatic detection is first, then English, the two Chinese forms, Cantonese and 97 more; each name stands for its own short code ("en", "zh-Hans", "de").
- **NEVER** A name stands beside a code of another language, so the speech is read in the wrong one.

#### Scenario: Only languages of the chosen model are listed

<!-- rule: G-330 -->

- **WHEN** the language list is opened
- **THEN** Only the languages of the chosen model and Automatic are listed; for a model that does not say what it knows, all are listed.

#### Scenario: A picked language is saved and used for the next take

<!-- rule: K3-133 -->

- **WHEN** A language is chosen in the list
- **THEN** It is saved, the list closes and the search is empty; the next take uses it.

#### Scenario: The language in use is marked in the list

<!-- rule: K3-136 -->

- **WHEN** The language list is open
- **THEN** The language in use is marked.
- **NEVER** The user does not see what is set.

#### Scenario: Nothing chosen yet: automatic detection is shown

<!-- rule: K3-130 -->

- **WHEN** No language was ever chosen
- **THEN** The field shows automatic detection.
- **NEVER** An empty field.

#### Scenario: A stored language without a name is shown as automatic

<!-- rule: K3-132 -->

- **WHEN** The stored language has no name in the list
- **THEN** The field shows the text for automatic detection.
- **NEVER** An empty field.

#### Scenario: A search without a result says so

<!-- rule: G-331 -->

- **WHEN** the search in the language list finds nothing
- **THEN** A line says so.

#### Scenario: Escape closes the list and keeps the language

<!-- rule: Z1-236 -->

- **WHEN** Escape is pressed in the language search
- **THEN** The list closes, the language stays, and the next time the search is empty.

#### Scenario: While a choice is saved the field is locked

<!-- rule: K3-134 -->

- **WHEN** a language is being saved and the field is clicked
- **THEN** The field is grey and the list does not open.
- **NEVER** Two choices are saved in the wrong order.

#### Scenario: An open list goes while a choice is saved

<!-- rule: K3-135 -->

- **WHEN** A choice is being saved while the list is open
- **THEN** The list is not shown until the saving is over.
- **NEVER** A second choice is made meanwhile.

#### Scenario: A chosen language stays chosen after a change to a model without it

<!-- rule: M2-029 -->

- **WHEN** A language is chosen, and then a dictation model is chosen whose language list does not have it
- **THEN** The choice stays stored and the field still shows that language by its name, so it counts again with a model that knows it; the open list offers only the languages of the new model and Automatic.
- **NEVER** The change of the model replaces the chosen language without a word.

### Requirement: Only choices the model can follow are offered

The model card on the General page SHALL show the language list and Translate to English only when the chosen model can follow them.

#### Scenario: A model that cannot be told a language shows no list

<!-- rule: G-189 -->

- **WHEN** the chosen model cannot be told a language (for example Parakeet)
- **THEN** The language picker is not shown.
- **NEVER** A language choice that has no effect.

#### Scenario: A model that detects several languages says so

<!-- rule: G-190 -->

- **WHEN** the chosen model knows several languages but detects them itself
- **THEN** A line says so in place of the picker.

#### Scenario: A model that cannot translate shows no translation switch

<!-- rule: G-192 -->

- **WHEN** the chosen model cannot translate
- **THEN** Translate to English is not offered.

#### Scenario: Without a model or without choices there is no card

<!-- rule: G-191 -->

- **WHEN** no model is chosen or it has no settings of its own
- **THEN** The whole card is not shown.

#### Scenario: Own Whisper files show no translation switch and are not asked to translate

<!-- rule: M2-028 -->

- **WHEN** A Whisper file that the user put into the models folder is the dictation model
- **THEN** No switch Translate to English is shown for it, and the text stays in the spoken language, also when the switch was left on with another model.
- **NEVER** The user switches on a translation that is never asked for.

### Requirement: Speech is written in English when the user asks for it

With Translate to English on, Handy SHALL deliver English text from models that can translate. With other models, and with a server that has no translation address, the text stays in the spoken language and the take does not fail.

#### Scenario: After a fresh install nothing is translated

<!-- rule: D-343 -->

- **WHEN** Handy was freshly installed
- **THEN** Translate to English is off, so the text stays in the spoken language.

#### Scenario: The switch on the model card sets the translation

<!-- rule: K6-013 -->

- **WHEN** the switch Translate to English on the model card of the General page is changed
- **THEN** The setting translate_to_english follows it; for a model that cannot translate there is no switch.
- **NEVER** The user switches on a translation that the model ignores.

#### Scenario: The switch shows the stored choice

<!-- rule: K3-228 -->

- **WHEN** "Translate to English" was never switched on
- **THEN** The switch is off; it shows the stored choice for whichever model that can translate is chosen.
- **NEVER** Takes come out in English without the user knowing why.

#### Scenario: Whisper writes a take in English

<!-- rule: K3-043 -->

- **WHEN** Whisper reads a take with "translate to English" on and the model can translate
- **THEN** The text is English; with the switch off it stays in the spoken language.

#### Scenario: Whisper writes the text of a file in English

<!-- rule: Z6-059 -->

- **WHEN** Translate to English is on and a file is read by a Whisper model that can translate
- **THEN** The text of the file is English.

#### Scenario: Whisper Turbo does not offer translation

<!-- rule: H2-081 -->

- **WHEN** Whisper Turbo is the dictation model
- **THEN** Translating to English is not offered.
- **NEVER** The switch is on and the text stays in the spoken language.

#### Scenario: A take with a model that cannot translate stays as spoken

<!-- rule: T-351 -->

- **WHEN** translation to English is on with a model that cannot translate
- **THEN** The text stays in the spoken language.

#### Scenario: A file with a model that cannot translate stays as spoken

<!-- rule: Z6-079 -->

- **WHEN** translate to English is on and the file model cannot translate
- **THEN** The text stays in the spoken language.
- **NEVER** The file fails.

#### Scenario: FLM leaves the text of a file as spoken

<!-- rule: Z6-026 -->

- **WHEN** a file is read by FLM while Translate to English is on
- **THEN** The text stays in the spoken language, because the FLM model cannot translate.

#### Scenario: A server that cannot translate is reported once

<!-- rule: T-350 -->

- **WHEN** Translate to English is on and the API Transcription server has no translation route
- **THEN** The text comes in the spoken language, and one message per server says so until Handy is started again.
- **NEVER** Every piece raises the message.

### Requirement: Chinese is written in the chosen script

When Simplified or Traditional Chinese is the dictation language, Handy SHALL deliver the text of a take in that script and change only the characters, never the words the user said.

#### Scenario: The text is put into the chosen script

<!-- rule: T-156 -->

- **WHEN** A take is transcribed while Simplified or Traditional Chinese is the dictation language
- **THEN** The text is converted to that script; with any other language nothing is converted.

#### Scenario: Only characters change, not regional words

<!-- rule: K2-010 -->

- **WHEN** Simplified or Traditional Chinese is the dictation language
- **THEN** Only the characters are changed to the other script; words stay the ones that were said (no change from mainland to Taiwan words or back).
- **NEVER** A word is replaced by a regional one the user did not say.

#### Scenario: The script is converted before post-processing

<!-- rule: K2-024 -->

- **WHEN** Simplified or Traditional Chinese is chosen and the take is post-processed
- **THEN** The script is converted first; the model gets the converted text.
- **NEVER** The model works on the other script.

### Requirement: The language of the system is read in either spelling

When Handy takes a language from the system, it SHALL understand the form with an underscore as well as the one with a hyphen.

#### Scenario: pt_BR counts as pt-BR

<!-- rule: D-047 -->

- **WHEN** Handy is started for the first time and the system names its language with an underscore, for example pt_BR
- **THEN** It is read as pt-BR when the language of the app is chosen.
