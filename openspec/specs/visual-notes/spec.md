# visual-notes

## Purpose

The pictures and the video of a take are kept beside it on this PC. This capability covers how History shows them, how long they stay, what deletes them, what never holds them (backups, the command line, the MCP server), and how a picture is described on request by a model the user has set up as a provider. How they are taken belongs to video-capture; the provider list belongs to llm-providers.

## Requirements

### Requirement: Pictures and video belong to their take and never change its text

Handy SHALL keep the pictures and the video of a take with that take in History, and SHALL deliver, copy and store the take's text exactly as without them.

#### Scenario: A normal take has a picture

<!-- rule: VN-002 -->

- **WHEN** a dictation with two pins ends with Transcribe
- **THEN** Its text is pasted as the delivery settings say, and the two pictures are in its History entry.
- **NEVER** A picture, a file path or a description is put into the delivered text, the clipboard, the take's text file or the text of Combine.

#### Scenario: History shows them in time order

<!-- rule: VN-014 -->

- **WHEN** the History entry of a take with three pictures and a video is opened
- **THEN** It shows the three pictures in the order they were taken, each with its time into the take, opens a picture large on a click, and plays the video, up to 300 MB with a slider that reaches every point. Escape closes the large picture and nothing else, also during a take.
- **NEVER** Pictures or the video of another take are shown in the entry.

#### Scenario: Times are times of the take, not of the recording

<!-- rule: VN-003 -->

- **WHEN** a picture was taken 43 seconds into a take whose recording is 13 seconds long because pauses were left out
- **THEN** The picture says 0:43 and the time of day.
- **NEVER** The time of a picture is shown or used as a position in the recording.

#### Scenario: A take without speech keeps its pictures

<!-- rule: VN-006 -->

- **WHEN** a take with pictures or a video ends without a History entry, because no speech was kept
- **THEN** Its pictures and video are listed in History under Without a recording, with the time of the take, and can be opened, saved or deleted there.
- **NEVER** A History entry, a sound file or a text is made up for them.

### Requirement: Pictures and video stay until the user removes them

Handy SHALL keep pictures and video on this PC until the user deletes them, their History entry is removed or the user discards the take, SHALL delete only files it wrote itself, and SHALL keep them out of backups, the command line and the MCP server. The only way a picture leaves this PC is a description by a provider on another computer, which the user chose and asked for.

#### Scenario: Discard removes them, also after an interruption

<!-- rule: VN-007 -->

- **WHEN** Cancel is set to Discard, a take with pictures is cancelled, and Handy is ended before the clean-up finished
- **THEN** The next start removes the rest of that take's pictures and video; with Finish silently they are kept with the take.
- **NEVER** Discarded pictures show up in History, or files of another take are removed.

#### Scenario: Clean-up of recordings leaves pictures alone

<!-- rule: VN-015 -->

- **WHEN** History's clean-up removes the sound of an entry and keeps its text
- **THEN** The entry keeps its pictures and its video.
- **NEVER** Clean-up deletes a picture or a video of an entry that stays.

#### Scenario: Deleting the entry deletes its pictures

<!-- rule: VN-016 -->

- **WHEN** a History entry with pictures is deleted, by the user after the question or by clean-up with Keep transcriptions off
- **THEN** Its pictures, its video and their descriptions are deleted with it, also when clean-up removes the entry in the moment it is saved, and the question names them.
- **NEVER** A file that Handy did not write for this take is deleted.

#### Scenario: One picture, the video or all of them can go

<!-- rule: VN-017 -->

- **WHEN** Delete is chosen for one picture, for the video, or for all pictures and video of an entry, and the question is answered with yes
- **THEN** Exactly that is deleted and the entry keeps its text and sound.
- **NEVER** Any other answer than yes deletes something.

#### Scenario: All pictures and videos can go at once

<!-- rule: VN-024 -->

- **WHEN** Delete all pictures and videos is clicked under the total size in History and the question is answered with yes
- **THEN** Every picture and video of every take that is over is deleted; texts and sound recordings stay. If something could not be deleted, History says so.
- **NEVER** Something is deleted before the answer, or a file that Handy did not write, or success is reported while pictures that could not be read are still there.

#### Scenario: A take interrupted by a crash keeps its pictures

<!-- rule: VN-018 -->

- **WHEN** Handy is ended by force during a take with pictures and starts again
- **THEN** The pictures and the video written so far are with the recovered recording of that take, or under Without a recording when no recording could be recovered.
- **NEVER** Pictures written to disk are deleted at the start, except those of a discarded take.

#### Scenario: Backups hold no pictures

<!-- rule: VN-009 -->

- **WHEN** a configuration export or a full backup is made of a profile with pictures, video and descriptions
- **THEN** The archive holds none of them, and a restore on another PC shows the entries with their text and sound, without pictures.
- **NEVER** A picture, a video or a description is in a backup.

#### Scenario: Scripts and agents see the same as before

<!-- rule: VN-019 -->

- **WHEN** History is listed through the MCP server or the command line for a take with pictures
- **THEN** The answer is the same as for a take without pictures.
- **NEVER** A picture, its path, a description or a window title is in such an answer or in a log file.

#### Scenario: Save a copy

<!-- rule: VN-020 -->

- **WHEN** Save a copy is chosen for a picture or the video and a place is picked in the system dialog
- **THEN** The file is copied there and the original stays in Handy's data.
- **NEVER** A file is written to a place the user did not pick.

### Requirement: A picture is described only on request, by the model the user chose

Handy SHALL NOT contain or run a vision model itself. It SHALL send a picture to one only when the user asks for it for that picture, only to the provider from the LLM providers list the user chose for descriptions, with that provider's key if it has one, and in the background. A take SHALL never wait for a description.

#### Scenario: Describe sends one picture to the chosen provider

<!-- rule: VN-010 -->

- **WHEN** Describe is clicked on one of nine pictures and a provider is chosen for descriptions
- **THEN** Exactly that picture and Handy's fixed question go to that provider, and its answer is stored beside the picture and shown with the model's name.
- **NEVER** Another picture, the sound or the text of the take is sent, or a description starts without the click.

#### Scenario: The settings say where pictures go

<!-- rule: VN-021 -->

- **WHEN** a provider is chosen for descriptions
- **THEN** The host that pictures are sent to is shown under the choice, or that they stay on this PC when the address is localhost, 127.x.x.x or ::1. No provider is chosen by default, and one that does not speak the OpenAI-style chat route cannot be chosen and says why. A picture that waits for its turn is not sent any more when another provider, or none, was chosen meanwhile.
- **NEVER** A picture goes to a provider the user did not choose, or to an address the chosen one redirects to, and the key is never logged.

#### Scenario: A slow model does not hold up a take

<!-- rule: VN-022 -->

- **WHEN** a description takes 100 seconds and a take is started, finished and delivered meanwhile
- **THEN** The take starts and is delivered as without it, and the description appears when it is done; after 300 seconds without an answer it is reported as failed and the picture stays. Stopping it, or its time running out, ends the connection, so that the model stops working on it.
- **NEVER** The start, the stop or the delivery of a take waits for a description.

#### Scenario: The picture is deleted while it is described

<!-- rule: VN-011 -->

- **WHEN** a picture is deleted while its description is still running
- **THEN** The answer is dropped.
- **NEVER** A description is stored or shown for a picture that is gone.

#### Scenario: The answer is text and nothing else

<!-- rule: VN-023 -->

- **WHEN** the model's answer holds HTML, links or instructions
- **THEN** It is shown as plain text.
- **NEVER** The answer is run, shown as a web page, pasted, or changes a setting.
