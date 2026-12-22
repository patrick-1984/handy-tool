# docs-consistency

## Purpose

Keeps what is written about Handy true: the check that compares setting names in the docs with the app, the table of default shortcuts, the promise in the winget description, and the moving pictures in the README. How the app behaves is specified in the other capabilities; building and publishing a version belongs to release-delivery, the translated texts to appearance-and-localization.

## Requirements

### Requirement: Public texts promise only what the app does

The promise about privacy in the store description and the table of default shortcuts in the docs SHALL be true for a fresh install, so that users can rely on them.

#### Scenario: The privacy promise in winget holds on a fresh install

<!-- rule: K6-114 -->

- **WHEN** A user reads the description of Handy Tool in winget
- **THEN** Its promise holds: with the settings of a fresh install Handy itself sends no sound and no text of a take to any server.
- **NEVER** Handy sends sound or text of a take to a server before the user has set up an online service.

#### Scenario: The table of default shortcuts equals the defaults of the app

<!-- rule: P-249 -->

- **WHEN** A user looks up the default shortcuts in docs/reference/shortcuts.md
- **THEN** Every key combination in the table is the one that a fresh install sets, and "none" stands where the app sets none.
- **NEVER** The docs name a default key combination that the app does not set.

### Requirement: A wrong setting name in a docs path makes the docs check fail

The docs check (bun run docs:check) SHALL compare the parts of a navigation path in the docs, one by one, with the names it knows, and SHALL fail when a part of a path written as code, or a quoted part, is not among them and is not marked as intended.

#### Scenario: Without options: code paths and quoted names count, others are advice

<!-- rule: K1-003 -->

- **WHEN** The docs check is started without options
- **THEN** A wrong name in a code-style path or in quotes makes it fail, unless the page marks it as intended; an unquoted name in bold or plain text is only listed as advice; a name needs 62 % likeness to be suggested.
- **NEVER** A plain sentence with an arrow and no quotes in it makes the check fail.

#### Scenario: An unknown unquoted part is advice in bold, a failure in code

<!-- rule: K1-039 -->

- **WHEN** A bold or plain path has an unknown part that is not in quotes
- **THEN** It is listed as advice and does not fail the check, unless the check runs with --strict; the same part in a code-style path always fails it.
- **NEVER** A sentence in bold without quotes makes the check fail.

#### Scenario: Which signs part a path

<!-- rule: K1-026 -->

- **WHEN** A docs line has an arrow or an angle sign in it
- **THEN** The typographic arrows and angle signs part a path with or without spaces; -> and > do so only with a space on both sides.
- **NEVER** HTML tags and quoted lines are taken for paths.

#### Scenario: Quotes, bold and code signs around a part do not count

<!-- rule: K1-030 -->

- **WHEN** A path in the docs is split into its parts
- **THEN** Quotes, bold and code signs around a part are removed before it is compared, and empty parts are dropped.

#### Scenario: Text without a path sign is not a path

<!-- rule: K1-031 -->

- **WHEN** A docs line has code or bold text without a path sign in it
- **THEN** It is not checked as a path.

#### Scenario: "Setting = Choice" at the end is checked as two names

<!-- rule: K1-032 -->

- **WHEN** A code-style path ends with 'Setting = Choice'
- **THEN** Setting and choice are checked separately, the choice as a value of that setting.

#### Scenario: A quoted choice after a path is checked too

<!-- rule: K1-027 -->

- **WHEN** A bold or plain path is followed by = and a text in quotes, or its last part is in quotes and is followed by a colon, "set to", "choose" or "select" and a text in quotes
- **THEN** That text is checked as the choice of the last setting in the path.
- **NEVER** A renamed choice stays in the docs unnoticed.

#### Scenario: An arrow in a plain sentence is not a path

<!-- rule: K1-033 -->

- **WHEN** A plain sentence has an arrow in it, such as small -> large-v3, and nothing in quotes
- **THEN** It is not checked; with --loose it is.
- **NEVER** Normal sentences are reported as wrong paths.

#### Scenario: The same path twice on a line is reported once

<!-- rule: K1-034 -->

- **WHEN** The same path is found twice on a line, for example as code and again in the whole line
- **THEN** It is counted and reported once; code comes first, then bold, then the text after a word such as "Path:" or "Go to:".
- **NEVER** One mistake is counted twice.

#### Scenario: With --warn-only the mistakes are listed, but the exit code is 0

<!-- rule: M1-019 -->

- **WHEN** The docs check is started with --warn-only and finds wrong names
- **THEN** It lists them as always and its last line says FAIL, but the exit code is 0. A missing docs folder, missing English texts or an unknown option still end it with code 2.
- **NEVER** The mistakes are missing from the report.

### Requirement: The docs check knows the names that the app shows

The docs check SHALL accept the English texts of the app, the names in its navigation map, texts with their placeholders filled in, and shortcuts, commands and files where a path announces them.

#### Scenario: Every English text of the app is a known name

<!-- rule: K1-008 -->

- **WHEN** The English texts are read for the docs check
- **THEN** Every text counts as a known name, at any depth and also inside lists.

#### Scenario: A placeholder accepts what the app would put there

<!-- rule: K1-011 -->

- **WHEN** A docs path names a text that has a placeholder in the app, such as {{count}} or {{percent}}
- **THEN** For counts, percentages, seconds and the like only a number fits; for other placeholders any words fit; a text that is nothing but a placeholder fits no name.
- **NEVER** One text such as {{file}} makes every wrong name pass.

#### Scenario: The choices of a setting are known names

<!-- rule: K1-015 -->

- **WHEN** A setting in the navigation map has a list of choices
- **THEN** Each choice counts as a known name, whether it is written as plain text or as an entry with a label.

#### Scenario: Where the navigation map takes a name from

<!-- rule: K1-014 -->

- **WHEN** The navigation map is read
- **THEN** The name of an entry is taken from label, else control, else title; an entry without any of them is left out and the others count.

#### Scenario: Without a navigation map the check goes on

<!-- rule: K1-013 -->

- **WHEN** There is no navigation map
- **THEN** The docs check goes on with the English texts alone and says so in its last line.
- **NEVER** A missing map stops the check.

#### Scenario: A name in the navigation map that the app lost is reported

<!-- rule: K1-017 -->

- **WHEN** An entry of the navigation map has a text key, but its name is no longer an English text of the app
- **THEN** The normal report lists it as drifted; entries without a key, names like &lt;model name>, ranges with an ellipsis and names joined by a slash are not listed.
- **NEVER** Untranslated choices such as xdotool or 100 ms bury the real finding.

#### Scenario: Tray, Shortcut, CLI and File may start a path

<!-- rule: K1-010 -->

- **WHEN** A docs path starts with Tray, Shortcut, CLI or File
- **THEN** These four are accepted as the first part although no screen has that name; further inside a path written as code they are reported.

#### Scenario: After "Shortcut" a real key combination is accepted

<!-- rule: K1-028 -->

- **WHEN** A docs path starts with Shortcut and names a key combination
- **THEN** It is accepted when it is written with +, begins with a modifier and goes on with modifiers, a letter, a digit, F1 to F24, space, enter, tab, escape, insert or delete.
- **NEVER** The F-key defaults of the app are reported as unknown names.

#### Scenario: A key combination as a value fits shortcut fields only

<!-- rule: K1-029 -->

- **WHEN** A docs path gives a chord as the value of a setting
- **THEN** It is accepted only for settings that the map lists as shortcut fields. Besides the known names, only a handy command line fits after CLI, and only the data folder of Handy with what lies in it, or portable.marker, after File.

### Requirement: The docs check stops when it has nothing to check with

When the docs folder or the English texts are missing, or an option is unknown, the docs check SHALL stop with exit code 2 and name the reason, instead of reporting that all is well.

#### Scenario: The check finds the project from any folder

<!-- rule: K1-001 -->

- **WHEN** The docs check is started from any folder
- **THEN** It finds the project by package.json together with the English text file, looking from its own folder upwards over at most 8 folders, then from the current folder.
- **NEVER** It checks the docs of another project or none.

#### Scenario: Outside the project without paths: exit code 2

<!-- rule: K1-002 -->

- **WHEN** The docs check lies outside a project, runs in a folder that is no project either, and is given no paths
- **THEN** The current folder is taken as the project; as the English text file is not there, the check stops with exit code 2.
- **NEVER** It ends with 0 without having checked anything.

#### Scenario: No readable English texts: exit code 2

<!-- rule: K1-009 -->

- **WHEN** The English text file is missing or is not valid JSON
- **THEN** The docs check says which file it is and stops with exit code 2.
- **NEVER** Without texts every page passes or every page fails.

#### Scenario: No docs folder: exit code 2

<!-- rule: K1-035 -->

- **WHEN** The docs folder does not exist
- **THEN** The check names the folder and stops with exit code 2.
- **NEVER** 0 pages were read and the check passes.

#### Scenario: An unknown option stops the check

<!-- rule: K1-005 -->

- **WHEN** The docs check is started with an option that it does not know, such as a typing error
- **THEN** It names the option and stops with exit code 2 before any page is read.
- **NEVER** A misspelt --strict is ignored and the check passes.

#### Scenario: Values can follow an option with = or a space

<!-- rule: K1-004 -->

- **WHEN** An option of the docs check takes a value
- **THEN** Both --docs=folder and --docs folder work, for --docs, --i18n, --nav-map, --sep and --threshold alike.

#### Scenario: --help prints the help and nothing else

<!-- rule: K1-006 -->

- **WHEN** The docs check is started with -h or --help
- **THEN** Only the help text is printed, with exit code 0; no page is read.

#### Scenario: Folders of other packages are left out

<!-- rule: K1-024 -->

- **WHEN** The docs folder is searched for pages
- **THEN** Folders named node_modules, .git, target, dist, build and .next are left out at any depth.
- **NEVER** Pages of other packages are checked as Handy docs.

### Requirement: The report leads straight to the mistake

The report of the docs check SHALL say where each wrong name stands and what it is, apart from mere advice, and SHALL be readable in a file or a CI log.

#### Scenario: File, line, column, name and path of every mistake

<!-- rule: K1-044 -->

- **WHEN** A docs path has a wrong name
- **THEN** The report shows file, line and column, the wrong name, whether it is a part on the way, the last part or a choice, and the whole path; with --quiet only the last line is printed.
- **NEVER** Somebody has to search the docs for the mistake.

#### Scenario: Advice stands apart from mistakes

<!-- rule: K1-045 -->

- **WHEN** Unquoted parts of bold or plain paths are unknown
- **THEN** They are listed under ADVISORY with file, line and suggestions, apart from the real mistakes, with the advice to put them in quotes.

#### Scenario: No colour codes in files and CI logs

<!-- rule: K1-040 -->

- **WHEN** The report is written to a file or a CI log, or NO_COLOR is set
- **THEN** It has no colour codes in it.

### Requirement: The docs check suggests the right name and changes nothing

For a wrong name the docs check SHALL propose the names of the app that are like it, if there are any, the best one first, and SHALL leave the docs as they are.

#### Scenario: How names are ranked

<!-- rule: K1-021 -->

- **WHEN** Names are suggested for a wrong one
- **THEN** A name that differs only in capitals or signs counts as 100 %; one that contains the other counts as at least 80 %; one on the same page gets 8 points more; texts over 80 characters are never suggested.
- **NEVER** A long help text of the app is proposed as the name of a setting.

#### Scenario: What likeness means

<!-- rule: K1-018 -->

- **WHEN** Two names are compared for a suggestion
- **THEN** Their likeness is 1 minus changed letters divided by the length of the longer one: 1 for equal names, 0 for nothing in common.

#### Scenario: The same words in another order still fit

<!-- rule: K1-019 -->

- **WHEN** A docs name has the same words as a text of the app in another order
- **THEN** It still gets a high likeness (up to 95 %), so the right name is suggested.

#### Scenario: Names from the navigation map are suggested too

<!-- rule: K1-022 -->

- **WHEN** A fitting name stands only in the navigation map and not in the English texts
- **THEN** It is suggested too; a name in both is suggested once.

#### Scenario: --fix-suggestions prints proposals and writes no file

<!-- rule: K1-042 -->

- **WHEN** The docs check runs with --fix-suggestions
- **THEN** It prints old and proposed names by file and line and changes no file.
- **NEVER** Docs are rewritten with a wrong guess.

#### Scenario: The best proposal comes first, others as alternatives

<!-- rule: K1-043 -->

- **WHEN** A proposed name is printed with --fix-suggestions
- **THEN** The best one stands as the new line with its text key and its likeness in percent, the others under it as alternatives.

### Requirement: README pictures show the real app with made-up data

The moving pictures in the README SHALL show the real pages and the real pill of Handy with invented data, and making them SHALL stop or give a sign when a page has changed or broken.

#### Scenario: Real pages, made-up data

<!-- rule: H2-112 -->

- **WHEN** The moving pictures for the README are made
- **THEN** The pages and the pill in them are the real ones, the windows of other programs are drawn, all data is made up, and a stand-in takes the place of the part of the app that runs behind them.
- **NEVER** Names, texts or recordings of a real person are in a public picture.

#### Scenario: Model Testing is shown with made-up providers and no key

<!-- rule: K5-053 -->

- **WHEN** The story about model testing starts
- **THEN** The real Model Testing page under More Tools is opened with four made-up provider entries and no key.
- **NEVER** The providers or keys of a real person get into a public picture.

#### Scenario: The pill in the picture is the pill of the app

<!-- rule: K5-042 -->

- **WHEN** a story that shows the pill starts
- **THEN** The pill is the app's own overlay page, loaded in a frame of the drawn desktop.
- **NEVER** The README shows a drawing of the pill that no longer looks like the app.

#### Scenario: The pill is shown whole at 130 %

<!-- rule: K5-041 -->

- **WHEN** the pill is shown in a story
- **THEN** Its frame is 1.3 times 208 x 56, the same factor as the pill size set for the story (130 %).
- **NEVER** The pill is cut off in the picture.

#### Scenario: The pill goes through the steps of a real take

<!-- rule: K5-043 -->

- **WHEN** A take runs in a story
- **THEN** The pill goes through the same steps as in the app: recording, then transcribing with a rising percentage, then gone.
- **NEVER** The README shows a step the app does not have.

#### Scenario: The sound bars move as in the app

<!-- rule: K5-040 -->

- **WHEN** the pill is shown while someone speaks in a story
- **THEN** It gets 16 bar levels every 60 ms in the same message as in the app, with 'live' on and 'too quiet' off.
- **NEVER** The README shows dead bars or the 'too quiet' hint.

#### Scenario: A download sends the messages of the app

<!-- rule: K5-038 -->

- **WHEN** the models story shows a download
- **THEN** The stand-in sends the same messages as the app (model-download-progress with model, bytes, total and percent, then model-download-complete), so the real card shows the real bar.
- **NEVER** The README shows a download that looks unlike the app.

#### Scenario: The chosen model is shown as the one in use

<!-- rule: K5-039 -->

- **WHEN** the models story chooses a model
- **THEN** The stand-in reports loading started and, 0.9 s later, loading completed, and the page shows the new model as the one in use.
- **NEVER** The story ends with the old model still marked.

#### Scenario: An error of the page is printed

<!-- rule: K5-037 -->

- **WHEN** The real page throws an error while pictures are taken
- **THEN** The console shows a line that begins with PAGEERR and the first 200 characters of the error.
- **NEVER** Broken pages end up as pictures in the README without a sign.

#### Scenario: History story: a renamed control stops the script

<!-- rule: K5-046 -->

- **WHEN** the history story searches, sorts and copies
- **THEN** It uses the real controls by their English names: the search field, 'Newest first', 'Most hits' and 'Copy transcription to clipboard'; if one was renamed the script stops.
- **NEVER** Pictures of a page that has changed go unnoticed.

#### Scenario: Model testing story: a renamed control stops the script

<!-- rule: K5-054 -->

- **WHEN** the model testing story runs
- **THEN** It uses the real controls by their English names: the prompt field, 'Select all to run', 'Run test', and the parts 'Summary' and 'Answers'; if one was renamed the script stops.
- **NEVER** Pictures of a page that has changed go unnoticed.

#### Scenario: One story can be made alone by its name, without names all are made

<!-- rule: M1-020 -->

- **WHEN** The two scripts for the README pictures are started, with or without names of stories after the folders
- **THEN** With names, only these stories are recorded and turned into moving pictures; without names all of them are: dictate, history, models, jumper and compare.
- **NEVER** A change to one story makes it necessary to record all the others again.

### Requirement: README stories teach keys, models and results that exist

A README story SHALL name only shortcuts of a fresh install, models and engines the app offers, and results that the app really gives when it is set up for them.

#### Scenario: The dictation story uses Ctrl+Space

<!-- rule: K5-044 -->

- **WHEN** the dictation story names the shortcut
- **THEN** It is Ctrl+Space, pressed once to start and once to stop, as on a fresh install on Windows.
- **NEVER** New users press keys from the README that do nothing.

#### Scenario: The dictation story ends with the text in place

<!-- rule: K5-045 -->

- **WHEN** the dictation story ends
- **THEN** The dictated text appears in the mail where the cursor was, and the caption says so.
- **NEVER** The picture ends before the text is there.

#### Scenario: The Jumper story uses Ctrl+Shift+F1 for the anchor

<!-- rule: K5-050 -->

- **WHEN** the Jumper story names the key for the anchor
- **THEN** It is Ctrl+Shift+F1, the one of a fresh install for Set Anchor.
- **NEVER** New users press keys from the README that do nothing.

#### Scenario: The Jumper story uses Ctrl+Shift+F9 to dictate and submit

<!-- rule: K5-051 -->

- **WHEN** the Jumper story names the key of Transcribe & Submit
- **THEN** It is Ctrl+Shift+F9, the one of a fresh install.
- **NEVER** New users press keys from the README that do nothing.

#### Scenario: The Jumper story ends in the chat, not in the window in front

<!-- rule: K5-052 -->

- **WHEN** the Jumper story ends its take
- **THEN** The pill goes, then the chat comes to the front, holds the text and shows it as sent, as when Handy is set up to jump to the anchor, paste and submit.
- **NEVER** The README shows text landing in the window the user was in.

#### Scenario: The local model shown is one that the app offers

<!-- rule: K5-047 -->

- **WHEN** the models story picks a local model
- **THEN** It is the card 'Whisper Large V3' of the real Models page; when the card is gone or renamed the script stops.
- **NEVER** The README shows a model that is no longer offered.

#### Scenario: The online ways named are on the Models page

<!-- rule: K5-048 -->

- **WHEN** The models story names online ways to transcribe
- **THEN** They are OpenRouter, an OpenAI-compatible API and an own STT server, and each of them is on the Models page.
- **NEVER** The README promises an online engine the app does not have.

#### Scenario: The online model is chosen as a user would do it

<!-- rule: K5-049 -->

- **WHEN** the models story switches to OpenRouter
- **THEN** The button 'Use this model' on the card 'OpenRouter Transcription' is pressed, as a user would.
- **NEVER** The picture shows a way to choose a model that is not in the app.

### Requirement: README pictures are easy to follow

Pictures, captions and the drawn pointer SHALL run together at the speed of a person, so that a viewer sees what is done and why the page changes.

#### Scenario: Pictures and captions stay in step

<!-- rule: K5-033 -->

- **WHEN** the pictures of a story for the README are taken
- **THEN** Each picture is kept in order with its time and with the caption that was shown at that moment.
- **NEVER** Captions run ahead of or behind the pictures.

#### Scenario: The last picture gets a duration

<!-- rule: K5-034 -->

- **WHEN** a story for the README ends
- **THEN** The list of its pictures ends with one mark that holds the total time, so the last picture gets a duration.
- **NEVER** make_gifs.py loses the last scene or shows it for no time at all.

#### Scenario: The pointer moves to a control before it is used

<!-- rule: K5-035 -->

- **WHEN** A story clicks or types somewhere while its pictures are taken
- **THEN** The drawn pointer glides to the control first, so the viewer sees where the click goes.
- **NEVER** Things change on the page with no visible cause.

#### Scenario: Typing appears letter by letter

<!-- rule: K5-036 -->

- **WHEN** a story types into a field
- **THEN** The text appears letter by letter in the real field, 28 ms apart, so the page reacts as to a person.
- **NEVER** The search or prompt appears at once and the picture does not show how it is used.

#### Scenario: Equal pictures become one, and the last one stays longer

<!-- rule: H2-113 -->

- **WHEN** A moving picture for the README is written
- **THEN** Equal pictures in a row become one with their times added up, and the last one stays 1.8 s longer.
- **NEVER** The story starts again before its end can be read.
