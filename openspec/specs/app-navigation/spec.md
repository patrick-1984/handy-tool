# app-navigation

## Purpose

Finding the way around the main window: the sidebar with its order, pinned pages and Show more, the tabs, Back and Forward, the settings search, help mode, and the jump straight to one setting. What a setting does belongs to its own capability, the life of the window (open, close, second start) to app-shell, and theme and languages to appearance-and-localization.

## Requirements

### Requirement: Every page is reached from the sidebar

The sidebar SHALL lead to every page that exists on this system, by an entry of its own or by a group that holds the page as a tab, in a sensible order out of the box, and SHALL mark the entry of the page that is open.

#### Scenario: History comes first, then General

<!-- rule: K2-104 -->

- **WHEN** the sidebar was never changed by the user
- **THEN** History stands first and General after it.
- **NEVER** The list of takes is hidden inside a group or under Show more out of the box.

#### Scenario: Models, Files and Jumper follow Shortcuts

<!-- rule: K2-105 -->

- **WHEN** the sidebar was never changed by the user
- **THEN** After Shortcuts come Models, Files and Jumper, in this order.

#### Scenario: What's new and About are entries of their own

<!-- rule: K2-106 -->

- **WHEN** the sidebar was never changed by the user
- **THEN** What's new and About are entries of their own in the sidebar, in this order, after More Tools; they are no tabs of Advanced settings.
- **NEVER** The version and the update button cannot be found.

#### Scenario: A page that is new in this version shows up in a changed order too

<!-- rule: G-041 -->

- **WHEN** A new version adds a sidebar entry that the saved order does not know
- **THEN** It appears after the entry that stands before it by default.
- **NEVER** A new page is invisible for users who changed the order.

#### Scenario: An entry that no longer exists is dropped from the order

<!-- rule: G-040 -->

- **WHEN** the saved order names an entry the app no longer has
- **THEN** It is dropped and the rest keeps its order.

#### Scenario: Exactly the open page is marked

<!-- rule: Z8-227 -->

- **WHEN** A page is open
- **THEN** Its entry in the sidebar is marked and no other entry is (for a tab the entry of its group); a pin to the same page is marked too.

#### Scenario: A page that is switched off has no entry

<!-- rule: Z8-225 -->

- **WHEN** A page is not available on this system or is switched off in the settings, for example Debug without debug mode
- **THEN** No entry, tab or pin in the sidebar leads to it, wherever the user had put it.

#### Scenario: The unchanged sidebar has divider lines

<!-- rule: G-043 -->

- **WHEN** Neither the order nor Show more was ever changed
- **THEN** A line stands below History and one above Advanced settings; changing the order or moving an entry under Show more removes the lines, pinning a page does not.

#### Scenario: Show more stays open until Show less is pressed or Handy starts again

<!-- rule: M1-002 -->

- **WHEN** Show more is opened in the sidebar
- **THEN** It stays open while other pages are opened, until Show less is pressed. After the next start of Handy it is closed again, unless the page that is open lies under it.
- **NEVER** The list closes as soon as the user opens a page that is not in it.

### Requirement: Related pages stand as tabs in two groups

Settings pages for advanced use and the tools SHALL each stand behind one sidebar entry as tabs, and opening a group SHALL lead to the tab the user worked on last.

#### Scenario: Advanced settings has its tabs in a fixed order

<!-- rule: K2-107 -->

- **WHEN** Advanced settings is opened
- **THEN** Its tabs stand in this order: Transcription providers, STT server, Speakers, Combine recordings, LLM providers, Post-processing, MCP and CLI, Proxy (Windows only), Appearance, Backup, Debug (debug mode only).
- **NEVER** One of these pages cannot be reached from any menu.

#### Scenario: More Tools has four tabs

<!-- rule: K2-108 -->

- **WHEN** More Tools is opened
- **THEN** It has four tabs in this order: Keyboard Typer, Token Count, Model Testing, Current Audio.
- **NEVER** A tool cannot be reached from any menu.

#### Scenario: A tab opened from elsewhere shows its group around it

<!-- rule: K2-109 -->

- **WHEN** a page that is a tab of Advanced settings or More Tools is opened from a search, a pin or a link
- **THEN** It opens as a tab inside its group, with the other tabs beside it; pages of the sidebar open alone.
- **NEVER** The page opens without the tabs and the way back is missing.

#### Scenario: Advanced settings opens on Transcription providers at first

<!-- rule: G-029 -->

- **WHEN** Advanced settings is opened and none of its tabs was shown since Handy started
- **THEN** Transcription providers is the tab shown; later it is the tab used last.

#### Scenario: More Tools opens on Keyboard Typer at first

<!-- rule: G-030 -->

- **WHEN** More Tools is opened and none of its tabs was shown since Handy started
- **THEN** Keyboard Typer is the tab shown; later it is the tab used last.

#### Scenario: Each group remembers its own last tab

<!-- rule: K1-154 -->

- **WHEN** A tab of More Tools or Advanced settings is opened, by click, search or pin
- **THEN** Each of the two groups remembers its own last tab and opens on it the next time, until Handy is closed.
- **NEVER** More Tools opens on a tab of Advanced settings.

#### Scenario: A group whose last tab is gone opens on its first tab

<!-- rule: G-051 -->

- **WHEN** More Tools or Advanced settings is opened and its last tab is not available any more
- **THEN** The first tab that is available opens.

#### Scenario: A tab that is not available is not shown

<!-- rule: G-074 -->

- **WHEN** a page of the group is switched off or not for this system
- **THEN** Its tab is not shown.

#### Scenario: A group without any page is not shown

<!-- rule: Z8-224 -->

- **WHEN** Every page behind More Tools or Advanced settings is switched off
- **THEN** The entry itself is not shown.
- **NEVER** An entry that opens nothing.

#### Scenario: A group entry opens tabs, any other entry opens its page

<!-- rule: Z8-226 -->

- **WHEN** a sidebar entry is one of the two groups
- **THEN** It opens the group with tabs; any other entry opens its page.

#### Scenario: History opens on its recordings

<!-- rule: H2-066 -->

- **WHEN** History is clicked in the sidebar
- **THEN** Its Recordings tab opens, also from another tab of History.

#### Scenario: Other pages do not change the open tab of History

<!-- rule: Z8-280 -->

- **WHEN** a page is opened without naming a History tab
- **THEN** The History tab stays the one it was; the History entry of the sidebar always names Recordings.
- **NEVER** A search result for another page changes the tab.

#### Scenario: The open tab is marked and no tab is cut off

<!-- rule: K5-157 -->

- **WHEN** A page with tabs is shown (History, Advanced settings, More Tools)
- **THEN** Exactly the open tab is marked, by bold text and a line under it; in a narrow window the tabs go on in a second row, so none is hidden.
- **NEVER** The user does not see which tab is open, or a tab cannot be reached.

#### Scenario: The tabs stay in view while the page scrolls

<!-- rule: K6-032 -->

- **WHEN** A long page with tabs (History, Advanced settings, More Tools) is scrolled
- **THEN** The row of tabs stays at the top and the content passes under it.

### Requirement: The settings search looks through names, pages, descriptions and key chords

A search field at the top of the sidebar SHALL look through the names, pages and descriptions of the settings it knows and through the names, descriptions and key chords of the shortcuts, and SHALL list the best matches first.

#### Scenario: Names, pages and descriptions are searched

<!-- rule: H1-042 -->

- **WHEN** Text is typed in the settings search
- **THEN** Titles, page names and descriptions are searched in the app language; the choices of a setting are found under their English names.
- **NEVER** Only titles can be found.

#### Scenario: Several words may come in any order

<!-- rule: G-066 -->

- **WHEN** several words are typed
- **THEN** Only settings that contain all of them are listed, in any order.

#### Scenario: The best match stands first, at most 20 are shown

<!-- rule: P-256 -->

- **WHEN** Several settings match the search
- **THEN** Titles that start with the search text come first, then titles that contain it, then titles that contain all its words, then all other hits; only the first 20 are listed.
- **NEVER** The wanted setting is buried under less fitting ones.

#### Scenario: A key chord finds its shortcut

<!-- rule: P-257 -->

- **WHEN** The user searches for a key chord such as ctrl+space
- **THEN** The shortcut that uses it is found.
- **NEVER** Only names can be searched.

#### Scenario: A shortcut is listed once, with the keys it has now

<!-- rule: G-060 -->

- **WHEN** A search matches a shortcut
- **THEN** The shortcut is listed once, is found by the keys it has at the moment, and leads to the Shortcuts page.

#### Scenario: Words printed bold in a help text are found

<!-- rule: K2-169 -->

- **WHEN** a word is searched that is printed bold in the help text of a setting
- **THEN** The setting is found, and the marks for bold (two asterisks) are never shown in a result.
- **NEVER** A phrase is not found because of marks the user cannot see.

#### Scenario: A hit finds a setting whose control stands beside or below its name

<!-- rule: K3-153 -->

- **WHEN** A setting stands on a page, with the control beside or below its name
- **THEN** A search result or a link from What's new that names the setting finds its row and outlines it.
- **NEVER** A hit opens the page and marks nothing although the setting is there.

#### Scenario: The results take the place of the page list while searching

<!-- rule: G-490 -->

- **WHEN** a search is typed
- **THEN** The list of results takes the place of the pages; clearing it brings them back as they were.

#### Scenario: The results can be used with the keyboard alone

<!-- rule: G-491 -->

- **WHEN** search results are shown
- **THEN** Up and Down move through them, Enter opens one, Escape clears the search.

#### Scenario: After a change of the text Enter opens the best match again

<!-- rule: K4-130 -->

- **WHEN** The search text in the sidebar is changed after another result was marked with the arrow keys
- **THEN** The first result is marked again, so Enter opens the best match.
- **NEVER** Enter opens a wrong page, or nothing.

#### Scenario: The X empties the search and the open page stays

<!-- rule: K4-131 -->

- **WHEN** The X in the sidebar search is pressed
- **THEN** The search is empty and the list of pages is back; the open page stays; the X is there only when something is typed.

#### Scenario: No hit is said in words

<!-- rule: G-059 -->

- **WHEN** nothing matches the search
- **THEN** A line says so.

#### Scenario: Each result says where the setting is, so equal names can be told apart

<!-- rule: M1-001 -->

- **WHEN** The settings search lists its results
- **THEN** Under the name of each setting stands where it is: the group, the page, the tab and the section, as far as it has them, with › between them. A place that is too long for the line is cut off and shown whole when the pointer rests on it; a shortcut names the Shortcuts page.
- **NEVER** Two settings of the same name look alike in the list, and the user has to try both.

### Requirement: The search offers only what can be opened here

The search SHALL not offer settings that only another system has, settings of a page that is switched off or of post-processing while it is off, nor the shortcuts of the Jumper, of post-processing or of a running take where they cannot be used.

#### Scenario: Windows-only settings are not offered on macOS or Linux

<!-- rule: G-061 -->

- **WHEN** A Windows-only setting of the General, Setups, Transcription or Jumper page is searched on macOS or Linux
- **THEN** It is not found.
- **NEVER** A result leads to a page without that setting.

#### Scenario: Settings of a page that is off are not offered

<!-- rule: H1-041 -->

- **WHEN** a page is not available now (for example Debug while debug mode is off)
- **THEN** Its settings are not found by the search.
- **NEVER** A result leads to a page that does not open.

#### Scenario: Linux-only settings are not offered elsewhere

<!-- rule: G-062 -->

- **WHEN** A setting that exists only on Linux, such as Typing Tool, is searched on Windows or macOS
- **THEN** It is not found.

#### Scenario: Settings that Linux lacks are not offered there

<!-- rule: G-494 -->

- **WHEN** a setting that Linux does not have is searched on Linux
- **THEN** It is not found.

#### Scenario: Post-processing's settings wait until it is on

<!-- rule: G-063 -->

- **WHEN** Post-processing is off and one of the settings hidden with it is searched
- **THEN** It is not found.
- **NEVER** A hit opens a page that does not show the setting.

#### Scenario: Post-processing's shortcut waits too

<!-- rule: G-493 -->

- **WHEN** post-processing is off
- **THEN** Its shortcut is not found by search.

#### Scenario: Jumper shortcuts are offered on Windows only

<!-- rule: G-064 -->

- **WHEN** search runs on macOS or Linux
- **THEN** Jumper shortcuts are not found.

#### Scenario: Shortcuts for a running take are offered only when they work

<!-- rule: G-065 -->

- **WHEN** The shortcut for Cancel, Pause or Undo word is searched on Linux, or the one for Pause or Undo word while its option is off
- **THEN** It is not found, as its row is not on the page either.

### Requirement: A jump to a setting opens its page and outlines it

A search result, a menu of the pill or another helper window SHALL open the page of the setting it names and, when the setting is on the page, scroll to it and outline it for a moment.

#### Scenario: A search result opens the page and outlines the setting

<!-- rule: G-058 -->

- **WHEN** A search result is chosen whose setting is on its page
- **THEN** Its page opens, for History on the right tab, the setting is outlined and the search field is empty again.

#### Scenario: A menu of the pill leads to the setting

<!-- rule: G-018 -->

- **WHEN** A menu of the pill or another helper window asks for a setting
- **THEN** The main window comes up on the page of that setting, and the setting is scrolled to and outlined.
- **NEVER** The window opens on a wrong page.

#### Scenario: A page that is still loading gets a second to show the setting

<!-- rule: P-258 -->

- **WHEN** The page of a chosen setting is still being drawn
- **THEN** Handy looks for the setting again for about one second, then scrolls to it and outlines it.
- **NEVER** The page opens without showing where the setting is because it was slow.

#### Scenario: The outline goes after two seconds

<!-- rule: H1-043 -->

- **WHEN** a setting was found and outlined
- **THEN** The outline goes after 2 s.
- **NEVER** An outline stays for good.

### Requirement: What's new leads to the page of a novelty

The What's new page SHALL lead from a novelty that has a page of its own in the app to that page, unless this system lacks it, and the sidebar SHALL show a sign until the news of this version was opened.

#### Scenario: Unread news puts a dot on What's new only

<!-- rule: Z8-228 -->

- **WHEN** The news of this version was not opened yet
- **THEN** Only the entry What's new has a dot, read out as "unread".
- **NEVER** Dots stand on other entries.

#### Scenario: The dot goes once the page was opened

<!-- rule: P-269 -->

- **WHEN** What's New is opened after an update
- **THEN** The dot in the sidebar goes and comes back with the next version.
- **NEVER** The dot never goes or never comes.

#### Scenario: "Show me" opens the page and outlines the setting it names

<!-- rule: P-270 -->

- **WHEN** "Show me" is pressed on an entry
- **THEN** The page of the change opens, for History on the right tab; when the news names a setting, that setting is outlined.
- **NEVER** The button opens a wrong page.

#### Scenario: A hidden setting is replaced by its main switch

<!-- rule: H2-071 -->

- **WHEN** "Show me" leads to a setting that is not on the page because its main switch is off, and the news names that switch
- **THEN** The main switch is outlined.
- **NEVER** Nothing is outlined.

#### Scenario: News about a setting Linux lacks has no "Show me" there

<!-- rule: H2-070 -->

- **WHEN** a news item is about a setting that Linux does not show
- **THEN** The text is there without Show me.

### Requirement: Back and Forward move through the visited pages

Handy SHALL keep the pages and History tabs visited since it started, and SHALL go through them one step at a time with the side buttons of the mouse or the keys known from browsers.

#### Scenario: The side buttons and Alt with an arrow go back and forward

<!-- rule: Z6-279 -->

- **WHEN** The first side button of the mouse is used, or Alt+Left is pressed with no text field in focus
- **THEN** The page before comes; the second side button or Alt+Right goes forward again.

#### Scenario: On a Mac Cmd+[ and Cmd+] do the same

<!-- rule: Z6-281 -->

- **WHEN** Cmd+[ or Cmd+] is pressed on a Mac
- **THEN** Handy goes back or forward one page, as a browser does.

#### Scenario: Every page counts once

<!-- rule: Z8-281 -->

- **WHEN** A page or a History tab is opened
- **THEN** The place before it can be reached with Back; opening the place that is open already adds nothing.
- **NEVER** Back skips pages or needs two presses to leave a page.

#### Scenario: Two History tabs are two places

<!-- rule: K5-146 -->

- **WHEN** the user goes from Favorites in History to another page and presses Back
- **THEN** History opens on Favorites again; two tabs of History are two places for Back and Forward.
- **NEVER** Back always shows Recordings, or leaves History at once.

#### Scenario: A new page after Back empties Forward

<!-- rule: G-034 -->

- **WHEN** the user went back and then opens another page
- **THEN** Forward is emptied.

#### Scenario: Pages switched off meanwhile are skipped

<!-- rule: G-035 -->

- **WHEN** Back or Forward meets a page that was switched off since it was visited
- **THEN** That page is passed over and the next one is shown.
- **NEVER** A page that is not in the sidebar is opened.

#### Scenario: Right after the start there is nowhere to go back to

<!-- rule: G-017 -->

- **WHEN** the last page was reopened at start
- **THEN** Back is not available yet.
- **NEVER** Back leads to the page that was never visited.

#### Scenario: Fifty steps are remembered

<!-- rule: G-032 -->

- **WHEN** more than 50 pages were visited
- **THEN** The oldest are forgotten.

### Requirement: Back and Forward never act by accident

The keys for Back and Forward SHALL do nothing while the user is typing or recording a shortcut, and neither the keys nor the side buttons of the mouse SHALL change the page while a dialog is open or the setup is on the screen.

#### Scenario: Typing, recording a shortcut and dialogs come first

<!-- rule: G-039 -->

- **WHEN** Alt+Left, Alt+Right, Cmd+[ or Cmd+] is pressed in a text field, an editable area or a list box, while a shortcut is being recorded, or with a dialog open
- **THEN** The page does not change.
- **NEVER** A page change takes away the word being edited, or an Alt+arrow chord cannot be recorded as a shortcut.

#### Scenario: The first-start setup cannot be left by accident

<!-- rule: K4-098 -->

- **WHEN** A side button of the mouse, Alt+Left, Alt+Right, Cmd+[ or Cmd+] is used while the first-start setup or the permission page is open
- **THEN** Nothing happens; they work only once the app itself is shown.
- **NEVER** The setup is left by accident.

#### Scenario: A dialog keeps the page behind it

<!-- rule: G-038 -->

- **WHEN** A side button of the mouse is pressed or released while a dialog is open
- **THEN** The page behind the dialog stays, and the web view does not act on the button either.
- **NEVER** The page behind the dialog is left.

#### Scenario: The web view's own history is never used

<!-- rule: G-037 -->

- **WHEN** A side button of the mouse, Alt+Left or Alt+Right moves through the pages
- **THEN** Only Handy's own page history moves, by one step.
- **NEVER** The web view also goes back, or loads itself anew.

#### Scenario: Alt with another modifier is somebody else's shortcut

<!-- rule: Z6-280 -->

- **WHEN** Alt+Left is pressed together with Ctrl, Shift or the Windows key
- **THEN** Nothing happens.
- **NEVER** A Jumper or window shortcut also changes the page.

#### Scenario: Two shortcut fields recording at once are both respected

<!-- rule: H2-062 -->

- **WHEN** two shortcut fields record at once and one of them ends
- **THEN** The page keys stay off until the last one ends, and an end that is reported twice counts once.
- **NEVER** Alt+Left leaves the page while a field still records.

#### Scenario: One press stays one step after settings changed

<!-- rule: Z6-364 -->

- **WHEN** Settings changed or the setup was opened since Handy started, and Back or Forward is pressed
- **THEN** The page changes by exactly one step.
- **NEVER** One press goes back several pages.

### Requirement: Handy opens on the page used last

Unless the user switches Reopen Last Page off, Handy SHALL start on the page that was open last, and in every doubtful case on General.

#### Scenario: The last page comes back by default

<!-- rule: P-260 -->

- **WHEN** Reopen Last Page is on, as it is on a fresh install, and Handy is closed and started again
- **THEN** The page that was open last is shown; History opens on its recordings.
- **NEVER** Handy opens on another page although the last one is available.

#### Scenario: With the option off Handy opens on General

<!-- rule: G-015 -->

- **WHEN** Handy starts and Reopen Last Page is off
- **THEN** General is shown.
- **NEVER** The last page is opened anyway.

#### Scenario: A last page that is not available any more gives General

<!-- rule: G-016 -->

- **WHEN** Handy starts, Reopen Last Page is on and the saved page is unknown or switched off now, for example Debug, or Proxy on macOS
- **THEN** General is shown.
- **NEVER** A hidden or an empty page is opened.

#### Scenario: An unknown page name shows General

<!-- rule: G-002 -->

- **WHEN** the current section name is not a known page
- **THEN** The General page is shown.
- **NEVER** An empty main area.

#### Scenario: Every way of opening a page counts

<!-- rule: Z8-279 -->

- **WHEN** a page is opened in any way (sidebar, pin, search, setup)
- **THEN** It becomes the page for the next start.
- **NEVER** Only some ways are remembered.

#### Scenario: The last page is kept under a fixed name

<!-- rule: G-028 -->

- **WHEN** The user opens a page
- **THEN** Its name is stored in the web view's storage as handy.lastPage and read from there at the next start.
- **NEVER** Another name in a later version silently resets the last page.

#### Scenario: Without web storage General opens

<!-- rule: Z8-278 -->

- **WHEN** Handy starts and the browser storage is not available
- **THEN** It counts as no last page and General opens.
- **NEVER** The window stays empty.

#### Scenario: The switch stands under General > App

<!-- rule: K6-011 -->

- **WHEN** the switch Reopen Last Page under General > App is changed
- **THEN** The setting reopen_last_page follows it; with it off Handy opens on General at the next start; the row is there on every system.

#### Scenario: Without a stored choice the switch shows On

<!-- rule: K5-154 -->

- **WHEN** the settings do not hold a choice for 'Reopen last page'
- **THEN** The switch shows On, which is what the app then does.
- **NEVER** The switch and the page shown at the start do not agree.

### Requirement: Any page can be pinned with one click

The pin in the title line of a page SHALL put exactly that page, for History that tab, at the top of the sidebar, and a second click SHALL take it away again.

#### Scenario: The pin adds the page or takes it away

<!-- rule: K6-028 -->

- **WHEN** The pin in the title line of a page is clicked
- **THEN** The page is added to the pinned pages, or taken away when it was there; on History the open tab belongs to the pin, so two tabs can be pinned separately; the hint reads "Pin to sidebar" or "Unpin".
- **NEVER** The pin of another page or History tab is removed.

#### Scenario: A new pin is visible at once

<!-- rule: K5-159 -->

- **WHEN** a page is pinned
- **THEN** It comes last among the pins, with the pin picture and the page's own name, and is visible, not under 'Show more'.
- **NEVER** The user pins a page and does not see it in the sidebar.

#### Scenario: The pin looks pressed only for this very page and tab

<!-- rule: K5-143 -->

- **WHEN** a page or a tab of History is open
- **THEN** Its pin button shows as pressed only when this very page and tab is pinned.
- **NEVER** Statistics looks pinned because Favorites is, and the press removes the wrong pin.

#### Scenario: The pin says what a click will do

<!-- rule: K5-144 -->

- **WHEN** the pin button is shown
- **THEN** Its hint, its name for screen readers and its picture say what the press will do: pin, or unpin.
- **NEVER** The button says Pin and takes the page out of the sidebar.

#### Scenario: A pin of History keeps the open tab

<!-- rule: G-003 -->

- **WHEN** the page on screen is History and the user pins it
- **THEN** The pin remembers the open History tab.
- **NEVER** A pin of another page carries a History tab.

#### Scenario: The 51st pin is refused with a message

<!-- rule: G-044 -->

- **WHEN** 50 pages are pinned and one more is pinned
- **THEN** Nothing is added and a message says that the limit is reached and one must be unpinned first.

#### Scenario: Each pin is handled on its own

<!-- rule: Z1-238 -->

- **WHEN** Several pages are pinned, also quickly one after the other
- **THEN** Each pin gets its own id, so moving, renaming or removing one changes only that one.

### Requirement: A pin leads exactly where it says

A pinned page SHALL show a name and an icon the user can recognise, SHALL open the page or History tab it names, and SHALL not be shown while that page cannot be opened.

#### Scenario: A click opens the pinned page and tab

<!-- rule: Z8-231 -->

- **WHEN** a pinned page is clicked
- **THEN** That page opens, for History on the pinned tab.
- **NEVER** The pin opens another tab than it names.

#### Scenario: A pinned History tab is marked only while it is open

<!-- rule: Z8-230 -->

- **WHEN** A pin leads to a tab of History
- **THEN** It is marked only while that tab is open; a pin to History without a tab is marked on every tab.

#### Scenario: A pin has its icon with a small arrow

<!-- rule: Z8-229 -->

- **WHEN** A pinned page is shown in the sidebar
- **THEN** It has its chosen icon with a small arrow, so that it reads as a jump and not as a second section, and the name the user gave it or the page's own.

#### Scenario: A name given by the user counts in every language

<!-- rule: Z1-231 -->

- **WHEN** A pinned page is shown
- **THEN** It has the name the user gave it, the same in every app language; without one it has the page's name in the app language, for a History tab "History › tab".

#### Scenario: A pinned History tab names page and tab

<!-- rule: Z1-233 -->

- **WHEN** A tab of History is pinned
- **THEN** The pin shows the page and the tab, "History › Favorites".
- **NEVER** Several pins that are all called History.

#### Scenario: Without pins there is no pinned block

<!-- rule: G-053 -->

- **WHEN** no page is pinned at the top
- **THEN** The pinned block is not there.

#### Scenario: A pin that leads nowhere is not in the sidebar

<!-- rule: G-042 -->

- **WHEN** a pin points at a removed page, an unknown History tab or a page switched off
- **THEN** It is not in the sidebar.

#### Scenario: A stored pin without an icon gets the pin icon

<!-- rule: D-046 -->

- **WHEN** A stored pin has no icon
- **THEN** It is loaded and shown with the pin icon.
- **NEVER** The settings are refused or the Appearance page fails.

#### Scenario: An icon this version does not know becomes the pin icon

<!-- rule: G-469 -->

- **WHEN** a stored pin icon is unknown to this version
- **THEN** The pin icon is shown.

### Requirement: The user arranges the sidebar on the Appearance page

Advanced settings > Appearance SHALL list the entries of the sidebar as they stand there, and SHALL let the user change their order and move them under Show more, effective at once.

#### Scenario: All entries and only the entries are listed

<!-- rule: Z4-177 -->

- **WHEN** Appearance page: the list of sidebar entries is shown
- **THEN** It holds exactly the pages that stand in the sidebar by themselves, plus the groups "More Tools" and "Advanced settings".
- **NEVER** A page that is only a tab is offered, or a sidebar page is missing and cannot be moved.

#### Scenario: The unchanged list has the order of the sidebar

<!-- rule: Z4-178 -->

- **WHEN** Appearance page: the order was never changed
- **THEN** More Tools stands right after Jumper and Advanced settings is last, as in the sidebar itself.
- **NEVER** The page shows another order than the sidebar, so an arrow moves the wrong entry.

#### Scenario: Entries have the names they have in the sidebar

<!-- rule: Z4-179 -->

- **WHEN** Appearance page: an entry is listed
- **THEN** A group shows its group name and any other entry its page name, in the app language, as in the sidebar.
- **NEVER** A key or an English name is shown.

#### Scenario: Entries have the icons they have in the sidebar

<!-- rule: Z4-180 -->

- **WHEN** Appearance page: an entry is listed
- **THEN** It has the same icon as in the sidebar.

#### Scenario: An arrow swaps an entry with its neighbour

<!-- rule: Z4-182 -->

- **WHEN** An arrow of a sidebar entry on the Appearance page is pressed
- **THEN** The entry changes places with its neighbour in this list, which also holds the entries under Show more; the whole order is saved and the sidebar follows at once.
- **NEVER** An entry is lost, only the moved entry is saved, or entries jump by more than one place.

#### Scenario: The first entry cannot go up, the last cannot go down

<!-- rule: G-467 -->

- **WHEN** The first or the last entry or pin is shown in its list
- **THEN** The first cannot be moved up and the last cannot be moved down.

#### Scenario: The place box shows and changes where an entry stands

<!-- rule: Z4-193 -->

- **WHEN** Appearance page: the place of a sidebar entry is shown
- **THEN** The box shows where the entry is now, and choosing the other place moves it at once, without a Save button.

#### Scenario: An entry goes under Show more and keeps its place in the order

<!-- rule: Z4-183 -->

- **WHEN** Appearance page: an entry is set to "Show more"
- **THEN** It goes under Show more, once, and keeps its place in the order.
- **NEVER** It is listed twice, or its place is lost.

#### Scenario: An entry comes back without the others

<!-- rule: Z4-184 -->

- **WHEN** Appearance page: an entry is set back to the sidebar
- **THEN** It leaves Show more; the other entries there stay.
- **NEVER** All entries leave Show more.

#### Scenario: Show more is there only when something is under it

<!-- rule: G-054 -->

- **WHEN** no entry or pin was moved under Show more
- **THEN** The Show more button is not there.

#### Scenario: Reset brings back order and Show more, not the pins

<!-- rule: G-468 -->

- **WHEN** "Reset the sidebar" on the Appearance page is used
- **THEN** Order and Show more are back to their defaults and the pins stay; it cannot be pressed while the sidebar is unchanged.

#### Scenario: The theme choice stands on top of the page

<!-- rule: Z4-188 -->

- **WHEN** The Appearance page is opened
- **THEN** The theme choice is the first thing on it, above pins and sidebar.
- **NEVER** The theme can only be found elsewhere.

### Requirement: Pins are renamed, given an icon and moved

The Appearance page SHALL list every pin, also one that cannot be used now, and SHALL let the user change its name, icon, order and place without touching the other pins.

#### Scenario: An emptied name brings back the page's own name

<!-- rule: G-465 -->

- **WHEN** a pin's name field is left unchanged
- **THEN** Nothing is saved; an emptied name brings back the page's own name.

#### Scenario: A name has at most 60 characters

<!-- rule: H2-067 -->

- **WHEN** A pin is given a name, on the page or by another way
- **THEN** At most 60 characters are kept; a longer name is cut after the 60th.

#### Scenario: An empty name field hints at the page's own name

<!-- rule: Z4-191 -->

- **WHEN** Appearance page: a pin has no own name
- **THEN** The empty name field shows the page's own name as a hint.
- **NEVER** The hint shows a name the user gave before, or nothing.

#### Scenario: The name field follows the stored name

<!-- rule: K3-166 -->

- **WHEN** The stored name of a pin changes while the page is open (for example by a reset)
- **THEN** The name field shows the stored name.
- **NEVER** The field shows an old name and writes it back when it is left.

#### Scenario: The icon button opens and closes the list of icons

<!-- rule: K3-163 -->

- **WHEN** The icon button of a pin is pressed
- **THEN** The list of icons opens; a second press closes it.

#### Scenario: Twenty icons are offered and the one in use is marked

<!-- rule: K3-164 -->

- **WHEN** The icon list of a pin is open
- **THEN** All 20 icons are offered and the one in use is marked, for a screen reader too.

#### Scenario: Picking an icon saves it and closes the list

<!-- rule: K3-165 -->

- **WHEN** An icon is picked for a pin
- **THEN** It is saved for that pin and the list closes.

#### Scenario: A click elsewhere closes the list without a change

<!-- rule: K3-161 -->

- **WHEN** The icon list of a pin is open and the user clicks elsewhere
- **THEN** It closes and the icon stays.
- **NEVER** The list stays over the page.

#### Scenario: Escape closes the list without a change

<!-- rule: K3-162 -->

- **WHEN** The icon list of a pin is open and Escape is pressed
- **THEN** It closes and the icon stays.

#### Scenario: A change lands on this pin only

<!-- rule: Z4-185 -->

- **WHEN** Appearance page: icon or place of a pin is changed
- **THEN** Only that pin changes; name, page and the other pins stay.
- **NEVER** The change lands on another pin with the same page.

#### Scenario: An arrow swaps a pin with its neighbour

<!-- rule: Z4-186 -->

- **WHEN** Appearance page: an arrow of a pin is pressed
- **THEN** The pin changes places with its neighbour in the list of pins, which also holds the pins under Show more, and the new order is saved.

#### Scenario: A pin stands at the top or under Show more

<!-- rule: Z4-192 -->

- **WHEN** The place of a pin is chosen on the Appearance page
- **THEN** "Under Show more" moves it from the top block to the Show more list, below the entries there and among the other pins in their order; "In the sidebar" puts it back into the top block.
- **NEVER** The two choices are swapped.

#### Scenario: The cross removes this pin only

<!-- rule: Z4-187 -->

- **WHEN** Appearance page: the cross of a pin is pressed
- **THEN** That pin is gone from the list and the sidebar; the page itself and the other pins stay.
- **NEVER** Another pin is removed.

#### Scenario: A pin that cannot be used now stays in the list, greyed

<!-- rule: G-466 -->

- **WHEN** A pin points at a page that is switched off or no longer exists, or at an unknown History tab
- **THEN** It stays in the list, greyed, with a line that says it is not available now; every other pin looks usable.
- **NEVER** It is deleted because the page is off for the moment, or it looks usable and opens an empty page.

#### Scenario: A pin to an unknown page does no harm

<!-- rule: Z1-232 -->

- **WHEN** The Appearance page lists a pin without a name of its own whose page this version does not know
- **THEN** The page's internal name stands as a hint in the greyed name field.
- **NEVER** The page or the sidebar fails.

#### Scenario: Without pins a line says so

<!-- rule: Z4-189 -->

- **WHEN** Appearance page: no page is pinned
- **THEN** A line says so in place of the list.
- **NEVER** An empty box.

### Requirement: Quick changes to the sidebar are never lost

Changes to order, Show more and pins SHALL build on each other and be stored in the order they were made, also when one of them cannot be saved.

#### Scenario: The second change builds on the first

<!-- rule: Z1-230 -->

- **WHEN** Two sidebar changes are made quickly one after the other
- **THEN** The second builds on the first, so both stay.
- **NEVER** The second undoes the first.

#### Scenario: Changes are written one after another

<!-- rule: D-106 -->

- **WHEN** Several sidebar changes are made quickly
- **THEN** They are written one after another in order.
- **NEVER** An older arrangement stored last.

#### Scenario: After a failed save the window shows what is stored

<!-- rule: F-340 -->

- **WHEN** Saving a sidebar change failed
- **THEN** Once no other change is waiting, the stored arrangement is read again and shown.
- **NEVER** A later change is lost, or the sidebar shows an order that is not stored.

#### Scenario: An arrangement is cleaned before it is stored

<!-- rule: D-103 -->

- **WHEN** A sidebar arrangement is sent to be stored
- **THEN** Entries and pins that appear twice are kept once, spaces around names go, and only the first 50 pins are kept.

### Requirement: The sidebar has the width the user gave it

The user SHALL be able to drag the sidebar to a width that suits, and Handy SHALL keep it and return to it after a search made the sidebar wider.

#### Scenario: The width survives a restart and an update

<!-- rule: P-263 -->

- **WHEN** The sidebar was dragged to another width and Handy is started again or updated
- **THEN** The width, between 140 and 420 pixels, is the same as before; a stored width outside this range becomes the default of 176 pixels.
- **NEVER** The width is lost.

#### Scenario: An unusable stored width gives the default

<!-- rule: G-048 -->

- **WHEN** The stored width is missing, is not a number or is out of range
- **THEN** The default width of 176 pixels is used.

#### Scenario: The width is stored once, when the edge is let go

<!-- rule: Z8-222 -->

- **WHEN** the edge of the sidebar is let go
- **THEN** The width is stored then, once.
- **NEVER** A write for every pixel.

#### Scenario: Dragging the edge marks no text

<!-- rule: Z8-223 -->

- **WHEN** the edge of the sidebar is dragged
- **THEN** No text gets marked and the pointer shows resizing; both end when the mouse is let go.
- **NEVER** Text can no longer be marked after the drag.

#### Scenario: A search widens a narrow sidebar for a while

<!-- rule: H6-067 -->

- **WHEN** A search is typed in a sidebar narrower than 320 pixels
- **THEN** The sidebar is 320 pixels wide while the text is there, and goes back to the user's width afterwards.
- **NEVER** The user's width is lost.

### Requirement: Help mode explains a setting without changing it

The "?" in the title line of a page SHALL switch on a mode in which pointing at a setting shows what it does and a click changes nothing.

#### Scenario: The "?" switches help mode on and says how to leave

<!-- rule: K6-029 -->

- **WHEN** the "?" in the title line of a page is clicked
- **THEN** Help mode is on; the button is filled and a line beside it says how to use it and how to leave.
- **NEVER** Help mode is on and nothing on the screen shows it or says how to end it.

#### Scenario: Pointing at a setting shows its description

<!-- rule: G-071 -->

- **WHEN** help mode is on and the pointer is over a setting that has a description
- **THEN** The description is shown at its name; a setting without a description shows nothing.

#### Scenario: The description goes when the pointer leaves

<!-- rule: K3-151 -->

- **WHEN** Help mode is on and the pointer leaves a setting
- **THEN** Its description and frame go away.
- **NEVER** Several descriptions stand on the page.

#### Scenario: The description hangs still under the setting's name

<!-- rule: K3-152 -->

- **WHEN** Help mode is on and the pointer moves over a setting
- **THEN** The description hangs under the name of the setting and does not follow the pointer; it does not catch clicks.
- **NEVER** The box jumps about, or covers the control so that it cannot be reached.

#### Scenario: The other settings are dimmed

<!-- rule: H1-056 -->

- **WHEN** Help mode is on and a setting with a description is pointed at
- **THEN** The other settings are dimmed and the pointer is a question mark everywhere in the window.
- **NEVER** The page looks editable while clicks do nothing.

#### Scenario: The key to leave is drawn as a key in every language

<!-- rule: K6-030 -->

- **WHEN** help mode is on, in any of the 17 languages
- **THEN** The key to leave is drawn as a key cap with the name the language uses ("Esc", in French "Échap"); a text without that word is shown whole and unchanged.
- **NEVER** A part of the sentence is missing in one language.

#### Scenario: Help mode is off after every start

<!-- rule: Z5-306 -->

- **WHEN** Handy is started
- **THEN** Help mode is off; it is not remembered from the last time.
- **NEVER** Handy starts with a window in which nothing can be changed.

### Requirement: Help mode is easy to leave and swallows only one click

A short click, Escape or Enter SHALL end help mode without acting on the page, while scrolling SHALL go on working, and the next click SHALL act as usual.

#### Scenario: A short click anywhere, Escape or Enter ends help mode

<!-- rule: Z5-307 -->

- **WHEN** Help mode is on and the user makes a short click anywhere but on a scrollbar, or presses Escape or Enter
- **THEN** Help mode ends and nothing else happens; a control under the click does not act.
- **NEVER** The user is caught in help mode, or the click changes a setting.

#### Scenario: Space or Enter on a control does not press it

<!-- rule: G-070 -->

- **WHEN** Help mode is on, a control has the focus and Space or Enter is pressed
- **THEN** The control does not act and help mode ends.

#### Scenario: Space without a focused control scrolls the page

<!-- rule: K6-152 -->

- **WHEN** help mode is on, no control has the focus and Space is pressed
- **THEN** The page scrolls down as usual and help mode stays on; Escape and Enter leave it in any case.
- **NEVER** Help mode ends while the user only wants to read further down.

#### Scenario: Dragging a scrollbar keeps help mode on

<!-- rule: Z5-310 -->

- **WHEN** a scrollbar is dragged in help mode: right, bottom, or left in Arabic
- **THEN** The page scrolls and help mode stays on.

#### Scenario: A click on a picture inside a button counts as a click

<!-- rule: Z5-308 -->

- **WHEN** a picture inside a button is clicked in help mode
- **THEN** It counts as a click, not as scrolling.
- **NEVER** The control acts.

#### Scenario: The border of a box that cannot scroll is no scrollbar

<!-- rule: Z5-309 -->

- **WHEN** the border of something that cannot scroll is clicked in help mode
- **THEN** It is no scrollbar: help mode ends.

#### Scenario: Only the click that left help mode is swallowed

<!-- rule: H1-054 -->

- **WHEN** Help mode was just left with a click
- **THEN** The mouse events that belong to this click are swallowed for at most 1 second; a click that comes later works as usual.
- **NEVER** The "?" button switches help mode on again, or a later real click is lost.

#### Scenario: A second click right after it works

<!-- rule: Z5-312 -->

- **WHEN** Help mode was left with a left click and the user clicks again at once
- **THEN** The second click works.
- **NEVER** Clicks are swallowed for a whole second.

### Requirement: Help texts stay readable at the edge of the window

A help text SHALL stand beside the item it explains, on the other side of it when the usual side has no room, and SHALL keep inside the left and the right edge of the window.

#### Scenario: It keeps a small distance to its item

<!-- rule: Z3-304 -->

- **WHEN** A help text is placed beside its item
- **THEN** It stands 8 pixels away from the item, measured with its real height (60 pixels are assumed until the height is known).
- **NEVER** It covers the item it explains.

#### Scenario: Without room above it opens below

<!-- rule: Z3-302 -->

- **WHEN** A help text opens above its item, there is less than 12 px left at the top of the window, and there is room below
- **THEN** It opens below the item.
- **NEVER** Its first lines are cut off.

#### Scenario: Without room below it opens above

<!-- rule: Z3-303 -->

- **WHEN** A help text opens below its item, there is less than 12 px left at the bottom of the window, and there is room above
- **THEN** It opens above the item.
- **NEVER** Its last lines are cut off.

#### Scenario: Near the left or right edge it is moved inside

<!-- rule: Z3-307 -->

- **WHEN** An item near the left or right edge of the window has a help text
- **THEN** The text is moved inside, at least 12 pixels from the edge.
- **NEVER** It is cut off.

#### Scenario: The small arrow still points at the item

<!-- rule: Z3-308 -->

- **WHEN** A help text was moved because of the window edge
- **THEN** Its small arrow still points at the item and stays 12 pixels inside the box.
- **NEVER** The arrow points at another item.

#### Scenario: In a narrow window it becomes narrower

<!-- rule: Z3-305 -->

- **WHEN** The window is too narrow for a help text (340 pixels wide, 410 in help mode)
- **THEN** The help text becomes narrower, with 12 pixels left at each side.
- **NEVER** It is cut off at the edge.

#### Scenario: In Arabic it hangs from the right end of the name

<!-- rule: Z3-306 -->

- **WHEN** Handy is shown in Arabic and a help text hangs from the start of a name
- **THEN** It hangs from the right end of the name and grows to the left.
- **NEVER** It grows out of the window to the right.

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

### Requirement: The floating transcript window opens without a delay

On Windows and Linux the floating transcript window SHALL be prepared, hidden, while Handy starts, so that opening it later never blocks the app.

#### Scenario: The window is ready before it is needed

<!-- rule: T-316 -->

- **WHEN** Handy starts on Windows or Linux
- **THEN** The floating transcript window is made in advance and kept hidden: 800 by 300 pixels, at least 400 by 150, on top of other windows.
- **NEVER** Opening it freezes Handy on Windows.
