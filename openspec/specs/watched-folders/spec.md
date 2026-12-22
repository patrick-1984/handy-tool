# watched-folders

## Purpose

Folders the user names are watched for new audio files, and each new recording gets a text file beside it, in the background and without standing in the way of dictation. Picking single files by hand belongs to file-transcription, the .txt files of Handy's own takes to recording-durability, and downloading and choosing the dictation model to model-library and engine-selection.

## Requirements

### Requirement: Only new recordings are transcribed, never an old archive

Handy SHALL leave alone the audio files it finds at its first look into a folder since Handy started, or since the folder was added, was itself switched off for longer than one scan interval or could not be read, as long as nobody changes them. It SHALL transcribe only files that arrive or are changed after that look and have no text beside them, and files that were still queued when Handy last ended.

#### Scenario: Files already in the folder are left alone

<!-- rule: T-511 -->

- **WHEN** Handy looks into a watched folder for the first time after Handy started, after the folder was added, or after the folder itself had been switched off for longer than one scan interval
- **THEN** The audio files already in it are left alone as long as nobody changes them; transcribed are only files that arrive or are changed afterwards, and files that were still queued when Handy ended.
- **NEVER** A recording that lay in the folder at this first look, was not changed since and was not already queued is transcribed.

#### Scenario: What came while a folder was switched off counts as old

<!-- rule: T-408 -->

- **WHEN** Watching is on, a folder in the list stays switched off for longer than one scan interval (15 seconds by default) and is switched on again
- **THEN** Files that came in between count as already there and are not started on their own.

#### Scenario: A folder that cannot be read is reported once and does not stop the others

<!-- rule: T-409 -->

- **WHEN** A watched folder cannot be read, for example because its drive is gone
- **THEN** One warning is written to the log, not one at every look; the other folders go on, and new files in this folder are taken again after it is back.

#### Scenario: A new file under an old name is transcribed again

<!-- rule: T-407 -->

- **WHEN** A file in a watched folder was deleted and a newer one with the same name appears, and no .txt of that name lies beside it
- **THEN** It is queued like any new file; an unchanged file never is.

#### Scenario: Several new files are taken oldest first

<!-- rule: T-467 -->

- **WHEN** several new files are found in one look
- **THEN** The one that was changed longest ago is queued first.

### Requirement: A recording that already has a text is skipped

Handy SHALL write the text of a recording beside it under the same name with .txt, and SHALL skip a recording that already has such a text when its turn comes.

#### Scenario: A queued file whose text exists by now is skipped

<!-- rule: T-421 -->

- **WHEN** The turn of a queued file comes and a .txt of the same name lies beside it by then
- **THEN** The file is skipped and the .txt stays as it is.
- **NEVER** A text that lay there when the turn of the file came, the user's own for example, is overwritten.

#### Scenario: A new file that comes with its text is not transcribed

<!-- rule: D-442 -->

- **WHEN** A new file already has a .txt beside it
- **THEN** It is not transcribed.

#### Scenario: The text stands beside the recording under the same name

<!-- rule: T-471 -->

- **WHEN** A watched file is done
- **THEN** Its text lies in the same folder under the same name with the ending .txt: take.opus gives take.txt.

#### Scenario: The text goes into the .txt and nowhere else

<!-- rule: M4-025 -->

- **WHEN** A recording from a watched folder has been transcribed
- **THEN** Its text goes only into the .txt beside it.
- **NEVER** It is pasted, put on the clipboard, sent to post-processing or added to History.

### Requirement: Only finished audio files are taken

A file SHALL be read only when it has stopped changing, is of a supported audio type and is not an unfinished piece of Handy's own work.

#### Scenario: A file still being copied is left until it is still

<!-- rule: T-406 -->

- **WHEN** A file appears in a watched folder
- **THEN** It is taken once it is not empty, was last changed at least 3 seconds ago, and had the same size and time in two looks one after the other.
- **NEVER** A file that is still being copied is read and half of it is transcribed.

#### Scenario: Eight audio types are taken, everything else is left alone

<!-- rule: Z3-262 -->

- **WHEN** A file is put directly into a watched folder
- **THEN** It is taken when its name ends in wav, ogg, opus, mp3, m4a, mp4, aac or flac, in small or capital letters; all other files and everything in subfolders are left alone.
- **NEVER** Notes or pictures are queued and fail.

#### Scenario: Hidden files are skipped

<!-- rule: Z3-261 -->

- **WHEN** A hidden file (name starts with a dot) lies in a watched folder
- **THEN** It is skipped.

#### Scenario: Pieces of a running take are skipped

<!-- rule: T-410 -->

- **WHEN** An unfinished piece or temporary file of Handy's own recording lies in a watched folder
- **THEN** It is skipped; only the finished recording can be taken.
- **NEVER** A take that is still running is transcribed as a file.

#### Scenario: A user's file that only looks like a piece is taken

<!-- rule: T-470 -->

- **WHEN** A user's own file is called something like "my-chunk-list.wav"
- **THEN** It is transcribed; only names that end in "-chunk-" and a number, in "-temp" or in ".partial" are skipped.

### Requirement: A text file is always the whole text

A .txt beside a recording SHALL appear only when every piece of the recording was transcribed; a recording with a failed piece is tried again a limited number of times instead.

#### Scenario: One failed piece means no text in that run

<!-- rule: T-466 -->

- **WHEN** One piece of a watched file failed
- **THEN** No .txt is written for the file in that run.
- **NEVER** A text with a hole passes for a complete one.

#### Scenario: A file with a failed piece is tried again at most twice

<!-- rule: T-419 -->

- **WHEN** A piece of a watched file failed, or its text could not be saved
- **THEN** The whole file goes to the end of the queue and is tried at most 2 more times; after that it counts as failed.
- **NEVER** It is tried again without end.

#### Scenario: The .txt appears only when it is completely written

<!-- rule: D-445 -->

- **WHEN** The text of a watched file is saved
- **THEN** It is written under a temporary name and then moved into place, so the .txt is complete from the moment it is there.
- **NEVER** Half a .txt is left after a crash.

#### Scenario: A recording without speech gets an empty text

<!-- rule: T-465 -->

- **WHEN** a file holds no speech
- **THEN** An empty .txt is written, so it is not looked at again.
- **NEVER** The file is transcribed again at every start.

### Requirement: One bad file does not stop the others

A damaged or oversized recording SHALL be counted as failed and left behind, so that the queue goes on. A file that ends Handy while it is being decoded SHALL not be opened again at the next start.

#### Scenario: A file that ends Handy while it is opened is not opened again at the next start

<!-- rule: T-463 -->

- **WHEN** A damaged file ends Handy while its sound is being decoded, before the first piece is transcribed
- **THEN** The saved queue no longer holds that file, so the next start does not read it again.
- **NEVER** Handy ends again at every start.

#### Scenario: A file that cannot be read counts as failed

<!-- rule: T-462 -->

- **WHEN** a file cannot be decoded
- **THEN** It is counted as failed and not tried again.
- **NEVER** The queue stops at a damaged file.

#### Scenario: A recording longer than two hours is refused

<!-- rule: T-464 -->

- **WHEN** A watched file holds more than 2 hours of audio
- **THEN** It counts as failed and is not tried again; the log says that it is too long and names the limit: 120 minutes, less for compressed files and FLAC above 48 kHz.

### Requirement: Dictation has priority unless the user decides otherwise

Folder work SHALL give way to dictation in the order the user chose. Whatever the order, no new piece of a file SHALL be started while a take is being processed after its stop.

#### Scenario: Dictation first: no piece starts during a take

<!-- rule: T-413 -->

- **WHEN** The priority is "Live dictation first" and a take is being recorded or processed
- **THEN** No piece of a watched file is started until the take is done.
- **NEVER** Dictation waits for a file.

#### Scenario: Folders first: files go on while a take records

<!-- rule: T-414 -->

- **WHEN** The priority is "Folder batch first" and a take is being recorded
- **THEN** With a model on this PC files go on and wait only while the take is processed; with OpenRouter or the user's own speech server as the folder model they wait for the whole take.

#### Scenario: First come, first served: a file in work goes on

<!-- rule: T-472 -->

- **WHEN** The priority is "First come, first served" and a take starts
- **THEN** With a model on this PC a file already in work goes on while the take records, and a new file waits for the take; with OpenRouter or the user's own speech server as the folder model the file in work waits too.

#### Scenario: The three orders of work have fixed names

<!-- rule: Z8-263 -->

- **WHEN** The order of work between dictation and folders is set
- **THEN** live_first, folder_first and fifo are known and stored; any other value is refused with an error and the old order stays.

#### Scenario: The order is looked at again after every piece

<!-- rule: T-468 -->

- **WHEN** A take starts while a long file is being transcribed
- **THEN** At most the piece in work is finished, then the priority is looked at again.
- **NEVER** The take waits for the whole file.

#### Scenario: Long recordings are read in short pieces

<!-- rule: T-418 -->

- **WHEN** A watched file is read
- **THEN** Silent parts are left out, and speech that goes on for more than 40 seconds is cut at its quietest moment between second 25 and second 40.

#### Scenario: Two local models take turns

<!-- rule: K4-108 -->

- **WHEN** A piece of a watched file is being read by a local model and a piece of a take is ready at the same moment
- **THEN** One waits for the other and both get their full text.
- **NEVER** Both models work at once and the take becomes slow or its piece fails with "busy".

### Requirement: The user decides which model reads the folders

The watched folders SHALL use the model chosen for them, else the model for files, else the dictation model, and SHALL never send recordings to an online service the user did not choose for this or for dictation.

#### Scenario: An online model is used only when the user picked it

<!-- rule: Z7-095 -->

- **WHEN** Handy looks for a model for the watched folders
- **THEN** Any downloaded local or NPU model may be used; an online model only when it was picked for the folders or is the dictation model.
- **NEVER** Recordings of a folder go online although the user never chose that.

#### Scenario: Without a model of their own the folders follow the Files page

<!-- rule: D-057 -->

- **WHEN** The watched folders have no model of their own, or it is no longer available
- **THEN** The model picked for files is used if the folders may use it, else the dictation model.

#### Scenario: The list says "Same as dictation" when the file model is an online one

<!-- rule: G-384 -->

- **WHEN** The model picked for files is an online one and is not the dictation model
- **THEN** The default entry of the folders' model list says "Same as dictation", because the folders do not follow an online file model on their own.
- **NEVER** Recordings of a folder go to an online service without the user choosing it.

#### Scenario: The default entry names the file model it follows

<!-- rule: G-385 -->

- **WHEN** no own model is set for folders and a usable file model exists
- **THEN** The default entry names that model.

#### Scenario: Models that still have to be downloaded are not offered

<!-- rule: G-383 -->

- **WHEN** a model is chosen for watched folders
- **THEN** Models that still have to be downloaded are not in the list.

#### Scenario: "Same as dictation" clears the folders' own choice

<!-- rule: Z8-265 -->

- **WHEN** The default entry ("Same as dictation" or "Same as the model for files") is chosen as the model for the folders
- **THEN** The folders' own choice is cleared, and they use the model for files or for dictation.
- **NEVER** The choice is refused as an unknown model.

#### Scenario: An unknown model is refused and the old one stays

<!-- rule: Z8-266 -->

- **WHEN** A model that Handy does not know or that is not downloaded is chosen for the folders
- **THEN** An error names it and the old choice stays.
- **NEVER** The folders stop working without a word.

#### Scenario: Models that can translate to English are marked in the list

<!-- rule: M4-027 -->

- **WHEN** The list of models for the watched folders is opened
- **THEN** Every model that can also translate to English is marked with "can translate to English" after its name.

### Requirement: The folder model works beside the dictation model

A folder model that runs on this PC and differs from the dictation model SHALL work without taking the dictation model out of memory, and a failure of the one SHALL not touch the other.

#### Scenario: Another local model is loaded beside the dictation model

<!-- rule: T-417 -->

- **WHEN** The watched folders use another local model than dictation
- **THEN** It is loaded into a second place in memory and both stay ready.
- **NEVER** The dictation model is loaded anew at every take.

#### Scenario: The NPU model for folders leaves dictation alone

<!-- rule: T-469 -->

- **WHEN** The watched folders use the NPU model (FastFlowLM)
- **THEN** Each piece goes straight to the FastFlowLM server.
- **NEVER** The dictation model is taken out of memory for it.

#### Scenario: A folder model that cannot be loaded does not harm dictation

<!-- rule: K4-107 -->

- **WHEN** Watched folders use another local model than dictation and it cannot be loaded
- **THEN** The reason is in the log, the piece counts as failed and no text is written; the dictation model stays loaded and dictation works.
- **NEVER** Dictation is without a model because of a folder.

#### Scenario: The dictation model is loaded again when a file needs it

<!-- rule: K4-109 -->

- **WHEN** Watched folders use the dictation model and it was unloaded after the idle time
- **THEN** It is loaded again for the file, once, and then used for its pieces.
- **NEVER** The file fails because no model is loaded.

### Requirement: The folder model leaves memory on its own schedule

How long a second local model for the folders stays loaded SHALL be a setting separate from the dictation model's, and the model SHALL never be taken away in the middle of a file.

#### Scenario: It stays loaded until the user sets a time

<!-- rule: H3-027 -->

- **WHEN** Watched folders use a local model of their own and its unload time was never set
- **THEN** That model stays loaded; its time is separate from the unload time of the dictation model.
- **NEVER** The dictation setting unloads the folder model.

#### Scenario: It is unloaded after its own idle time

<!-- rule: H3-028 -->

- **WHEN** A local model of the folders' own has an unload time and no file is being worked on
- **THEN** It is unloaded when its own idle time is over; Handy checks every 10 seconds, and "immediately" means at the next check after the file.
- **NEVER** The model is taken away in the middle of a file.

#### Scenario: "Immediately" waits for the end of the file

<!-- rule: Z6-074 -->

- **WHEN** unload is "Immediately" for folders and a folder file is in work
- **THEN** The model stays until the file is done.
- **NEVER** The model is loaded anew for each piece.

#### Scenario: "Immediately" also applies when a backup model borrows the second place

<!-- rule: Z6-076 -->

- **WHEN** Unload is "Immediately" for the folder model, no watched or picked file is in work, and a take's local backup model has read a piece in the second place in memory
- **THEN** That model leaves memory right after the piece; with any other choice it is not unloaded after a single piece.

#### Scenario: The choices run from never to an own time

<!-- rule: K1-086 -->

- **WHEN** The unload time for the folder model is opened
- **THEN** It offers never, immediately, 2, 5, 10 and 15 minutes, 1 hour and an own time; never is set as long as nothing was chosen.

#### Scenario: The 5-second choice needs debug mode

<!-- rule: G-527 -->

- **WHEN** debug mode is off
- **THEN** The 5-second unload option for the folder model is not offered.

#### Scenario: An own time has a number and a unit

<!-- rule: G-391 -->

- **WHEN** Custom is chosen for unloading the folder model
- **THEN** Number and unit can be entered, at least 1.

#### Scenario: An own time is saved when the field is left

<!-- rule: Z5-316 -->

- **WHEN** an own unload time is entered
- **THEN** It is saved in seconds, for the folder model only, when the field is left or the unit changes.

#### Scenario: A stored own time is shown in its largest whole unit

<!-- rule: K1-087 -->

- **WHEN** A stored own unload time of the folder model is shown
- **THEN** It is shown in the largest unit without a rest: 7200 s = 2 hours, 300 s = 5 minutes, 90 s = 90 seconds.
- **NEVER** 1.5 minutes is rounded and saved as another time.

#### Scenario: An unknown unload time is refused

<!-- rule: D-356 -->

- **WHEN** An unload time that Handy does not know is sent for the watched folders
- **THEN** An error is returned and the old time stays.

### Requirement: Waiting files survive a restart

Files that were waiting or in work when Handy ended SHALL be taken up at the next start, unless they are gone or already have their text.

#### Scenario: Files left in the queue are done after the next start

<!-- rule: T-405 -->

- **WHEN** Handy starts with watching on, and files were left in the queue
- **THEN** Those that still exist and have no .txt yet are taken up; a file that was in work starts from its beginning.
- **NEVER** Finished files are done again.

#### Scenario: A crash while the queue is saved keeps the old queue

<!-- rule: D-241 -->

- **WHEN** Handy ends while the queue is written
- **THEN** The old queue stays whole.

#### Scenario: A damaged queue file means an empty queue, not a failed start

<!-- rule: D-240 -->

- **WHEN** The saved queue (translator_queue.json) is damaged
- **THEN** Handy starts with an empty queue and says so in the log.
- **NEVER** Handy does not start.

### Requirement: Handy's own takes are not transcribed a second time

Handy SHALL stop watching its own recordings folder where an older version had set that up, and SHALL respect it when the user adds that folder again.

#### Scenario: The recordings folder leaves the list once

<!-- rule: D-210 -->

- **WHEN** Settings from an older version watch Handy's own recordings folder
- **THEN** It is removed from the watched folders once, before watching starts.
- **NEVER** Every take is transcribed twice.

#### Scenario: A recordings folder the user adds later stays

<!-- rule: D-247 -->

- **WHEN** The recordings folder was removed from the list and the user adds it again
- **THEN** It stays; the clean-up is remembered and does not run a second time.

#### Scenario: The recordings folder is recognised however it is written

<!-- rule: T-411 -->

- **WHEN** The recordings folder stands in the list with other slashes, a slash at its end or, on Windows, other capital letters
- **THEN** It is recognised as the same folder; on macOS and Linux small and capital letters count as different.

#### Scenario: Old takes left in the queue are dropped

<!-- rule: D-444 -->

- **WHEN** An older version left takes in the queue and the recordings folder is no longer watched
- **THEN** They are taken out of the queue.
- **NEVER** Every old take is transcribed again.

### Requirement: Watching starts and keeps its rhythm without a restart

Watching SHALL be off until the user switches it on, SHALL then begin at once, and SHALL look through the folders at a steady interval.

#### Scenario: A fresh install watches nothing

<!-- rule: H6-090 -->

- **WHEN** Fresh install
- **THEN** No folder is watched; when switched on, dictation goes first and folders are looked at every 15 seconds.

#### Scenario: Dictation first is the order until the user picks another

<!-- rule: K1-085 -->

- **WHEN** Watched folders were never set up
- **THEN** Watching is off and the order is 'dictation first'; the list offers dictation first, folders first and first come first served.
- **NEVER** Folder work slows down a dictation without the user having chosen it.

#### Scenario: A folder switched on later works at once

<!-- rule: Z3-259 -->

- **WHEN** Handy starts
- **THEN** The worker for watched folders runs in the background from the start, also when no folder is set, so a folder switched on later works at once.
- **NEVER** A restart is needed after the first folder.

#### Scenario: Folders are looked through every 15 seconds by default

<!-- rule: Z4-011 -->

- **WHEN** No scan interval is stored (there is no switch for it in the window)
- **THEN** Watched folders are looked through every 15 seconds.
- **NEVER** A new file waits for minutes, or the folder is read without a pause.

#### Scenario: Another interval can be set in the settings file

<!-- rule: T-412 -->

- **WHEN** Watching is on and translator_poll_secs in the settings holds a value from 2 to 3600
- **THEN** The folders are looked through every so many seconds, that is every 2 seconds to 1 hour.

#### Scenario: An interval outside 2 to 3600 seconds is corrected

<!-- rule: D-249 -->

- **WHEN** A stored scan interval is outside 2-3600 seconds
- **THEN** The nearest allowed value is used.

#### Scenario: Switched off in the middle of a file, that file is done again later

<!-- rule: M4-026 -->

- **WHEN** Watching is switched off while a file is being transcribed
- **THEN** The file goes back to the front of the queue and is done from its beginning once watching is on again.
- **NEVER** The file is left out, or a .txt with half of its text appears.

### Requirement: Folders are added, switched and removed one by one

Each change to the list of watched folders SHALL touch only the folder it is meant for, SHALL never delete files, and SHALL tell the user when it did not work.

#### Scenario: A folder that cannot be added is explained

<!-- rule: G-387 -->

- **WHEN** A folder cannot be added because it is gone, is not a folder or stands in the list with the same path
- **THEN** An error is returned and a message on the page gives the reason; the list stays as it was.

#### Scenario: Closing the folder window without a choice adds nothing

<!-- rule: G-386 -->

- **WHEN** the folder window is closed without a choice
- **THEN** Nothing is added.

#### Scenario: Removing a folder keeps the folder and its files

<!-- rule: Z8-268 -->

- **WHEN** A watched folder is removed from the list
- **THEN** Only the entry with exactly this path goes; the folder and its files stay on the disk.
- **NEVER** Other folders leave the list too, or files are deleted.

#### Scenario: The bin stops watching at once and can be undone by adding again

<!-- rule: K1-091 -->

- **WHEN** The bin in a folder row is pressed
- **THEN** No new file of that folder is taken any more, at once and without a question; it can be added again with 'Add folder'.

#### Scenario: Removing a folder that is not in the list gives an error

<!-- rule: Z8-269 -->

- **WHEN** a folder is removed that is not in the list
- **THEN** An error names it.

#### Scenario: Switching one folder while another is removed keeps both changes

<!-- rule: D-367 -->

- **WHEN** One folder is switched while another is removed
- **THEN** Both changes are stored.
- **NEVER** A removed folder comes back.

#### Scenario: Only the row being changed is blocked

<!-- rule: Z5-317 -->

- **WHEN** A folder is being switched or removed, or two folders shortly after each other
- **THEN** Each row cannot be used until its own change has ended; all other rows can.
- **NEVER** The wrong row is freed or changed.

#### Scenario: A change that failed is explained

<!-- rule: Z5-318 -->

- **WHEN** a folder cannot be switched or removed
- **THEN** A message gives the reason.

#### Scenario: After a change the page shows what is really saved

<!-- rule: Z5-319 -->

- **WHEN** the change of a folder ended, also with an error
- **THEN** Its row can be used again and the page shows the saved state.
- **NEVER** A switch that shows on while the folder is off.

#### Scenario: A row shows the folder's name and, in its help, the whole path

<!-- rule: K1-090 -->

- **WHEN** Watched folders are listed
- **THEN** Each row shows the last part of the path as its name and the whole path in its help; a drive root such as D:\ is shown as it is.

#### Scenario: An empty list says so

<!-- rule: G-393 -->

- **WHEN** no folder is watched
- **THEN** A line says so.

### Requirement: The page shows what the watcher is doing

The status line SHALL say at any moment whether watching is off, idle, working or paused, and why, and SHALL count finished and failed files since Handy started.

#### Scenario: File, piece, waiting files and results are reported

<!-- rule: K4-106 -->

- **WHEN** A watched folder has files in work
- **THEN** The page gets the name of the file, the piece in work and how many there are, the first 20 waiting names and the number of all, why it waits, and how many files are done and failed since Handy started.
- **NEVER** The page shows progress of a file that is long finished.

#### Scenario: A pause for dictation is explained

<!-- rule: G-390 -->

- **WHEN** Folder work waits because of a dictation
- **THEN** The line says why: "paused for live dictation" or "paused while a recording is finishing".

#### Scenario: Without a file in work the line shows the queue or idle

<!-- rule: K1-088 -->

- **WHEN** No folder file is in work
- **THEN** The status line gives the number of waiting files, or the reason why they wait; with none waiting it says idle.

#### Scenario: Switched off, the line says off

<!-- rule: G-388 -->

- **WHEN** watching folders is off
- **THEN** The status line says off, whatever is queued.

#### Scenario: A file without a known number of pieces is shown by name only

<!-- rule: G-389 -->

- **WHEN** the current file has no known number of pieces yet
- **THEN** The line names the file without "1 of 0".

#### Scenario: Finished and failed files are counted under the status

<!-- rule: K1-089 -->

- **WHEN** Folder files were transcribed or failed since Handy started
- **THEN** Under the status stand the numbers of finished and failed files; before the first one the line is not there.
- **NEVER** Failed files go unnoticed.

#### Scenario: The page never waits for the file in work

<!-- rule: Z3-260 -->

- **WHEN** The page asks how far the watched folders are
- **THEN** It gets the state of that moment without waiting for the file in work.
- **NEVER** The page hangs while a file is transcribed.

#### Scenario: A late first answer does not replace a newer status

<!-- rule: G-382 -->

- **WHEN** a live status arrives before the first answer
- **THEN** The older answer does not replace it.
