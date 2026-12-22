# first-start-setup

## Purpose

The way from the first start to the first dictation: the permission screen of macOS and the setup that asks for languages, a speech model, the basic shortcuts and the microphone and lets the user try a take. The setups for Appearance, Jumper, Post-processing, History and Remote Desktop belong to guided-setups; the full list of models belongs to model-library.

## Requirements

### Requirement: The setup opens when no speech model can be used

Handy SHALL open the first-start setup in its window when its check at the start finds no usable speech model, and SHALL skip the setup when it finds one; on macOS a missing permission is asked for first. The user can skip the setup and start it again later.

#### Scenario: No usable model: the setup opens

<!-- rule: P-320 -->

- **WHEN** Handy starts and no usable speech model exists
- **THEN** The first-start setup opens in the main window, on macOS after the permission screen.
- **NEVER** The pages of the app open first, without the setup.

#### Scenario: One usable model: no first start

<!-- rule: Z5-178 -->

- **WHEN** Handy starts and finds at least one usable speech model
- **THEN** The app opens without the setup, on macOS after the permission screen if a permission is missing; only when it finds none it is a first start.
- **NEVER** A user with a working model has to go through the setup.

#### Scenario: An online or server engine counts only when it is set up

<!-- rule: P-321 -->

- **WHEN** Only online or server engines are there
- **THEN** One counts as usable only when it has what it needs: an address for the OpenAI-compatible API and for the own STT server, address and key for OpenRouter, a key and a valid function id for NVIDIA.
- **NEVER** An engine without its settings keeps the setup from opening.

#### Scenario: Nothing is drawn until the start checks are finished

<!-- rule: G-026 -->

- **WHEN** The checks at the start are not finished yet
- **THEN** The window stays empty until they are.
- **NEVER** The setup flashes up for a returning user.

#### Scenario: Starting the basic setup again takes over the whole window

<!-- rule: G-020 -->

- **WHEN** The user starts the basic setup again from the Setups page
- **THEN** The first-start setup replaces the whole window until it is finished or skipped.
- **NEVER** The setup runs in a corner of the settings.

#### Scenario: Every run begins on the welcome page with nothing marked

<!-- rule: K3-110 -->

- **WHEN** The first setup opens, also when it is started again later
- **THEN** It begins on the welcome page, no language is marked, and the model step shows the suggestions and not the whole list.
- **NEVER** The setup starts in the middle, or with languages the user did not pick.

### Requirement: macOS asks for its two permissions first

On macOS Handy SHALL ask for a missing Accessibility or Microphone permission before the app or the setup opens, and SHALL go on by itself when both are given; Windows and Linux users never see this screen.

#### Scenario: A returning Mac user without a permission sees the permission screen first

<!-- rule: G-024 -->

- **WHEN** On macOS a returning user starts Handy and the Accessibility or the Microphone permission is missing, for example after a new build or a reset
- **THEN** The permission screen is shown before the app.
- **NEVER** The app opens without being able to record or paste, and without a reason.

#### Scenario: After the permissions: the app for a returning user, the setup for a new one

<!-- rule: G-025 -->

- **WHEN** The permission screen is finished
- **THEN** A returning user goes to the app, a new user to the setup.
- **NEVER** A returning user has to go through the setup again.

#### Scenario: Windows and Linux skip the permission screen

<!-- rule: G-102 -->

- **WHEN** Handy starts for the first time on Windows or Linux
- **THEN** The permission screen is left at once and the setup opens.
- **NEVER** A permission screen for macOS that cannot be completed.

#### Scenario: The permission screen can ask for and read both permissions

<!-- rule: K6-092 -->

- **WHEN** The permission screen of macOS is shown
- **THEN** It can ask for the permissions Accessibility and Microphone and read whether they are given.
- **NEVER** A permission cannot be asked for, so Handy cannot be set up on a Mac.

#### Scenario: Both permissions already given: the screen leaves by itself

<!-- rule: G-496 -->

- **WHEN** both permissions were given before the screen opened
- **THEN** The screen leaves by itself.

#### Scenario: Both given: a short "All set!" and the setup goes on

<!-- rule: G-105 -->

- **WHEN** Both permissions are allowed
- **THEN** A success screen is shown for a moment and Handy goes on by itself.
- **NEVER** The user has to look for a button to go on.

#### Scenario: The microphone list is fresh after the permissions

<!-- rule: P-316 -->

- **WHEN** Both permissions are granted on macOS
- **THEN** Handy goes on by itself, with a list of microphones that was read again.
- **NEVER** An empty list of microphones.

#### Scenario: The permission check fails: the app opens anyway

<!-- rule: H1-045 -->

- **WHEN** On macOS the permission check itself fails at the start of a returning user
- **THEN** The app opens as if the permissions were there.
- **NEVER** The app stays blank because a check failed.

### Requirement: The permission screen shows the true state of each permission

Each permission SHALL have its own card that shows whether it is given, awaited or still to be asked for. After Grant Permission was pressed, a permission given in the System Settings SHALL be noticed without a restart.

#### Scenario: A turning wheel until both answers are in

<!-- rule: K3-157 -->

- **WHEN** The permission screen opens on macOS and the two answers are not in yet
- **THEN** A turning wheel is shown and no "Grant Permission" button.
- **NEVER** A button to allow something that is already allowed.

#### Scenario: Each card shows its own state

<!-- rule: G-497 -->

- **WHEN** one permission is given and the other not
- **THEN** Each card shows its own state: given, waiting, or a button to allow it.

#### Scenario: Accessibility: the system asks, the card waits

<!-- rule: Z4-286 -->

- **WHEN** Grant Permission is pressed for Accessibility on macOS
- **THEN** The system's own question is opened, the card says waiting and Handy looks every second whether it was allowed.
- **NEVER** The card still asks after the user allowed it.

#### Scenario: Accessibility cannot be asked for: the button stays

<!-- rule: Z4-287 -->

- **WHEN** The question for Accessibility cannot be opened
- **THEN** The button stays, so the user can press it again.
- **NEVER** The card waits for something that was never asked.

#### Scenario: Microphone: the system asks, the card waits

<!-- rule: Z4-288 -->

- **WHEN** Grant Permission is pressed for the microphone on macOS
- **THEN** The system's own question is opened, the card says waiting and Handy looks every second whether it was allowed.

#### Scenario: Microphone cannot be asked for: the button stays

<!-- rule: Z4-289 -->

- **WHEN** The question for the microphone cannot be opened
- **THEN** The button stays, so the user can press it again.
- **NEVER** The card waits for ever.

#### Scenario: A permission given in the System Settings is noticed within a second

<!-- rule: K3-159 -->

- **WHEN** The user pressed Grant Permission and then allows the permission in the System Settings
- **THEN** The screen notices it within about a second, with no further click in Handy.
- **NEVER** The user has to restart the app.

#### Scenario: Accessibility given: typing and shortcuts work without a restart

<!-- rule: G-103 -->

- **WHEN** On macOS the permission screen finds that Accessibility is allowed, at its start or within a second after the user allowed it
- **THEN** Typing and shortcuts are switched on at once.
- **NEVER** A restart is needed.

#### Scenario: Two buttons pressed one after the other start one check

<!-- rule: K3-158 -->

- **WHEN** The user presses the buttons for both permissions one after the other
- **THEN** One check per second looks for both; it is not started twice.
- **NEVER** The screen goes on twice or skips a step of the setup.

#### Scenario: Closing the screen ends its checks

<!-- rule: K3-160 -->

- **WHEN** The permission screen closes
- **THEN** The checks and the waiting step forward stop.
- **NEVER** The setup jumps forward later by itself.

#### Scenario: The card in the app goes away without a restart

<!-- rule: Z2-264 -->

- **WHEN** On macOS the user gave the Accessibility permission and presses the button of the card in the app again
- **THEN** The permission is read anew and the card goes away without a restart; if it is still missing the card stays.
- **NEVER** The card still asks although the permission is there.

### Requirement: The setup never locks the user in

On every page of the setup but the last the user SHALL be able to leave the whole setup, and the steps with a choice can be skipped one by one, without losing what is already set and without a setting being changed by skipping.

#### Scenario: Skip setup is on every page but the last

<!-- rule: P-322 -->

- **WHEN** Any page of the setup except the last one is open
- **THEN** "Skip setup" ends all of it; languages, model, shortcuts and microphone also have a Skip button of their own, and "Try it" can be passed with Next.
- **NEVER** The user is locked in.

#### Scenario: Skip setup keeps what is set and what downloads

<!-- rule: G-131 -->

- **WHEN** The user presses "Skip setup"
- **THEN** The app opens; what was already saved stays and a running download goes on.
- **NEVER** A started download is lost.

#### Scenario: Skip on a step opens the next one without saving

<!-- rule: G-120 -->

- **WHEN** Skip is pressed on the language or the model step
- **THEN** The next step opens and nothing of this step is saved; on the shortcuts and microphone steps each change is saved as it is made and stays.
- **NEVER** A skipped choice changes a setting.

#### Scenario: Skip or Back on the language step changes no setting

<!-- rule: G-119 -->

- **WHEN** Skip or Back is pressed on the language step
- **THEN** The language setting is not changed; only Save & next writes it.

#### Scenario: One page at a time, in a fixed order

<!-- rule: K3-111 -->

- **WHEN** The user goes through the first setup
- **THEN** Exactly one page is on the screen at a time: welcome, languages, model, shortcuts, microphone, try it, the end.
- **NEVER** A page is left out or two are mixed.

#### Scenario: No Back button on the first and the last page

<!-- rule: G-132 -->

- **WHEN** the welcome or the last page is shown
- **THEN** There is no Back button.

#### Scenario: No Skip button where there is nothing to skip

<!-- rule: G-133 -->

- **WHEN** The welcome page, "Try it" or the last page is open
- **THEN** It has no Skip button; its main button leads on.
- **NEVER** A Skip button that does the same as the main button.

#### Scenario: The five steps are numbered, the welcome and the last page are not

<!-- rule: M1-029 -->

- **WHEN** One of the five steps of the first setup is open: languages, model, shortcuts, microphone or Try it
- **THEN** At the top stands its number, from "Step 1 of 5" to "Step 5 of 5", with a bar of five parts that is filled up to this step. The welcome page and the last page have no number.
- **NEVER** The user cannot see how much of the setup is still to come.

### Requirement: The languages picked decide what Handy listens for

On the language step the user SHALL be able to find and mark every language that some speech model understands, and the choice SHALL become the spoken-language setting only with Save & next.

#### Scenario: One language is set as spoken, several mean automatic detection

<!-- rule: G-118 -->

- **WHEN** Save & next is pressed on the language step
- **THEN** With exactly one language picked, that language becomes the spoken one; with two or more, automatic detection is set.
- **NEVER** A second language is transcribed as the first.

#### Scenario: No language picked: the setting stays

<!-- rule: H1-005 -->

- **WHEN** Save & next is pressed on the language step with no language picked
- **THEN** The spoken language setting stays as it was.
- **NEVER** A returning user loses the language that was set.

#### Scenario: A click marks a language, a second click unmarks it

<!-- rule: K3-112 -->

- **WHEN** A language is clicked on the language step
- **THEN** It is marked, a second click takes the mark away; several can be marked; a screen reader is told which are marked.
- **NEVER** A click on a second language takes away the first.

#### Scenario: Only languages that a speech model understands are offered

<!-- rule: G-117 -->

- **WHEN** The language step lists the languages
- **THEN** Only languages that at least one speech model in the list understands are offered.
- **NEVER** The user picks a language that no model can transcribe.

#### Scenario: Without a search: common languages, then the picked ones

<!-- rule: H1-002 -->

- **WHEN** the language step is open and nothing is typed in its search
- **THEN** A short list of common languages is shown, followed by every other language the user already picked.
- **NEVER** A picked language disappears from view when the search is cleared.

#### Scenario: A language is found by its own-language name, English name or code

<!-- rule: H1-003 -->

- **WHEN** text is typed in the language search of the first setup
- **THEN** A language is found by its name in the app language, its English name or its code.
- **NEVER** A user whose app is not in English has to guess the English name.

#### Scenario: No name in the app language: the English name is shown

<!-- rule: Z8-276 -->

- **WHEN** The system has no name for a language in the language of the app
- **THEN** The English name is shown, and the code only if there is no English name either.
- **NEVER** A code such as "yue" without a name, a blank line, or a page that does not open.

#### Scenario: Names are in the app language with a capital letter

<!-- rule: Z8-275 -->

- **WHEN** languages are offered in the setup
- **THEN** Their names are in the language of the app and start with a capital letter.

#### Scenario: A search without a match says so

<!-- rule: G-124 -->

- **WHEN** the language search on the language step matches nothing
- **THEN** A line says so.

#### Scenario: The picked languages are named under the list and again on the model step

<!-- rule: M2-001 -->

- **WHEN** One or more languages are marked on the language step
- **THEN** A line under the list names all of them, and the text of the model step names them again, so the user sees what the three suggestions are based on; with no language marked neither names one.
- **NEVER** The user cannot tell for which languages the models are suggested.

### Requirement: The suggested models suit the languages and need nothing else

The model step SHALL suggest up to three different models that run on this computer, understand every picked language and need no key or extra software; all other models stay one click away.

#### Scenario: A suggested model knows every picked language

<!-- rule: K4-145 -->

- **WHEN** Several languages are picked in the setup, or none
- **THEN** A model is suggested only when it knows every picked language; with none picked the language rules out only the model tuned for Chinese.
- **NEVER** The user gets a model that cannot understand one of the picked languages.

#### Scenario: Only local models that need no setup are suggested

<!-- rule: P-324 -->

- **WHEN** Models are suggested in the setup
- **THEN** Only models that understand every picked language and run on this computer without a key or extra software are suggested: no online engine, no own STT server and no FastFlowLM engine.
- **NEVER** A model that needs a key or extra software is suggested.

#### Scenario: The user's own Whisper files are not suggested

<!-- rule: G-113 -->

- **WHEN** the user has own Whisper files
- **THEN** They are not proposed as a suggestion.

#### Scenario: The recommended model is the balanced one when it fits

<!-- rule: G-114 -->

- **WHEN** The setup proposes a balanced model
- **THEN** It is the recommended model if that one understands the picked languages, otherwise the one with the best mix of accuracy and speed.
- **NEVER** A model that lacks a picked language is called balanced.

#### Scenario: Most accurate, Balanced and Fastest are three different models

<!-- rule: H1-014 -->

- **WHEN** The model step shows its suggestions
- **THEN** "Most accurate", "Balanced" and "Fastest" are three different models; with fewer fitting models fewer cards are shown.
- **NEVER** The same model is offered twice under two names.

#### Scenario: The model tuned for Chinese is suggested only for Chinese

<!-- rule: H1-013 -->

- **WHEN** models are suggested and no Chinese language was picked
- **THEN** The model tuned for Chinese is not suggested; it stays in See all models.
- **NEVER** A user who speaks another language is offered a Chinese model as the most accurate one.

#### Scenario: A model is already chosen when the step opens

<!-- rule: P-325 -->

- **WHEN** The model step opens and nothing was picked
- **THEN** The model in use is marked, otherwise the balanced suggestion.
- **NEVER** The user goes on with Next without a model although one fits.

#### Scenario: One button switches between suggestions and all models

<!-- rule: K3-113 -->

- **WHEN** The button under the suggestions of the model step is pressed
- **THEN** It switches between the three suggestions and all models, and its text says what the next press does; the model picked stays picked.
- **NEVER** The user is stuck in the long list.

#### Scenario: "See all models" opens the whole list with a search

<!-- rule: G-501 -->

- **WHEN** "See all models" is pressed on the model step
- **THEN** Every model of the list is offered, with a search by name; before that only the suggestions are shown.
- **NEVER** A model that is not suggested cannot be chosen in the setup.

#### Scenario: All models: those that fit all languages first, then by size

<!-- rule: H1-006 -->

- **WHEN** See all models is open on the model step
- **THEN** Models that understand every picked language come first; within each group the smaller download comes first.

#### Scenario: A model that lacks a picked language says so

<!-- rule: G-126 -->

- **WHEN** "See all models" is open and a listed model does not understand every picked language
- **THEN** A line at its card says so.
- **NEVER** The user picks a model that does not understand one of the languages without knowing it.

### Requirement: The picked model downloads in the background and is then used

Handy SHALL fetch the picked model while the user goes on with the setup and make it the dictation model as soon as it is ready. When the download fails, the model step says so.

#### Scenario: "Download and continue": the download runs while the setup goes on

<!-- rule: G-134 -->

- **WHEN** The picked model is not on this computer yet
- **THEN** The main button says "Download and continue"; the download goes on in the background while the next steps are done.
- **NEVER** The user has to wait for the download.

#### Scenario: The model is used once it is unpacked, even after the setup

<!-- rule: G-019 -->

- **WHEN** The model chosen in the setup is still downloading or unpacking when the setup ends
- **THEN** It becomes the dictation model as soon as it is ready, also after the setup was left.
- **NEVER** It is selected before it is unpacked.

#### Scenario: A model that is already here is used at once

<!-- rule: G-166 -->

- **WHEN** Save & next is pressed on the model step with a model that is already on this computer but not in use
- **THEN** It becomes the dictation model at once, without a download.
- **NEVER** A model that is there is downloaded again.

#### Scenario: Picking another model cancels the first download

<!-- rule: G-122 -->

- **WHEN** The user goes back to the model step while the first model still downloads and continues with another one that must be downloaded too
- **THEN** The first download is cancelled and the new one starts.
- **NEVER** Two big downloads run.

#### Scenario: Only a failure of the last pick is shown

<!-- rule: G-500 -->

- **WHEN** the download of the picked model fails and another was picked meanwhile
- **THEN** Only a failure of the last pick is shown.

#### Scenario: A failed download is named on the model step and can be tried again

<!-- rule: G-125 -->

- **WHEN** The download of the chosen model fails in the setup
- **THEN** The model step says that the download failed, and the same or another model can be chosen again; until then the model that was in use before, if there was one, counts as the chosen one.
- **NEVER** The setup waits for good.

#### Scenario: Cancel on a card stops the download and the later switch

<!-- rule: Z8-277 -->

- **WHEN** a download is cancelled on a card of the setup
- **THEN** It stops, and that model is no longer the one that will be used when it lands; another pick stays.
- **NEVER** A cancelled model is switched to later.

#### Scenario: Later steps speak about the picked model

<!-- rule: H1-011 -->

- **WHEN** A model was picked in the setup but is not in use yet
- **THEN** "Try it" and the last page speak about the picked model.
- **NEVER** The steps name a model that the user has just replaced.

### Requirement: The basic shortcuts and the microphone are shown with what counts now

The setup SHALL show the basic shortcuts with their default keys and a fresh list of microphones, and SHALL save each change as it is made.

#### Scenario: The three basic shortcuts are listed

<!-- rule: G-127 -->

- **WHEN** The shortcuts step opens
- **THEN** Transcribe, push-to-talk and Cancel are listed.
- **NEVER** One of the basic shortcuts is missing from the step.

#### Scenario: The default keys stand under each shortcut

<!-- rule: H1-007 -->

- **WHEN** a basic shortcut is shown in the first setup
- **THEN** Its default keys are named under it, also after the user changed it.

#### Scenario: Windows: a line points to the Remote Desktop setup

<!-- rule: H1-008 -->

- **WHEN** the shortcuts step is shown on Windows
- **THEN** A line points to the Remote Desktop setup, which keeps chosen shortcuts on this PC; macOS and Linux do not show it.

#### Scenario: The microphones are read again when the step opens

<!-- rule: G-115 -->

- **WHEN** the microphone step opens
- **THEN** The list of microphones is read again.
- **NEVER** A headset plugged in during the setup is missing.

### Requirement: "Try it" shows what a first take does

On "Try it" the shortcuts SHALL work, the page SHALL show whether Handy listens, is paused, works on the text or has a problem with the microphone, and the text of the take SHALL appear on the page.

#### Scenario: The shortcuts work from this step on

<!-- rule: P-328 -->

- **WHEN** "Try it" opens on a first start
- **THEN** The shortcuts work from here on and the text appears on this page, whatever the paste method is.
- **NEVER** The user presses the taught key and nothing happens.

#### Scenario: The page names what the take is doing

<!-- rule: H1-009 -->

- **WHEN** a take runs on the Try it step
- **THEN** The page names what happens now: listening with the keys to press, paused, transcribing (with a percentage and a bar once known), processing, or the microphone problem.
- **NEVER** A blank box leaves the user guessing.

#### Scenario: The text of the take stands in the box

<!-- rule: K3-116 -->

- **WHEN** A take of the Try it step is done
- **THEN** Its text stands in the box; before the first take the box holds a hint what to do.
- **NEVER** An empty box, or the text goes only to another window.

#### Scenario: A new take clears the last text

<!-- rule: G-499 -->

- **WHEN** A new take starts on "Try it"
- **THEN** The text of the last try goes.
- **NEVER** The user takes the old text for the new one.

#### Scenario: No model yet: the page says so or shows the download

<!-- rule: G-128 -->

- **WHEN** Try it is opened and no model was chosen
- **THEN** The step says that no model was chosen; while it downloads the percentage is shown instead.

#### Scenario: The download line has a name and a whole percentage

<!-- rule: K3-114 -->

- **WHEN** The picked model downloads while Try it is open
- **THEN** The line names the model and a whole percentage; before the first figure it is 0 %.
- **NEVER** "undefined %" or "NaN %".

#### Scenario: A microphone problem stays on screen

<!-- rule: G-116 -->

- **WHEN** the try-out take could not start because of the microphone
- **THEN** The reason stays on screen after the app went back to idle.

#### Scenario: A microphone problem has a warning sign, not the recording dot

<!-- rule: K3-115 -->

- **WHEN** The microphone cannot be used on the Try it step
- **THEN** A warning sign stands before the reason, not the red recording dot.
- **NEVER** It looks as if a take was running.

### Requirement: The last page tells how to dictate and what else can be set up

The last page SHALL name the shortcut that is set now, SHALL say when the picked model is still downloading, and SHALL offer only further setups that work on this system.

#### Scenario: The keys that are set now are named

<!-- rule: K3-117 -->

- **WHEN** The last page of the first setup opens
- **THEN** It names the keys of Transcribe that are set now; if that shortcut is switched off no keys are named.
- **NEVER** The page teaches the default keys although the user changed them.

#### Scenario: A model still downloading is named with its percentage

<!-- rule: H1-010 -->

- **WHEN** the last page of the first setup opens while the picked model still downloads
- **THEN** It names the model that was picked and its percentage, not the model that was in use before.
- **NEVER** The user is told that Handy is ready while the picked model still downloads.

#### Scenario: Appearance first, then Post-processing, then the Jumper

<!-- rule: H1-012 -->

- **WHEN** The last page of the setup is shown
- **THEN** Appearance is offered first and marked as recommended, then Post-processing, then (on Windows) the Jumper; all are optional.
- **NEVER** The user believes that more setups are needed.

#### Scenario: macOS and Linux: the Jumper is not offered

<!-- rule: G-129 -->

- **WHEN** The last page lists further setups on macOS or Linux
- **THEN** The Jumper is not listed.
- **NEVER** A setup that works on Windows only is started.

#### Scenario: A chosen setup is already open when the app appears

<!-- rule: G-130 -->

- **WHEN** A further setup is chosen on the last page
- **THEN** The first setup closes and the chosen one is already open on the Setups page.
- **NEVER** The user has to look for it again.

#### Scenario: The last page names the speech model or says that none is chosen

<!-- rule: M2-002 -->

- **WHEN** The last page of the first setup opens and no download of the picked model is running
- **THEN** It names the speech model that was picked or is in use; when there is none, it says that no model is chosen yet and that one can be picked on the Models page.
- **NEVER** The setup ends without a word about the missing model.
