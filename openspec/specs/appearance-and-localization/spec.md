# appearance-and-localization

## Purpose

This capability covers how Handy looks and which language it speaks: the light, dark or system look, the 17 interface languages, Arabic from right to left, the look of buttons, fields and help texts, the sign of the app, and the previews of the Appearance setup. The size, colours and buttons of the recording pill belong to recording-overlay, the steps of the Appearance setup to guided-setups, and the language that is dictated to language-and-translation.

## Requirements

### Requirement: The user chooses a light, a dark or the system's look

Handy SHALL offer System, Light and Dark, start with System, and show the main window and its messages in the chosen look at once, without a restart.

#### Scenario: System, Light and Dark are offered in this order

<!-- rule: K3-224 -->

- **WHEN** The theme list is opened
- **THEN** System, Light and Dark are offered, in this order; System follows the operating system.

#### Scenario: A fresh install follows the system

<!-- rule: H6-079 -->

- **WHEN** Handy is installed fresh
- **THEN** Handy follows the light or dark theme of the system.

#### Scenario: With System the window follows a change of the system at once

<!-- rule: G-005 -->

- **WHEN** the look is System and the operating system switches between light and dark
- **THEN** The main window follows at once; with Light or Dark chosen it ignores the change.
- **NEVER** A restart is needed.

#### Scenario: A chosen Light or Dark wins over the system

<!-- rule: G-004 -->

- **WHEN** app theme is Light or Dark
- **THEN** The app uses that theme whatever the system theme is.
- **NEVER** A system theme change overrides an explicit choice.

#### Scenario: The choice is on two pages and the same on both

<!-- rule: K6-009 -->

- **WHEN** the user picks System, Light or Dark in Appearance
- **THEN** app_theme becomes "system", "light" or "dark"; the same row is on General > App and on the Appearance page, and both show the same choice; on every system.
- **NEVER** One page shows another theme than the one in use.

#### Scenario: Each of the three words is stored as that look

<!-- rule: Z3-057 -->

- **WHEN** The theme is chosen
- **THEN** "system", "light" and "dark" are stored as that theme and saved at once.
- **NEVER** One of the three words stores another look.

#### Scenario: An unknown word means System

<!-- rule: Z3-058 -->

- **WHEN** An unknown theme word is sent
- **THEN** A warning is logged and the system theme is stored.

#### Scenario: Other parts of the app are told about the new look

<!-- rule: Z3-060 -->

- **WHEN** The theme is changed
- **THEN** The event settings-changed is sent with setting "app_theme" and the chosen word.

### Requirement: The floating transcript has the same look as the main window

The floating transcript window SHALL change its look together with the main window, and on Windows and Linux it SHALL have the chosen look from its first moment. The pill, the live text box and the 'too quiet' box SHALL stay dark in every look.

#### Scenario: A new choice reaches the floating transcript at once

<!-- rule: Z3-059 -->

- **WHEN** the look is changed while the floating transcript exists
- **THEN** It takes the new look at once, together with the main window; the pill, the live text box and the 'too quiet' box stay dark in every look.
- **NEVER** A light transcript window stands beside a dark app until a restart.

#### Scenario: The chosen look counts from the start of Handy

<!-- rule: P-372 -->

- **WHEN** Handy starts on Windows or Linux with Light or Dark chosen
- **THEN** The floating transcript has this look when it is opened for the first time.
- **NEVER** The first floating transcript has the wrong look.

#### Scenario: No flash of the other look when the window loads

<!-- rule: Z2-233 -->

- **WHEN** The floating transcript window is made on Windows or Linux while Light or Dark is chosen
- **THEN** It has this look before it draws for the first time and after each reload.
- **NEVER** The other look flashes up.

#### Scenario: With System the helper windows follow the system themselves

<!-- rule: Z2-234 -->

- **WHEN** a helper window is made while System is chosen
- **THEN** Nothing is forced, so the window follows the operating system by itself.

### Requirement: The interface speaks the user's language

On the first start Handy SHALL use the language of the system when it has it. The user SHALL be able to pick any of its 17 languages; the texts of the main window SHALL change at once and the choice SHALL be remembered.

#### Scenario: The first start uses the language of the system

<!-- rule: P-235 -->

- **WHEN** The very first start on a system in a supported language
- **THEN** The interface starts in that language.
- **NEVER** A Polish system starts in English.

#### Scenario: A picked language changes the main window at once

<!-- rule: P-242 -->

- **WHEN** another language is picked on the About page
- **THEN** The texts of the main window change at once, the choice is saved and the tray menu follows.
- **NEVER** The choice is lost at the next start.

#### Scenario: The saved language is used at every start

<!-- rule: P-234 -->

- **WHEN** Handy starts
- **THEN** The interface uses the saved language; when none is saved it uses the language of the system, and English if Handy does not have that one.
- **NEVER** It starts in English every time.

#### Scenario: 17 languages, each under its own name and its English one

<!-- rule: K6-065 -->

- **WHEN** the list of app languages on About is opened
- **THEN** It holds 17 languages, each with its own name and the English one, in this order: English, Simplified Chinese, Traditional Chinese, Spanish, French, German, Japanese, Korean, Vietnamese, Polish, Italian, Russian, Ukrainian, Portuguese, Czech, Turkish, Arabic.
- **NEVER** Somebody who cannot read the current language does not find their own, or a translated language cannot be chosen.

#### Scenario: Every language file in the program is offered

<!-- rule: P-232 -->

- **WHEN** The interface starts
- **THEN** All 17 language files are found and offered.
- **NEVER** A language vanishes from the list.

#### Scenario: Models are listed under translated names where there are any

<!-- rule: Z1-242 -->

- **WHEN** A model is listed in the app language
- **THEN** Its translated name is shown; a model without a translation (own or Hugging Face file) shows its own name.
- **NEVER** An internal text name or an empty line is shown.

### Requirement: A missing translation is caught, and never shows a raw key

The check on a pull request SHALL notice a text that lacks an entry in one of the languages, and the interface SHALL fall back to English for a missing one.

#### Scenario: A pull request with a text in English only does not pass

<!-- rule: P-218 -->

- **WHEN** a pull request adds a text to the English file only
- **THEN** The check fails until all 17 language files have an entry for it.
- **NEVER** An entry is missing in one language without anybody noticing.

#### Scenario: A missing text appears in English

<!-- rule: P-233 -->

- **WHEN** A text is missing in the chosen language
- **THEN** The English text is shown.
- **NEVER** A raw key name is shown.

#### Scenario: A new language without an entry in the name list can still be chosen

<!-- rule: K1-142 -->

- **WHEN** a new language file is added without its names in src/i18n/languages.ts
- **THEN** The language can still be chosen, under its code and at the end of the list, and the console has a warning.
- **NEVER** A finished translation cannot be reached.

#### Scenario: Ranked languages come first, the others by name

<!-- rule: K1-143 -->

- **WHEN** The languages of the app are listed
- **THEN** Those with a rank come first in the order of their rank, the others after them by their English names.

### Requirement: Arabic is shown from right to left

The main window SHALL run in the reading direction of the chosen language and change it together with the language, without a restart.

#### Scenario: Choosing Arabic mirrors the main window at once

<!-- rule: P-240 -->

- **WHEN** Arabic, or another language after it, is chosen
- **THEN** The reading direction of the main window changes at once, without a restart: right to left for Arabic, left to right for every other language.
- **NEVER** Mirrored text stands in a left-to-right page.

#### Scenario: Leaving Arabic turns the page back

<!-- rule: P-241 -->

- **WHEN** The language is changed from Arabic to another one while the app runs
- **THEN** Dir and lang of the page change with it.
- **NEVER** The page stays mirrored until a restart.

#### Scenario: Unknown languages run from left to right

<!-- rule: Z6-324 -->

- **WHEN** a language is chosen that is not Arabic, or one that is not known
- **THEN** The page goes from left to right.

#### Scenario: The page is marked with its language for screen readers

<!-- rule: Z6-326 -->

- **WHEN** the language changes
- **THEN** The page is marked with that language, so that screen readers can use it.

### Requirement: Controls show where the focus is and whether they can be used

In light and dark alike, the standard fields and buttons SHALL show clearly when they have the keyboard focus and when they cannot be used.

#### Scenario: Keyboard focus draws a clear ring, a mouse click does not

<!-- rule: H1-098 -->

- **WHEN** a button or another control gets the focus by keyboard
- **THEN** A clear ring is drawn round it (a text field shows its cyan line instead); a mouse click on a button draws none.
- **NEVER** Keyboard users cannot see where they are.

#### Scenario: The text field with the focus has a cyan line

<!-- rule: K6-034 -->

- **WHEN** A standard text field of the settings has the keyboard focus, by a click or with Tab
- **THEN** It shows a cyan line at its lower edge, in light and dark; a field that cannot be used is greyed and takes no text.
- **NEVER** Nobody can see which field takes the typing.

#### Scenario: A button that cannot be used is grey and does nothing

<!-- rule: K3-231 -->

- **WHEN** One of the app's standard buttons cannot be used at the moment
- **THEN** It is grey with a 'not allowed' pointer, in both looks and for every kind of button, and a click or Enter does nothing.
- **NEVER** A blocked button looks like one that works.

#### Scenario: A blocked text field takes no typing

<!-- rule: K1-141 -->

- **WHEN** A text field cannot be used now (it is being saved, or a switch above it is off)
- **THEN** It is grey and takes no typing.
- **NEVER** Somebody types a text that is then not saved.

#### Scenario: Blocked fields and buttons lose their coloured edge

<!-- rule: K3-234 -->

- **WHEN** A text field or button of a page cannot be used now
- **THEN** It is grey, without the coloured edge, and the pointer says so.

#### Scenario: The switch of a setting says On or Off in words beside it

<!-- rule: M1-005 -->

- **WHEN** A setting with a switch is shown
- **THEN** Beside the switch its state stands as a word, On or Off in the language of the app, and the word changes with the switch.
- **NEVER** Only the colour of the switch tells whether a setting is on.

### Requirement: Help texts and groups of settings are easy to read

Help texts SHALL be shown with their paragraphs, lists and bold words, and the layout of the settings SHALL show what belongs together and what works on one system only.

#### Scenario: Bold words, paragraphs and lists instead of stars and dashes

<!-- rule: K6-038 -->

- **WHEN** A help text of a setting has words between pairs of stars (**like this**), line breaks or lines that start with '- '
- **THEN** The user sees bold words without the stars, a new paragraph after each line break and one bullet list for lines that start with '- ', after which the text goes on as a paragraph; a text without any of them is one paragraph; the text is never read as HTML.
- **NEVER** Stars and dashes stand in the help, or a text puts code into the page.

#### Scenario: Settings revealed by a switch hang on a cyan line below it

<!-- rule: K6-040 -->

- **WHEN** a switch reveals more settings below it
- **THEN** They appear directly below the switch, moved in and joined to it by a cyan line; the setting after them starts a new card.

#### Scenario: A field for longer texts shows about four lines

<!-- rule: K6-036 -->

- **WHEN** a field for a longer text (a prompt) is shown
- **THEN** It is at least 100 px high (80 px in its small form), so about four lines are in view.

#### Scenario: A hint beside a shortcut tells 'may not work' from 'needs a change'

<!-- rule: H2-109 -->

- **WHEN** a hint stands beside a shortcut
- **THEN** A question mark means that it may not work, an exclamation mark that it needs a change; both are amber, not red.

#### Scenario: Key names and options fit the system the app runs on

<!-- rule: Z1-239 -->

- **WHEN** A page shows key names or options for one system
- **THEN** It goes by the system the app runs on; any other system counts as "unknown" and gets no Windows-only options.
- **NEVER** The page breaks on an unknown system.

### Requirement: The app shows the same sign everywhere

Handy SHALL use one drawing as its sign inside the program and on the installed icon, and SHALL need no internet for its name in its own font.

#### Scenario: Sidebar and first start show the installed icon

<!-- rule: K6-044 -->

- **WHEN** the sidebar or the first-start guide is shown
- **THEN** The drawing of the app (three cyan sound bars and a white text caret on a dark rounded square) is the same as the icon of the installed program, in light and dark.
- **NEVER** The app shows another sign than the taskbar.

#### Scenario: macOS: the name appears in the font that comes with the program

<!-- rule: K6-045 -->

- **WHEN** the permission page of macOS is shown
- **THEN** The name of the app reads "Handy TOOL" in the font that comes with the program, also without internet; "TOOL" is cyan.
- **NEVER** The font is loaded from a server.

### Requirement: The Appearance setup previews what the user will get

The previews in the Appearance setup SHALL move and look like the real pill, live text box and app window, so that every choice can be judged before it is saved.

#### Scenario: The previews of percentage and hint run over and over

<!-- rule: K5-071 -->

- **WHEN** the preview of the pill shows a transcription, or the 'too quiet' hint
- **THEN** The percentage goes from 0 to 100 in 6 s, stays there for 1 s and starts again; the hint is there for 3.2 s of every 5 s, then the bars; when the system asks for less motion the preview stands still at a telling moment, with a line instead of the circling light and with the hint shown.
- **NEVER** The moving preview stops, or shows no difference between two choices.

#### Scenario: Wide sound bars look wide in the preview

<!-- rule: K5-072 -->

- **WHEN** 'wide sound bars' is chosen in the Appearance setup
- **THEN** The preview draws the bars with the same wider style as the real pill; bars of a very low level are in the darker cyan.
- **NEVER** The preview looks the same for both choices.

#### Scenario: The Pause button is in the preview only when it is chosen

<!-- rule: K5-073 -->

- **WHEN** the preview shows a take
- **THEN** The Pause button is there only when the pause button is chosen; the X to cancel is always there.
- **NEVER** The preview shows a button the real pill will not have.

#### Scenario: The preview shows exactly the chosen progress style

<!-- rule: K5-074 -->

- **WHEN** a progress style is chosen in the Appearance setup (line, ring or circling light)
- **THEN** While it 'transcribes' the preview shows exactly that style; line and ring follow the percent.
- **NEVER** Two styles are drawn at once, or the ring does not fill.

#### Scenario: The preview of the hint box does not move the page

<!-- rule: K5-075 -->

- **WHEN** the 'too quiet' hint in its own box is previewed
- **THEN** The box fades in and out under the pill and keeps its place, so nothing on the page moves.
- **NEVER** The whole page jumps every few seconds.

#### Scenario: The live text sample has the proportions of the real box

<!-- rule: K5-076 -->

- **WHEN** width, text size, lines or mode of the live text are changed in the Appearance setup
- **THEN** The sample has the measures of the real text box, drawn smaller: one line is 8/3 of the text size high; the whole text is at most lines x text size x 1.55 + 26 px high; the newest words stay in view and older ones fade at the edge.
- **NEVER** The sample is drawn with another width, text size or number of lines than the user chose.

#### Scenario: The Light and Dark cards keep their own colours

<!-- rule: K5-077 -->

- **WHEN** the theme step shows the cards Light and Dark
- **THEN** Each card keeps its own colours, whatever theme is in use now.
- **NEVER** Both cards look alike, so the user cannot tell the choices apart.
