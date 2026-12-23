# history-library

## Purpose

History is the library of finished takes: it lists them, finds them by text, date and length, plays their recordings, copies one text or several as one, gives names and stars, transcribes a recording again, and sums up lengths and costs. It keeps the list in a database and, unless that is switched off, a text file beside each recording. What is deleted and when belongs to history-retention; how audio is written while speaking belongs to recording-durability; how speakers are found belongs to speaker-diarization.

## Requirements

### Requirement: A finished take is in History before its text is delivered

Handy SHALL first try to save a finished take to History and paste or type its text only after that, so that a saved text is still there when the delivery fails or is interrupted. If saving fails, the text is delivered all the same. No row is made for a take without any sound, for one under 1 second without text and without an error, and for one that Cancel discarded.

#### Scenario: The History row comes before the delivery

<!-- rule: D-148 -->

- **WHEN** A take has been turned into text, in one go or in pieces
- **THEN** Handy waits until its History row is written, or until writing it has failed, and only then delivers the text.
- **NEVER** The delivery starts while the History row is still being written.

#### Scenario: A take read in pieces is kept when it is long enough, has text or failed

<!-- rule: T-094 -->

- **WHEN** A take that was read in pieces ends
- **THEN** It gets a History row when it holds at least 1 s of sound, has text, or its transcription failed.
- **NEVER** A take whose transcription failed is thrown away because it is short.

#### Scenario: A short tap without text is dropped, a failed one is kept

<!-- rule: F-085 -->

- **WHEN** A take with less than 1 s of recorded speech ends without text
- **THEN** Without an error it gets no History row; when its transcription failed it is kept.
- **NEVER** The only copy of a failed take is deleted.

#### Scenario: A take whose Opus file is missing is saved as WAV

<!-- rule: T-141 -->

- **WHEN** The .opus file of a take that was read live or in one go is missing at stop
- **THEN** The take is saved from memory as a .wav file and its row points to that file.
- **NEVER** The History row points at nothing.

#### Scenario: After a crash the next start tries to bring the saved part of the take into History

<!-- rule: P-036 -->

- **WHEN** Handy starts after it crashed or was ended by force while a take was being recorded with Crash-Safe Recording switched on
- **THEN** Handy tries to repair the recording up to the last part that reached the disk (one is written about every half second) and to add it to History without a text, ready to be transcribed again; when that fails, the start goes on.
- **NEVER** A recovery that fails stops the start of Handy.

#### Scenario: A new recording never overwrites an older file

<!-- rule: D-143 -->

- **WHEN** A take is saved as WAV and the names for the next 1000 seconds are all taken
- **THEN** Saving fails with an error.
- **NEVER** An existing recording is overwritten.

#### Scenario: The row holds everything known about the take

<!-- rule: Z5-275 -->

- **WHEN** A take is saved
- **THEN** Its row holds file, start time, transcript, post-processed text and its prompt, cost, length, model and the text with speakers, and is no favourite.
- **NEVER** One of these values ends up in the place of another.

### Requirement: The list shows every take, newest first, and stays up to date

History SHALL list all takes, the newest first, and load more of them while the user scrolls. It SHALL show a new or changed take, and drop one that the user deletes, without being opened again.

#### Scenario: All takes come, also favourites and takes without audio

<!-- rule: K3-143 -->

- **WHEN** The History page asks for its rows
- **THEN** All rows come, newest first, also favourites and rows whose audio was removed.
- **NEVER** Rows without audio vanish from History.

#### Scenario: The page opens with the newest take and without a filter

<!-- rule: Z5-098 -->

- **WHEN** History is opened
- **THEN** The newest take is first and no filter is set.

#### Scenario: Twenty takes are drawn at first, but all are searched and counted

<!-- rule: G-209 -->

- **WHEN** History holds more than 20 matching takes
- **THEN** 20 are drawn and more are added while the user scrolls; search and counts cover all of them.

#### Scenario: Scrolling brings the next twenty until all are shown

<!-- rule: Z5-106 -->

- **WHEN** the user scrolls near the end of the list
- **THEN** The next 20 takes come by themselves, until all are shown.
- **NEVER** The list ends at 20.

#### Scenario: The next takes are drawn before the user reaches the end

<!-- rule: Z5-107 -->

- **WHEN** The end of the drawn list comes within 400 px of the visible part
- **THEN** The next takes are added already.

#### Scenario: A new search, filter, tab or order starts at twenty again

<!-- rule: Z5-104 -->

- **WHEN** search, filter, tab or order changes after many takes were scrolled in
- **THEN** The list starts again with 20.
- **NEVER** Hundreds of rows are drawn at once and the page hangs.

#### Scenario: The next page after a new search adds to its first twenty

<!-- rule: Z5-105 -->

- **WHEN** more takes are asked for just after the search changed
- **THEN** 20 are added to the first 20, not to the old number.

#### Scenario: The open list follows every change of the takes

<!-- rule: Z5-109 -->

- **WHEN** A take is saved, named, starred, transcribed again or deleted while History is open, or clean-up runs after a new take
- **THEN** The list is read again by itself.
- **NEVER** A new take or a changed row shows only after the page was left and opened again.

#### Scenario: A deleted take disappears from the open page

<!-- rule: Z5-277 -->

- **WHEN** a take was deleted
- **THEN** The open History page is told after files and row are gone; if it failed it is not told.
- **NEVER** The row is still there until the page is opened again.

### Requirement: The page tells loading, failure and an empty list apart

History SHALL say whether it is loading, could not be read, is empty or has nothing that matches, and SHALL never present a failure as an empty list.

#### Scenario: A list that cannot be read shows the error

<!-- rule: G-215 -->

- **WHEN** History cannot be read
- **THEN** The page shows the error.
- **NEVER** "no recordings yet", which hides the failure.

#### Scenario: While the list is loading the page says so

<!-- rule: Z5-097 -->

- **WHEN** History is opened and the rows are not there yet
- **THEN** It says that it loads.
- **NEVER** "no recordings yet" flashes up.

#### Scenario: "Empty" and "no matches" appear only after a good read

<!-- rule: Z5-166 -->

- **WHEN** History cannot be read, or is loading
- **THEN** That is said first; "empty" and "no matches" come only after a good read.

#### Scenario: The error goes away when a later read works

<!-- rule: Z5-108 -->

- **WHEN** History could not be read and a later try works
- **THEN** The list comes back and the error goes.
- **NEVER** The error stays until the page is opened again.

#### Scenario: No recordings, no favourites and no matches have their own lines

<!-- rule: G-217 -->

- **WHEN** nothing is listed
- **THEN** The line tells apart no recordings, no favourites and nothing that matches.

#### Scenario: Without any take there is no search box and no filter row

<!-- rule: G-216 -->

- **WHEN** History is empty or still loading
- **THEN** There is no search box or filter row.

### Requirement: Each row says when, how long, with which model and at what cost

A row in History SHALL show the time of the take in local time and in the way of the app language, and its length, the model that read it and its real cost when they are known.

#### Scenario: Times are local and written as the app language does it

<!-- rule: Z5-090 -->

- **WHEN** the time of a take is shown
- **THEN** It is the PC's local time, written as the app language does it.
- **NEVER** UTC, or always the English form.

#### Scenario: Takes of today and yesterday say so

<!-- rule: Z5-092 -->

- **WHEN** a take is of today or yesterday
- **THEN** It says Today or Yesterday in the app language, with a capital, then the time; older ones have a date.

#### Scenario: A take of late yesterday evening is not from today

<!-- rule: Z5-091 -->

- **WHEN** a take was made late yesterday evening, less than 24 hours ago
- **THEN** It says Yesterday: calendar days count, also across a clock change.
- **NEVER** Today.

#### Scenario: The year is shown only for takes of another year

<!-- rule: Z5-093 -->

- **WHEN** a take is from another year
- **THEN** The year is in its date; for this year it is left out.
- **NEVER** A take of last year looks like one of this year.

#### Scenario: A time that cannot be read shows as the raw number

<!-- rule: Z5-089 -->

- **WHEN** an old row has a time that cannot be read
- **THEN** The raw number is shown and the list still opens.
- **NEVER** The whole page fails.

#### Scenario: Lengths read 0:18, 12:05 or 1:02:07

<!-- rule: H1-059 -->

- **WHEN** The length of a take is shown in its row
- **THEN** It is rounded once to whole seconds and reads minutes and seconds under an hour (0:05, 0:18, 12:05), with hours from one hour on (1:02:07); 59.6 s reads 1:00.
- **NEVER** 0:60, 0:5, 0:12:05 or a negative length.

#### Scenario: The model stands after the length

<!-- rule: Z5-094 -->

- **WHEN** a take has the name of the model that made it
- **THEN** The name stands after the length; without one nothing stands there.

#### Scenario: A known cost is shown in dollars with four decimals

<!-- rule: H1-060 -->

- **WHEN** A take was read by a paid engine that reports the real cost
- **THEN** The row shows the model and the cost in dollars with four decimals; a take without a known cost shows the model only.
- **NEVER** A cost of $0.0000 is made up for engines on this PC, or a cost of half a cent reads $0.00.

#### Scenario: OpenRouter without a chosen model names its default model

<!-- rule: K2-003 -->

- **WHEN** a take was read by OpenRouter while its model field is empty
- **THEN** Its History row says "openai/whisper-large-v3" with OpenRouter behind it, the model that was really asked.
- **NEVER** A row without a model name.

#### Scenario: A model that is no longer listed is named by its id

<!-- rule: K2-004 -->

- **WHEN** the model on this PC that read a take is no longer in the model list when the row is written
- **THEN** The row names the internal id of the model with "local" behind it.
- **NEVER** A row without a model name.

#### Scenario: A text converted to the chosen Chinese script is kept beside the original

<!-- rule: K2-027 -->

- **WHEN** a take was converted to the chosen Chinese script and not post-processed
- **THEN** History keeps the converted text as the processed text next to the text of the engine, with no prompt.
- **NEVER** The pasted text cannot be found in History.

#### Scenario: A take without a text says so

<!-- rule: M2-013 -->

- **WHEN** A take without a text is shown in the list, for example after a failed transcription
- **THEN** The row says that there is no transcript; while its audio is still there, it also says that the recording can be transcribed, and after the audio was removed it no longer says so.
- **NEVER** The row is empty, or it advises to transcribe a recording that is gone.

### Requirement: History has four tabs for the list, favourites, statistics and settings

The History page SHALL have the tabs Recordings, Favorites, Statistics and Settings, and SHALL keep the search and the ticked takes when the user goes from one tab to another.

#### Scenario: The page opens with its four tabs

<!-- rule: Z5-118 -->

- **WHEN** History is opened
- **THEN** It has four tabs: Recordings, Favorites, Statistics, Settings.

#### Scenario: Search, filters and ticks survive a change of tab

<!-- rule: Z5-164 -->

- **WHEN** the tab changes between Recordings and Favorites
- **THEN** Search, filters and ticked takes go on for both; Statistics and Settings show none of them.
- **NEVER** The search is lost at each change of tab.

#### Scenario: The Favorites tab lists favourites only

<!-- rule: G-211 -->

- **WHEN** the Favorites tab is open
- **THEN** Only favourites are listed whatever the filter says.

#### Scenario: The Favorites tab does not offer the Favorites only filter

<!-- rule: G-202 -->

- **WHEN** the Favorites tab is open
- **THEN** The Favorites filter is not offered, as the tab already does it.

#### Scenario: The statistics are worked out only when their tab is opened

<!-- rule: G-220 -->

- **WHEN** the Statistics tab is opened
- **THEN** Only then the report is loaded.

#### Scenario: The Settings tab holds the limits, the clean-up and the text file switch

<!-- rule: G-221 -->

- **WHEN** The Settings tab of History is open
- **THEN** Crash-Safe Recording, Keep transcriptions when recordings are removed, Save a text file next to each recording, History Limit and Auto-Delete Recordings are found there.

#### Scenario: Show me how starts the History guide

<!-- rule: Z5-119 -->

- **WHEN** Show me how is pressed
- **THEN** The History guide starts.

#### Scenario: A button opens the folder with the recordings

<!-- rule: M2-014 -->

- **WHEN** "Open Recordings Folder" is pressed on the Recordings or the Favorites tab of History
- **THEN** The folder that holds the recordings of this copy of Handy opens in the file manager of the system; for a portable copy it is the one in its own data folder.
- **NEVER** The folder of another installation opens.

### Requirement: Search finds a take by any of its texts

The search of History SHALL look in the name, the title and every text of a take, without regard to capital letters, as plain text or as a pattern, and SHALL work together with the filters.

#### Scenario: A hit in one text of the take is enough

<!-- rule: Z5-296 -->

- **WHEN** Something is searched and a take has several texts: name, title with its date and time, transcript, post-processed text, text with speakers
- **THEN** The take is listed as soon as one of them has a real hit; texts that are missing do not matter.

#### Scenario: Search and filters must all fit

<!-- rule: H5-040 -->

- **WHEN** a search and filters are used together in History
- **THEN** A take must fit all of them; the search looks in its name, title, transcript, cleaned text and speaker text.
- **NEVER** A take found by its name only is not listed.

#### Scenario: Capital and small letters find the same takes

<!-- rule: H6-025 -->

- **WHEN** A word is searched in capital or small letters
- **THEN** Both find the same recordings.

#### Scenario: The list is searched 200 ms after the last key

<!-- rule: Z5-099 -->

- **WHEN** the user types in the search box
- **THEN** The list is searched 200 ms after the last key.
- **NEVER** Every key redraws the whole list.

#### Scenario: The X empties the search

<!-- rule: Z5-120 -->

- **WHEN** the X in the search box is pressed
- **THEN** The search is empty and all takes that fit the filters are back.

#### Scenario: The page says how many of all takes are listed

<!-- rule: Z5-117 -->

- **WHEN** a search or filter is on
- **THEN** The number of listed takes and of all takes is shown; without one it is not.

#### Scenario: A valid pattern is used as a pattern, anything else as plain text

<!-- rule: G-478 -->

- **WHEN** the search text has pattern signs and is a valid pattern
- **THEN** It is used as a pattern; an invalid one is searched as plain text.

#### Scenario: A label shows that the search is used as a pattern

<!-- rule: G-218 -->

- **WHEN** the search text is used as a pattern
- **THEN** A label says so.

#### Scenario: A pattern that can match nothing finds only real hits

<!-- rule: G-479 -->

- **WHEN** a pattern can match nothing (a*)
- **THEN** Only real hits are counted and marked, and the search ends.

#### Scenario: A pattern that matches nothing steps over whole characters

<!-- rule: Z5-295 -->

- **WHEN** a pattern matches nothing and the text has emoji
- **THEN** The search steps over a whole character and ends.
- **NEVER** An endless loop, or a broken emoji.

#### Scenario: Several words are searched as one phrase in exactly that order

<!-- rule: M2-010 -->

- **WHEN** Several words without pattern signs are typed into the search of History, for example: meeting on Tuesday
- **THEN** They are searched as one phrase: only takes that hold these words in exactly this order, next to each other, are listed; capital letters and spaces before or after the phrase do not matter.
- **NEVER** Every take that holds only one of the words is listed.

### Requirement: Hits are counted, marked and explained

While a search is on, History SHALL mark every hit in the text it shows, show how often the search was found, and say where a hit is when the text on screen does not hold it.

#### Scenario: Every hit in the shown text is marked and no text is lost

<!-- rule: Z5-301 -->

- **WHEN** Hits are marked in the text that a row shows
- **THEN** Every hit in it is marked, and the text between and after them stays complete and in order.
- **NEVER** Words are lost or doubled on the screen.

#### Scenario: The text after the last hit is still shown

<!-- rule: Z5-302 -->

- **WHEN** Short previews is off, and text follows the last hit or there is no hit
- **THEN** It is shown in full.
- **NEVER** The text ends at the last hit.

#### Scenario: Each row and the total show the number of hits

<!-- rule: Z5-100 -->

- **WHEN** a search is on
- **THEN** Each row and the total count how often the text is found, in the rows that are listed.
- **NEVER** Rows that a filter hides are counted too.

#### Scenario: A search of several words also counts each word alone

<!-- rule: H2-088 -->

- **WHEN** Two or more words are searched as plain text
- **THEN** The number of hits is shown per recording and in total, and a line under the search box gives the hits of each word alone in the listed takes.

#### Scenario: One word or a pattern gets no counts per word

<!-- rule: H2-089 -->

- **WHEN** The search is one word, or is used as a pattern
- **THEN** There is no line with counts per word; a pattern is never split into words.

#### Scenario: A word typed twice is counted once

<!-- rule: Z5-304 -->

- **WHEN** a word is typed twice in the search, with other capitals
- **THEN** It is counted once, in the order typed.

#### Scenario: Hits in the name count too

<!-- rule: Z3-275 -->

- **WHEN** A search runs and a row shows how often it was found
- **THEN** Hits in the name count together with those in the text on screen.

#### Scenario: A hidden text counts only when the shown text has no hit

<!-- rule: Z3-276 -->

- **WHEN** A search is found only in a text the row does not show
- **THEN** Those hits are counted; when the text on screen has hits, the hidden texts are not counted too.
- **NEVER** Hits in a hidden text are added to those in the text on screen.

#### Scenario: The total and the order by hits use the text a row opens with

<!-- rule: Z3-277 -->

- **WHEN** The total number of hits and the order by hits are worked out
- **THEN** The speaker text counts when a recording has one, else the plain text, as a row shows it at first.
- **NEVER** The same words are counted twice, in the plain and in the speaker text.

#### Scenario: A hit in a text that is not on screen is shown under the row

<!-- rule: G-232 -->

- **WHEN** The search hit is only in a text that the row does not show at the moment
- **THEN** That text is shown under the row with the hits marked and a line that names where it was found; when the shown text has a hit, there is no such line.

### Requirement: Short previews keep long takes readable

With Short previews on, History SHALL show only a few lines of each take, around the first hit while a search is on, and SHALL remember this choice. Copy and search SHALL still use the whole text.

#### Scenario: Short previews change the view only, not the text

<!-- rule: K5-142 -->

- **WHEN** 'Short previews' is ticked above the list of History
- **THEN** All rows change at once, without a new search; the texts themselves stay whole for Copy and Search.
- **NEVER** Copy gives only the shortened text.

#### Scenario: Without a search a preview has at most three lines

<!-- rule: K4-080 -->

- **WHEN** Short previews is on and nothing is searched
- **THEN** A row shows at most three lines of its text; in a text with speakers every turn starts on its own line, with short previews or without.
- **NEVER** A long take fills the page, or the turns of the speakers run together.

#### Scenario: The preview is cut around the first hit

<!-- rule: Z5-300 -->

- **WHEN** Short previews is on, the text is longer than 320 characters and its first hit comes after the first 160 characters
- **THEN** The preview shows 120 characters before the hit, the hit, and 200 characters after it, with dots where text was cut.
- **NEVER** The preview shows the start of the text without the hit.

#### Scenario: A hit near the start leaves the preview at the start

<!-- rule: Z5-299 -->

- **WHEN** Short previews is on during a search, and the first hit is in the first 160 characters of a text of more than 320 characters, or the shown text has no hit
- **THEN** The preview shows the first 320 characters and dots at the end.

#### Scenario: A short text is shown whole

<!-- rule: Z5-297 -->

- **WHEN** Short previews is on during a search, and the text of a take has at most 320 characters
- **THEN** Its whole text is shown, without dots.

#### Scenario: The preview goes to the first real hit of a pattern

<!-- rule: Z5-298 -->

- **WHEN** the pattern also matches nothing (a*)
- **THEN** The preview goes to the first real hit.
- **NEVER** The start of the text without any hit.

#### Scenario: The choice is kept after a restart and an update

<!-- rule: G-208 -->

- **WHEN** Short previews is switched on or off and Handy is started again, also after an update
- **THEN** The choice is still there; it is kept on this PC in the storage of the window under handy.history.shortPreviews.

#### Scenario: A choice that cannot be stored still works until the page is left

<!-- rule: Z5-096 -->

- **WHEN** the choice "short previews" cannot be stored
- **THEN** It still works until the user leaves the History page.

### Requirement: Takes can be filtered by date and length

History SHALL offer filters for the time and the length of a take, with borders that are clear: every take with a known length fits exactly one length group, and own dates count whole local days.

#### Scenario: The time filter offers ranges back from now and own dates

<!-- rule: H6-026 -->

- **WHEN** The time filter is opened
- **THEN** It offers any time, the last 3, 12 and 24 hours, the last 7 and 30 days, and own dates; the ranges count back from now.

#### Scenario: A range counts exactly that much time back

<!-- rule: H5-038 -->

- **WHEN** "Last 3 hours", "12 hours", "24 hours", "7 days" or "30 days" is chosen in History
- **THEN** Exactly that much time back from now counts, not whole calendar days; only custom dates count whole days.

#### Scenario: The from and to dates show only for own dates

<!-- rule: G-203 -->

- **WHEN** the date filter is not Custom
- **THEN** The from and to dates are hidden.

#### Scenario: Days begin and end at local midnight, also when the clock changes

<!-- rule: Z3-274 -->

- **WHEN** Own dates are set in the History filter
- **THEN** Each day begins and ends at midnight of this PC; a day of 23 or 25 hours, when the clock changes, is whole.
- **NEVER** Recordings from late in the evening belong to the wrong day, or the last hour of such a day is missing.

#### Scenario: The end date counts as a whole day

<!-- rule: G-205 -->

- **WHEN** a custom end date is set
- **THEN** Takes of that whole day are included, later ones are not.

#### Scenario: An empty or unfinished date sets no limit

<!-- rule: Z3-273 -->

- **WHEN** A date field of the History filter is empty or not a full date
- **THEN** That side of the period has no limit.
- **NEVER** No recording is listed while the user types a date.

#### Scenario: The length filter offers eight choices without overlap

<!-- rule: H6-027 -->

- **WHEN** The length filter is opened
- **THEN** It offers any, under 10 s, 10 to 30 s, 30 s to 1 min, 1 to 2, 2 to 5, 5 to 10 and over 10 min; a take that is exactly as long as a border, such as 10 s, is in the longer group only.
- **NEVER** A take is in two groups or in none.

#### Scenario: A take without a known length is left out by a length filter

<!-- rule: G-206 -->

- **WHEN** a length filter is set and an old take has no known length
- **THEN** It is not listed.

### Requirement: The order of the list can be chosen

History SHALL sort the listed takes by newest, by oldest or, while a search is on, by the number of hits, with the same result every time.

#### Scenario: Oldest first puts the oldest take at the top

<!-- rule: Z3-280 -->

- **WHEN** The order "oldest" is chosen
- **THEN** The oldest recording is at the top; with the order "newest" the newest one is.

#### Scenario: Most hits puts the take with the most hits first

<!-- rule: Z3-281 -->

- **WHEN** The order "most hits" is chosen
- **THEN** The recording with the most hits comes first, equal ones by newest; without a search the list is newest first.
- **NEVER** The list is empty or random without a search.

#### Scenario: Most hits can be chosen only during a search

<!-- rule: G-204 -->

- **WHEN** nothing is searched
- **THEN** Sorting by number of hits cannot be picked.

#### Scenario: Clearing the search goes back to newest first

<!-- rule: G-212 -->

- **WHEN** the search is cleared while sorted by hits
- **THEN** The order goes back to newest first.

#### Scenario: Takes with the same time keep a fixed order

<!-- rule: Z3-278 -->

- **WHEN** Two recordings have the same time
- **THEN** The one saved later comes first in "newest", last in "oldest".
- **NEVER** Rows change their places at every refresh.

#### Scenario: Changing the order never changes which takes are listed

<!-- rule: Z3-279 -->

- **WHEN** The order of the list is changed
- **THEN** The same takes are listed in the new order, and going back to an earlier order gives the earlier list again.
- **NEVER** Changing the order adds, loses or mixes up takes.

### Requirement: Favourites are marked and kept

The user SHALL be able to mark a take as a favourite with its star. The star SHALL show what is really stored, and clean-up SHALL leave favourites alone.

#### Scenario: The star changes what is stored and what clean-up may remove

<!-- rule: D-379 -->

- **WHEN** The star of a row is pressed
- **THEN** Its stored state changes; from then on clean-up leaves a favourite alone and counts a take that is no favourite any more.

#### Scenario: The star changes only after the stored state was read back

<!-- rule: Z5-165 -->

- **WHEN** the star is pressed
- **THEN** The star changes only when the saved state was really read back.
- **NEVER** A star that is only painted.

#### Scenario: A filled star means favourite and offers to take it out

<!-- rule: K4-079 -->

- **WHEN** A take is a favourite, or is not
- **THEN** Its star is filled and the hint offers to take it out; else the star is empty and the hint offers to add it.
- **NEVER** The star shows the opposite of what is stored.

#### Scenario: A favourite has a coloured edge

<!-- rule: H1-069 -->

- **WHEN** a take is a favourite
- **THEN** Its row has a coloured edge besides the star.

### Requirement: Takes can be given a name

The user SHALL be able to give a take a name of up to 120 characters, change it and remove it. An edit that was cancelled or could not be saved SHALL never look as if it was saved.

#### Scenario: A name is trimmed and an empty name removes it

<!-- rule: D-169 -->

- **WHEN** A name is given to a take
- **THEN** It is trimmed and cut to 120 characters; an empty name removes it.

#### Scenario: The field takes at most 120 characters

<!-- rule: G-520 -->

- **WHEN** a name over 120 characters is typed
- **THEN** It is cut to 120 characters.

#### Scenario: Enter saves the name and Escape keeps the old one

<!-- rule: G-519 -->

- **WHEN** Escape is pressed while a take is named
- **THEN** The old name stays; Enter or the tick saves the new one.

#### Scenario: A saved name appears on the row

<!-- rule: Z5-126 -->

- **WHEN** a name was saved
- **THEN** The field closes and the name is shown on the row.

#### Scenario: A name that cannot be saved stays in the open field

<!-- rule: Z5-125 -->

- **WHEN** a name cannot be saved
- **THEN** The reason is shown and the field stays open with what was typed.
- **NEVER** The field closes as if it had been saved.

#### Scenario: The field always starts with the stored name

<!-- rule: K4-076 -->

- **WHEN** The name of a take is opened for editing a second time after an edit was left with Escape, or was changed elsewhere
- **THEN** The field starts with the name that is stored now.
- **NEVER** The thrown-away text is in the field again and is saved by mistake.

#### Scenario: Naming a take that was deleted meanwhile gives an error

<!-- rule: D-378 -->

- **WHEN** A name is given to a row that was deleted meanwhile
- **THEN** An error is returned.

#### Scenario: A take without a name shows its time and details only

<!-- rule: G-222 -->

- **WHEN** A take has no name of its own
- **THEN** The row shows the time and the details of the take and no name label.

### Requirement: Copy gives exactly the text on screen

Copy on a row SHALL put the whole text that the row shows on the clipboard, plain or with speakers, and nothing else.

#### Scenario: Copy takes the shown text without date, model or name

<!-- rule: Z5-110 -->

- **WHEN** Copy is pressed on a row, also on a take that has a plain text and a text with speakers
- **THEN** Exactly the version that the row shows is on the clipboard.
- **NEVER** Another version than the one shown, or the date, model or name, is copied.

#### Scenario: A tick confirms the copy for two seconds

<!-- rule: K4-078 -->

- **WHEN** Copy is pressed on a row and the text was copied
- **THEN** A tick stands in place of the copy sign of this row for 2 s, then the copy sign is back.

#### Scenario: A take with speakers opens with its speaker text

<!-- rule: H2-087 -->

- **WHEN** a take has a text with speakers
- **THEN** It opens with the speakers; Text shows it without.

#### Scenario: Only a take with speakers can switch between two texts

<!-- rule: G-231 -->

- **WHEN** a take has a text with speakers
- **THEN** The row offers to switch between that and the plain text; other rows do not.

### Requirement: The menu of a row offers only what is possible

The menu behind the three dots of a row SHALL hold the less frequent actions, each with a line that explains it, and SHALL leave out or lock those that Handy knows cannot work at the moment.

#### Scenario: The menu closes again without doing anything

<!-- rule: K1-139 -->

- **WHEN** The button with the three dots of a recording is pressed
- **THEN** Its menu opens, a second press or a click anywhere else closes it without doing anything; screen readers hear whether it is open.

#### Scenario: Escape closes the menu

<!-- rule: G-517 -->

- **WHEN** the menu of a take is open and Escape is pressed
- **THEN** It closes and nothing is done.

#### Scenario: A chosen action runs once and Delete is marked in red

<!-- rule: K1-140 -->

- **WHEN** An action is chosen in the menu of a recording
- **THEN** The menu closes and the action runs once; each action has a name and one line about what it does, those that destroy something are red, and one that cannot be used now is pale and does nothing.
- **NEVER** Delete looks like any other action.

#### Scenario: Transcribe again is offered as long as the audio is there

<!-- rule: E-006 -->

- **WHEN** The menu of a History row is opened and the audio file is there, with or without a text
- **THEN** Transcribe again is offered.
- **NEVER** A take whose transcription failed or came out empty cannot be transcribed again.

#### Scenario: Without audio the menu keeps only Name and Delete

<!-- rule: G-223 -->

- **WHEN** Clean-up removed the audio of a take and kept its text
- **THEN** Its menu has no Transcribe again and no Transcribe again with speakers; Name and Delete stay.

#### Scenario: An action that already runs cannot be started again

<!-- rule: G-230 -->

- **WHEN** a take is being transcribed again
- **THEN** The same action cannot be started twice for it.

#### Scenario: Delete asks before a recording and its text are removed

<!-- rule: M2-015 -->

- **WHEN** Delete is chosen in the menu of a row
- **THEN** Handy first asks whether the recording and its text are to be deleted; only a yes deletes them, any other answer leaves the row as it is.
- **NEVER** One wrong click in the menu deletes a take.

### Requirement: A take can be transcribed again from its recording

Transcribe again SHALL read the stored recording with the current dictation model and replace the text of the row. It SHALL read all pieces of a recording of less than 2 hours, SHALL NOT pass over a gap between the pieces in silence, and SHALL keep the old text when it ends with an error. Before a text is replaced, with or without speakers, Handy SHALL ask and wait for the answer.

#### Scenario: The new text replaces the old text and what was made from it

<!-- rule: D-174 -->

- **WHEN** "Transcribe again" succeeds
- **THEN** The new text replaces the old one; the old post-processed text is cleared, and the old text with speakers is replaced by the new one or cleared.
- **NEVER** An old post-processed text or an old text with speakers is shown for the new text.

#### Scenario: The row names the model that made the new text

<!-- rule: K5-090 -->

- **WHEN** a recording is transcribed again with another model
- **THEN** Its row in History names the model that made the new text, by the name shown on the Models page.
- **NEVER** The row goes on naming the old model, so results cannot be compared.

#### Scenario: The row shows that the work is going on

<!-- rule: K4-077 -->

- **WHEN** A take of the list is transcribed again
- **THEN** A turning sign is shown in this row until the new text or the error is there.
- **NEVER** The user presses again because nothing seems to happen.

#### Scenario: A recording of several pieces is read to its end

<!-- rule: X-057 -->

- **WHEN** A recording of more than 10 minutes and less than 2 hours (several joined Opus pieces) is transcribed again
- **THEN** All pieces are read, in the order they were spoken.
- **NEVER** Only the first 10 minutes are transcribed.

#### Scenario: The pieces are read when the joined file holds no sound

<!-- rule: D-382 -->

- **WHEN** The own file of a row is an empty WAV and the pieces are there
- **THEN** The pieces are read.
- **NEVER** An empty recording transcribed.

#### Scenario: Pieces with a gap are not taken for the whole recording

<!-- rule: D-172 -->

- **WHEN** The joined file is missing and the numbers of the remaining pieces have a gap, for example the first or a middle piece is gone
- **THEN** Transcribe again reports that the recording file is missing and the row stays as it is.
- **NEVER** The new text has a silent hole.

#### Scenario: A recording without readable audio gives an error

<!-- rule: X-059 -->

- **WHEN** a recording holds no readable audio
- **THEN** An error says so.
- **NEVER** An empty text replaces the stored one.

#### Scenario: Only one take is transcribed again at a time

<!-- rule: F-364 -->

- **WHEN** A second row is transcribed again at the same time
- **THEN** It is refused with a reason.

#### Scenario: While an update is installed Transcribe again is refused

<!-- rule: H5-017 -->

- **WHEN** Transcribe again is pressed in History while an update is being installed
- **THEN** It is refused with a reason to try again after the restart, and the next try is possible at once.
- **NEVER** The installer ends the app in the middle of a transcription.

#### Scenario: Transcribe again pastes nothing and starts no post-processing

<!-- rule: M2-011 -->

- **WHEN** Transcribe again has read a recording, also while post-processing is switched on
- **THEN** The new text goes only into the row and into the text file that belongs to it; nothing is pasted, the clipboard stays as it is, and no text is sent to post-processing.
- **NEVER** An old take is typed into the window in front.

#### Scenario: A recording of 2 hours or more is refused and keeps its text

<!-- rule: M2-012 -->

- **WHEN** Transcribe again is used on a joined recording of 2 hours or more
- **THEN** It is refused with the reason "audio too long" and the limit of 120 minutes, shown in the row; the row keeps its old text.
- **NEVER** The text of only a part of the recording replaces the whole text.

#### Scenario: Transcribe again waits for a yes before it replaces a text

<!-- rule: N-003 -->

- **WHEN** Transcribe again is chosen for a row that has a text
- **THEN** Handy asks whether that text is to be replaced, and starts only when the answer is yes; a row without a text starts at once.
- **NEVER** The transcription starts while the question is still open, or after No or a closed question.

#### Scenario: Transcribe again with speakers waits for a yes as well

<!-- rule: N-004 -->

- **WHEN** Transcribe again with speakers is chosen for a row that has a text
- **THEN** Handy asks whether that text is to be replaced by one with speakers, and starts only when the answer is yes; a row without a text starts at once.
- **NEVER** The recording is sent to a speech server while the question is still open, or after No or a closed question.

### Requirement: Transcribe again with speakers says what is missing

Transcribe again with speakers SHALL show the text with speakers when it found them. When something is not set up or not reachable, it SHALL say what is missing in plain words and offer a button to the page where that is set.

#### Scenario: Found speakers are shown at once

<!-- rule: H1-067 -->

- **WHEN** transcribing again with speakers found speakers
- **THEN** The row shows the text with speakers at once.

#### Scenario: A missing setup gives a message with a button to the right page

<!-- rule: H1-070 -->

- **WHEN** transcribing again with speakers fails because something is not set up or not reachable
- **THEN** A message says what to set up, stays for 10 s and has a button to the page where it is set; other errors stay in the row.
- **NEVER** A code or a bare "failed" that leads nowhere.

#### Scenario: Problems on this PC lead to the Speakers page

<!-- rule: K4-074 -->

- **WHEN** "Transcribe again with speakers" is refused because nothing is set for speakers, the dictation model is an online one, or the speakers model is not downloaded
- **THEN** Each of the three has its own text, and the button opens the Speakers page.
- **NEVER** The user is sent to a page where the problem cannot be solved.

#### Scenario: Problems with the speech server lead to the STT server page

<!-- rule: K4-075 -->

- **WHEN** "Transcribe again with speakers" fails at the speech server: no address, no speakers model chosen, not reachable, or the model is not on the server
- **THEN** Each has its own text (with the network error, or the missing model and the models that the server has), and the button opens the STT server page.
- **NEVER** The user sees a code such as STT_SERVER_UNREACHABLE.

### Requirement: Transcribe again reads only Handy's own recordings

For Transcribe again, plain or with speakers, Handy SHALL read audio only from recordings that it made itself and that really lie in its recordings folder, whatever name the row holds.

#### Scenario: A name with a path in it is refused

<!-- rule: F-357 -->

- **WHEN** Transcribe again is asked for a row whose recording name has a path or ".." in it
- **THEN** It is refused before a file is read.
- **NEVER** A file outside the recordings folder is read.

#### Scenario: A file that Handy did not make is refused

<!-- rule: D-170 -->

- **WHEN** "Transcribe again" is asked for a file Handy did not make
- **THEN** It is refused.
- **NEVER** A path from outside the folder read.

#### Scenario: A link that leads out of the folder is refused

<!-- rule: D-171 -->

- **WHEN** Transcribe again is asked for a row whose recording name is a link to a file elsewhere, or leads outside the recordings folder
- **THEN** It is refused.
- **NEVER** A file that does not belong to Handy is read or sent to an online engine.

### Requirement: The text file beside a recording is never taken from the user

Handy SHALL replace or delete the .txt file beside a recording only while it still holds exactly the text that Handy wrote. A file that the user edited or made SHALL stay as it is.

#### Scenario: A text file that cannot be written stops the change of the row

<!-- rule: D-380 -->

- **WHEN** "Transcribe again" cannot write the text file
- **THEN** Row and file stay as they were.
- **NEVER** A new text in one place and the old in the other.

#### Scenario: The text file gets its old text back when the row cannot change

<!-- rule: F-358 -->

- **WHEN** Transcribe again has written the new text into the text file, but the row cannot be changed
- **THEN** The text file gets its old text back.
- **NEVER** Row and text file differ.

#### Scenario: The switch decides whether new takes get a text file

<!-- rule: K6-020 -->

- **WHEN** The switch "Save a text file next to each recording" on the Settings tab of History is changed
- **THEN** The setting recording_text_file follows it and counts for takes made from then on; the switch is there on Windows, macOS and Linux.
- **NEVER** Texts of new takes are written to disk although the user switched it off.

### Requirement: Recordings can be played in the list

A take in History SHALL be read when Play is pressed and not before, SHALL play from any point the user picks once it is in memory, and SHALL be the only recording that is heard.

#### Scenario: A recording is read at the first press of Play

<!-- rule: G-077 -->

- **WHEN** Play is pressed for the first time
- **THEN** The recording is read then, and starts.
- **NEVER** Every row of History loads its audio at once.

#### Scenario: The whole recording is in memory, so any point can be reached

<!-- rule: Z5-112 -->

- **WHEN** a recording is played
- **THEN** It is read into memory first, so the slider can go to any point.
- **NEVER** The slider jumps back in a long take.

#### Scenario: Opus and WAV recordings both play

<!-- rule: Z5-113 -->

- **WHEN** an .opus or .ogg recording is played, and an old .wav one
- **THEN** Each is given to the player as its own sort of sound.
- **NEVER** Old WAV takes do not play.

#### Scenario: A recording that cannot be read into memory plays from the disk

<!-- rule: Z5-115 -->

- **WHEN** the recording cannot be read into memory
- **THEN** It is still offered to the player straight from the disk.

#### Scenario: The player finds out by itself that a file is gone

<!-- rule: Z7-205 -->

- **WHEN** History wants to play a recording
- **THEN** It gets the full path of that file in Handy's recordings folder, also when the file is gone; the player then finds that out.

#### Scenario: A folder name that is no valid text gives an error

<!-- rule: Z7-206 -->

- **WHEN** the recordings folder has a name that is no valid text
- **THEN** An error comes back instead of a broken path.

#### Scenario: Without a path nothing plays and the page goes on

<!-- rule: Z5-111 -->

- **WHEN** Handy cannot give the path of a recording
- **THEN** Nothing plays and the page stays usable.

#### Scenario: A second press of Play while loading does nothing

<!-- rule: G-076 -->

- **WHEN** Play is pressed again while the file loads
- **THEN** The second press does nothing.

#### Scenario: Starting one recording stops the other

<!-- rule: G-075 -->

- **WHEN** a recording starts to play while another plays
- **THEN** The other one stops.
- **NEVER** Two recordings are heard at once.

#### Scenario: A player that ends does not disturb the one that plays

<!-- rule: Z8-201 -->

- **WHEN** a player stops, ends or disappears while another one plays
- **THEN** The other goes on and stays the one that a new start will stop.
- **NEVER** Two recordings play at once.

#### Scenario: A player whose recording was unloaded goes back to its start

<!-- rule: Z8-205 -->

- **WHEN** another player loads its recording
- **THEN** This one stops, goes back to 0:00 with the stored length, shows Play, and loads again at the next press.
- **NEVER** A row that shows playing but is silent.

#### Scenario: At the end the button shows Play and the slider stands at the end

<!-- rule: K5-096 -->

- **WHEN** a recording has played to its end
- **THEN** The button shows Play again and the slider stands at the full length.
- **NEVER** The slider stops short of the end, or the button still says Pause.

### Requirement: Playing many recordings does not fill the memory

Once a recording is loaded, Handy SHALL keep only its audio in memory and SHALL free it when another one is loaded or its row goes away.

#### Scenario: Loading another recording frees the last one

<!-- rule: Z8-202 -->

- **WHEN** a recording is loaded in another row
- **THEN** The copy the last player held in memory is freed; only one recording is kept in memory.
- **NEVER** Listening through a long history fills the memory.

#### Scenario: The copy in memory is released in every case

<!-- rule: Z8-204 -->

- **WHEN** a loaded recording is unloaded, its row goes, or its load ends after the row went
- **THEN** The copy in memory is released.
- **NEVER** Memory grows with every played recording.

#### Scenario: A row that disappears does not disturb a recording loaded later

<!-- rule: Z8-203 -->

- **WHEN** A row whose recording was loaded disappears from the page
- **THEN** Its copy in memory is freed, and a recording that was loaded later in another row stays loaded.
- **NEVER** Loading the next recording runs into an error because of a row that is gone.

### Requirement: The slider spans the whole recording

The player SHALL show the length of a recording before it is loaded, correct it when the audio tells its own length, and keep slider, bar and time in step with the sound.

#### Scenario: The stored length is shown before the recording is loaded

<!-- rule: K5-094 -->

- **WHEN** a row in History shows a player whose audio was not loaded yet
- **THEN** Its length is shown from the stored value.
- **NEVER** Every row reads 0:00 until it is played.

#### Scenario: The length that the audio reports is used from then on

<!-- rule: K5-095 -->

- **WHEN** a loaded recording reports its own length, also late or changed
- **THEN** Its own length is used from then on; as long as it has none the stored one stays, so the slider spans the whole recording.
- **NEVER** A recording of 25 minutes gets a slider for its first part only.

#### Scenario: A length that makes no sense counts as unknown

<!-- rule: K5-093 -->

- **WHEN** the length of a recording is given as nothing, 0, a negative number or 'endless' (Ogg files report this at first)
- **THEN** It counts as unknown and is not used as a length.
- **NEVER** The slider has an endless scale or the time reads NaN:NaN.

#### Scenario: An unknown length reads 0:00

<!-- rule: Z8-209 -->

- **WHEN** the length of a recording is not known
- **THEN** 0:00 is shown.
- **NEVER** NaN:NaN or Infinity.

#### Scenario: The bar is empty while the length is unknown

<!-- rule: Z8-211 -->

- **WHEN** the length is not known
- **THEN** The bar is empty.

#### Scenario: The slider is locked until the recording is loaded

<!-- rule: G-078 -->

- **WHEN** the recording was not loaded yet
- **THEN** The time slider cannot be moved.

#### Scenario: The slider follows the sound but not against the user's hand

<!-- rule: Z8-206 -->

- **WHEN** a recording plays
- **THEN** The slider follows the sound smoothly, but not while the user holds it.
- **NEVER** The handle jumps back while it is dragged.

#### Scenario: The keyboard moves the sound at once, dragging when let go

<!-- rule: Z8-208 -->

- **WHEN** The slider is moved
- **THEN** With the keyboard the sound jumps at once; while the slider is dragged only the shown time changes, and the sound follows when it is let go.

#### Scenario: Player times are minutes and seconds without hours

<!-- rule: Z8-210 -->

- **WHEN** a time in the player is shown
- **THEN** It is minutes and two-digit seconds, cut to full seconds; there are no hours, so 90 minutes read 90:00.

#### Scenario: The bar is full at the end of the recording

<!-- rule: Z8-212 -->

- **WHEN** playback is within 0.1 s of the end
- **THEN** The bar is full.
- **NEVER** A gap stays at the end of a finished recording.

### Requirement: Takes of more than 10 minutes play to their end

A take that was stored as several joined pieces SHALL play as one continuous recording, with one running time and without a stop at the border of a piece. The file on disk SHALL stay unchanged.

#### Scenario: A long take plays past its first 10 minutes

<!-- rule: Z5-114 -->

- **WHEN** a take over 10 minutes, joined from pieces, is played
- **THEN** It plays to its end.
- **NEVER** The sound stops after the first 10 minutes.

#### Scenario: Only a take of several pieces is joined for the player

<!-- rule: G-476 -->

- **WHEN** A take is played
- **THEN** A take of one piece, as every take under 10 minutes is, is played from its file as it is; a take of several pieces is joined in memory so that it plays to the end.

#### Scenario: The headers of the later pieces are left out

<!-- rule: H2-110 -->

- **WHEN** A recording of more than 10 minutes is joined for the player
- **THEN** Header and tags are kept from the first piece only, and the times run on.
- **NEVER** The player stops at a header in the middle, or jumps to 0:00 after 10 minutes.

#### Scenario: The time runs through all pieces from one start

<!-- rule: Z4-104 -->

- **WHEN** A take of more than 10 minutes is made one stream for the player
- **THEN** The time starts with the lead-in of the first part and goes on through all parts; only there it is counted.
- **NEVER** Later parts start at 0 again, so the slider jumps.

#### Scenario: Only the end of the take is trimmed

<!-- rule: Z4-108 -->

- **WHEN** The last page of the joined take is written
- **THEN** Its time is cut by the silence that was only filled in at the end; the end of earlier parts is played in full.
- **NEVER** The take ends with extra silence, or speech is cut.

#### Scenario: An empty end page between two pieces is left out

<!-- rule: Z4-106 -->

- **WHEN** An earlier part ends with an empty end page
- **THEN** That page is left out; the one at the very end of the take stays.

#### Scenario: Only the first page starts and only the last page ends the recording

<!-- rule: Z4-107 -->

- **WHEN** The parts are joined
- **THEN** Only the first page of all has the start flag and only the very last one the end flag.
- **NEVER** The player stops at the end of the first part (10 minutes).

#### Scenario: All pages carry the number of one stream

<!-- rule: Z4-109 -->

- **WHEN** The parts are joined
- **THEN** Every page gets the stream number of the first part.
- **NEVER** The player sees a second stream and stops.

#### Scenario: The pages are numbered without a gap

<!-- rule: Z4-110 -->

- **WHEN** The parts are joined
- **THEN** Pages are numbered on without a gap from 0.
- **NEVER** The player reports lost pages or stops.

#### Scenario: A changed page gets a new checksum

<!-- rule: Z4-111 -->

- **WHEN** A page was changed
- **THEN** Its checksum is calculated last, over the changed page.
- **NEVER** The player drops the page.

#### Scenario: The joined copy has no filler and the file on disk stays the same

<!-- rule: Z4-112 -->

- **WHEN** The joined take is given to the player
- **THEN** It has only the bytes really written; the file on disk is not changed.
- **NEVER** Zero bytes at the end, or a changed recording.

### Requirement: A damaged recording is played as it is

When a recording is damaged, cut off or incomplete, the player SHALL get the unchanged file, so that the part that is there can still be heard. Handy SHALL never guess missing parts.

#### Scenario: A damaged or foreign file reaches the player unchanged

<!-- rule: G-477 -->

- **WHEN** a recording is damaged or was not written by Handy
- **THEN** The player gets the unchanged file.

#### Scenario: A place where a page should start does not look like one

<!-- rule: Z4-074 -->

- **WHEN** A recording is opened in the player: some place where a page should start does not begin with "OggS" and version 0
- **THEN** The unchanged file is played.
- **NEVER** A broken file made of guessed pages.

#### Scenario: The file ends inside a page header

<!-- rule: Z4-075 -->

- **WHEN** A recording is opened in the player: the file ends inside a page header
- **THEN** The unchanged file is played.
- **NEVER** The player shows an error instead of the part that is there.

#### Scenario: A page announces more packets than the file has bytes

<!-- rule: Z4-076 -->

- **WHEN** A recording is opened in the player: a page says it has more packet lengths than the file has bytes
- **THEN** The unchanged file is played.

#### Scenario: A page is longer than the rest of the file

<!-- rule: Z4-077 -->

- **WHEN** A recording is opened in the player: a page says it is longer than the rest of the file (cut off by a full disk or a crash)
- **THEN** The unchanged file is played.
- **NEVER** Bytes behind the end are read.

#### Scenario: A page of a piece is missing

<!-- rule: Z4-092 -->

- **WHEN** A recording is opened in the player: the page numbers of a part do not run 0, 1, 2, ... (a page is missing) or unknown flags are set
- **THEN** The file is played unchanged.
- **NEVER** A gap is hidden and all later sound comes too early.

#### Scenario: A piece ends in the middle of a packet

<!-- rule: Z4-099 -->

- **WHEN** A recording is opened in the player: a part ends in the middle of a packet
- **THEN** The file is played unchanged.

#### Scenario: A file without any Ogg page, or an empty file

<!-- rule: Z4-101 -->

- **WHEN** A recording is opened in the player: the file cannot be read as Ogg pages, or is empty
- **THEN** The same bytes are given back, without an error.
- **NEVER** The player does not start.

#### Scenario: One bad piece keeps all pieces unjoined

<!-- rule: Z4-103 -->

- **WHEN** A recording is opened in the player: one of its parts is not written the way Handy writes it
- **THEN** The whole file is played unchanged.
- **NEVER** The good parts are joined and the other one is missing without a word.

### Requirement: Only recordings laid out exactly as Handy writes them are joined

Before it joins pieces for the player, Handy SHALL check that each piece has the layout that Handy itself writes: mono Opus, its own tags, one frame per packet and matching time stamps. Any other file SHALL be played unchanged.

#### Scenario: The first packet is not an Opus header

<!-- rule: Z4-078 -->

- **WHEN** A recording is opened in the player: the first packet of a part is not "OpusHead" letter for letter
- **THEN** The file counts as foreign and is played unchanged.
- **NEVER** A Vorbis or FLAC file is rewritten.

#### Scenario: The Opus header has another form

<!-- rule: Z4-088 -->

- **WHEN** A recording is opened in the player: the Opus header of a part is not exactly 19 bytes, version 1, mapping family 0
- **THEN** The file is played unchanged.
- **NEVER** A surround or foreign file is rewritten.

#### Scenario: A piece is not mono

<!-- rule: Z4-089 -->

- **WHEN** A recording is opened in the player: a part is not mono
- **THEN** The file is played unchanged.
- **NEVER** Parts with different channel counts are joined under one header.

#### Scenario: A piece asks for a change of volume

<!-- rule: Z4-090 -->

- **WHEN** A recording is opened in the player: a part asks for a volume change in its header
- **THEN** The file is played unchanged.
- **NEVER** The change is lost, because the later headers are dropped.

#### Scenario: A later piece has another input sample rate

<!-- rule: Z4-091 -->

- **WHEN** A recording is opened in the player: a later part names another input sample rate than the first part
- **THEN** The file is played unchanged.

#### Scenario: The tags are not the ones that Handy writes

<!-- rule: Z4-081 -->

- **WHEN** A recording is opened in the player: the tags packet of a part differs from the one Handy writes ("OpusTags", maker "handy", no comments)
- **THEN** The file is played unchanged.
- **NEVER** Tags of a foreign file are dropped.

#### Scenario: A header does not fill exactly one page

<!-- rule: Z4-080 -->

- **WHEN** A recording is opened in the player: a header packet runs on to the next page, or a header page is empty or holds more than one packet
- **THEN** The file is played unchanged.
- **NEVER** Audio is dropped together with the header page.

#### Scenario: A header page starts inside a packet

<!-- rule: Z4-079 -->

- **WHEN** A recording is opened in the player: a header page starts in the middle of a packet
- **THEN** The file is played unchanged.

#### Scenario: A header page carries a time

<!-- rule: Z4-087 -->

- **WHEN** A recording is opened in the player: a header page of a part carries a time other than 0
- **THEN** The file is played unchanged.

#### Scenario: A piece has fewer than three pages

<!-- rule: Z4-086 -->

- **WHEN** A recording is opened in the player: one part has fewer than three pages (header, tags, sound)
- **THEN** The file is played unchanged.

#### Scenario: A packet is empty, too long or holds several frames

<!-- rule: Z4-082 -->

- **WHEN** A recording is opened in the player: an Opus packet is empty, longer than 1276 bytes or holds more than one frame
- **THEN** The file is played unchanged.
- **NEVER** A wrong length is guessed and the time axis shifts.

#### Scenario: The start or end flag is on the wrong page

<!-- rule: Z4-093 -->

- **WHEN** A recording is opened in the player: the start flag is not on exactly the first page of a part, or the end flag not on exactly the last
- **THEN** The file is played unchanged.

#### Scenario: The mark for a continued packet does not fit

<!-- rule: Z4-095 -->

- **WHEN** A recording is opened in the player: the flag "goes on from the last page" does not fit the packets
- **THEN** The file is played unchanged.

#### Scenario: A page without a finished packet has a wrong time stamp

<!-- rule: Z4-097 -->

- **WHEN** A recording is opened in the player: a page without a finished packet has a time stamp other than -1 in the middle, or other than the end time on the last page
- **THEN** The file is played unchanged; the empty last page that Handy writes when a take stops right after a full page is accepted.
- **NEVER** A take that ends this way stops after its first 10 minutes.

#### Scenario: A page time does not match the sound before it

<!-- rule: Z4-098 -->

- **WHEN** A recording is opened in the player: the time stamp of a page that is not the last one of its part does not equal lead-in plus the packets so far
- **THEN** The file is played unchanged.
- **NEVER** Pages are put on a time axis that does not fit their sound.

#### Scenario: The end time of a piece is not possible

<!-- rule: Z4-100 -->

- **WHEN** A recording is opened in the player: the end time of a part is negative, after its sound, or cuts off more than its last page
- **THEN** The file is played unchanged.
- **NEVER** Seconds of speech are cut at the end.

#### Scenario: The pieces are mixed into each other

<!-- rule: Z4-102 -->

- **WHEN** A recording is opened in the player and two of its parts are mixed into each other: they use the same stream number with another part between them
- **THEN** The file is played unchanged.
- **NEVER** Parts are put together in the wrong order.

### Requirement: Times and checksums of joined recordings follow the Ogg and Opus formats

Handy SHALL work out packet lengths, lead-in and page checksums of a recording as the Ogg and Opus formats define them, so that a joined take keeps its true length and every page is accepted.

#### Scenario: The page checksum is the CRC-32 of the Ogg format

<!-- rule: Z4-072 -->

- **WHEN** The checksum of an Ogg page is calculated
- **THEN** It is the Ogg CRC-32: polynomial 0x04c11db7, highest bit first, start value 0, no final flip.
- **NEVER** Every page of a real recording counts as damaged and a long take stops after 10 minutes.

#### Scenario: The checksum field itself counts as zero

<!-- rule: Z4-073 -->

- **WHEN** The checksum of a page is calculated for checking or for writing
- **THEN** The four checksum bytes of the page itself (22 to 25) count as zero.
- **NEVER** The checksum never matches.

#### Scenario: Speech packets last 10, 20, 40 or 60 ms

<!-- rule: Z4-083 -->

- **WHEN** The length of a speech packet (configuration 0 to 11) is needed
- **THEN** It is 10, 20, 40 or 60 ms (480, 960, 1920, 2880 samples at 48 kHz).
- **NEVER** The slider and the end of a long take are at the wrong place.

#### Scenario: Hybrid packets last 10 or 20 ms

<!-- rule: Z4-084 -->

- **WHEN** The length of a hybrid packet (configuration 12 to 15) is needed
- **THEN** It is 10 or 20 ms (480, 960 samples).

#### Scenario: Music packets last 2.5, 5, 10 or 20 ms

<!-- rule: Z4-085 -->

- **WHEN** The length of a music packet (configuration 16 to 31) is needed
- **THEN** It is 2.5, 5, 10 or 20 ms (120, 240, 480, 960 samples).

#### Scenario: The lead-in is read from two bytes of the header

<!-- rule: Z4-094 -->

- **WHEN** The lead-in of a part (pre-skip) is read
- **THEN** It is the two bytes 10 and 11 of the header, low byte first.
- **NEVER** The take starts late or with a click.

#### Scenario: A long packet that goes over several parts counts once

<!-- rule: Z4-096 -->

- **WHEN** A packet is longer than 254 bytes
- **THEN** It is counted as one packet: it goes on after a length value of 255, also on the next page.
- **NEVER** One packet is counted twice and the time runs ahead.

### Requirement: Every recording gets its true length

Handy SHALL measure the length of a recording from the file itself, also for takes of several pieces and for files that were cut off, and SHALL leave the length empty when it cannot be known.

#### Scenario: The length comes from the file, and an unreadable file has none

<!-- rule: Z5-269 -->

- **WHEN** The length of an old .wav take, or of an .opus or .ogg take, is measured
- **THEN** It comes from the file itself; a file that cannot be read or is of an unknown kind, a file that is not Ogg although its name says so, and a WAV that claims 0 samples a second have no length.
- **NEVER** A length of 0:00 for a file that cannot be read.

#### Scenario: The length of a long take is the sum of its pieces

<!-- rule: Z1-157 -->

- **WHEN** The length of a take of several joined pieces is measured
- **THEN** It is the sum of all pieces, each without its lead-in of 312 samples (at 48 kHz).
- **NEVER** Only the first or the longest piece counts.

#### Scenario: The latest time in a piece gives its length

<!-- rule: Z1-155 -->

- **WHEN** The length of one recorded chunk is worked out
- **THEN** The latest time found in its pages counts.
- **NEVER** The number of pages or the file size.

#### Scenario: A page without a time is left out of the measurement

<!-- rule: Z1-154 -->

- **WHEN** A page carries the mark "no packet ends here"
- **THEN** It is ignored for the length.
- **NEVER** A length of thousands of years.

#### Scenario: A cut-off recording is measured up to its last whole page

<!-- rule: Z1-153 -->

- **WHEN** The length of a damaged or cut-off recording is asked for
- **THEN** The length up to the last whole page is given.
- **NEVER** No length at all.

#### Scenario: Missing lengths are filled in after the start

<!-- rule: D-168 -->

- **WHEN** Handy starts and History holds old takes without a length
- **THEN** The lengths are measured from the files in the background.
- **NEVER** The start waits until all recordings are measured.

#### Scenario: A missing file does not stop the measuring of the others

<!-- rule: K3-144 -->

- **WHEN** A row has no length and its audio file is gone
- **THEN** The row stays without a length and the other rows are still measured.
- **NEVER** One missing file stops the measuring of all.

#### Scenario: A file that cannot be read does not get a length of zero

<!-- rule: K3-145 -->

- **WHEN** A row has no length and its file cannot be read as a recording
- **THEN** It stays without a length; the length is not set to 0.
- **NEVER** The list shows 0:00 as if the length was known.

#### Scenario: Recalculate durations measures the missing lengths on request

<!-- rule: Z7-230 -->

- **WHEN** 'Recalculate durations' is pressed
- **THEN** Missing lengths are read from the audio files, then the report is loaded again; the button is blocked meanwhile and free again after an error.
- **NEVER** A second run starts beside the first.

#### Scenario: A failed recalculation shows its reason and reloads the report

<!-- rule: Z7-231 -->

- **WHEN** recalculating fails
- **THEN** The reason is shown and the report is still loaded again.

### Requirement: Takes are ticked in the order in which they will be combined

The user SHALL be able to tick takes in the list for one combined text. The ticks SHALL show their order, and a take that the list no longer holds SHALL leave the selection.

#### Scenario: The clicks give the order, and a second click takes a take out

<!-- rule: Z5-103 -->

- **WHEN** takes are ticked for Combine
- **THEN** They are numbered in the order of the clicks; a second click takes one out.
- **NEVER** The order of the list is used.

#### Scenario: Each tick shows its number

<!-- rule: H1-068 -->

- **WHEN** takes are ticked for combining
- **THEN** Each tick shows its number in the order of ticking, which is the order Combine starts with.
- **NEVER** The user cannot see which take comes first.

#### Scenario: A bar offers Combine and Clear as soon as one take is ticked

<!-- rule: G-219 -->

- **WHEN** at least one recording is ticked
- **THEN** A bar with the count, Combine and Clear is shown.

#### Scenario: Clear removes all ticks

<!-- rule: Z5-123 -->

- **WHEN** Clear is pressed in the selection bar
- **THEN** No take is ticked and the bar goes.

#### Scenario: A take that is gone loses its tick

<!-- rule: Z5-102 -->

- **WHEN** A ticked take is deleted, or is gone when the list is read again
- **THEN** It leaves the selection, the others stay ticked.
- **NEVER** Combine counts a take that is gone.

#### Scenario: A take removed in the combine window loses its tick too

<!-- rule: Z5-124 -->

- **WHEN** a take is removed inside the combine window
- **THEN** It is also not ticked in the list any more.

### Requirement: The order of a combined text is in the user's hands

The combine window SHALL offer the order of the ticks, oldest first and newest first, and SHALL let the user drag single rows. No recording SHALL be lost or doubled by a change of the order.

#### Scenario: The window opens in the order of the ticks

<!-- rule: H6-033 -->

- **WHEN** The combine dialog opens
- **THEN** The recordings are in the order they were ticked; oldest first and newest first can be picked, and rows can be dragged.

#### Scenario: A dragged row moves alone

<!-- rule: K3-230 -->

- **WHEN** A row is dragged in the combine dialog or in the order window of Files
- **THEN** Only this row moves, to the place where it was dropped (at most the end); all others keep their order and none is lost or doubled.
- **NEVER** A recording is missing in the combined text.

#### Scenario: A drop at the same place changes nothing

<!-- rule: K3-229 -->

- **WHEN** A row is dropped at its own place, or the dragged row is no longer in the list
- **THEN** The order stays as it was.
- **NEVER** A row vanishes from the list.

#### Scenario: A row changes places at the middle of another row

<!-- rule: Z2-202 -->

- **WHEN** a row is dragged by its grip
- **THEN** It changes place when the pointer passes the middle of another row.
- **NEVER** Rows jump to and fro at their edge.

#### Scenario: Dragging in a sorted list keeps that list and makes it the hand-made order

<!-- rule: E-002 -->

- **WHEN** A recording is dragged in the combine window while the list is sorted by oldest or newest first
- **THEN** The order on screen becomes the hand-made order (As picked), and only the dragged recording moves in it.
- **NEVER** The list jumps back to the order in which the recordings were ticked.

#### Scenario: Going back to As picked restores the hand-made order

<!-- rule: K2-154 -->

- **WHEN** Oldest first or Newest first is pressed in the combine window and then As picked again
- **THEN** The list changes at once, one of the three is marked, and As picked brings back the last order made by hand.
- **NEVER** The order made by hand is gone after a look at another one.

#### Scenario: As picked keeps the order of the ticks and drags

<!-- rule: Z6-311 -->

- **WHEN** The order As picked is chosen
- **THEN** The recordings stay in the order in which they were ticked and dragged.
- **NEVER** They are sorted by time.

#### Scenario: Sorting by time does not change the order of the ticks

<!-- rule: Z6-313 -->

- **WHEN** the order is oldest or newest first
- **THEN** The recordings are sorted by their time; the list of clicks itself is not changed.

#### Scenario: A moved row keeps its number from the list

<!-- rule: H2-082 -->

- **WHEN** rows are moved in the combine window
- **THEN** Each keeps the number it has in the list (the order of the clicks), so 3, 1, 2 can be read from top to bottom.
- **NEVER** The numbers change with the place.

#### Scenario: Removing one recording keeps the hand-made order of the rest

<!-- rule: G-196 -->

- **WHEN** A recording is taken out of the combine window, or deleted, while the order is set by hand
- **THEN** The hand-made order of the rest is kept.

#### Scenario: A recording deleted meanwhile leaves the window

<!-- rule: Z2-200 -->

- **WHEN** a chosen recording is deleted or cleaned up while the combine dialog is open
- **THEN** It leaves the list and the rest can still be copied.

### Requirement: The combine window shows what will be copied

The combine window SHALL show each chosen recording with its length and the start of its text, say when one has no text, and SHALL close without losing the selection.

#### Scenario: Lengths are whole seconds and never negative

<!-- rule: Z2-197 -->

- **WHEN** the length of a recording is shown in the combine list
- **THEN** It is rounded to whole seconds and never negative.

#### Scenario: Lengths from one hour on show the hours

<!-- rule: Z2-198 -->

- **WHEN** a recording is one hour or longer
- **THEN** Its length is h:mm:ss; a shorter one is m:ss with two digits for the seconds.
- **NEVER** 65 minutes shown as 5:00.

#### Scenario: A recording without a text says so

<!-- rule: Z2-210 -->

- **WHEN** a chosen recording has no text
- **THEN** Its row says so; it can be left out by hand.

#### Scenario: The choice for speaker texts shows only when there is one

<!-- rule: G-198 -->

- **WHEN** none of the chosen recordings has a text with speakers
- **THEN** The choice between plain and speaker text is not shown.

#### Scenario: Escape closes the window and keeps the ticks

<!-- rule: G-518 -->

- **WHEN** Escape is pressed in the combine dialog
- **THEN** It closes and the chosen recordings stay chosen.

#### Scenario: A click beside the window closes it and keeps the ticks

<!-- rule: K2-153 -->

- **WHEN** the user clicks beside the combine window
- **THEN** It closes and the chosen recordings stay chosen; a click inside does not close it; dates in it are written in the way of the app language.
- **NEVER** The selection made in History is lost.

#### Scenario: The window closes when the last recording is taken out

<!-- rule: G-210 -->

- **WHEN** the last chosen recording is removed while the combine dialog is open
- **THEN** The dialog closes.

### Requirement: The combined text holds each recording once, joined as chosen

Copy as one text SHALL join the texts of the chosen recordings in their order with the chosen separator, put the prefix and suffix of Combine around the whole, and leave out recordings without a text.

#### Scenario: An empty line stands between recordings unless another choice was made

<!-- rule: H2-083 -->

- **WHEN** recordings are combined
- **THEN** An empty line, a new line or a space stands between them, as chosen; an empty line is the default.

#### Scenario: The transcript is used and not the AI-cleaned text

<!-- rule: H5-037 -->

- **WHEN** Recordings that have an AI-cleaned text and no text with speakers are combined
- **THEN** The plain transcript is used, the same text the row shows and Copy gives, not the cleaned one.
- **NEVER** The combined text differs from what the rows show.

#### Scenario: Texts with speakers are used first

<!-- rule: H6-036 -->

- **WHEN** Some of the combined recordings have a text with speakers
- **THEN** That text is used at first; the user can take the tick away to use the plain texts.

#### Scenario: A recording without speakers gives its plain text

<!-- rule: G-200 -->

- **WHEN** speaker texts are asked for and one recording has none
- **THEN** That recording gives its plain text.
- **NEVER** It is left out.

#### Scenario: A recording without a text leaves no gap

<!-- rule: H6-035 -->

- **WHEN** One of the combined recordings has no text
- **THEN** It is skipped, without an extra separator.

#### Scenario: Combine's prefix and suffix stand once around the whole

<!-- rule: H2-084 -->

- **WHEN** Recordings are combined
- **THEN** The prefix and the suffix of Combine stand once around the whole text, each only when it is switched on and not empty; the Transcribe prefix and suffix are added to each recording only when "Keep each recording's prefix and suffix" is on.
- **NEVER** Each recording gets the dictation prefix without being asked for.

#### Scenario: The prefix stands before the text

<!-- rule: Z6-309 -->

- **WHEN** A prefix is set for the combined text
- **THEN** It stands before the text, on a line of its own when that is on.
- **NEVER** The text is glued to the prefix although a line of its own was chosen.

#### Scenario: The suffix stands after the text

<!-- rule: Z6-310 -->

- **WHEN** A suffix is set for the combined text
- **THEN** It stands after the text, on a line of its own when that is on.

#### Scenario: Prefix and suffix get their own line by default

<!-- rule: Z2-204 -->

- **WHEN** a prefix or suffix is used and its line-break choice was never set
- **THEN** It stands on a line of its own.

#### Scenario: An empty prefix adds nothing

<!-- rule: Z6-308 -->

- **WHEN** A prefix is switched on but empty, also with a line of its own
- **THEN** Nothing is added, not even a new line.
- **NEVER** The combined text starts with an empty line.

#### Scenario: Without any text there is no prefix and no suffix either

<!-- rule: Z6-307 -->

- **WHEN** None of the chosen recordings has a text
- **THEN** The combined text is empty, without the prefix and suffix of Combine.

#### Scenario: A copy that fails gives its reason

<!-- rule: Z2-208 -->

- **WHEN** the clipboard refuses the combined text
- **THEN** A message gives the reason; the list and its order stay.
- **NEVER** The user pastes an old clipboard without a warning.

### Requirement: How recordings are joined is one stored choice

The settings for combining SHALL be one stored choice for the combine window, the page Combine recordings and the History setup. A setting name or value that does not exist SHALL be refused and change nothing.

#### Scenario: A fresh install joins with an empty line and without the texts around each take

<!-- rule: H6-034 -->

- **WHEN** Handy is freshly installed and recordings are combined
- **THEN** An empty line stands between them, and the Transcribe prefix and suffix of each take are left out.

#### Scenario: Three separators can be chosen

<!-- rule: K6-024 -->

- **WHEN** The user picks what stands between combined recordings on the page Combine recordings or in the last step of the History setup
- **THEN** The list offers an empty line, a new line and a space, in this order and in the app language; combine_separator is stored as "blank_line", "new_line" or "space" as chosen, and both places show the same value.
- **NEVER** Two recordings run into each other because the copy does not know the choice.

#### Scenario: The switch for each recording's prefix and suffix changes nothing else

<!-- rule: K6-025 -->

- **WHEN** "Keep each recording's prefix and suffix" is switched in the settings of Combine
- **THEN** Only combine_keep_take_affixes follows it; the prefix and suffix around the whole combined text have their own fields and are not touched.

#### Scenario: The next combined copy follows the switch

<!-- rule: K5-141 -->

- **WHEN** "Keep each recording's prefix and suffix" is switched and recordings are combined afterwards
- **THEN** The next combined copy has the prefix and suffix of each recording, or not, as the switch says.
- **NEVER** The switch shows one thing and the copied text another.

#### Scenario: A prefix or suffix is stored exactly as typed

<!-- rule: Z4-066 -->

- **WHEN** A prefix or suffix for the combined text is entered
- **THEN** It is stored exactly as typed, spaces included; its switch and its new-line choice are stored apart.

#### Scenario: A switch takes only true or false

<!-- rule: Z4-062 -->

- **WHEN** A switch of the combine settings is sent with a value other than "true" or "false"
- **THEN** An error names the value and the switch stays.

#### Scenario: An unknown separator is refused

<!-- rule: Z4-065 -->

- **WHEN** An unknown separator is sent
- **THEN** An error names it and the old one stays.

#### Scenario: An unknown setting name is refused

<!-- rule: D-346 -->

- **WHEN** An unknown "combine" setting name is sent
- **THEN** An error is returned and nothing is stored.

### Requirement: Statistics sum up the recordings by day, week, month and year

The report SHALL add up the number, the length and, in the cost report, the cost of the recordings for the newest days, weeks and months and for every year, in local time, and SHALL give a line for all time.

#### Scenario: The statistics show recordings and lengths, but no money

<!-- rule: G-184 -->

- **WHEN** The report is shown on History > Statistics
- **THEN** The number of recordings and their length are shown; money is shown only in the cost report.

#### Scenario: Recordings of one period are added up in one line

<!-- rule: Z7-217 -->

- **WHEN** several recordings fall into one period
- **THEN** Their number, length and cost are added up in one line.

#### Scenario: The newest period comes first

<!-- rule: Z7-219 -->

- **WHEN** periods are listed
- **THEN** The newest comes first.

#### Scenario: A week starts on Monday

<!-- rule: Z7-216 -->

- **WHEN** recordings are added up by week
- **THEN** A week begins on Monday, local time, and is named by that day.
- **NEVER** Sunday recordings count for the next week.

#### Scenario: The all-time line still counts what clean-up removed

<!-- rule: H6-031 -->

- **WHEN** Clean-up removed recordings
- **THEN** The all-time line of the statistics still counts what clean-up removed; days, weeks, months and years count only what is still in History.

#### Scenario: The all-time line works without the kept totals

<!-- rule: Z7-224 -->

- **WHEN** the kept totals of cleaned-up recordings cannot be read
- **THEN** The all-time line shows the recordings still in History.
- **NEVER** The whole page fails.

#### Scenario: A recording without length or cost still counts

<!-- rule: Z7-218 -->

- **WHEN** an old recording has no stored length or no cost
- **THEN** It counts as a recording with length 0 and cost 0.
- **NEVER** The sums show 'NaN' or skip the recording.

#### Scenario: Lengths read HH:MM:SS, also past 24 hours

<!-- rule: Z7-213 -->

- **WHEN** a length is shown or exported
- **THEN** It is rounded to whole seconds and written HH:MM:SS; hours go on past 24 and a negative length is 00:00:00.
- **NEVER** 100 hours are shown as 04:00:00.

#### Scenario: Costs on the page have four decimals

<!-- rule: Z7-214 -->

- **WHEN** a cost is shown on the page
- **THEN** It is in US dollars with 4 decimals; the export has 6.
- **NEVER** Small amounts show as $0.00.

#### Scenario: A table without recordings says so

<!-- rule: G-186 -->

- **WHEN** A period table has no recordings to show
- **THEN** A line says so instead of an empty table.

#### Scenario: A report that cannot be loaded shows the reason

<!-- rule: Z7-222 -->

- **WHEN** History cannot be read
- **THEN** The reason is shown under the report.
- **NEVER** 'No recordings yet' as the only answer.

### Requirement: The report can be saved as a CSV file

Download CSV SHALL save every recording with its time and length and the sums that the report shows as comma-separated text, with quotes where a cell needs them, and SHALL say so when the file cannot be written.

#### Scenario: The file lists every recording and then the sums

<!-- rule: Z7-225 -->

- **WHEN** the report is saved as CSV
- **THEN** It starts with its title and the time, then every recording from the oldest to the newest, then days, weeks, months, years and the all-time sum, in the app language.
- **NEVER** Only the sums are exported.

#### Scenario: The file never holds a transcript

<!-- rule: H6-032 -->

- **WHEN** The statistics or the cost report are exported
- **THEN** A CSV file is offered in the Downloads folder: one line for each recording, oldest first, then the sums; costs only in the cost report.
- **NEVER** A transcript or the name of a recording is in the export.

#### Scenario: Only the cost report has a cost column

<!-- rule: Z7-226 -->

- **WHEN** the statistics of History are exported
- **THEN** There is no cost column; the cost report has one.

#### Scenario: Times are written the same way in every language

<!-- rule: Z7-215 -->

- **WHEN** a time is written to the export
- **THEN** It is YYYY-MM-DD HH:MM:SS in the time zone of the PC, whatever the app language.

#### Scenario: Commas, quotes and line breaks stay inside their cell

<!-- rule: Z7-221 -->

- **WHEN** a text in the export holds a comma, a quote or a line break
- **THEN** It is put in quotes and quotes inside are doubled.
- **NEVER** A column moves to the right in Excel.

#### Scenario: The save window proposes a new name in the Downloads folder

<!-- rule: Z7-228 -->

- **WHEN** the save window opens
- **THEN** It proposes the title of the report with date and time in the Downloads folder; without such a folder only the name.
- **NEVER** An older export is overwritten without a question.

#### Scenario: Closing the save window writes nothing

<!-- rule: G-185 -->

- **WHEN** the save dialog of an export is closed without a file
- **THEN** Nothing is written and no error is shown.

#### Scenario: A file that cannot be written gives the reason

<!-- rule: Z7-229 -->

- **WHEN** the CSV cannot be written
- **THEN** The reason is shown under the report.

### Requirement: The history database is made, updated and never thrown away

Handy SHALL keep the list of takes in history.db in its data folder, bring an older database to the newest form at start, and keep all rows while doing so.

#### Scenario: The list and the recordings lie in Handy's data folder

<!-- rule: Z5-273 -->

- **WHEN** Handy runs, also as portable copy
- **THEN** Recordings lie in the folder "recordings" and the list in history.db, both in Handy's data folder.
- **NEVER** A second history is started elsewhere.

#### Scenario: History needs no SQLite on the system

<!-- rule: K6-100 -->

- **WHEN** Handy is installed on a system without SQLite, or with an old one
- **THEN** History works, because the database is part of the program.
- **NEVER** History cannot be opened on some PCs.

#### Scenario: The database is ready before the History page asks for it

<!-- rule: K3-139 -->

- **WHEN** Handy starts
- **THEN** The history database is made if it is missing and brought to the newest form before a page can ask for it.
- **NEVER** The History page reads a table that is not complete.

#### Scenario: Rows of the first versions stay

<!-- rule: D-112 -->

- **WHEN** A database from the first versions is opened
- **THEN** Its table and rows stay; only missing parts are added.
- **NEVER** Old rows lost.

#### Scenario: The version mark of an older database system is taken over

<!-- rule: D-114 -->

- **WHEN** A database still tracked by _sqlx_migrations is opened
- **THEN** Its version is taken over so finished migrations do not run again.
- **NEVER** Columns added twice, start fails.

#### Scenario: A database that was taken over is not converted again

<!-- rule: D-113 -->

- **WHEN** The table of the older database system (_sqlx_migrations) is still there, but its version was already taken over
- **THEN** Nothing is converted again.

#### Scenario: Migration 2 adds the post-processed text

<!-- rule: D-115 -->

- **WHEN** Migration 2 runs
- **THEN** Rows can hold the post-processed text beside the raw text.
- **NEVER** Migrations reordered or edited after release.

#### Scenario: Migration 3 adds the prompt

<!-- rule: D-116 -->

- **WHEN** Migration 3 runs
- **THEN** Rows can hold the prompt that was used.

#### Scenario: Migration 4 adds the real cost

<!-- rule: D-117 -->

- **WHEN** Migration 4 runs
- **THEN** Rows can hold the real cost; empty for local engines.

#### Scenario: Migration 5 adds the length

<!-- rule: D-118 -->

- **WHEN** Migration 5 runs
- **THEN** Rows can hold the length in seconds.

#### Scenario: Migration 6 adds the model name

<!-- rule: D-119 -->

- **WHEN** Migration 6 runs
- **THEN** Rows can hold the model name.

#### Scenario: Migration 10 adds the user's own name

<!-- rule: D-123 -->

- **WHEN** Migration 10 runs
- **THEN** Rows can hold a name given by the user.

#### Scenario: The latest take is the one with the newest time

<!-- rule: D-377 -->

- **WHEN** The latest take is asked for, by Paste Last Transcription after a restart or by Copy Last Transcript in the tray menu
- **THEN** The row with the newest time is given.
