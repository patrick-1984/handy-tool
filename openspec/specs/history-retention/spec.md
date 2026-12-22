# history-retention

## Purpose

How long History keeps recordings and their text: the choice between keeping everything, the newest few or a period of time, what clean-up removes and what it spares, deleting an entry, and the lifetime totals that stay. Searching, playing and naming recordings belongs to history-library; writing the files while the user speaks belongs to recording-durability.

## Requirements

### Requirement: The text outlives the recording unless the user says otherwise

When clean-up removes a recording, Handy SHALL by default remove only the sound and keep the text for good. Texts SHALL be deleted by clean-up only after the user has switched "Keep transcriptions when recordings are removed" off.

#### Scenario: On a fresh install clean-up removes only the sound

<!-- rule: D-339 -->

- **WHEN** Settings were never changed and clean-up removes an old recording
- **THEN** Only the sound goes; the text stays for good.
- **NEVER** Texts are deleted by default.

#### Scenario: The text stays when clean-up removes the recording

<!-- rule: D-373 -->

- **WHEN** Clean-up removes a recording and "Keep transcriptions when recordings are removed" is on
- **THEN** Only the sound goes; the entry, its text and its text file stay, and the entry no longer offers to transcribe the recording again.
- **NEVER** The text is deleted together with the sound.

#### Scenario: Older settings without this choice keep the texts

<!-- rule: D-027 -->

- **WHEN** The settings come from a version that did not have "Keep transcriptions when recordings are removed"
- **THEN** The setting counts as on.
- **NEVER** Texts are deleted because the setting was missing.

#### Scenario: The switch on History > Settings decides

<!-- rule: K6-019 -->

- **WHEN** The switch "Keep transcriptions when recordings are removed" on the Settings tab of History is changed
- **THEN** The setting preserve_transcriptions follows it; without a stored value the switch shows on.
- **NEVER** The texts of old takes are deleted although the switch shows on.

#### Scenario: Without a stored choice page and clean-up agree

<!-- rule: K3-198 -->

- **WHEN** The settings hold no choice for "Keep transcriptions when recordings are removed"
- **THEN** The switch on History > Settings is on, and clean-up keeps the texts as well.
- **NEVER** The page says that texts are deleted although they are kept, or the other way round.

#### Scenario: Sound removed on purpose is told apart from a missing file

<!-- rule: D-120 -->

- **WHEN** The history database of an older version is opened
- **THEN** Its entries can from now on record that their sound was removed on purpose.

### Requirement: Clean-up follows the chosen period or number

Handy SHALL remove old recordings only by the rule the user chose: never, all but the newest ones, or older than 3 days, 2 weeks or 3 months.

#### Scenario: "Never" removes nothing

<!-- rule: D-149 -->

- **WHEN** "Auto-Delete Recordings" is set to Never
- **THEN** Nothing is removed.

#### Scenario: "Keep latest" touches only what lies behind the newest N

<!-- rule: D-150 -->

- **WHEN** "Auto-Delete Recordings" is set to Keep latest and the limit is N
- **THEN** Only recordings older than the newest N are cleaned; favourites do not count and are never cleaned.

#### Scenario: Nothing is removed while the limit is not exceeded

<!-- rule: D-376 -->

- **WHEN** There are no more recordings that are not favourites than the limit allows
- **THEN** Nothing is removed.

#### Scenario: 3 days means older than 72 hours

<!-- rule: D-153 -->

- **WHEN** "Auto-Delete Recordings" is set to 3 days
- **THEN** Only recordings older than 72 hours are cleaned.

#### Scenario: 2 weeks means older than 14 days

<!-- rule: D-154 -->

- **WHEN** "Auto-Delete Recordings" is set to 2 weeks
- **THEN** Only recordings older than 14 days are cleaned.

#### Scenario: 3 months means older than 90 days

<!-- rule: D-155 -->

- **WHEN** "Auto-Delete Recordings" is set to 3 months
- **THEN** Only recordings older than 90 days are cleaned.

#### Scenario: An unknown period changes nothing

<!-- rule: D-166 -->

- **WHEN** An unknown clean-up period is sent
- **THEN** An error is returned; nothing is stored and nothing is cleaned.

#### Scenario: Clean-up runs after each stored take, not on a timer

<!-- rule: M2-016 -->

- **WHEN** A finished take was stored in History
- **THEN** Clean-up runs right after it, by the number or period that is set; there is no timer that cleans up in between.
- **NEVER** Recordings are removed while no take is made and no setting is changed.

#### Scenario: A new limit or period is applied at once

<!-- rule: M2-017 -->

- **WHEN** The number of recordings to keep or the choice under "Auto-Delete Recordings" is changed and stored
- **THEN** Clean-up runs at once with the new choice, so recordings that no longer fit it go immediately and not only after the next take.
- **NEVER** The old choice still counts until the next take.

### Requirement: Favourites are never cleaned up

Clean-up SHALL leave recordings marked as favourites alone, whatever number or period is set.

#### Scenario: Clean-up by number skips favourites

<!-- rule: D-151 -->

- **WHEN** Clean-up by number runs
- **THEN** Favourites are neither counted nor removed; entries whose sound was already removed are not counted either.
- **NEVER** A favourite is deleted.

#### Scenario: Clean-up by age skips favourites

<!-- rule: D-152 -->

- **WHEN** Clean-up by age runs
- **THEN** Favourites are not removed, however old they are.
- **NEVER** A favourite is deleted.

### Requirement: Clean-up leaves the user's own files alone

The recordings folder may also hold the user's own files. Clean-up, deleting an entry and crash recovery SHALL delete only audio files whose names follow Handy's own pattern, and only text files that still hold the text of their entry.

#### Scenario: Only recordings with Handy's names and unchanged text files are deleted

<!-- rule: F-354 -->

- **WHEN** Clean-up, deleting or crash recovery works in the recordings folder
- **THEN** Only recordings named handy-*.wav, handy-*.opus or handy-*.ogg are deleted, and with a deleted entry its handy-*.txt as long as that still holds the text of the entry; spaces and line breaks at the start and end do not count.
- **NEVER** A file with another name, or a text file with other content, is deleted.

#### Scenario: A foreign file named by an entry stays

<!-- rule: D-162 -->

- **WHEN** Clean-up removes an entry whose file does not have the name of a Handy recording
- **THEN** The file is not deleted.
- **NEVER** A file of the user is deleted by clean-up.

#### Scenario: A text file the user edited stays

<!-- rule: D-142 -->

- **WHEN** An entry is deleted and the user has changed the words in its text file
- **THEN** The text file stays; only added spaces or line breaks at its start or end do not count as a change.
- **NEVER** A note of the user is deleted together with the entry.

#### Scenario: No text file is touched for a file name that contains a path

<!-- rule: D-163 -->

- **WHEN** The file name of an entry contains a folder, a drive or ".."
- **THEN** No text file is looked for, written or deleted for that entry.
- **NEVER** A text file outside the recordings folder is deleted.

#### Scenario: The pieces of a long recording go with it

<!-- rule: D-164 -->

- **WHEN** A long recording that was joined from pieces is removed, by clean-up or by the user
- **THEN** The pieces beside it are removed together with the full file.
- **NEVER** Hours of speech stay on the disk although the entry is gone.

#### Scenario: Deleting an entry by hand removes its text, sound, pieces and text file

<!-- rule: M2-018 -->

- **WHEN** The user deletes an entry of History by hand, also a favourite or while "Keep transcriptions when recordings are removed" is on
- **THEN** The entry goes with its text, its sound file, the pieces of a long recording and its text file, as long as the user did not change that text file.
- **NEVER** The entry is gone from the list, but its speech is still on the disk.

### Requirement: The limit starts at 5 and counts only when it is fully typed

Handy SHALL start with "Keep latest" and a limit of 5, and SHALL use a new limit only once the user has finished typing it.

#### Scenario: Without a choice the newest 5 recordings keep their sound

<!-- rule: D-028 -->

- **WHEN** Handy is freshly installed, or the settings hold no choice for clean-up
- **THEN** Clean-up is set to "Keep latest" with a limit of 5: the newest 5 recordings that are not favourites keep their sound.

#### Scenario: A half-typed number deletes nothing

<!-- rule: K3-197 -->

- **WHEN** The number of recordings to keep is being typed, for example 500
- **THEN** Nothing is saved until the field is left or Enter is pressed.
- **NEVER** At "5" the clean-up already removes all but 5 recordings.

#### Scenario: A number out of range is taken back

<!-- rule: G-328 -->

- **WHEN** A limit below 0, above 9999 or something that is not a number is entered
- **THEN** The field goes back to the stored limit.

### Requirement: Lifetime totals do not shrink when old entries go

Before clean-up deletes an entry, Handy SHALL add its figures to totals that stay, so that the lifetime statistics of History still count it.

#### Scenario: A deleted entry is counted first

<!-- rule: D-157 -->

- **WHEN** Clean-up deletes an entry together with its text
- **THEN** Its count, seconds, cost and characters are first added to the kept totals.
- **NEVER** The lifetime statistics of History shrink.

#### Scenario: Tiny costs are not lost

<!-- rule: D-158 -->

- **WHEN** The cost of a removed entry is added to the totals
- **THEN** It is kept in billionths of a dollar.
- **NEVER** Small costs are rounded to zero.

#### Scenario: An older history gets the kept totals

<!-- rule: D-121 -->

- **WHEN** The history database of an older version is opened
- **THEN** It gets a place for the totals of removed entries.
