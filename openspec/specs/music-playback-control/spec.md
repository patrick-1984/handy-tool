# music-playback-control

## Purpose

On Windows, Handy can pause the music or video that is playing while a take is recorded from the microphone, and let it continue when the recording has ended. This capability covers the switch for it, which players are paused and which are left alone, when they continue, and how a player comes back to its level. Muting the PC during a take and the choice of sound source belong to audio-capture.

## Requirements

### Requirement: Pausing music is one switch that is off until the user turns it on

On Windows Handy SHALL offer one switch, Pause Music While Recording, under General, Sound. It SHALL be off until the user turns it on, SHALL be stored alone and SHALL change no other setting. Whether a take pauses players SHALL be settled when that take starts. On macOS and Linux the switch SHALL NOT be shown and a stored value SHALL have no effect.

#### Scenario: An older profile opens

<!-- rule: MUS-001 -->

- **WHEN** a 2.8.1 profile with Mute While Recording on is opened by this version for the first time
- **THEN** Pause Music While Recording is off and Mute While Recording is still on.
- **NEVER** An update pauses a player, or asks Windows which players are playing, before the user turned the switch on.

#### Scenario: The switch is stored alone and survives a restart

<!-- rule: MUS-002 -->

- **WHEN** the user turns the switch on while Audio Feedback and Mute While Recording are off, and restarts Handy
- **THEN** the switch is still on, and Audio Feedback and Mute While Recording are still off.
- **NEVER** Turning the switch on or off changes another setting.

#### Scenario: The switch is changed during a recording

<!-- rule: MUS-003 -->

- **WHEN** Handy paused a player at the start of a take and the user turns the switch off before the take ends
- **THEN** that player is still asked to continue after this take, and the next take pauses nothing; a take that started with the switch off pauses nothing when the switch is turned on during it.
- **NEVER** A player that Handy paused stays paused because the switch was turned off meanwhile.

#### Scenario: macOS and Linux do not show the switch

<!-- rule: MUS-022 -->

- **WHEN** Handy runs on macOS or Linux, also with settings brought over from Windows in which the switch is on
- **THEN** the Sound group does not show the switch, and takes start and end as they do without it.
- **NEVER** A switch is offered that does nothing.

### Requirement: Only playing media is paused, and only for a take from the microphone alone

With the switch on, once the recorder has accepted the start of a take from the microphone alone, Handy SHALL ask every player that Windows lists as playing and able to pause to pause, once. It SHALL ask nothing of a player for a take that records the computer's sound, for a start that failed, of a player that is not playing, or of a calling app or Phone Link. It SHALL NOT send a media key or mute anything to control music.

#### Scenario: Push-to-talk and ordinary dictation use the same rule

<!-- rule: MUS-005 -->

- **WHEN** a take from the microphone alone starts, by holding push-to-talk or by a toggle shortcut, while a player is playing
- **THEN** Handy asks that player to pause once, after the recorder accepted the start, and the take does not wait for the player's answer.
- **NEVER** The first words are cut off or held back to hide the time the player needs to pause.

#### Scenario: A start is rejected

<!-- rule: MUS-006 -->

- **WHEN** the microphone cannot be opened, or a take shortcut is pressed while Handy is still busy with the last take
- **THEN** no player is asked to pause.
- **NEVER** An open or warm microphone, a file transcription or a rejected start pauses music.

#### Scenario: The player was paused before recording

<!-- rule: MUS-007 -->

- **WHEN** a player is already paused or stopped when the take starts
- **THEN** Handy asks nothing of it, at the start and at the end of the take.
- **NEVER** Stopping the recording starts music the user had paused.

#### Scenario: A player Windows cannot control keeps playing

<!-- rule: MUS-008 -->

- **WHEN** the program that plays is not listed by Windows as a media session, or its session does not allow Pause (for example VLC 3)
- **THEN** it keeps playing and the take is recorded, transcribed and delivered as usual.
- **NEVER** Handy sends a media key, mutes the PC or a program, or changes the volume of a program it could not pause.

#### Scenario: The take pauses and changes its sound source

<!-- rule: MUS-009 -->

- **WHEN** Handy paused a player, the take is paused for ten minutes, resumed, and its source is changed from Microphone to Microphone + system audio
- **THEN** the player stays paused until the recording has ended, and Handy asks nothing of it meanwhile.
- **NEVER** The music continues while the take is paused, or a player is asked to pause a second time in the same take.

#### Scenario: A take that records the computer's sound pauses nothing

<!-- rule: MUS-021 -->

- **WHEN** a take starts with System audio or Microphone + system audio as its sound source while a player is playing
- **THEN** no player is asked to pause, so what is playing is recorded.
- **NEVER** The sound the user wants to record is paused away.

#### Scenario: Calling apps and Phone Link are left alone

<!-- rule: MUS-023 -->

- **WHEN** Windows lists a playing session of Teams, Zoom, Skype, Webex, Slack, Discord, WhatsApp, Telegram, Signal or Phone Link
- **THEN** that session is not asked to pause.
- **NEVER** A session of one of these apps is asked to pause or to play.

### Requirement: Music that Handy paused continues after the recording

Handy SHALL ask a player to continue only if Handy paused it for this take and it is still paused, and SHALL do so 1 second after the recorder has stopped or the take was discarded, unless a new take has started by then. It SHALL NOT wait for the transcription or the delivery. It SHALL ask nothing of a player that the user started, stopped or closed meanwhile, and SHALL start no player when Handy closes or starts.

#### Scenario: A long transcription follows a short take

<!-- rule: MUS-010 -->

- **WHEN** the recorder has stopped and transcribing the take needs 20 seconds
- **THEN** the paused player is asked to continue 1 second after the recorder stopped, while the transcription still runs. A player that gives no answer then is asked again until 5 seconds after the recorder stopped.
- **NEVER** The music waits for the text, the paste, the unloading of the model or the History entry.

#### Scenario: A long or missing stop sound changes nothing

<!-- rule: MUS-011 -->

- **WHEN** the stop sound lasts 3 seconds, or cannot be played
- **THEN** the paused player is still asked to continue 1 second after the recorder stopped.
- **NEVER** A player is asked to continue while the take is still being recorded.

#### Scenario: A discarded take gives the music back

<!-- rule: MUS-012 -->

- **WHEN** Cancel is used with "Discard recording" during a take that paused a player
- **THEN** the player is asked to continue 1 second after the Cancel; by then the recorder, which looks for Cancel at least every 100 ms, has thrown the take away.
- **NEVER** The music stays paused because the take left no recording.

#### Scenario: Finish silently, and Cancel again during processing

<!-- rule: MUS-013 -->

- **WHEN** a take that paused a player is finished silently by Cancel, and Cancel is used again while the take is processed
- **THEN** the player is asked to continue once, 1 second after the recorder stopped.
- **NEVER** A later Cancel asks a player to play a second time.

#### Scenario: The user takes control

<!-- rule: MUS-014 -->

- **WHEN** during the take the user starts the paused player again, stops it or closes it
- **THEN** Handy asks nothing more of that player when the take ends.
- **NEVER** Handy pauses that player again in the same take, or starts a player that is no longer paused.

#### Scenario: A player answers late or not at all

<!-- rule: MUS-015 -->

- **WHEN** a player does not confirm the pause within 1 second
- **THEN** it does not count as paused by Handy, and Handy asks nothing of it at the end of the take.
- **NEVER** A request without a confirmation in time is taken as a reason to ask for Play later.

#### Scenario: A second recording starts before the music is back

<!-- rule: MUS-019 -->

- **WHEN** a second take from the microphone alone starts 500 ms after the first one stopped, before its player was asked to continue, or so soon after it was asked that it does not play yet
- **THEN** the player stays paused through the second take and is asked to continue 1 second after that take has stopped.
- **NEVER** Music plays into the second recording, or the player is asked to pause twice.

#### Scenario: Handy closes or crashes while music is paused

<!-- rule: MUS-020 -->

- **WHEN** Handy is quit, updated or crashes while a player is paused for a take
- **THEN** the player stays paused until the user starts it again.
- **NEVER** Handy starts playback while it closes or at its next start.

### Requirement: A player with its own sound session comes back softly

Handy SHALL let a player it continues rise from silence to its former level within 1.5 seconds, using only the volume Windows keeps for that program, and only if exactly one sound session belongs to it and it is not a browser. Every other player SHALL continue at once at its own volume. Handy SHALL NOT change another program's volume or the volume of the PC, and SHALL put back a level it lowered, after a crash at its next start.

#### Scenario: A player returns to 60 percent

<!-- rule: MUS-016 -->

- **WHEN** a player that Handy paused stands at 60 percent in the Windows volume mixer and is continued
- **THEN** it starts silent, is at about 30 percent after 0.75 seconds and at exactly 60 percent after 1.5 seconds.
- **NEVER** It ends at another level than before, or the volume of the PC or of another program changes.

#### Scenario: The user changes the volume during the rise

<!-- rule: MUS-017 -->

- **WHEN** the user sets the player to 12 percent in the volume mixer halfway through the rise
- **THEN** Handy stops at once and the player stays at 12 percent.
- **NEVER** A later step writes over the level the user chose, or unmutes a player.

#### Scenario: The player does not start again

<!-- rule: MUS-018 -->

- **WHEN** Handy has lowered the player from 60 percent to silence and the player does not confirm Play
- **THEN** Handy puts 60 percent back at once and does not ask again.
- **NEVER** A player is left silent because it did not start.

#### Scenario: A browser or an unclear player continues at once

<!-- rule: MUS-026 -->

- **WHEN** the paused player is a browser, or none or more than one sound session of Windows belongs to it
- **THEN** it is asked to continue at its own volume and no volume is changed.
- **NEVER** A call in another tab or another program gets quieter because music comes back.

#### Scenario: A new take starts during the rise

<!-- rule: MUS-028 -->

- **WHEN** a take from the microphone alone starts while a player is still rising to 60 percent
- **THEN** the rise ends, the player is paused, its level is put back to 60 percent, and after that take it rises to 60 percent again.
- **NEVER** The level reached halfway is taken for the former level.

#### Scenario: Handy ends during the rise

<!-- rule: MUS-027 -->

- **WHEN** Handy crashed or was closed while a player was rising to 60 percent, and is started again
- **THEN** Handy sets that program back to 60 percent if it still stands at the level Handy wrote last; a program that is not running yet is tried again at the next takes that pause music.
- **NEVER** Handy starts music at its start, or writes over a level that was changed meanwhile.

### Requirement: Controlling music never costs the take

Handy SHALL control players beside the recording. A missing, slow or failing media service of Windows SHALL NOT delay, shorten or end a take, and SHALL NOT change its text or its delivery. Handy SHALL NOT read the title of what is playing. It SHALL keep nothing about it but how many players it paused and continued, and during a rise the level to put back.

#### Scenario: Windows gives no answer

<!-- rule: MUS-024 -->

- **WHEN** the media service of Windows does not answer for 10 seconds while a take starts and stops
- **THEN** the take is recorded, transcribed and delivered as with the switch off, and the log says that players could not be reached.
- **NEVER** The start of the recording, the stop sound or the text waits for a player.

#### Scenario: Nothing about the music is kept

<!-- rule: MUS-025 -->

- **WHEN** players were paused and continued for a take
- **THEN** the log holds only how many players were paused and how many were asked to continue.
- **NEVER** A title, an artist or a web address is read, or the name of a playing program is written to the log, to History or to the settings. The file that puts a level back after a crash holds the program name and the level, and is deleted when the rise has ended.
