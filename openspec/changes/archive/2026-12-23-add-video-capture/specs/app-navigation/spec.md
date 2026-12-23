## MODIFIED Requirements

### Requirement: Every page and every setting row is built the same way

Pages SHALL share one title line and one footer, and setting rows SHALL show in the same way what they are called, whether they can be used and whether more is behind them.

#### Scenario: The title line has icon, name, pin and "?"

<!-- rule: K6-027 -->

- **WHEN** a page is opened
- **THEN** Its title line shows the icon of its sidebar entry, its name as the main heading, then the pin and the "?" at the far end.

#### Scenario: The title is the name of the sidebar entry

<!-- rule: K4-097 -->

- **WHEN** A page of the sidebar is opened
- **THEN** Its title and icon are those of its entry in the sidebar, in the app language; a tab shows those of its group.
- **NEVER** The title names another page than the entry that was clicked.

#### Scenario: The model in use stands at the lower edge of every page

<!-- rule: K6-026 -->

- **WHEN** Any page of the main window is open once the first-start setup is done
- **THEN** A bar at the lower edge shows the model in use with its state, and a click opens the list to change it; it stays in place while the page scrolls.
- **NEVER** The user must leave the page to see or change the model.

#### Scenario: General shows the most used settings from top to bottom

<!-- rule: K2-177 -->

- **WHEN** General is opened
- **THEN** From top to bottom stand: the four shortcuts that start a take or paste the last one again, with Cancel and Pause; shortcuts that could not be registered; the model; transcription; sound; on Windows, video capture; the app; updates.
- **NEVER** A shortcut that could not be registered goes unnoticed.

#### Scenario: A description is shown in help mode or under the name

<!-- rule: K3-154 -->

- **WHEN** A setting has a description that is not printed under its name
- **THEN** Help mode shows the description; where a page prints descriptions under the names, they stand there all the time.
- **NEVER** A description can be read nowhere.

#### Scenario: A switch with more behind it says so while it is off

<!-- rule: K3-155 -->

- **WHEN** A switch that reveals more settings is off and can be switched on
- **THEN** A line with a down arrow under it says that switching it on shows more settings.

#### Scenario: The name of a setting that cannot be used is grey too

<!-- rule: K3-156 -->

- **WHEN** A setting cannot be used now
- **THEN** Its name is grey as well as its control, and so is a description printed under the name.
- **NEVER** The user looks for the reason in a setting that seems to work.

#### Scenario: Groups for one system carry a mark

<!-- rule: K1-126 -->

- **WHEN** A group of settings works only on one system
- **THEN** The mark given for it (such as 'Windows only') stands beside its heading in normal letters, while headings are in capitals.

#### Scenario: A choice that is not possible is grey

<!-- rule: G-487 -->

- **WHEN** a choice is marked as not possible
- **THEN** It is shown grey and cannot be picked.

#### Scenario: Escape in an open list closes only the list

<!-- rule: G-486 -->

- **WHEN** Escape is pressed in an open list inside a dialog
- **THEN** Only the list closes, not the dialog.
