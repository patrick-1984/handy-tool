# audio-capture

## Purpose

How Handy gets the sound of a take: from the microphone, from the computer's sound or from both, with the microphone open only as long as the user allows. It covers the choice and change of devices, warm-up, muting, speech detection and the input level. Starting and stopping takes belongs to take-lifecycle, writing the sound to files to recording-durability, and turning it into text to take-transcription.

## Requirements

### Requirement: A take holds the speech between its start and its stop

Once the microphone delivers sound, a take SHALL hold the speech its detector recognises between the start and the stop of the recording. Handy SHALL throw away sound it held back from before the start, SHALL still use sound captured just before the stop, and SHALL NOT carry sound from one take into the next.

#### Scenario: An always-on microphone does not add earlier sound to a take

<!-- rule: T-176 -->

- **WHEN** a take starts with an always-on microphone
- **THEN** Sound Handy held back from before the start is thrown away; at most the short block the sound device is just handing over at that moment can come in.
- **NEVER** Seconds of sound from before the start are transcribed.

#### Scenario: Sound captured just before the stop still goes into the take

<!-- rule: T-180 -->

- **WHEN** a take that is not paused is stopped
- **THEN** Audio already captured but not yet processed still goes through the speech detector and into the take.
- **NEVER** Audio that was already waiting at the stop is thrown away.

#### Scenario: A live take ends its recording before it waits for the text

<!-- rule: T-079 -->

- **WHEN** a live take stops while a preview is still being read
- **THEN** The recording is stopped first, then the wait begins; an always-on microphone, or one kept open after takes, stays open but is no longer recorded.
- **NEVER** Speech said during that wait ends up in the take.

#### Scenario: Older system audio is thrown away when a take starts

<!-- rule: T-177 -->

- **WHEN** a take with system audio starts
- **THEN** System audio buffered before the press is thrown away.
- **NEVER** Up to 2 s of earlier system sound is in the take.

#### Scenario: The last incomplete piece of sound is used

<!-- rule: T-288 -->

- **WHEN** a take stops with a partial frame
- **THEN** It is filled with silence and used.
- **NEVER** The incomplete piece is dropped.

#### Scenario: A very short take is filled up with silence

<!-- rule: T-259 -->

- **WHEN** a take holds some sound, but less than 1 s
- **THEN** It is padded with silence to 1.25 s; a take without any sound stays empty.
- **NEVER** Very short words are refused by Whisper.

#### Scenario: A stop that belongs to another take does not end the running one

<!-- rule: T-258 -->

- **WHEN** stop is asked for with another id than the one that started the take
- **THEN** The recorder keeps recording and nothing is returned.

#### Scenario: The sound is handed over only when the file is complete

<!-- rule: Z8-039 -->

- **WHEN** a take is stopped
- **THEN** The caller gets the audio only when the last file piece is closed and the pieces are joined, however long that takes.
- **NEVER** The audio is handed over while the file is still being written.

#### Scenario: Rejected sound and speech level are forgotten between takes

<!-- rule: T-188 -->

- **WHEN** a take ends or a new one starts
- **THEN** Rejected audio and speech level are forgotten.
- **NEVER** The tail of one take lands in the next.

#### Scenario: A cancelled take leaves no system audio behind

<!-- rule: T-195 -->

- **WHEN** a take is cancelled and thrown away
- **THEN** Buffered system audio is thrown away.
- **NEVER** It is heard at the start of the next take.

#### Scenario: The next take never begins with the end of the last one

<!-- rule: K3-214 -->

- **WHEN** A take was stopped
- **THEN** Its last incomplete piece was handed out and nothing waits to be converted any more; what the filter still remembers is cleared when the next take starts.
- **NEVER** The next take begins with the end of the last one.

#### Scenario: Sound waiting in the converter from before the press is thrown away

<!-- rule: Z2-240 -->

- **WHEN** a take starts with a microphone that is always open
- **THEN** Sound still waiting to be converted, a few hundredths of a second from before the press, is thrown away.
- **NEVER** The take begins with a word spoken before the press.

#### Scenario: The converter starts each take without sound from the last one

<!-- rule: Z2-241 -->

- **WHEN** a take starts
- **THEN** Sound that the converter still held from before is cleared.
- **NEVER** A trace of the last take at the start of the new one.

### Requirement: Speech detection keeps whole words

Handy SHALL keep the speech of a take and leave out longer silence. It keeps some sound before and after each stretch of speech, so that beginnings and endings of words survive, and it keeps the sound when the detector fails during a take.

#### Scenario: The first syllable is kept, although speech is recognised a moment later

<!-- rule: T-238 -->

- **WHEN** voice begins
- **THEN** It counts as speech after 2 voiced frames in a row, and the frames before it are added.
- **NEVER** The first syllable is cut.

#### Scenario: The sound after the last voiced moment is kept for 450 ms

<!-- rule: T-240 -->

- **WHEN** voice stops
- **THEN** The next 15 frames (450 ms) are still kept.
- **NEVER** Word endings are cut.

#### Scenario: Up to 450 ms before and 450 ms after speech are kept

<!-- rule: T-244 -->

- **WHEN** the speech detector is set up
- **THEN** Up to 450 ms before speech was recognised and 450 ms after it are kept; 2 voiced frames in a row, 60 ms, start it.

#### Scenario: A quick new start of speech does not repeat sound

<!-- rule: T-239 -->

- **WHEN** speech starts again within 450 ms after it ended
- **THEN** Every piece of sound is in the take exactly once; frames that were already kept are not added a second time.
- **NEVER** A syllable or a word is heard and written twice.

#### Scenario: A word that had just begun at the stop is added

<!-- rule: T-242 -->

- **WHEN** a take stops while the speech detector still holds back the start of a word it was not sure about
- **THEN** The voiced sound held back is handed out once and added to the end of the take; when nothing is held back, nothing is added.
- **NEVER** The last short word is missing.

#### Scenario: A frame counts as voice above a probability of 0.3

<!-- rule: T-245 -->

- **WHEN** the speech detector is set up
- **THEN** A frame is voice above probability 0.3.

#### Scenario: The end of speech is reported exactly once

<!-- rule: T-241 -->

- **WHEN** the 450 ms after the last voice are over
- **THEN** 'speech ended' is reported for exactly one frame; the cut of a piece from 20 s on, the cut between file pieces and the live preview depend on it.

#### Scenario: A failing detector never costs speech

<!-- rule: T-211 -->

- **WHEN** the speech detector fails on a frame
- **THEN** The frame is kept as speech.
- **NEVER** Speech is lost because the detector failed.

#### Scenario: Without a usable detector file no take starts

<!-- rule: Z6-106 -->

- **WHEN** the file of the speech detector is missing or damaged
- **THEN** The take does not start and the reason is in the log.
- **NEVER** The take is recorded without speech detection, or Handy ends.

#### Scenario: A recorder that was built without a detector keeps all sound

<!-- rule: T-212 -->

- **WHEN** no speech detector is loaded
- **THEN** All audio is kept.

#### Scenario: The detector accepts only frames of 30 ms

<!-- rule: T-243 -->

- **WHEN** the detector gets a frame that is not 30 ms
- **THEN** It refuses it with an error.

#### Scenario: A detector limit outside 0 to 1 is refused

<!-- rule: Z5-331 -->

- **WHEN** the speech detector is started with a limit outside 0 to 1
- **THEN** It is refused with that reason.
- **NEVER** Everything, or nothing, counts as speech.

#### Scenario: The detector is loaded once and then kept

<!-- rule: Z6-107 -->

- **WHEN** the microphone opens for the first time
- **THEN** The recorder and the speech detector are made once and then kept.
- **NEVER** The detector is loaded for each take.

### Requirement: Last words the detector rejected are rescued at the stop

When a take that is not paused stops, Handy SHALL look once more at up to the last 3 seconds of sound the detector rejected after the last kept word, and SHALL keep all of it when it holds at least 250 ms of continuous sound about as loud as the speech of this take. Silence, short clicks or room noise well below the voice alone add nothing.

#### Scenario: Rejected last words are kept when they sound like speech

<!-- rule: T-183 -->

- **WHEN** the speech detector had rejected the last words when the stop came, in a take that is not paused
- **THEN** Up to 3 s of them are kept if they hold at least 250 ms of continuous sound at speech level.
- **NEVER** At least 250 ms of continuous sound at speech level just before the stop is lost because the detector rejected it.

#### Scenario: At most the newest 3 s can be rescued

<!-- rule: T-185 -->

- **WHEN** the speech detector rejected more than 3 s in a row before the stop
- **THEN** Only the newest 3 s after the last kept frame can still be rescued; older sound is dropped in steps of 30 ms.
- **NEVER** The newest words are dropped instead, or memory grows during a long silence.

#### Scenario: Silence, short clicks and quieter room noise at the end are left out

<!-- rule: T-184 -->

- **WHEN** a take ends in silence, in clicks shorter than 250 ms, or in room noise more than 15 dB quieter than the speech of the take
- **THEN** Nothing is added at the end.

#### Scenario: Short clicks do not add up to speech

<!-- rule: Z8-058 -->

- **WHEN** the end of a take is checked for speech the detector rejected
- **THEN** Only frames in a row at or above the sound level count together; one frame below it starts the count again and the longest run decides.
- **NEVER** Many short clicks add up to speech.

#### Scenario: What counts as sound depends on how loud this take was spoken

<!-- rule: T-186 -->

- **WHEN** the rescue decides what counts as sound
- **THEN** Within 15 dB of this take's own speech level and never below -50 dBFS; -40 dBFS when no speech was heard.
- **NEVER** A level learnt from gaps between words blocks the rescue.

#### Scenario: The speech level is learnt only from clear speech

<!-- rule: T-187 -->

- **WHEN** the take's speech level is learnt
- **THEN** Only frames the detector is confident about count (probability 0.5 and up).

#### Scenario: Loudness is measured as average power, not as a peak

<!-- rule: Z8-060 -->

- **WHEN** the level of a frame is measured
- **THEN** It is the average power of the frame in dBFS (a full-scale constant signal is 0), not its peak.
- **NEVER** One click makes a silent frame loud.

#### Scenario: Full silence has a fixed level of -120 dBFS

<!-- rule: Z8-059 -->

- **WHEN** the level of an empty or fully silent piece of audio is needed
- **THEN** It is -120 dBFS.
- **NEVER** Minus infinity or a division by zero that breaks the bars, the too-quiet hint and the end rescue.

#### Scenario: The log tells for every stop whether the end was kept

<!-- rule: T-189 -->

- **WHEN** any take stops
- **THEN** One log line says whether the rejected tail was kept, with run length, speech level and highest probability.

### Requirement: A take without a usable microphone does not start and says why

When Handy learns at the start that the microphone cannot be used, the take SHALL not start, and the pill tells whether there is no microphone, whether it is blocked, or whether another error came up. The next take tries again.

#### Scenario: The pill names one of three microphone problems

<!-- rule: Z6-131 -->

- **WHEN** a take cannot start because of the microphone
- **THEN** The pill says "No microphone", "Microphone blocked" or "Microphone error"; when the cause is something else, for example system audio, the log holds the reason.

#### Scenario: Missing, blocked and broken stay three different reasons

<!-- rule: Z6-114 -->

- **WHEN** the microphone cannot be opened
- **THEN** Three reasons are told apart: no input device, blocked by the Windows privacy settings, and any other failure with the reason the system gave.
- **NEVER** One general message covers all of them.

#### Scenario: A blocked microphone is recognised in every display language

<!-- rule: T-214 -->

- **WHEN** Windows refuses the microphone, in any display language
- **THEN** It is recognised as 'blocked' by its code, not by its text.

#### Scenario: A PC without any microphone is reported as such

<!-- rule: Z8-027 -->

- **WHEN** the chosen microphone is not there, or none is chosen, and the system has no default input
- **THEN** The start fails with the kind "not found", which the pill shows as no microphone.
- **NEVER** An unnamed error or a recording of nothing.

#### Scenario: The reason of the system is logged when the microphone cannot be opened

<!-- rule: Z8-031 -->

- **WHEN** the capture stream cannot be built
- **THEN** The reason of the system is logged and handed to the caller, which fails the take.
- **NEVER** A take that records silence.

#### Scenario: A microphone that opens but does not start fails the take

<!-- rule: Z8-034 -->

- **WHEN** the capture stream was built but does not start
- **THEN** The start of the take fails with that reason and the recorder is marked faulted.
- **NEVER** A take that says it records and holds nothing.

#### Scenario: A device without a usable format fails the take, not the app

<!-- rule: Z8-030 -->

- **WHEN** the chosen device offers no format to record in
- **THEN** The start fails with the reason and the recorder is marked faulted, so the next take tries again.
- **NEVER** The whole app dies without a message, or every later take is empty.

#### Scenario: An unknown sample format fails the start with a clear reason

<!-- rule: Z8-046 -->

- **WHEN** a device delivers another sample format
- **THEN** The start fails with "unsupported sample format ...".
- **NEVER** The app crashes without a message.

#### Scenario: A recording thread that ends early counts as a failed start

<!-- rule: Z8-036 -->

- **WHEN** the recording thread ends before it reported anything
- **THEN** The start fails with a message.
- **NEVER** The start counts as success.

#### Scenario: After a failed start no take is active

<!-- rule: T-266 -->

- **WHEN** starting the recorder fails
- **THEN** No take is active and the start is reported as failed, with the reason when it lies with the microphone.

#### Scenario: A failed start leaves the recorder closed for a fresh try

<!-- rule: Z8-037 -->

- **WHEN** the start of the stream failed
- **THEN** The recorder stays closed (no device, no thread kept), so the next start opens it anew.
- **NEVER** A half-open recorder that answers "already open".

#### Scenario: A closed recorder refuses to start a take

<!-- rule: T-235 -->

- **WHEN** a take starts while the recorder is closed
- **THEN** The start fails with an error.
- **NEVER** A take without sound is shown as recording.

#### Scenario: Stopping a closed recorder answers at once with an error

<!-- rule: Z8-038 -->

- **WHEN** a take is stopped while the recorder is closed
- **THEN** It returns the error "recorder is not open" at once.
- **NEVER** The calling thread waits for ever.

### Requirement: Handy records from the chosen microphone, or from the system's default

Handy SHALL record from the microphone the user chose, and from the default microphone of the system when none was chosen or the chosen one is not connected. The list of microphones is current when it is opened and always offers Default.

#### Scenario: The system's default microphone steps in when the chosen one is not there

<!-- rule: Z6-108 -->

- **WHEN** no microphone is chosen, or the chosen one is not connected
- **THEN** The default input device of the system is used.
- **NEVER** The take fails because a chosen microphone is unplugged.

#### Scenario: Default is stored without a device name

<!-- rule: Z1-125 -->

- **WHEN** "Default" is chosen as microphone
- **THEN** No device name is stored, so Handy follows the system default when that changes.
- **NEVER** The present default device is stored by name.

#### Scenario: An open microphone moves to the new choice at once

<!-- rule: Z6-137 -->

- **WHEN** another microphone is chosen with no take running
- **THEN** An open stream is closed and opened again with the new microphone at once; a closed one stays closed.

#### Scenario: A choice is kept even if the microphone cannot be opened now

<!-- rule: Z1-126 -->

- **WHEN** A microphone is chosen and it cannot be opened now
- **THEN** The choice is stored first and stays; the change is answered with an error, and the next take tries this microphone again.

#### Scenario: Default is shown when nothing was chosen

<!-- rule: K2-150 -->

- **WHEN** no microphone was chosen yet, or the stored word is "default"
- **THEN** The list shows Default as chosen, the microphone the system uses.
- **NEVER** An empty choice looks as if no microphone is used.

#### Scenario: One press brings back the default microphone

<!-- rule: K2-151 -->

- **WHEN** the arrow beside the microphone is pressed
- **THEN** The default microphone of the system is chosen again.
- **NEVER** A microphone that is no longer there stays chosen.

#### Scenario: A missing choice is reported as "default"

<!-- rule: Z1-129 -->

- **WHEN** No microphone was ever chosen
- **THEN** The answer is "default".
- **NEVER** An empty name.

#### Scenario: A microphone that was just plugged in appears in the list

<!-- rule: X-025 -->

- **WHEN** a microphone was plugged in and the microphone list is opened
- **THEN** The list is read again and shows it.
- **NEVER** A restart is needed to see a new microphone.

#### Scenario: Default is offered even when the list cannot be read

<!-- rule: G-083 -->

- **WHEN** the microphone list cannot be read
- **THEN** Default is still offered.
- **NEVER** An empty microphone list.

#### Scenario: The list shows every input in the order of the system

<!-- rule: Z7-183 -->

- **WHEN** the list of microphones is asked for
- **THEN** Every input of the system is listed in its order with a number that is only good for this list.

#### Scenario: A device without a name does not empty the list

<!-- rule: Z7-184 -->

- **WHEN** a microphone does not tell its name
- **THEN** It is listed as 'Unknown' and the others stay in the list.
- **NEVER** One broken device empties the whole list.

#### Scenario: The device lists are read when the setup ends or Handy starts

<!-- rule: K4-101 -->

- **WHEN** The first-start setup ends, or the app starts with the setup done
- **THEN** The lists of microphones and playback devices are read, so the pages have them without a wait.

#### Scenario: Microphones on Linux are listed through ALSA

<!-- rule: P-353 -->

- **WHEN** Microphones are listed on Linux
- **THEN** ALSA is used.
- **NEVER** The list depends on a sound server that is not there.

### Requirement: The microphone is open only as long as the user allows

The microphone SHALL be open only for a take, unless the user keeps it ready for some minutes after a take or switches the always-on microphone on. While it is closed, changing its settings or those of the sound source does not open it; only switching Always-On Microphone on does.

#### Scenario: A new installation opens the microphone only for a take

<!-- rule: D-344 -->

- **WHEN** Handy is newly installed
- **THEN** The microphone is open only during a take.

#### Scenario: By default the microphone closes right after a take

<!-- rule: H6-087 -->

- **WHEN** Handy is newly installed
- **THEN** The microphone closes right after a take, and the wait for its warm-up is on.

#### Scenario: With "Keep microphone ready" off, the microphone closes with the take

<!-- rule: T-264 -->

- **WHEN** "Keep microphone ready" is Off and the microphone is not always on
- **THEN** The microphone closes right after the take.
- **NEVER** The microphone stays open.

#### Scenario: The microphone stays ready for the chosen minutes, then closes

<!-- rule: E-003 -->

- **WHEN** A take has ended and "Keep microphone ready" is set to a number of minutes
- **THEN** The microphone stays open for that many minutes, then closes if no take runs and no newer take has renewed the time.
- **NEVER** It closes after seconds, or under a running take.

#### Scenario: Switching "Keep microphone ready" off closes an idle microphone at once

<!-- rule: Z1-121 -->

- **WHEN** "Keep microphone ready" is set to Off
- **THEN** A wait that still runs is cancelled and an idle microphone closes at once; during a take, or while the microphone is always on, it stays open.
- **NEVER** The microphone stays open for the rest of the old time, or a running take is cut.

#### Scenario: A new number of minutes counts from the next take

<!-- rule: Z1-122 -->

- **WHEN** "Keep microphone ready" is changed from one number of minutes to another
- **THEN** The new time counts from the next take; a wait that already runs keeps its old time.

#### Scenario: Off, 1, 5 and 15 minutes can be chosen

<!-- rule: H6-088 -->

- **WHEN** "Keep microphone ready" is opened
- **THEN** Off, 1, 5 and 15 minutes are offered; the setting is hidden while the microphone is always on.

#### Scenario: The setting shows Off until it is changed

<!-- rule: K3-226 -->

- **WHEN** "Keep microphone ready" was never set
- **THEN** Off is shown; another choice is saved as a number of minutes.
- **NEVER** The microphone stays open although the page says Off.

#### Scenario: Changing a sound setting does not open a closed microphone

<!-- rule: Z6-123 -->

- **WHEN** a sound setting is changed and the microphone is closed in on-demand mode
- **THEN** It stays closed.
- **NEVER** The microphone light goes on because a setting was changed.

#### Scenario: A cancelled take is thrown away and lets go of the microphone

<!-- rule: T-260 -->

- **WHEN** a take is cancelled and thrown away
- **THEN** Its sound and its file pieces are deleted, and the microphone closes, unless it is always on or kept ready for some minutes.

#### Scenario: The recorder stops before its device is closed

<!-- rule: Z6-119 -->

- **WHEN** the stream is closed while the recorder still records
- **THEN** The recorder is stopped before the device is closed.

#### Scenario: Closing a microphone that is not open does nothing

<!-- rule: Z6-117 -->

- **WHEN** the microphone is to be closed and is not open
- **THEN** Nothing happens.

#### Scenario: After closing, no sound source counts as open

<!-- rule: Z6-120 -->

- **WHEN** the stream was closed
- **THEN** No source counts as open and nothing is left to reopen.

### Requirement: The always-on microphone is a choice the user has to make

The microphone SHALL stay open all the time only after the user switched Always-On Microphone on. A microphone that is missing or blocked when Handy starts does not stop Handy from starting, and each take tries it again.

#### Scenario: The always-on microphone is off until it is switched on

<!-- rule: K1-149 -->

- **WHEN** The always-on microphone was never switched on
- **THEN** Its switch on the Debug page is off, and the microphone is open only for takes and for the minutes set under "Keep microphone ready".
- **NEVER** The microphone listens without the user having asked for it.

#### Scenario: The switch is on the Debug page, which only debug mode shows

<!-- rule: K6-021 -->

- **WHEN** the switch Always-On Microphone on the Debug page is changed
- **THEN** The setting always_on_microphone follows it; the row is only on the Debug page, which is in the sidebar only while debug mode is on.
- **NEVER** The switch is offered while debug mode is off.

#### Scenario: Without debug mode the switch is hidden, but the choice stays in effect

<!-- rule: G-482 -->

- **WHEN** debug mode is off
- **THEN** The always-on microphone setting is found nowhere, but a stored choice stays in effect.

#### Scenario: Switching the mode without a take works at once

<!-- rule: Z6-129 -->

- **WHEN** "Always-on microphone" is switched on or off while no take runs
- **THEN** Switched on, the microphone opens at once and stays open; switched off, it closes at once; no restart is needed.
- **NEVER** The microphone stays open although the switch is off.

#### Scenario: The mode is not saved when the microphone cannot be opened

<!-- rule: Z1-117 -->

- **WHEN** Always-On Microphone is switched on and the microphone cannot be opened
- **THEN** The change is refused with an error; the microphone stays on demand and the stored setting stays off.
- **NEVER** The setting is saved and fails again at every start.

#### Scenario: A microphone that is missing at the start is tried again with each take

<!-- rule: T-267 -->

- **WHEN** the always-on microphone cannot be opened when Handy starts
- **THEN** Handy starts all the same, and each take tries to open the microphone again.
- **NEVER** Handy does not start, or every take fails until a restart.

### Requirement: The microphone can be changed during a take

A microphone chosen during a take SHALL take over only when it delivers audio data. Until then, and when it cannot be used, Handy SHALL go on with the old microphone as long as that one gives sound, and the pill, when it is shown, SHALL name the new choice as used now or from the next take. A take that records system audio alone keeps its source.

#### Scenario: The take holds the old microphone up to the change, then the new one

<!-- rule: T-231 -->

- **WHEN** the microphone is changed during a take and the new one takes over
- **THEN** The take holds the speech the old one delivered up to the change, then that of the new one; what the new one heard before the change is left out.
- **NEVER** The take is cut in two or loses the part before.

#### Scenario: The new microphone takes over only after its first sound

<!-- rule: Z8-024 -->

- **WHEN** a microphone is chosen during a take
- **THEN** The new one is opened beside the old one and takes over only after its first audio arrived.
- **NEVER** A gap in the take while the new device starts.

#### Scenario: Words spoken during the change are in the take once

<!-- rule: H2-098 -->

- **WHEN** the microphone is changed during a take
- **THEN** Sound the new one caught while it was being opened is left out, as the old one recorded that time.
- **NEVER** The same words are in the take twice.

#### Scenario: The old microphone goes on when the new one fails at the start

<!-- rule: T-232 -->

- **WHEN** the new microphone fails as it starts, gives no sound within 3 s, or the change was given up after 5 s
- **THEN** The old microphone goes on recording as long as it still gives sound.
- **NEVER** The failed change ends or silences the old microphone.

#### Scenario: A microphone that cannot be used now counts from the next take

<!-- rule: X-019 -->

- **WHEN** another microphone is chosen during a take and cannot be switched in
- **THEN** The take goes on with the old microphone, the next take uses the new one, and the answer says so.
- **NEVER** The take stops or loses what was said.

#### Scenario: The pill names the microphone that really records

<!-- rule: Z1-128 -->

- **WHEN** The microphone could not be switched in the running take
- **THEN** The pill says that the new microphone counts from the next take; if it was switched, the pill names the device that really records.
- **NEVER** The pill names a microphone that does not record.

#### Scenario: The pill names the new microphone only while a take runs

<!-- rule: Z1-127 -->

- **WHEN** A microphone is chosen while a take runs
- **THEN** The pill names a microphone; without a take nothing is shown.

#### Scenario: Choosing a microphone that is not connected switches to the system's default

<!-- rule: K2-145 -->

- **WHEN** a microphone that is not connected is chosen during a take
- **THEN** The default microphone of the system takes over the rest of the take; with no microphone at all the take stays as it is and the change counts from the next one.
- **NEVER** The take ends without the user having stopped it.

#### Scenario: A take of system audio alone is left as it is

<!-- rule: K2-144 -->

- **WHEN** another microphone is chosen while a take that began on system audio alone runs
- **THEN** The take goes on untouched; the new microphone is used from the next take that needs one, and the answer says "next take".
- **NEVER** The take gets the sound of a microphone the user left out.

#### Scenario: A new microphone that sends nothing for 3 s is refused

<!-- rule: H2-097 -->

- **WHEN** a microphone chosen during a take opens but gives no sound data for 3 s
- **THEN** The change is refused with this reason and the old one goes on.
- **NEVER** A working microphone is replaced by a dead one.

#### Scenario: A new microphone that is in use or blocked is refused with the reason

<!-- rule: Z8-021 -->

- **WHEN** a microphone chosen during a take cannot be opened (in use, blocked)
- **THEN** The switch fails with the reason of the device; the old microphone goes on recording.
- **NEVER** A take without a microphone.

#### Scenario: A new microphone without a usable format is refused

<!-- rule: Z8-020 -->

- **WHEN** a microphone is chosen during a take and offers no usable format
- **THEN** The switch fails with that reason and the take goes on with the old microphone.
- **NEVER** The take ends or loses audio.

#### Scenario: A new microphone that opens but does not start is closed again

<!-- rule: Z8-022 -->

- **WHEN** a microphone chosen during a take opens but does not start
- **THEN** The switch fails and the new stream is closed.

#### Scenario: A change that takes longer than 5 s is given up for good

<!-- rule: T-233 -->

- **WHEN** the recorder does not answer a microphone change
- **THEN** It is given up after 5 s and can no longer happen later.

#### Scenario: A microphone that opens slowly joins the take that runs by then

<!-- rule: T-272 -->

- **WHEN** a new microphone takes long to open and the take changes meanwhile
- **THEN** The take that runs then gets it.

#### Scenario: Unplugging the old microphone after the change does no harm

<!-- rule: H2-101 -->

- **WHEN** the old microphone reports an error after the change (it was unplugged)
- **THEN** It does not count against the new one.
- **NEVER** The running take ends because of a device it no longer uses.

#### Scenario: A change during a take shows no "Starting mic" and stores no warm-up

<!-- rule: H2-099 -->

- **WHEN** the microphone was changed during a take
- **THEN** No "Starting mic" is shown and no warm-up time is stored for it.

#### Scenario: A microphone chosen during a long pause stays released until Resume

<!-- rule: H2-100 -->

- **WHEN** the microphone is changed while a long pause has released it
- **THEN** The new one is released too, until Resume.
- **NEVER** The sign for an open microphone comes on during the pause.

#### Scenario: A long pause releases the microphone now in use

<!-- rule: Z8-004 -->

- **WHEN** a take whose microphone was changed during the take stays paused long enough to release the microphone
- **THEN** The microphone now in use is the one released, through its own thread.
- **NEVER** The old microphone is addressed and the new one stays open.

#### Scenario: Resume starts the microphone now in use

<!-- rule: Z8-005 -->

- **WHEN** a take whose microphone was changed during the take is resumed after the microphone was released
- **THEN** The microphone now in use starts again; a failure is passed on as text and logged.
- **NEVER** Silence for the rest of the take.

#### Scenario: A microphone that is no longer needed is really closed

<!-- rule: Z8-003 -->

- **WHEN** a microphone switched in during a take is let go (take over, another switch, app closing)
- **THEN** Its stream is closed completely, on the thread that opened it, before Handy goes on.
- **NEVER** A microphone nobody uses stays open and its sign stays on.

#### Scenario: Changes of microphone and source are made one after the other

<!-- rule: Z1-124 -->

- **WHEN** Microphone and sound source are changed at nearly the same time (settings, pill menu, shortcut)
- **THEN** One change is finished before the next starts.
- **NEVER** A take on a mix of old and new devices.

### Requirement: Pausing and taking words back leave the rest of the take intact

Handy SHALL NOT record while a take is paused, and SHALL throw away sound it held back from the pause when the take is resumed or stopped. Resuming continues the same take. Taking back the last words changes only the running take they belong to and keeps what was said after them.

#### Scenario: Stopping a paused take adds nothing from the pause

<!-- rule: T-179 -->

- **WHEN** a paused take is stopped
- **THEN** Audio queued during the pause is not added.
- **NEVER** Words said while paused are transcribed.

#### Scenario: Resuming starts afresh, without sound from the pause

<!-- rule: T-192 -->

- **WHEN** a paused take is resumed
- **THEN** Sound held back from the pause is thrown away, the speech detector forgets the sound it had buffered, and the take goes on with the sound that arrives from then on.

#### Scenario: Pausing a live take keeps a word that had just begun

<!-- rule: T-190 -->

- **WHEN** a live take is paused while the start of a word is still held back
- **THEN** The start of that word is kept, and the preview treats the pause as the end of an utterance.

#### Scenario: A pause of 10 minutes releases the microphone until Resume

<!-- rule: T-193 -->

- **WHEN** a take stays paused for 10 minutes
- **THEN** The microphone is released and the system's microphone sign goes out; resume opens it again.

#### Scenario: Pause without a take does nothing

<!-- rule: T-261 -->

- **WHEN** pause is asked for without a take
- **THEN** Nothing happens.

#### Scenario: Sound recorded after the words taken back is kept

<!-- rule: T-196 -->

- **WHEN** an undo cut is made while recording goes on
- **THEN** Audio after the cut range is kept and the next snapshot reads from the cut.

#### Scenario: A cut that does not fit the take is limited or ignored

<!-- rule: T-197 -->

- **WHEN** an undo cut lies past the end or is empty
- **THEN** It is clamped or ignored.
- **NEVER** Handy crashes.

#### Scenario: Taking words back never touches a newer take

<!-- rule: T-262 -->

- **WHEN** an undo cut of an earlier take arrives during a new one
- **THEN** The new take is not cut.

### Requirement: A dead or outdated sound stream is replaced before the next take

Before each take Handy SHALL check whether the open sound streams still work and match the settings, and open them again if not. The user does not have to restart Handy after a device was unplugged or a setting was changed.

#### Scenario: An unplugged or failed microphone is opened again

<!-- rule: T-265 -->

- **WHEN** the open microphone was unplugged or failed since the last take
- **THEN** The next take closes the dead stream first and opens it again with the current settings.
- **NEVER** The take records silence, or a second stream is opened beside the dead one.

#### Scenario: A failure of system audio alone is noticed too

<!-- rule: H4-012 -->

- **WHEN** Only the system-audio device failed since the last take; the microphone is healthy
- **THEN** The open streams count as faulty and the next take opens both again.
- **NEVER** Later takes hold only the user's own voice while system audio is still shown as recorded.

#### Scenario: A microphone that fails late is opened again by the next take

<!-- rule: Z8-043 -->

- **WHEN** a microphone reports only after the 3 s wait that it could not start
- **THEN** It counts as broken too, so the next take opens it again.
- **NEVER** Every take stays empty until Handy is restarted.

#### Scenario: A reopened microphone starts without the old fault

<!-- rule: Z8-028 -->

- **WHEN** the microphone is opened again after a fault or a failed start
- **THEN** Both old fault marks of the microphone are cleared before the new stream starts.
- **NEVER** The new stream counts as broken from the start.

#### Scenario: A changed sound source is opened for the next take

<!-- rule: T-269 -->

- **WHEN** the sound source was changed since the stream opened
- **THEN** The next take opens the chosen sources.
- **NEVER** The take records the old source.

#### Scenario: Changed system-audio settings apply although the microphone was kept ready

<!-- rule: Z6-353 -->

- **WHEN** a take starts within the time the microphone is kept warm and the playback device, loudness or delay of system audio was changed during the last take
- **THEN** The streams are opened anew before the take.
- **NEVER** The take is made with the old values.

#### Scenario: Healthy streams with current settings are used again

<!-- rule: Z6-103 -->

- **WHEN** the open streams are healthy and were opened with the current settings
- **THEN** The next take uses them as they are.
- **NEVER** Each take opens the microphone anew.

#### Scenario: Opening an open microphone changes nothing

<!-- rule: Z8-026 -->

- **WHEN** the microphone is opened while it is already open
- **THEN** It counts as success and the open stream stays, also when another device was passed.
- **NEVER** Two streams on one recorder.

### Requirement: A slow sound device does not freeze Handy

At the start of a take Handy SHALL wait at most 3 seconds for the sound device to report that it is open, and a slow microphone then records as soon as its sound arrives. The windows and the pill stay usable while a microphone or sound source is changed during a take. A take SHALL be stoppable although its opened device sends no sound any more.

#### Scenario: Stop, Cancel and Pause work although no sound arrives any more

<!-- rule: T-175 -->

- **WHEN** the open microphone stream delivers no more sound
- **THEN** The recorder still looks for Stop, Cancel and Pause at least every 100 ms and carries them out without waiting for sound.
- **NEVER** Stopping waits for sound that never comes.

#### Scenario: A slow Bluetooth headset does not lose the take

<!-- rule: Z8-035 -->

- **WHEN** a microphone needs more than 3 s to start (a Bluetooth headset changing profile)
- **THEN** The take goes on and records as soon as the audio comes; only a warning is logged.
- **NEVER** The take is refused.

#### Scenario: Handy waits at most 3 s for a device to report ready

<!-- rule: T-234 -->

- **WHEN** a sound device does not report within 3 s that it is ready
- **THEN** Handy stops waiting for it: a microphone counts as started and records as soon as its sound comes, system audio counts as failed.
- **NEVER** The start hangs.

#### Scenario: System audio that hangs for 3 s fails the start

<!-- rule: Z8-014 -->

- **WHEN** the playback device hangs and system audio does not start within 3 s
- **THEN** The start fails with "system audio capture did not start within 3s", system audio counts as faulty, and the stuck thread is left to end by itself.
- **NEVER** Handy waits without an end for the stuck device while the recorder is locked.

#### Scenario: A new microphone that hangs is given up after 5 s

<!-- rule: Z8-025 -->

- **WHEN** the driver of a microphone chosen during a take hangs while opening
- **THEN** After 5 s in all the switch fails with "the microphone did not start"; the hanging thread is not waited for.
- **NEVER** Handy hangs with the take.

#### Scenario: Window and pill stay usable while a microphone opens

<!-- rule: Z1-123 -->

- **WHEN** Another microphone is chosen during a take and it needs seconds to open
- **THEN** The window and the pill stay usable meanwhile.
- **NEVER** The app freezes.

#### Scenario: Changing the sound source by shortcut does not block Handy

<!-- rule: K2-031 -->

- **WHEN** the sound source shortcut is pressed during a take
- **THEN** The change runs beside the app; windows and other shortcuts react while the devices are opened again.
- **NEVER** Handy stands still until the sound device answers.

#### Scenario: Throwing a take away does not wait for an answer

<!-- rule: Z8-040 -->

- **WHEN** the recorder is told to throw a take away
- **THEN** The order is queued and returns without waiting for an answer; with a closed recorder it is an error.

#### Scenario: Orders to a closed recorder come back as errors

<!-- rule: Z8-041 -->

- **WHEN** pause, resume, undo or a source change is asked of a recorder that is closed or whose thread ended
- **THEN** An error comes back.
- **NEVER** It counts as done although nothing took it.

#### Scenario: A switched-in microphone that does not answer is given up after 2 s

<!-- rule: Z8-002 -->

- **WHEN** a microphone switched in during a take is asked to pause or play and its thread does not answer
- **THEN** The request fails after 2 s with "the stream did not answer".
- **NEVER** The recording thread hangs, so Stop is never handled.

#### Scenario: A switched-in microphone that is closed answers at once

<!-- rule: Z8-001 -->

- **WHEN** a pause or play is asked of a switched-in microphone that is already closed
- **THEN** The answer is the error "stream closed" at once.
- **NEVER** A wait or a crash.

#### Scenario: Closing the recorder frees the devices in a fixed order

<!-- rule: Z8-044 -->

- **WHEN** the recorder is closed
- **THEN** System audio is ended first, then the recording thread is told to end and waited for; without a take or a second time it does no harm.
- **NEVER** The playback device stays held.

### Requirement: Handy waits for a cold microphone before it asks the user to speak

Some microphones deliver nothing or fade in after a cold start. With "Wait for the microphone to warm up" on, the pill SHALL show "Starting mic..." until sound arrives and for the time this microphone was measured to need, which is never more than 3 s.

#### Scenario: Pure silence from a sleeping microphone does not count as ready

<!-- rule: K5-068 -->

- **WHEN** a microphone that was asleep sends exact zeros first (up to a level of 0.00001, about -100 dBFS)
- **THEN** This counts as silence before the start: the pill keeps "Starting mic..." until the first real sample, but at most 3 s after the first data, and the time is not counted as warm-up.
- **NEVER** The pill asks the user to speak as soon as such a microphone sends its first zeros, and the first words are lost.

#### Scenario: The wait is the shortest of the measured cold starts plus 0.1 s

<!-- rule: K2-160 -->

- **WHEN** the wait for a microphone that needs time after a cold start is worked out
- **THEN** Five measured cold starts of this microphone are needed; the wait is the shortest of them plus 100 ms, none when one start had no delay, and never more than 3 s.
- **NEVER** One slow start makes every take wait, or the user speaks into a microphone that is not ready.

#### Scenario: Too few measured starts mean no wait

<!-- rule: D-050 -->

- **WHEN** A microphone has fewer cold starts measured than needed
- **THEN** No warm-up wait is used for it.
- **NEVER** A wait taken from too few or another microphone's measures.

#### Scenario: One start without a fade-in rules the wait out

<!-- rule: D-052 -->

- **WHEN** One measured cold start had no fade-in
- **THEN** No wait is used for that microphone.

#### Scenario: The wait belongs to exactly one microphone

<!-- rule: Z6-102 -->

- **WHEN** a microphone is opened cold
- **THEN** The wait is the one measured for this microphone, found by its name; without a readable name there is no wait.
- **NEVER** The wait of another microphone is used.

#### Scenario: A microphone that delivers within 250 ms counts as warm

<!-- rule: T-217 -->

- **WHEN** a stream opens and delivers audio within 250 ms
- **THEN** It counts as warm: no waiting sign and no measuring.

#### Scenario: The wait is on by default and its help lists the measured microphones

<!-- rule: K1-134 -->

- **WHEN** The wait for the microphone was never changed
- **THEN** It is on; its help has one line for each microphone measured so far, or says that none was measured yet.

#### Scenario: The help counts the measured starts until there are enough

<!-- rule: G-334 -->

- **WHEN** a microphone was measured in only a few takes
- **THEN** The note says how many of the needed takes are done, not a wait time.

#### Scenario: The help works the wait out in the same way as the recorder

<!-- rule: H4-015 -->

- **WHEN** A microphone was measured in enough cold starts
- **THEN** The note says "no fade-in - no wait" when one start had none, else the wait in seconds with one decimal, worked out in the same way as the recorder does.
- **NEVER** The note promises another wait than the one the pill makes.

#### Scenario: Help and recorder use the same numbers

<!-- rule: K1-133 -->

- **WHEN** The note about the warm-up of a microphone is shown
- **THEN** It uses the same numbers as the recorder: 5 measured cold starts are needed, the wait is the shortest of them plus 0.1 s, and never more than 3 s.
- **NEVER** The note names another wait than the pill makes.

#### Scenario: An always-on microphone needs no wait and offers none

<!-- rule: G-333 -->

- **WHEN** the microphone is always on
- **THEN** The wait for a quiet start is not offered.

#### Scenario: The common list of older versions is loaded but not used

<!-- rule: D-018 -->

- **WHEN** Settings from before the per-microphone table hold one common list
- **THEN** The old key loads without error and is not used to choose a wait.
- **NEVER** The old common list applied to a microphone.

### Requirement: The warm-up of each microphone is measured by itself

Handy SHALL measure how long each microphone needs after a cold start, from the sound of normal takes and under the name of this microphone. A start that cannot be judged is not stored.

#### Scenario: Warm-up lasts until the sound settles at the level of the room

<!-- rule: T-219 -->

- **WHEN** a microphone fades in after a cold start
- **THEN** The warm-up is the time from the first sound to the start of the first half second that stays at the level of the room.
- **NEVER** The pause before the first word counts as warm-up.

#### Scenario: A start with speech only is not used as a measurement

<!-- rule: T-218 -->

- **WHEN** the first 3 s after a cold start hold no room level
- **THEN** No warm-up time is stored.
- **NEVER** A guess makes the pill wait for nothing.

#### Scenario: The level is taken every 50 ms at any sample rate

<!-- rule: Z8-061 -->

- **WHEN** a cold microphone start is measured
- **THEN** One level is taken per 50 ms, at whatever sample rate the device has.
- **NEVER** A wrong warm-up time for 44.1 or 48 kHz devices.

#### Scenario: Sound pieces of any length are measured in even steps

<!-- rule: Z8-063 -->

- **WHEN** the device delivers audio in pieces that do not fit 50 ms
- **THEN** A part that is not full is carried into the next piece.
- **NEVER** Windows of different length.

#### Scenario: Each cold start gives one result after 3 s

<!-- rule: Z8-062 -->

- **WHEN** the first 3 s after a cold start were measured
- **THEN** The result comes exactly once; later audio is not measured.
- **NEVER** The stored warm-up time changes in the middle of a take.

#### Scenario: The result is stored for the device that was really opened

<!-- rule: Z8-032 -->

- **WHEN** the warm-up of a cold microphone was measured
- **THEN** It is stored under the name of the device this stream was opened on.
- **NEVER** The time of one microphone is used for another.

#### Scenario: A microphone without a readable name is not stored

<!-- rule: Z6-098 -->

- **WHEN** the opened microphone has no readable name
- **THEN** Its warm-up time is not stored.
- **NEVER** One time is shared by all unnamed devices.

#### Scenario: A stored warm-up is never longer than 3 s

<!-- rule: Z6-100 -->

- **WHEN** a cold start needed more than 3 s
- **THEN** 3 s are stored for that microphone, never more.

#### Scenario: Only the newest five results of a microphone count

<!-- rule: Z6-101 -->

- **WHEN** a microphone has more than 5 stored warm-up times
- **THEN** The newest 5 are kept.
- **NEVER** An old slow start counts for ever.

#### Scenario: Storing a result does not undo a setting saved before

<!-- rule: Z6-099 -->

- **WHEN** a warm-up time is stored while the user changes settings
- **THEN** It is added, in one step, to the settings as they are stored at that moment.
- **NEVER** A setting that was saved a moment before is put back.

### Requirement: The user decides whether the microphone, the computer's sound or both are recorded

Handy SHALL record the microphone alone until the user chooses system audio or both. The choice can be made on the settings page, in the menu of the pill or with a shortcut, and all of them show and use the same source.

#### Scenario: The computer's sound is never recorded unasked

<!-- rule: K6-167 -->

- **WHEN** a fresh install, or settings without a sound source
- **THEN** Takes record the microphone only, and the one the system uses as its default; the sound of the PC has to be chosen by the user.
- **NEVER** A call or a video is recorded without the user having asked for it.

#### Scenario: Settings from before 1.6.0 keep recording the microphone

<!-- rule: D-336 -->

- **WHEN** Settings saved before version 1.6.0 hold no sound source
- **THEN** The microphone is the source.
- **NEVER** The old settings are rejected.

#### Scenario: Microphone means only the microphone

<!-- rule: Z6-094 -->

- **WHEN** the sound source is the microphone
- **THEN** Only the microphone is opened.
- **NEVER** System audio gets into the take.

#### Scenario: System audio alone leaves the microphone closed

<!-- rule: Z6-095 -->

- **WHEN** the sound source is system audio alone
- **THEN** Only the chosen playback device is recorded, and it sets the clock of the take; the microphone is not opened.
- **NEVER** The microphone is on although it was not chosen.

#### Scenario: With both sources the microphone leads

<!-- rule: Z6-096 -->

- **WHEN** the sound source is microphone and system audio
- **THEN** The microphone sets the clock and system audio is mixed into it.

#### Scenario: The settings show Microphone until another source is chosen

<!-- rule: K3-174 -->

- **WHEN** No sound source was ever chosen
- **THEN** Microphone is shown as the source.

#### Scenario: The three source names mean what they say

<!-- rule: Z3-125 -->

- **WHEN** The sound source is chosen on the settings page
- **THEN** "microphone", "system_audio" and "microphone_and_system_audio" are applied as that source.
- **NEVER** A word records another source.

#### Scenario: An unknown source name falls back to the microphone

<!-- rule: Z3-126 -->

- **WHEN** An unknown sound source is sent
- **THEN** A warning is logged and the microphone is used.
- **NEVER** The sound of the PC is recorded unasked.

#### Scenario: Options for the computer's sound appear only when they matter

<!-- rule: G-325 -->

- **WHEN** the sound source is the microphone only
- **THEN** Options for the computer's sound are hidden.

#### Scenario: The shortcut goes through the three sources in a fixed order

<!-- rule: Z4-067 -->

- **WHEN** The sound source shortcut is pressed (Windows)
- **THEN** The source moves on from the saved one: from microphone to system audio, then to both, then back to microphone.
- **NEVER** A source is skipped, or the order changes, so the user records the wrong thing.

#### Scenario: Two quick presses move two sources on

<!-- rule: Z3-128 -->

- **WHEN** Cycle sound source is pressed twice quickly
- **THEN** The two presses move two sources on.
- **NEVER** Both land on the same source.

#### Scenario: The pill shows what the shortcut chose

<!-- rule: Z3-130 -->

- **WHEN** Cycle sound source is pressed
- **THEN** The pill, unless it is switched off, shows the new source for a moment and says when it only counts from the next take.
- **NEVER** The user does not know what is recorded.

#### Scenario: A change on the settings page is not announced on the pill

<!-- rule: Z3-127 -->

- **WHEN** The sound source is changed on the settings page
- **THEN** No notice is shown on the recording pill.
- **NEVER** The page change is announced on the pill as if a shortcut had been pressed.

#### Scenario: Open pages follow a change made elsewhere

<!-- rule: K3-107 -->

- **WHEN** The sound source is changed by the shortcut, the pill or a page
- **THEN** Every open page shows the new source without a reload; the pill names it when the change did not come from the page.
- **NEVER** A page shows, and later saves, the old source.

#### Scenario: A change also reaches the stream that is already open

<!-- rule: K3-106 -->

- **WHEN** The sound source is changed while the microphone is held open or a take runs
- **THEN** The open stream is switched as well, and the answer says whether the change counts now or from the next take; the pill passes this on when the change came from the shortcut or from the pill's own menu.
- **NEVER** The change is reported as in force while the old source is still recorded.

#### Scenario: Changes from several places are applied one after the other

<!-- rule: Z3-131 -->

- **WHEN** The source is changed on the page, in the pill menu and by the shortcut at the same moment
- **THEN** One change after the other is saved and applied, so the last one counts for the setting and for the recorder.
- **NEVER** One change wins in the settings and another one in the recorder.

### Requirement: The computer's sound can be recorded on Windows only

On macOS and Linux Handy SHALL not offer the computer's sound as a source, refuse it when it is asked for, and record the microphone when settings from Windows ask for system audio.

#### Scenario: macOS and Linux do not offer the sound source

<!-- rule: G-324 -->

- **WHEN** Handy runs on macOS or Linux
- **THEN** The settings do not show the sound source, so recording the computer's sound cannot be chosen.
- **NEVER** A choice is offered that records nothing.

#### Scenario: A request for system audio is refused there

<!-- rule: D-359 -->

- **WHEN** System audio is asked for on macOS or Linux
- **THEN** The change is refused with a reason and the saved source stays.
- **NEVER** A source that records nothing is saved.

#### Scenario: Settings brought over from Windows record the microphone

<!-- rule: D-030 -->

- **WHEN** Settings that record system audio are used on macOS or Linux, for example after a restore
- **THEN** The microphone is recorded; the stored choice stays.
- **NEVER** Recording fails or records nothing.

### Requirement: System audio comes from exactly the playback device the user means

System audio SHALL be recorded from the playback device the user named, or from the system's default when none was named. When the named device is missing or its name is not unique the take does not start; another device never takes its place.

#### Scenario: Without a choice, the system's default playback device is recorded

<!-- rule: Z7-190 -->

- **WHEN** no playback device is chosen and a take opens system audio
- **THEN** Windows itself is asked which playback device is its default at that moment, not the list of names; a stream that is kept open between takes stays on its device until it is opened again.
- **NEVER** The first of two devices with the same name is recorded although the sound plays through the other.

#### Scenario: Without any playback device the take does not start

<!-- rule: H4-004 -->

- **WHEN** System audio follows the system's default and the PC has no playback device
- **THEN** The take does not start, and the log says "No playback device is available to capture.".
- **NEVER** A take without sound is shown as recording.

#### Scenario: Only a device with exactly the chosen name is used

<!-- rule: Z7-191 -->

- **WHEN** a system-sound source is chosen
- **THEN** Only an output with exactly this name is used.
- **NEVER** Another output is recorded in its place.

#### Scenario: A chosen device that is missing stops the take

<!-- rule: H4-002 -->

- **WHEN** A playback device was chosen by name and is not there when the take opens system audio
- **THEN** The take does not start; the log names the device and says to pick another system-audio source in Settings.
- **NEVER** Another device is recorded in its place, or the take runs on silence.

#### Scenario: A name that fits several devices stops the take

<!-- rule: Z7-192 -->

- **WHEN** two or more playback devices have the chosen name
- **THEN** The take does not start; the log gives their number and says to rename one in the Windows sound settings.
- **NEVER** One of them is picked by chance.

#### Scenario: Default is stored without a device name

<!-- rule: D-360 -->

- **WHEN** "Default" is chosen as the system audio device
- **THEN** No name is stored, so Handy follows the current default device.
- **NEVER** A device name frozen.

#### Scenario: The list has one entry for the default device

<!-- rule: H4-005 -->

- **WHEN** The list of playback devices is shown
- **THEN** Only "Follow system default" stands for the default; the device list's own "Default" entry is left out.
- **NEVER** A device literally named "Default" is stored and every take fails.

#### Scenario: All outputs are listed, and an unreadable list is an error

<!-- rule: Z7-185 -->

- **WHEN** the list of speakers is asked for
- **THEN** Every output of the system is listed; a list that cannot be read is an error, not an empty list.

#### Scenario: Two devices of the same name both look like the default

<!-- rule: Z7-186 -->

- **WHEN** two speakers have the same name and one of them is the default
- **THEN** Both are marked as default in the list, so the mark is not used to choose the device that is recorded.

#### Scenario: The default can be chosen even when the list cannot be read

<!-- rule: K3-175 -->

- **WHEN** The list of playback devices cannot be read
- **THEN** The field still offers the default device of Windows and the rest of the page works.
- **NEVER** The page fails, or system audio cannot be chosen.

### Requirement: A take with system audio starts complete or not at all

When system audio is part of the source, a take SHALL start only if system audio really runs. When the microphone then fails to open, system audio is closed again, so that no later take records it by accident.

#### Scenario: A mixed take does not start with the microphone alone

<!-- rule: H4-010 -->

- **WHEN** Microphone and system audio are the source and system audio cannot be opened
- **THEN** The take does not start; the reason is in the log.
- **NEVER** The take goes on with the microphone alone while the user believes that both are recorded.

#### Scenario: System audio is opened before the microphone

<!-- rule: Z6-111 -->

- **WHEN** microphone and system audio are recorded together
- **THEN** System audio is opened before the microphone.
- **NEVER** The take holds the microphone only, without a message.

#### Scenario: System audio is closed again when the microphone fails

<!-- rule: Z6-113 -->

- **WHEN** microphone and system audio are the source, system audio is already open and the microphone cannot be opened
- **THEN** System audio is closed again and the take fails with the reason of the microphone.
- **NEVER** A later take holds system audio that was not asked for.

#### Scenario: System audio that cannot be opened fails the start with a reason

<!-- rule: Z8-013 -->

- **WHEN** system audio cannot be opened (format, build or start)
- **THEN** System audio counts as faulty and the start fails with "system audio capture failed to start (reason)".
- **NEVER** The take starts and says it records system audio.

#### Scenario: The playback device is recorded in its own format

<!-- rule: Z8-011 -->

- **WHEN** system audio is captured from a playback device
- **THEN** It is opened in the format the device plays in; the search for 16 kHz is only for microphones.
- **NEVER** The start fails because a playback device offers no format for recording.

#### Scenario: Each opening begins with an empty buffer for the delay set now

<!-- rule: Z8-009 -->

- **WHEN** system audio is opened
- **THEN** Its buffer is made new, empty and sized for the delay set now, before the first sound can enter it.
- **NEVER** Sound of an earlier take at the start, or a changed delay that has no effect.

#### Scenario: Level and delay are read when the streams open

<!-- rule: Z6-110 -->

- **WHEN** the streams are opened
- **THEN** Loudness and delay of system audio are taken from the settings at that moment.

#### Scenario: Opening system audio twice keeps the running one

<!-- rule: Z8-008 -->

- **WHEN** system audio is opened while it is already open
- **THEN** Nothing happens and it counts as success; the running capture and what it buffered stay.
- **NEVER** A second capture of the same playback device.

#### Scenario: Without system audio the microphone sound is untouched

<!-- rule: Z8-029 -->

- **WHEN** the microphone is opened and system audio is not open
- **THEN** The microphone sound goes through untouched; system audio is mixed in when it was opened before the microphone, or is added later during the take.

#### Scenario: Closing system audio ends its stream at once

<!-- rule: Z8-012 -->

- **WHEN** system audio is closed or removed
- **THEN** Its stream ends at once, on the thread that opened it.
- **NEVER** It runs on until a next check, or the stream is dropped on another thread.

#### Scenario: A playback device that fails during a take is noted for the next one

<!-- rule: Z8-049 -->

- **WHEN** in a take with microphone and system audio the playback device fails while it is captured (unplugged, driver reset)
- **THEN** System audio counts as faulty and "System audio stream error" is logged; the microphone goes on.
- **NEVER** The fault goes unnoticed for the next take.

### Requirement: The sound source can be changed during a take

A take that began on the microphone SHALL switch to another source at once and go on. When the new source cannot be used now, or when the take began on system audio alone, the take keeps its source, and the change counts from the next take.

#### Scenario: A take that began on the microphone switches at once

<!-- rule: T-271 -->

- **WHEN** the source is changed during a take that began on the microphone, and the new source can be opened
- **THEN** It changes at once and the take goes on.

#### Scenario: The new source is opened before the old one is left

<!-- rule: T-290 -->

- **WHEN** the source changes from microphone to system audio during a take
- **THEN** The new source is opened before the old one is left.
- **NEVER** A moment with neither source.

#### Scenario: Adding or removing system audio takes effect without a delay

<!-- rule: T-225 -->

- **WHEN** system audio is added or removed during a take
- **THEN** It takes effect from the next frame.

#### Scenario: A take can go on with system audio alone

<!-- rule: T-227 -->

- **WHEN** the microphone is left out during a take
- **THEN** Only system audio is recorded.

#### Scenario: A source that cannot be opened now counts from the next take

<!-- rule: K2-143 -->

- **WHEN** the sound source is changed during a take and the new one cannot be opened (for example the playback device is busy)
- **THEN** The take goes on with the old source and the next take opens the new one; the pill says so when the change came from the shortcut or from the pill's own menu.
- **NEVER** The take is cut or goes on without sound.

#### Scenario: A take that began on system audio alone keeps its source

<!-- rule: T-270 -->

- **WHEN** the source is changed during a take that began on system audio alone
- **THEN** The take goes on as it is and the new source counts from the next one; the pill says so when the change came from the shortcut or from the pill's own menu.

### Requirement: Adding and removing system audio during a take keeps the order of the words

When system audio is removed from a running take, or removed and added again, Handy SHALL first use up what was already captured and then go on. No sound is lost, repeated or put in the wrong order.

#### Scenario: The rest of the removed system audio is still recorded

<!-- rule: T-226 -->

- **WHEN** system audio is removed during a take
- **THEN** What it had buffered is still played out into the take first.
- **NEVER** The last 100 ms of the other speaker are lost.

#### Scenario: New system audio waits until the old rest is used up

<!-- rule: Z8-054 -->

- **WHEN** system audio is added again, or another capture of it, while the old one is still mixed in or its rest plays out
- **THEN** What the old one had buffered is mixed first, then the new sound.
- **NEVER** Sound is lost, both lie over each other or the order of the words changes.

#### Scenario: At the stop, leftovers are added in the order they were heard

<!-- rule: T-228 -->

- **WHEN** a take stops while the rest of removed system audio still plays out
- **THEN** The leftovers are added in the order they were heard.

#### Scenario: A removed capture ends with its take, an attached one stays

<!-- rule: T-229 -->

- **WHEN** a take ends while the rest of removed system audio still plays out
- **THEN** The removed capture ends with the take; one that is still attached stays.

#### Scenario: The same capture can come back while its rest plays out

<!-- rule: Z8-053 -->

- **WHEN** removed system audio is attached again while its buffered sound still plays out
- **THEN** It is simply attached again.
- **NEVER** The same sound is played out and mixed twice.

#### Scenario: Attaching system audio that is already mixed changes nothing

<!-- rule: Z8-052 -->

- **WHEN** the system audio that is already mixed is attached again
- **THEN** Nothing changes.
- **NEVER** It is taken for an old capture and ends.

#### Scenario: Removing system audio from a take without any changes nothing

<!-- rule: Z8-055 -->

- **WHEN** system audio is removed from a take that has none
- **THEN** Nothing changes; the microphone sound stays bit for bit the same.

#### Scenario: System audio added again gets a buffer of its own

<!-- rule: Z8-019 -->

- **WHEN** system audio is removed during a take and added again shortly after
- **THEN** The new capture gets a buffer of its own.
- **NEVER** The sound still playing out of the old capture is wiped.

#### Scenario: The take is told before system audio stops

<!-- rule: Z8-018 -->

- **WHEN** system audio is removed during a take
- **THEN** The take is told first, then the stream stops; if the take cannot be told, nothing is closed and the change fails.
- **NEVER** The stream ends while the take still counts on it.

#### Scenario: System audio the take cannot use is closed again

<!-- rule: Z8-017 -->

- **WHEN** system audio was opened for a running take but the recorder cannot take it over
- **THEN** The new system audio is closed again and the change is reported as failed.
- **NEVER** It stays open in the background.

#### Scenario: System audio is not opened for a closed recorder

<!-- rule: Z8-016 -->

- **WHEN** system audio is to be added to a take while the recorder is closed
- **THEN** It fails with "recorder is not open" before the playback device is touched.
- **NEVER** An open capture nobody uses.

### Requirement: Changing a sound setting never cuts a take

When the streams have to be opened again because a setting changed, Handy SHALL do it between takes. A take that runs is not interrupted, and a new take does not start in the middle of the reopening.

#### Scenario: Playback device, level and delay count from the next take

<!-- rule: Z6-121 -->

- **WHEN** the playback device, loudness or delay of system audio is changed during a take
- **THEN** The take goes on unchanged and the change applies from the next one.
- **NEVER** The take in progress is lost.

#### Scenario: Streams are reopened after the take, and only while no new one runs

<!-- rule: Z6-126 -->

- **WHEN** the source changed during a take, the take has ended, and the microphone stays open after it (always on, or kept ready)
- **THEN** The streams are opened anew in the background, only while no new take runs.
- **NEVER** A new take is cut by the reopening.

#### Scenario: Without a take the change is applied at once

<!-- rule: Z6-122 -->

- **WHEN** a sound setting is changed with no take running and the stream is open
- **THEN** The stream is opened again with it at once.
- **NEVER** A take starts in the middle of the reopening.

#### Scenario: A failed reopening is logged and tried again by the next take

<!-- rule: Z6-124 -->

- **WHEN** opening the streams with the new source fails
- **THEN** It is only logged; the next take tries again.

#### Scenario: Without a change the streams stay as they are

<!-- rule: Z6-125 -->

- **WHEN** a take ends and nothing about the source changed
- **THEN** The streams stay as they are.

### Requirement: Mixing in the computer's sound leaves the voice untouched and in step

In a mixed take the microphone SHALL set the pace, and the mix SHALL not make its sound louder, quieter or shorter. System audio is added on top and kept in step with it, corrected in quiet moments and in others only when it is far out of step.

#### Scenario: The level setting changes only the computer's sound

<!-- rule: Z1-200 -->

- **WHEN** Microphone and system audio are mixed
- **THEN** The volume setting changes only the system sound; with a silent PC the microphone comes out bit by bit the same.
- **NEVER** The microphone gets louder or quieter through the mix.

#### Scenario: Missing system audio never shortens the microphone sound

<!-- rule: Z1-199 -->

- **WHEN** There is less system sound than microphone sound in a block
- **THEN** The rest counts as silence and every microphone sample is kept.
- **NEVER** The block gets shorter.

#### Scenario: The microphone goes on when no system audio arrives

<!-- rule: T-286 -->

- **WHEN** the system-audio buffer runs empty
- **THEN** Silence is mixed in and the microphone goes on.
- **NEVER** The take stalls.

#### Scenario: The end of the system audio is still added at the stop

<!-- rule: T-181 -->

- **WHEN** a take with system audio stops
- **THEN** What the system-audio buffer still holds is added at the end.
- **NEVER** The other speaker's last words are missing.

#### Scenario: Surround sound is recorded as loud as stereo

<!-- rule: T-236 -->

- **WHEN** the playback device has more than two channels, for example 5.1, and is recorded alone or with the microphone
- **THEN** Only front left and front right are mixed to mono and keep their level.
- **NEVER** A meeting on a surround device is too quiet and is dropped as noise.

#### Scenario: System audio is brought to 16 kHz before it is mixed

<!-- rule: Z8-048 -->

- **WHEN** the playback device runs at another rate (usually 48 kHz)
- **THEN** Its sound is converted to 16 kHz in 30 ms frames before it is buffered.
- **NEVER** System audio at the wrong speed or out of step with the microphone.

#### Scenario: Only a sum above full scale is limited

<!-- rule: T-277 -->

- **WHEN** microphone and system audio add up beyond full scale
- **THEN** The sum is clipped; anything within the range is unchanged.

#### Scenario: The two clocks are matched in quiet moments

<!-- rule: T-279 -->

- **WHEN** microphone and system clocks drift apart
- **THEN** Samples are dropped or added only while it is quiet, or when the drift reaches 250 ms.
- **NEVER** A click in the middle of a word.

#### Scenario: System audio that runs behind gets short silence

<!-- rule: Z1-196 -->

- **WHEN** The system sound runs behind the microphone and it is quiet
- **THEN** 10 ms of silence are put in front, once for each block of the microphone.

#### Scenario: System audio that runs ahead loses short quiet pieces

<!-- rule: Z1-197 -->

- **WHEN** The system sound runs ahead of the microphone and it is quiet
- **THEN** The oldest 10 ms are dropped, once for each block of the microphone, until the set delay is reached.
- **NEVER** All waiting sound is dropped at once.

#### Scenario: Less than 10 ms of difference is left alone

<!-- rule: Z1-195 -->

- **WHEN** The system-audio buffer is less than 10 ms away from the set delay
- **THEN** Nothing is corrected.
- **NEVER** Samples are added and dropped all the time.

#### Scenario: Quiet means below -50 dBFS in the next 10 ms

<!-- rule: Z1-198 -->

- **WHEN** It is decided whether samples may be dropped or added now
- **THEN** Only the next 10 ms are looked at, and they count as quiet below -50 dBFS.

#### Scenario: A PC that plays nothing is not taken for a slow clock

<!-- rule: Z1-194 -->

- **WHEN** Nothing is playing on the PC during a take with system audio
- **THEN** The gap counts as silence, not as clocks that run apart, and no correcting samples are put in.

#### Scenario: At most 2 s of system audio are kept waiting

<!-- rule: T-280 -->

- **WHEN** system audio arrives while nothing reads it
- **THEN** The buffer keeps the newest 2 s.
- **NEVER** Memory grows without limit.

#### Scenario: The end of the system audio also goes through speech detection

<!-- rule: T-182 -->

- **WHEN** the system-audio tail is not a multiple of 30 ms
- **THEN** It is fed to the speech detector in full 30 ms frames, the last padded with silence.
- **NEVER** An odd frame is kept unexamined.

### Requirement: Delay and level of the mixed-in system audio can be set

When system audio is recorded together with the microphone, Handy SHALL use the delay and the level the user set. Values outside the allowed range are brought to the nearest allowed one.

#### Scenario: By default system audio is held back 100 ms at its own level

<!-- rule: H6-089 -->

- **WHEN** Handy is newly installed and records system audio with the microphone
- **THEN** System audio is held back 100 ms and is not made louder or softer.

#### Scenario: The delay shows 100 ms until another one is chosen

<!-- rule: K3-176 -->

- **WHEN** System audio is recorded and no delay was chosen
- **THEN** 100 ms is shown; another choice is saved in milliseconds.

#### Scenario: The level shows 1x until another one is chosen

<!-- rule: K3-177 -->

- **WHEN** System audio is recorded and no loudness was chosen
- **THEN** 1x (unchanged) is shown; another choice is saved as a factor.

#### Scenario: A delay is stored between 0 and 2000 ms

<!-- rule: D-095 -->

- **WHEN** A system audio delay outside 0-2000 ms is sent
- **THEN** The nearest allowed value is stored.

#### Scenario: A delay of more than 1 s has no further effect

<!-- rule: T-287 -->

- **WHEN** the stored system-audio delay is longer than 1000 ms
- **THEN** The computer's sound is held back 1000 ms.

#### Scenario: A level is stored between 0.25 and 4

<!-- rule: D-096 -->

- **WHEN** A system audio gain outside 0.25-4 is sent
- **THEN** The nearest allowed value is stored.

#### Scenario: A recorder without own values uses 100 ms and an unchanged level

<!-- rule: Z8-006 -->

- **WHEN** a recorder is made and no system-audio settings were given to it
- **THEN** System audio is mixed at gain 1.0 with a delay of 100 ms.

### Requirement: The computer can be muted while the microphone records

With Mute While Recording on, Handy SHALL mute the computer's default output while a take records the microphone alone, and take this mute back when the take ends. It never mutes while system audio is recorded, and a take does not fail when muting does not work.

#### Scenario: Only takes from the microphone alone mute the output

<!-- rule: T-274 -->

- **WHEN** a take starts with Mute While Recording on
- **THEN** The output is muted after the start sound while the microphone records; it is not muted when system audio is part of the source.
- **NEVER** System audio is recorded muted.

#### Scenario: System audio is never recorded from a muted output

<!-- rule: D-031 -->

- **WHEN** "Mute while recording" is on and system audio is part of the take
- **THEN** The output is not muted.
- **NEVER** The recorded system audio is silent.

#### Scenario: Adding system audio during a take takes the mute back

<!-- rule: T-289 -->

- **WHEN** system audio is added during a take with 'mute while recording'
- **THEN** The mute is taken back; back on the microphone alone it applies again.
- **NEVER** Muted system audio is recorded.

#### Scenario: The start sound is heard before the mute

<!-- rule: Z6-105 -->

- **WHEN** the microphone stream opens
- **THEN** Nothing is muted yet; the mute comes after the start sound.
- **NEVER** The start sound is silent.

#### Scenario: A take that did not mute the output does not unmute it

<!-- rule: T-275 -->

- **WHEN** a take ends that did not mute the output, for example with Mute While Recording off
- **THEN** The output stays as it is; only a take that muted it takes the mute back.
- **NEVER** An output the user had muted gives sound because such a take ended.

#### Scenario: Closing the microphone first takes back a mute that Handy still holds

<!-- rule: Z6-118 -->

- **WHEN** the microphone stream closes while Handy still holds the mute
- **THEN** The output is unmuted first.
- **NEVER** The PC stays silent.

#### Scenario: A device that cannot be muted does not stop the take

<!-- rule: Z6-089 -->

- **WHEN** the playback device cannot be reached for muting
- **THEN** The take goes on without the mute and without a message.
- **NEVER** A take fails because of the mute.

#### Scenario: The switch shows Off until it is changed

<!-- rule: K5-153 -->

- **WHEN** the settings do not hold a choice for 'mute while recording'
- **THEN** The switch shows Off, which is what the app then does.
- **NEVER** The page says On and the user counts on a silent PC.

#### Scenario: Windows: the default playback device is muted

<!-- rule: Z6-088 -->

- **WHEN** a take mutes the computer on Windows
- **THEN** The default playback device of Windows (the one for multimedia) is muted, no other.

#### Scenario: Linux: three tools are tried in a fixed order

<!-- rule: Z6-090 -->

- **WHEN** a take mutes the computer on Linux
- **THEN** Wpctl is tried first; when it is missing or fails pactl, then amixer.

#### Scenario: Linux: pactl mutes the default output when wpctl does not work

<!-- rule: Z6-091 -->

- **WHEN** wpctl is missing or fails on a Linux computer
- **THEN** The default PulseAudio output is muted with pactl.

#### Scenario: Linux: amixer is the last way to mute

<!-- rule: Z6-092 -->

- **WHEN** neither wpctl nor pactl works on a Linux computer
- **THEN** The ALSA Master channel is muted; a failure there is not reported.

#### Scenario: macOS: the system output is muted by AppleScript

<!-- rule: Z6-093 -->

- **WHEN** a take mutes a Mac
- **THEN** The system output is muted, and unmuted after the take, by AppleScript.

#### Scenario: The mute is taken back before the stop sound is played

<!-- rule: M1-007 -->

- **WHEN** A take that muted the computer is finished while Audio Feedback is on
- **THEN** The mute is taken back first and the stop sound is played after that, so it can be heard.
- **NEVER** The stop sound is played into a muted output, and the user does not hear that the take has ended.

### Requirement: The sound bars show the voice, not the room

The bars of the pill SHALL move with the voice at any microphone level and stay flat in a quiet room. Handy learns how loud the room is and measures the voice against it.

#### Scenario: A deep or quiet voice moves the bars as well

<!-- rule: H2-095 -->

- **WHEN** a quiet or a deep voice speaks
- **THEN** The loudness sets the height and the tone only the shape: the lowest bar has at least 60 % of the height.
- **NEVER** A deep voice draws flat bars.

#### Scenario: The level of the room falls at once and rises slowly

<!-- rule: T-281 -->

- **WHEN** the room gets quieter or louder
- **THEN** The room level falls at once and rises slowly (0.02 dB a frame).
- **NEVER** One loud sentence is taken for the room.

#### Scenario: Music and long meetings do not make the bars go flat

<!-- rule: H2-094 -->

- **WHEN** music or a meeting without a pause is recorded, or a microphone that sends pure zeros
- **THEN** The room level is held between -75 and -40 dBFS, so the bars still move with it.
- **NEVER** The bars go flat because the sound itself is learnt as the room.

#### Scenario: A new take starts with flat bars and the known room level

<!-- rule: T-178 -->

- **WHEN** a take starts
- **THEN** The sound bars start flat but keep the room level heard before.
- **NEVER** Speech at the press is taken for room noise.

#### Scenario: A changed microphone gets a room level of its own

<!-- rule: H2-096 -->

- **WHEN** the microphone is changed or left out during a take
- **THEN** The bars fall flat and the room level is learnt anew.
- **NEVER** The room level of the old microphone is used.

#### Scenario: High tones are lifted so that the right-hand bars move too

<!-- rule: H2-092 -->

- **WHEN** the shape of the sound bars is drawn
- **THEN** Higher bands are lifted by 8 dB for each octave above 500 Hz, as speech gets weaker there; the height of the whole picture is not changed by it.
- **NEVER** The right-hand bars are always low.

#### Scenario: Bars for high tones cover a wider range

<!-- rule: H2-093 -->

- **WHEN** the sound is split into bars
- **THEN** The bands get wider towards high tones (power 1.5).

#### Scenario: Without a take the level is sent only about every 60 ms

<!-- rule: T-213 -->

- **WHEN** the microphone is open but no take runs
- **THEN** Sound levels are sent at most about every 60 ms.
- **NEVER** Handy keeps the processor busy all the time while idle.

### Requirement: A hint tells the user when the voice is too quiet

When the hint is switched on and someone speaks too quietly for Handy to take the sound as speech, the pill SHALL say so, not more often than every few seconds and without reacting to single noises.

#### Scenario: Speech that is too quiet to be kept brings the hint

<!-- rule: K5-069 -->

- **WHEN** the hint is switched on, and about 0.7 s of the last 1.5 s sound a little like a voice, are louder than the room and are not kept as speech
- **THEN** The pill shows "Too quiet — speak up" for about 2 s and the counting starts from zero; the next hint comes at the earliest 4.5 s later, and a short noise does not bring it.
- **NEVER** The hint blinks at every key click, or never comes for someone who speaks softly.

#### Scenario: A take keeps the hint settings it started with

<!-- rule: Z6-132 -->

- **WHEN** a take starts
- **THEN** The "too quiet" choices of that moment are used for the whole take.

### Requirement: Sound of every sample rate is turned into one format

Handy SHALL turn sound of every sample rate and of the usual sample formats into 16,000 samples a second in pieces of 30 ms, each continuing where the one before ended. All times, cuts and limits are worked out from this one rate.

#### Scenario: One sample rate counts everywhere

<!-- rule: K6-068 -->

- **WHEN** sound is recorded, stored, cut or handed to an engine
- **THEN** One rate counts everywhere: 16,000 samples a second; every time in seconds is worked out from it.
- **NEVER** Speech is read at the wrong speed and cuts, limits and times are all wrong.

#### Scenario: Every sample rate ends in pieces of 30 ms at 16 kHz

<!-- rule: Z2-235 -->

- **WHEN** sound of any sample rate is recorded
- **THEN** It is handed on in frames of exactly 30 ms at 16 kHz (480 samples).
- **NEVER** Frames of another length, which the speech detection cannot read.

#### Scenario: 16 kHz is used directly when the device offers it

<!-- rule: T-237 -->

- **WHEN** the device supports 16 kHz
- **THEN** It is opened at 16 kHz, otherwise at its own rate and resampled.

#### Scenario: Sound that already has 16 kHz is not converted

<!-- rule: Z2-236 -->

- **WHEN** the device already gives 16 kHz
- **THEN** The sound is not converted, only cut into 30 ms pieces, unchanged and without a delay.

#### Scenario: The usual sample formats can all be recorded

<!-- rule: Z8-045 -->

- **WHEN** a microphone delivers signed or unsigned 8 bit, signed 16 bit or signed 32 bit whole numbers, or 32 bit floats
- **THEN** It can be recorded; the samples are converted.
- **NEVER** A device that worked is refused.

#### Scenario: The best sample format of the microphone is chosen

<!-- rule: Z8-051 -->

- **WHEN** a microphone supports 16 kHz in several sample formats
- **THEN** 32 bit float is preferred, then 16 bit, then 32 bit whole numbers, then anything else; at a tie the first listed stays.
- **NEVER** An odd format is chosen although a better one is offered.

#### Scenario: The size of the delivered pieces does not matter

<!-- rule: Z2-238 -->

- **WHEN** a device gives sound in pieces of any size
- **THEN** Every sample is used once and in order, whatever the size of the pieces.
- **NEVER** Clicks or missing bits between two pieces.

#### Scenario: A rest that fills no piece waits for more sound

<!-- rule: Z2-242 -->

- **WHEN** the sound at hand does not fill a frame
- **THEN** It waits and is the beginning of the next frame.
- **NEVER** The rest of each piece is lost.

#### Scenario: No sound is converted twice, even after an error

<!-- rule: K3-215 -->

- **WHEN** One sound piece was converted, also when the conversion failed
- **THEN** The next piece starts empty.
- **NEVER** The same sound stands twice in the recording.

#### Scenario: Extras such as detector, level and preview are optional for the recorder

<!-- rule: Z8-007 -->

- **WHEN** a recorder is made without a speech detector, level, warm-up or text callback
- **THEN** Recording still works: all of them are optional, the too-quiet watch is off and the warm-up wait is 0 ms.
- **NEVER** The recorder refuses to start.

#### Scenario: A microphone with several channels is averaged, so no channel is lost

<!-- rule: M1-006 -->

- **WHEN** A microphone or an audio interface delivers two or more channels
- **THEN** The average of all its channels is recorded, each with the same weight, so a voice that is on one channel only is in the take as well.
- **NEVER** Only the first channel is recorded, and a microphone plugged into the second input is not heard.

### Requirement: macOS asks for the microphone and says why

On macOS Handy SHALL carry the right and the explanation the system needs, so that the user is asked and understands the question.

#### Scenario: The app is allowed to ask for sound input

<!-- rule: K6-083 -->

- **WHEN** Handy asks for the microphone on macOS
- **THEN** The signature of the app holds the right "audio-input", so macOS asks the user and the microphone gives sound.
- **NEVER** The request is refused without a question and every take is silent.

#### Scenario: The question of macOS comes with a reason

<!-- rule: P-170 -->

- **WHEN** Handy asks for the microphone on macOS
- **THEN** The system shows the question with a reason.
- **NEVER** macOS ends the app at the first access.

### Requirement: A MacBook with a closed lid can use another microphone

On a Mac laptop the user SHALL be able to choose a microphone for the time the lid is closed. Other computers do not show this setting, and when the state of the lid is not known the normal microphone is used.

#### Scenario: With the lid closed, the microphone chosen for it records

<!-- rule: T-268 -->

- **WHEN** a MacBook is used with the lid closed and a microphone was chosen for that
- **THEN** That microphone is used.
- **NEVER** The covered built-in microphone is used.

#### Scenario: An unknown lid state means the normal microphone

<!-- rule: K1-146 -->

- **WHEN** The Mac does not tell whether its lid is closed
- **THEN** The take is recorded with the normal microphone.
- **NEVER** A take fails, or the microphone for the closed lid is used with the lid open.

#### Scenario: Only a Mac with a built-in battery offers the setting

<!-- rule: Z8-285 -->

- **WHEN** Handy runs on a Mac
- **THEN** One with a built-in battery counts as a laptop, and only then the microphone for the closed lid can be chosen; on Windows and Linux it never can.
- **NEVER** A desktop Mac offers a lid setting.

#### Scenario: The setting is hidden on a computer that is not a laptop

<!-- rule: G-326 -->

- **WHEN** the computer is not a laptop
- **THEN** The microphone for a closed lid is not offered.

#### Scenario: The setting stays hidden when the battery cannot be read

<!-- rule: Z8-286 -->

- **WHEN** the battery of the Mac cannot be read
- **THEN** An error comes back and the setting for the closed lid stays hidden.

#### Scenario: The list for the closed lid is read again when it is opened

<!-- rule: K1-119 -->

- **WHEN** The list of microphones for the closed lid is opened
- **THEN** The microphones are read again, so one plugged in a moment ago is in the list; while a choice is saved, list and reset button are blocked.

#### Scenario: Without a choice the answer is "default"

<!-- rule: Z1-135 -->

- **WHEN** No microphone was chosen for a closed MacBook
- **THEN** The answer is "default".
