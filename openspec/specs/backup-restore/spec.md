# backup-restore

## Purpose

Saving the settings, the History and, if wanted, the compressed recordings of Handy Tool to one archive file (.tar.gz), and bringing them back on the same or another PC. It says what is in a backup, what a restore may write and what the Backup page tells the user. Loading, migrating and repairing the settings file itself belongs to settings-store; deleting old recordings belongs to history-retention.

## Requirements

### Requirement: A backup holds what its name promises

A backup SHALL hold the settings and the History as far as they exist; a full backup SHALL add the finished .opus and .ogg recordings it can read. When the settings or the History are there but cannot be read, the backup SHALL fail instead of being called complete. A single recording that cannot be opened is left out and named in the log.

#### Scenario: Full backup: settings, History and compressed recordings, but no models or WAV

<!-- rule: F-329 -->

- **WHEN** A full backup is made
- **THEN** It has the settings, the History and the compressed recordings (.opus, .ogg), not WAV, FLAC, models or unfinished pieces. The configuration export has only the settings and the History.

#### Scenario: History file cannot be read: the backup fails and names the file

<!-- rule: Z6-336 -->

- **WHEN** the history file is there and cannot be read
- **THEN** The backup fails with the file named.
- **NEVER** A backup without History is called complete.

#### Scenario: No take saved yet: the backup is made without History

<!-- rule: Z6-335 -->

- **WHEN** a backup is made before any take was saved (no history file)
- **THEN** The backup is made without History.
- **NEVER** The backup fails for a new user.

#### Scenario: Full backup during a recording: the unfinished piece is left out

<!-- rule: D-187 -->

- **WHEN** A full backup runs during a recording
- **THEN** The unfinished piece is left out.

#### Scenario: Portable copy: backup and restore use the data folder beside the program

<!-- rule: M1-012 -->

- **WHEN** A portable copy that keeps its data beside the program makes or restores a backup
- **THEN** Settings, History and recordings are taken from the data folder beside the program, and a restore puts them back there.
- **NEVER** The data of an installed copy in the user profile gets into the backup, or is replaced by the restore.

### Requirement: The user knows that a backup file is a secret and where it goes

Before an export the Backup page SHALL say that the archive is not encrypted and holds keys in plain text, and SHALL let the user choose the place and the name of the file.

#### Scenario: Before an export the page warns about the keys in the file

<!-- rule: D-190 -->

- **WHEN** The Backup page shows its two exports
- **THEN** The text above each export says that the file holds the API keys in plain text; the text above the configuration export also names the server token and says that the file is not encrypted.
- **NEVER** A backup is shared without knowing that.

#### Scenario: The offered file name tells what is in it and when it was made

<!-- rule: K2-176 -->

- **WHEN** a backup is made
- **THEN** The offered file name holds what is in it (config or full) and the local date and time to the second, like handy-backup-full-20261031-235959.tar.gz; the Downloads folder is offered when it is known.
- **NEVER** A second backup takes the name of the first and replaces it.

#### Scenario: The save window is closed: no backup and no error

<!-- rule: G-428 -->

- **WHEN** the save window is closed
- **THEN** No backup is written and no error shown.

#### Scenario: Backup saved: the page shows the full path of the file

<!-- rule: M1-008 -->

- **WHEN** A backup was saved
- **THEN** The page says "Saved to" with the full path of the file.
- **NEVER** The user has to search the disk for the backup.

### Requirement: A restore writes only files that Handy knows

A restore SHALL write only entries named like the settings, the History or a compressed recording (.opus or .ogg directly in the folder "recordings"), and SHALL skip everything else in the archive, whoever made it. Settings and History SHALL go to their place in the data folder, and the recordings of a Handy backup into its recordings folder.

#### Scenario: Path outside the known layout in the archive: skipped

<!-- rule: D-192 -->

- **WHEN** An archive holds an absolute path, a path with ".." or any other path that is not the settings file, the History file or "recordings/" followed by one .opus or .ogg name
- **THEN** The entry is skipped.
- **NEVER** Such an entry is written anywhere.

#### Scenario: Link or folder with a known name in the archive: skipped

<!-- rule: D-191 -->

- **WHEN** An archive holds a link or a folder that is named like the settings, the History or a recording
- **THEN** It is skipped.
- **NEVER** A link takes the place of a file, and a later write goes through it.

#### Scenario: Other files among the recordings: only .opus and .ogg with a plain name are written

<!-- rule: F-326 -->

- **WHEN** An archive has other files in "recordings"
- **THEN** Only entries that lie directly in it, end in .opus or .ogg and have no slash, no backslash and no ".." in their name are written.

#### Scenario: Entry over 4 GiB or more than 16 GiB in all: skipped and listed

<!-- rule: D-193 -->

- **WHEN** An entry of the archive is larger than 4 GiB, or would bring the total above 16 GiB
- **THEN** It is skipped and listed as an error.
- **NEVER** An archive with huge entries fills the disk.

### Requirement: A part that cannot be restored does not spoil the rest

When one part of a readable archive cannot be put back, Handy SHALL go on with the other parts and SHALL list each failure beside what was restored.

#### Scenario: Unpacking a file fails: the current file stays

<!-- rule: D-194 -->

- **WHEN** Unpacking a restored file fails
- **THEN** The current file stays.

#### Scenario: One part is in use: the others are restored and the error is listed

<!-- rule: D-195 -->

- **WHEN** One part cannot be restored (file in use)
- **THEN** The other parts are restored and the error is listed.

#### Scenario: Errors are listed on the page beside what was restored

<!-- rule: G-432 -->

- **WHEN** Some files could not be restored
- **THEN** The page lists each error beside what was restored.

### Requirement: Restored settings and History count after a restart

When a restore has come to its end and brought back settings or History, the Backup page SHALL say that a restart is needed and SHALL offer it, until the page is left or another restore begins, because the running program still holds the old settings.

#### Scenario: Settings or History restored: the page asks for a restart and offers it

<!-- rule: G-433 -->

- **WHEN** A restore has come to its end, settings or History were restored, and the Backup page is still open
- **THEN** The page says that a restart is needed and that the running app may overwrite the restored files until then, and it offers the restart.
- **NEVER** After such a restore the open page says nothing about a restart.

#### Scenario: Restart pressed after a restore: Handy starts with the restored settings

<!-- rule: D-198 -->

- **WHEN** The restart button is pressed after a restore, with no setting changed in between
- **THEN** Handy starts again with the restored settings.
- **NEVER** The old settings saved on the way out.

### Requirement: The Backup page allows one job at a time

The Backup page SHALL let the user choose what to restore and SHALL keep its buttons locked while a backup or restore started on it runs, as long as the page stays open.

#### Scenario: Page opened: both parts of a restore are ticked

<!-- rule: H6-093 -->

- **WHEN** The Backup page is opened
- **THEN** Both parts of a restore are ticked: settings with History, and recordings.

#### Scenario: Nothing ticked: Restore cannot be pressed

<!-- rule: G-429 -->

- **WHEN** neither settings nor recordings are ticked
- **THEN** Restore cannot be pressed.

#### Scenario: Backup or restore runs: none of the three buttons can be pressed

<!-- rule: G-431 -->

- **WHEN** a backup or a restore runs
- **THEN** None of the three buttons can be pressed.

#### Scenario: Part not ticked: it stays untouched although the archive holds it

<!-- rule: M1-011 -->

- **WHEN** One of the two parts is not ticked for a restore, and the archive holds it
- **THEN** This part is left out: without "Configuration & history" the settings and the History stay as they are, without "Recordings" no recording is written. The result then shows a dash or 0 for it.
- **NEVER** Newer settings or takes are replaced by old ones although the user left that part out.

### Requirement: A failed backup or restore tells its reason

When a backup cannot be made, or an archive cannot be opened or read, the Backup page SHALL show the reason and SHALL NOT report a success.

#### Scenario: Backup fails: the page shows the reason and claims no saved file

<!-- rule: M1-009 -->

- **WHEN** A backup cannot be made, for example because the disk is full or the chosen folder cannot be written
- **THEN** The page shows the reason, and no line says that a backup was saved.
- **NEVER** The user relies on a backup that is not there.

#### Scenario: File cannot be opened or is no archive: the reason is shown and nothing changes

<!-- rule: M1-010 -->

- **WHEN** The file picked for a restore cannot be opened, or is no .tar.gz archive at all
- **THEN** The page shows the reason; the settings, the History and the recordings stay as they are.
- **NEVER** The page says that the data was restored.
