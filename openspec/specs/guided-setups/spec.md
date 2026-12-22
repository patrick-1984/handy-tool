# guided-setups

## Purpose

Step-by-step guides on the Setups page that ask a few questions and set a feature up: Appearance, Jumper, Post-processing and Remote Desktop, a tour of History, and a way to run the first-start guide again. This capability covers the guides themselves. What the settings they change then do belongs to the capability of each feature; the first-start guide itself belongs to first-start-setup.

## Requirements

### Requirement: The Setups page offers the guides that work on this system

The Setups page SHALL list every guide that can be used on the user's system, say what each covers, and SHALL NOT offer a guide for a feature the system does not have.

#### Scenario: Four guides are offered on every system

<!-- rule: P-264 -->

- **WHEN** The Setups page is open
- **THEN** Basic setup, Appearance, Post-processing and History are offered on every system.
- **NEVER** One of them is missing on macOS or Linux.

#### Scenario: Jumper and Remote Desktop are offered on Windows only

<!-- rule: G-156 -->

- **WHEN** The Setups page is open
- **THEN** The Jumper and Remote Desktop setups are offered on Windows; on macOS and Linux they are not.
- **NEVER** A setup for a Windows-only feature is started on another system.

#### Scenario: The Remote Desktop setup does not open on macOS or Linux

<!-- rule: G-155 -->

- **WHEN** the Remote Desktop setup is asked for on macOS or Linux
- **THEN** It does not open.

#### Scenario: Tags mark the tour and the Windows-only setups

<!-- rule: Z2-262 -->

- **WHEN** A setup only explains or works on Windows only
- **THEN** Its row has the tag "Show me how" or "Windows only"; the others have none.

#### Scenario: Start begins exactly that setup

<!-- rule: Z2-263 -->

- **WHEN** Start is pressed in a row
- **THEN** This setup begins at once; nothing else in the row reacts to a press.

#### Scenario: Basic setup can be run again at any time

<!-- rule: P-267 -->

- **WHEN** A returning user starts Basic setup from the Setups page
- **THEN** The first-start guide opens over the app and returns to it.
- **NEVER** Nothing happens.

### Requirement: A guide can be started from where it is needed

A guide that is offered in another place SHALL open directly on the Setups page, already running, and the settings search SHALL find the rows that start a guide.

#### Scenario: The offer on another page starts the guide at once

<!-- rule: H1-026 -->

- **WHEN** A setup is started from another place: the row on the App tab of General, on the Jumper page or in the Post-processing settings, the "Show me how" link in History, or the last page of the first-start guide
- **THEN** The Setups page opens with that setup already running.
- **NEVER** Only the list of setups is shown.

#### Scenario: Search finds the row that starts a guide

<!-- rule: H1-027 -->

- **WHEN** a setup is searched in the settings search
- **THEN** The row that starts it is found and outlined like a setting.

#### Scenario: A link from What's new marks the right row

<!-- rule: Z2-261 -->

- **WHEN** What's new points at a setup
- **THEN** The row is found by its title and shown.
- **NEVER** The link opens the page without marking the row.

### Requirement: Every guide works the same way and can be left at any time

All guides SHALL share one frame: where the user is, one main button, Back and Skip where they make sense, and a Close button that is always there and keeps what was already saved.

#### Scenario: Close is on every page, Back and Skip where they apply

<!-- rule: K1-115 -->

- **WHEN** A page of a setup is shown
- **THEN** Back and Skip are there only on pages that have them; the main button is always there, and grey while it cannot be used; 'Close setup' at the top is always there.
- **NEVER** Somebody is caught in a setup.

#### Scenario: The step counter is shown as bars and as words

<!-- rule: K1-114 -->

- **WHEN** A setup page has the step counter
- **THEN** There is one bar for each step; those done and the current one are filled and the current one is longer; screen readers get only the words 'Step N of M'.

#### Scenario: The closing page has no step counter

<!-- rule: G-154 -->

- **WHEN** The closing page of the Appearance, Jumper, Post-processing or Remote Desktop setup is shown
- **THEN** There is no step counter.

#### Scenario: Leaving the page ends the running guide

<!-- rule: G-503 -->

- **WHEN** Another page is opened while a setup runs, and Setups is opened again
- **THEN** The list of setups is shown; what was saved so far stays, the running setup is gone.

#### Scenario: A choice is never told by colour alone

<!-- rule: K1-116 -->

- **WHEN** Prompts, providers or other choices are shown as cards in a setup
- **THEN** The chosen one has a dot, a coloured edge and a tint, and is announced as the chosen one.
- **NEVER** The choice is told by colour alone.

### Requirement: The Appearance guide goes one thing at a time and asks only what applies

The Appearance guide SHALL walk through the look of the app, the pill and the live text box one step at a time, and SHALL leave out every step that has no effect with the choices made so far.

#### Scenario: The steps have a fixed order

<!-- rule: Z7-234 -->

- **WHEN** The Appearance setup is walked through
- **THEN** The order is intro, theme, position, size, bars, progress, glow, colour, live text, width, text size, too quiet, end; the counter counts only the steps that apply.

#### Scenario: Without a pill the guide goes straight to the end

<!-- rule: G-158 -->

- **WHEN** "None" is chosen for the position of the pill
- **THEN** All later steps are left out, those about the live text box too, and the end page follows.

#### Scenario: The circling light has no glow step

<!-- rule: Z7-232 -->

- **WHEN** The circling light is chosen as the progress style
- **THEN** The step about the strength of the glow is left out, as that light does not glow.

#### Scenario: Width and text size are asked only when the live text box works

<!-- rule: Z7-233 -->

- **WHEN** the live text box is off or the model runs online
- **THEN** The steps for its width and text size are left out.

#### Scenario: A new choice decides the next step at once

<!-- rule: G-163 -->

- **WHEN** a choice adds or removes later steps (no pill, circling light, live text on or off)
- **THEN** The next step follows the choice just made, not the one stored before.

#### Scenario: The guide always begins with its first page

<!-- rule: K1-071 -->

- **WHEN** The Appearance setup is opened, also after it was closed half-way
- **THEN** It begins with its first page; choices saved before the close are kept, a choice that was only clicked is gone.

#### Scenario: Back saves nothing

<!-- rule: K1-075 -->

- **WHEN** Back is pressed in the Appearance setup
- **THEN** The step before that applies is shown and nothing is saved; the first and the last page have no Back, and while a choice is being saved Back does nothing.

#### Scenario: Finish saves nothing more

<!-- rule: K1-076 -->

- **WHEN** The end page of the Appearance setup is shown
- **THEN** Finish closes the setup; it saves nothing more, as each step was saved by itself.

### Requirement: In the Appearance guide only "Save & next" changes a setting

Looking at or marking a choice SHALL NOT change anything. A step SHALL be stored only with "Save & next", and Skip and Close SHALL leave its setting as it was.

#### Scenario: Clicking a card only marks it

<!-- rule: K1-077 -->

- **WHEN** A card is clicked in a step of the Appearance setup
- **THEN** It is only marked; the pill changes when Save & next is pressed.
- **NEVER** Trying a card changes the settings of somebody who then closes the setup.

#### Scenario: Skip saves nothing

<!-- rule: G-161 -->

- **WHEN** Skip is pressed on a step of the Appearance setup
- **THEN** The choice of this step is not saved.

#### Scenario: A double press saves once

<!-- rule: G-160 -->

- **WHEN** Save & next is pressed twice
- **THEN** The step is saved once.

#### Scenario: A step opens on what is stored

<!-- rule: Z7-241 -->

- **WHEN** A step is opened, also with Back
- **THEN** The mark follows what is stored now, not what was clicked before without saving.

#### Scenario: A change elsewhere does not move the user's mark

<!-- rule: Z7-242 -->

- **WHEN** a setting changes elsewhere while a step is open
- **THEN** The choice the user has just clicked stays.

### Requirement: Each Appearance step offers fixed choices and marks the one in use

Every step SHALL show all its choices side by side and SHALL mark the one in use when it is among them. A colour of the user's own SHALL stand beside the ready colours and SHALL NOT be replaced unless the user picks another one.

#### Scenario: Theme: system, light or dark

<!-- rule: Z7-247 -->

- **WHEN** the theme step is shown
- **THEN** System, light and dark are offered.

#### Scenario: Theme: "System" is marked when nothing was chosen

<!-- rule: Z7-235 -->

- **WHEN** The theme step opens and nothing was ever chosen
- **THEN** "System" is marked, which follows the system's light or dark setting.

#### Scenario: Position: bottom, top or no pill

<!-- rule: Z7-248 -->

- **WHEN** the position step is shown
- **THEN** Bottom, top and no pill are offered.

#### Scenario: Position: the place in use is marked

<!-- rule: Z7-236 -->

- **WHEN** the position step opens
- **THEN** The position in use is marked; bottom when none is stored.

#### Scenario: Size: 100, 125 or 150 percent

<!-- rule: Z7-249 -->

- **WHEN** the size step is shown
- **THEN** 100 %, 125 % and 150 % are offered, each with a preview in its size.

#### Scenario: Sound bars: narrow or wide

<!-- rule: Z7-250 -->

- **WHEN** the sound bar step is shown
- **THEN** Narrow and wide bars are offered.

#### Scenario: Progress: line, light around the edge or circling light

<!-- rule: Z7-251 -->

- **WHEN** the progress step is shown
- **THEN** Line, light around the edge and circling light are offered.

#### Scenario: Glow: the choices depend on the progress style

<!-- rule: Z7-252 -->

- **WHEN** the glow step is shown
- **THEN** A line offers none, 100, 150 and 200 %; the light around the edge offers 50, 100, 150 and 200 %.

#### Scenario: Glow: "No glow" is marked for a line without glow

<!-- rule: Z7-237 -->

- **WHEN** the glow step opens and the progress is a line without glow
- **THEN** 'No glow' is marked, whatever strength is stored.

#### Scenario: Glow: "No glow" keeps the stored strength

<!-- rule: G-164 -->

- **WHEN** "no glow" is chosen for the line
- **THEN** The line's glow is switched off and the stored strength stays for the next time.

#### Scenario: Colour: six ready colours and the user's own

<!-- rule: H6-071 -->

- **WHEN** The colour step of the Appearance setup is shown
- **THEN** Six ready colours are offered (cyan, blue, violet, pink, amber, green); a colour of the user's own that is none of them is a seventh card with its code, and it is the one marked.

#### Scenario: Colour: the colour in use is marked

<!-- rule: Z7-239 -->

- **WHEN** the colour step opens
- **THEN** The ready colour in use is marked, cyan when none is stored, 'Your colour' for any other.
- **NEVER** An own colour is shown as cyan and replaced on Save.

#### Scenario: Colour: keeping the own colour changes nothing

<!-- rule: G-165 -->

- **WHEN** the user's own colour is kept in the colour step
- **THEN** That colour is not changed.

#### Scenario: Colour: cyan stands for the default

<!-- rule: Z7-246 -->

- **WHEN** cyan is chosen as the colour
- **THEN** An empty value is stored, so the pill follows the default colour of the app.

#### Scenario: Live text box: four widths and four text sizes

<!-- rule: Z7-255 -->

- **WHEN** the width and text size steps are shown
- **THEN** 360, 460, 640 and 860 px and 13, 15, 18 and 22 px are offered.

#### Scenario: Too quiet: box, pill or no hint

<!-- rule: Z7-256 -->

- **WHEN** the 'too quiet' step is shown
- **THEN** In a box, in the pill and no hint are offered.

#### Scenario: Too quiet: the stored choice is marked

<!-- rule: Z7-240 -->

- **WHEN** the 'too quiet' step opens
- **THEN** Off, box or pill is marked as the two stored settings say; the box is the default.

#### Scenario: Too quiet: no hint keeps the earlier place

<!-- rule: H1-031 -->

- **WHEN** A choice is saved on the "too quiet" step
- **THEN** The hint is stored as a box under the pill, inside the pill, or off; "Don't tell me" keeps the choice between box and pill for later.

### Requirement: The live text step tells the truth about online models

The live text box works only with a model on this PC. With an online model the guide SHALL offer only Off, say why, and SHALL NOT change what was set before.

#### Scenario: Off, last words or whole text can be chosen

<!-- rule: Z7-254 -->

- **WHEN** the live text step is shown
- **THEN** Off, last words and whole text are offered.

#### Scenario: With an online model only Off can be picked

<!-- rule: G-162 -->

- **WHEN** The live text step is open and the chosen model runs online
- **THEN** Only Off can be picked, and a line names the model that is the reason.

#### Scenario: A choice that cannot be used stays in view

<!-- rule: K1-069 -->

- **WHEN** A choice of a step cannot be used now (live text with an online model)
- **THEN** Its card stays in view, paler, and a click on it changes nothing.

#### Scenario: With an online model the step opens on Off

<!-- rule: G-157 -->

- **WHEN** the chosen model runs online
- **THEN** The live text step starts at off.

#### Scenario: Saving with an online model keeps the stored live text settings

<!-- rule: G-159 -->

- **WHEN** The live text step is saved while an online model is chosen
- **THEN** The stored live text settings are kept, so a box that was switched on works again when a model on this PC is chosen.
- **NEVER** Going through the setup switches the live text box off for good.

#### Scenario: Off keeps the kind of live text for later

<!-- rule: Z7-243 -->

- **WHEN** Live text is set to Off in the setup while a model on this PC is chosen
- **THEN** Only the box is switched off; its mode (last words or whole text) stays for the next time.

#### Scenario: The mode is saved before the box is switched on

<!-- rule: Z7-244 -->

- **WHEN** Last words or whole text is chosen on the live text step
- **THEN** The mode is saved first, then the box is switched on.
- **NEVER** The box appears for a moment in the old mode.

### Requirement: Every look can be seen before it is saved

Every look the Appearance guide offers SHALL be shown as a preview, moving where the real thing moves, and SHALL stand still when the system asks for less motion.

#### Scenario: Later previews use the look already saved

<!-- rule: K1-073 -->

- **WHEN** Bars, progress style, glow or colour were saved in an earlier step of the Appearance setup
- **THEN** The pill previews of the later steps use them, together with the stored pause button and live text.

#### Scenario: Without own settings the previews show the defaults

<!-- rule: K1-072 -->

- **WHEN** The Appearance setup runs with settings that were never changed
- **THEN** Previews and marked cards start from the defaults of the app: line without glow, glow strength 100, narrow bars, 100 % size, live text off, 460 px, 15 px, 6 lines, no fade, "too quiet" in a box.
- **NEVER** The guide starts from other values than the app uses.

#### Scenario: The marked card is easy to tell, and each has its name

<!-- rule: K1-070 -->

- **WHEN** A choice is marked in a step of the Appearance setup
- **THEN** Exactly one card has a filled dot, a coloured edge and a tint; under each preview stand the name and, where there is one, a line about it.
- **NEVER** The choice is told by colour alone.

#### Scenario: Each colour is shown while recording and transcribing

<!-- rule: K1-074 -->

- **WHEN** The colour step is shown
- **THEN** Each colour is shown on two moving pills, one recording (with the T and the bars) and one transcribing (with the chosen progress style), so all coloured parts can be seen.

#### Scenario: The sound bars move like speech

<!-- rule: Z1-204 -->

- **WHEN** The pill preview is shown while "recording"
- **THEN** 16 bars move like speech and stay inside the pill.

#### Scenario: The position is shown on a small screen

<!-- rule: H1-037 -->

- **WHEN** the card "no overlay" is shown in the position step
- **THEN** Its small screen shows no pill; the other cards show the pill at the top or the bottom.

#### Scenario: "System" is shown half light and half dark

<!-- rule: H1-038 -->

- **WHEN** the card System is shown in the theme step
- **THEN** It shows a light and a dark half.

#### Scenario: The live text preview starts from the app's defaults

<!-- rule: Z1-205 -->

- **WHEN** The live text preview is shown without own values
- **THEN** It uses the defaults of the app: width 460, text size 15, 6 lines, no fade.
- **NEVER** A preview that differs from the real box.

#### Scenario: The live text preview grows word by word

<!-- rule: Z1-207 -->

- **WHEN** The live text preview runs
- **THEN** One word more every 260 ms, then a pause and again from the start; a full box or less motion shows the whole text at once.

#### Scenario: Chinese and Japanese samples grow character by character

<!-- rule: Z1-206 -->

- **WHEN** The app language is Chinese or Japanese, whose sample sentence has no spaces
- **THEN** The sentence appears one character at a time, without added spaces.
- **NEVER** The whole sentence appears at once.

#### Scenario: The preview of a fading box fades

<!-- rule: Z1-208 -->

- **WHEN** The live text box is set to fade out and its preview is shown
- **THEN** The box fades out about a second and a half after the last word; without that setting, or with less motion, it stays.

#### Scenario: With less motion a preview stands still at a telling moment

<!-- rule: Z1-202 -->

- **WHEN** The system asks for less motion and a preview of the Appearance setup is shown
- **THEN** It stands still at a telling moment (2.6 s in), with sound bars and a progress of 43 percent.
- **NEVER** Moving pictures, or an empty pill.

#### Scenario: A preview that is gone uses no more time

<!-- rule: Z1-203 -->

- **WHEN** A preview leaves the page
- **THEN** Its clock stops.
- **NEVER** Old clocks go on and slow the app down.

### Requirement: The Jumper guide remembers places by showing them

The Jumper guide SHALL let the user click into the field to be remembered during a short countdown, for up to eleven places, and SHALL count a place only when it was really remembered.

#### Scenario: Opening the guide changes nothing

<!-- rule: K4-088 -->

- **WHEN** The Jumper setup is opened
- **THEN** It starts at the first step with "Both" and "No, just the field" marked, and nothing is changed until a step is saved or a place is remembered.
- **NEVER** A guide that is opened and closed again changes the Jumper.

#### Scenario: Five numbered steps and an end page

<!-- rule: K4-089 -->

- **WHEN** The user goes through the Jumper setup
- **THEN** It says step 1 to 5 of 5; the last page has no number; Back is missing on the first and the last page.

#### Scenario: The first step asks what the Jumper is for

<!-- rule: K4-091 -->

- **WHEN** The first step of the Jumper setup asks what the Jumper is for
- **THEN** Three answers can be chosen, one at a time: jump there, let dictation land there, or both.

#### Scenario: Skipping the first step keeps the delivery as it was

<!-- rule: K4-090 -->

- **WHEN** The first step of the Jumper setup is skipped
- **THEN** The next step opens and the way dictation is delivered stays as it was.
- **NEVER** Skipping stores the marked goal.

#### Scenario: A countdown leaves time to click into the field

<!-- rule: G-504 -->

- **WHEN** a place is being captured
- **THEN** The page counts down so that the user can click into the field.

#### Scenario: The place in focus after 5 seconds is remembered

<!-- rule: G-137 -->

- **WHEN** "Show me the place" or "Add another place" is pressed
- **THEN** After 5 seconds the place that has the focus, normally the field the user clicked into, is stored in the slot; a refusal (a password field, a window of Handy itself) is shown on the page.
- **NEVER** A failed attempt is counted as a place.

#### Scenario: The mouse choice is stored with each place

<!-- rule: G-136 -->

- **WHEN** A place is being remembered
- **THEN** The choice made before about the mouse position is saved for that slot.

#### Scenario: Places fill Hot 1, Hot 2 and then the slots 1 to 9

<!-- rule: K4-087 -->

- **WHEN** Places are added one after the other in the Jumper setup
- **THEN** The first place goes to Hot 1, the next ones to Hot 2 and the slots 1 to 9; after eleven places no further one is offered.
- **NEVER** A place is stored in a slot that does not exist.

#### Scenario: Further places use empty slots first

<!-- rule: G-138 -->

- **WHEN** A second or later place is added
- **THEN** An empty slot is used before one the user filled earlier.
- **NEVER** A filled slot from Hot 2 on is overwritten while empty slots are left.

#### Scenario: A failed second try keeps the place

<!-- rule: H1-016 -->

- **WHEN** A place is shown again and this fails
- **THEN** The place stays in the list with its earlier target, and the reason is shown.
- **NEVER** The list loses a place because a new try failed.

#### Scenario: The app name beside a place follows changes

<!-- rule: H1-021 -->

- **WHEN** a slot changes while the Jumper setup is open
- **THEN** The app name beside the place follows at once.

#### Scenario: The shortcuts page shows the shortcuts of the places

<!-- rule: H1-019 -->

- **WHEN** the shortcuts page of the Jumper setup opens
- **THEN** It shows the Set and Jump shortcut of every place just remembered; with none it shows those of Hot 1.
- **NEVER** An empty page.

#### Scenario: The test page says when there is no place to test

<!-- rule: H1-020 -->

- **WHEN** the test page of the Jumper setup opens and no place was remembered
- **THEN** A line says so instead of a list of test buttons.

#### Scenario: "Have my dictation land there" and "Both" send the takes of both shortcuts to the first place

<!-- rule: M2-003 -->

- **WHEN** The first step of the Jumper setup is saved with "Have my dictation land there" or with "Both"
- **THEN** From then on a take that is finished with Transcribe and a take that is finished with Transcribe & Submit are both delivered to Hot 1, the slot of the first place.
- **NEVER** Only one of the two shortcuts delivers to the place.

#### Scenario: Saving the places step keeps the places after a restart

<!-- rule: M2-004 -->

- **WHEN** Save & next is pressed on the places step of the Jumper setup after at least one place was remembered
- **THEN** "Remember slots across restarts" is switched on, so the places are still there when Handy is started again; with Skip, or without a place, that switch stays as it was.
- **NEVER** The places shown in the guide are gone after a restart.

#### Scenario: The test page has a button for each place that really jumps there

<!-- rule: M2-005 -->

- **WHEN** The test page of the Jumper setup is open and places were remembered
- **THEN** Each place has its own row with its number, its app and the button "Jump there"; the button really brings the window of that place to the front, like its Jump shortcut.
- **NEVER** The button only shows an example.

### Requirement: The Post-processing guide goes from a prompt to a real try

The Post-processing guide SHALL take the user from a prompt and a provider to a shortcut and a real try, and SHALL switch post-processing on only when the prompt step is saved.

#### Scenario: Four numbered steps and an end page

<!-- rule: K1-156 -->

- **WHEN** The Post-processing setup is walked through
- **THEN** The steps are prompt, provider, shortcut, try it and the end, counted as 'Step N of 4'; Back is missing on the first and the last page, and 'Close setup' keeps what was saved.

#### Scenario: Only saving the prompt step switches post-processing on

<!-- rule: G-145 -->

- **WHEN** The prompt step is saved
- **THEN** Post-processing is switched on; Skip leaves it as it was.
- **NEVER** A user who skipped finds dictations rewritten.

#### Scenario: An own prompt needs a text

<!-- rule: G-148 -->

- **WHEN** Own prompt is chosen and its text is empty
- **THEN** Save & next is blocked.

#### Scenario: An own prompt without a name gets the example name

<!-- rule: K1-157 -->

- **WHEN** An own prompt is written in the setup without a name
- **THEN** It is saved under the name that the empty field shows as an example ("My prompt" in English).
- **NEVER** A prompt without a name stands in the list.

#### Scenario: Try it uses the real provider and prompt

<!-- rule: H1-025 -->

- **WHEN** The try-out at the end of the Post-processing setup is started
- **THEN** The sample goes through the real provider and prompt; the answer, or a line that none came, is shown on the page.
- **NEVER** A failure shows nothing.

#### Scenario: A new try clears the old answer

<!-- rule: Z7-293 -->

- **WHEN** The try-out is started again
- **THEN** The old answer and the old error disappear first.
- **NEVER** An old answer is taken for the new one.

#### Scenario: A failed try can be repeated

<!-- rule: Z7-294 -->

- **WHEN** The AI does not answer in the try-out
- **THEN** The page says that no answer came, and the try-out can be started again.

#### Scenario: A try needs a sample text

<!-- rule: G-151 -->

- **WHEN** The sample text is empty or a try-out is running
- **THEN** The try-out cannot be started.

#### Scenario: The saved prompt, a ready one or an own one, is the one in use

<!-- rule: M2-007 -->

- **WHEN** The prompt step of the Post-processing setup is saved with Save & next
- **THEN** The marked prompt becomes the prompt in use; an own prompt is first added to the list of prompts and then used.
- **NEVER** The own prompt is stored, but takes are still rewritten with the old one.

#### Scenario: The prompt step lists all stored prompts and marks the one in use

<!-- rule: M2-008 -->

- **WHEN** The prompt step of the Post-processing setup opens
- **THEN** Every stored prompt has a card with its name and the beginning of its text, and "Write my own" stands below them; the prompt in use is marked, or the first one when none was chosen yet.
- **NEVER** A returning user finds another prompt marked than the one in use.

### Requirement: The provider step asks for what is missing and spares the rest

The provider step SHALL show for each AI provider whether it is ready, SHALL NOT ask for a key for a server on this PC, and SHALL change no other provider than the one the user edits.

#### Scenario: Only providers that can answer are listed

<!-- rule: G-146 -->

- **WHEN** Providers are listed in the setup
- **THEN** The local token counter, which cannot answer a chat, is not listed.

#### Scenario: A card says whether the provider is ready

<!-- rule: G-506 -->

- **WHEN** A provider is shown on its card
- **THEN** It says "Ready" when it has a model, and a key where one is needed; a server on this PC without a model says "Needs a model", an online provider without a key "Needs a key".

#### Scenario: The card follows the typing

<!-- rule: H1-024 -->

- **WHEN** a key or model is typed for a provider in the setup
- **THEN** Its card says at once whether it is ready, before anything is saved.

#### Scenario: Each status has its own icon and word

<!-- rule: H1-028 -->

- **WHEN** a provider card in a setup shows its status
- **THEN** Ready, needs a key and needs a model each have their own icon and word; only needs a model is amber.
- **NEVER** The status can be told by colour alone.

#### Scenario: A long model name is cut on one line

<!-- rule: K1-117 -->

- **WHEN** A provider card in the Post-processing setup has a long model name
- **THEN** The name stays on one line and is cut at the end; on the large cards the text wraps.

#### Scenario: A server on this PC is not asked for a key

<!-- rule: G-143 -->

- **WHEN** The setup says which provider needs a key
- **THEN** An OpenAI-compatible server on this PC (localhost, 127.0.0.1 or [::1]) is not asked for one.

#### Scenario: No key field where no key is needed

<!-- rule: G-150 -->

- **WHEN** the chosen provider needs no key
- **THEN** No key field is shown.

#### Scenario: The key is saved before models are listed

<!-- rule: G-147 -->

- **WHEN** "List models" is pressed right after a key was typed
- **THEN** The key is saved first, then the list is asked for.
- **NEVER** The list is asked for with the old key.

#### Scenario: Without a model list the name can be typed

<!-- rule: G-505 -->

- **WHEN** the provider gives no model list
- **THEN** The model name can be typed.

#### Scenario: Only the edited provider changes

<!-- rule: Z7-292 -->

- **WHEN** Key, address and model of a provider are saved in the setup
- **THEN** Only these three fields of this provider change, in the same list the settings show under LLM providers.
- **NEVER** The token counter or another provider is lost from the list.

#### Scenario: Without a provider the step can only be skipped

<!-- rule: Z7-291 -->

- **WHEN** No provider is there to be chosen on the provider step
- **THEN** "Save & next" cannot be pressed and the list of providers is not touched; Skip goes on.

#### Scenario: The saved provider is the one post-processing uses

<!-- rule: M2-006 -->

- **WHEN** The provider step of the Post-processing setup is saved with Save & next
- **THEN** The marked provider is the one that post-processing uses from then on, also for the try-out in the guide; Skip leaves the choice as it was.
- **NEVER** Takes still go to the provider that was chosen before.

### Requirement: The Remote Desktop guide goes on only when Shortcut Keeper works

The Remote Desktop guide SHALL make sure that Shortcut Keeper is switched on and can run on this PC before it lets the user choose the shortcuts to keep.

#### Scenario: The switch step waits until Shortcut Keeper is on

<!-- rule: G-153 -->

- **WHEN** Shortcut Keeper is off on its step
- **THEN** The setup cannot go on until it is switched on; Back and Close still work.

#### Scenario: A Shortcut Keeper that cannot run does not count as on

<!-- rule: G-152 -->

- **WHEN** Shortcut Keeper cannot run on this PC now, or only after a restart of Handy
- **THEN** The setup says so and does not count it as switched on.

#### Scenario: The four shortcuts used most in a session are offered

<!-- rule: H2-106 -->

- **WHEN** The shortcuts step of the Remote Desktop setup is open
- **THEN** Transcribe, Transcribe & Submit, Paste Last and Cancel are offered.
- **NEVER** A shortcut that Shortcut Keeper never keeps, such as push-to-talk, is offered.

#### Scenario: Each shortcut has its "Keep on this PC" box

<!-- rule: G-507 -->

- **WHEN** the shortcuts step of the Remote Desktop setup opens
- **THEN** Each row has the Keep on this PC box, as on the Shortcuts page.

#### Scenario: The try page shows live whether Shortcut Keeper is active

<!-- rule: M2-009 -->

- **WHEN** The try page of the Remote Desktop setup is open and the user clicks into a Remote Desktop session
- **THEN** The page shows the live state of Shortcut Keeper, the same line as on the Shortcuts page: it changes from waiting to active while the session has the keyboard and at least one shortcut is ticked.
- **NEVER** The user has to guess whether the session was recognised.

### Requirement: The History tour shows the way and ends in History

The History tour SHALL explain History in six pages without changing any recording, and SHALL end on the list of recordings.

#### Scenario: Six pages in a fixed order

<!-- rule: K4-139 -->

- **WHEN** Next is pressed in the History tour
- **THEN** It goes through six pages in this order: overview, find, name, menu, combine, settings for combining; closing it earlier leaves History as it was.

#### Scenario: The last page holds real settings

<!-- rule: K4-140 -->

- **WHEN** The last page of the History tour opens
- **THEN** It shows the real settings for combining; a change there is a real change, not an example.
- **NEVER** The user sets something that has no effect.

#### Scenario: The tour ends on the recordings

<!-- rule: G-135 -->

- **WHEN** the History tour ends
- **THEN** History opens on Recordings.
