# model-library

## Purpose

The library of speech models: what is listed, what a model card tells, how a model is downloaded, resumed, checked, unpacked and deleted, the user's own Whisper files, and Parakeet versions from Hugging Face. Which model dictation uses and when it is loaded belongs to engine-selection, FastFlowLM itself to npu-engine-flm, the settings of online services to online-engines and stt-server, and backup models to transcription-failover.

## Requirements

### Requirement: The model list shows what can be used on this PC

Handy SHALL list its built-in speech models, the online engines and the models the user added, and SHALL leave out the FastFlowLM model while its program is missing or blocked.

#### Scenario: Engines outside Handy count as available without a file

<!-- rule: Z3-153 -->

- **WHEN** A model runs outside Handy: FastFlowLM, own API, NVIDIA, OpenRouter or speech server
- **THEN** It counts as available without a file in the models folder and is never looked for on disk.
- **NEVER** It is shown as not downloaded.

#### Scenario: Models on this PC need their files before they can be used

<!-- rule: Z3-154 -->

- **WHEN** A model is Whisper, Parakeet, Moonshine or SenseVoice
- **THEN** It counts as a model on this PC: it needs its files before it can be used.
- **NEVER** A take starts without a model file.

#### Scenario: Parakeet V3 is the one recommended model

<!-- rule: H2-080 -->

- **WHEN** a new user looks for a model
- **THEN** Exactly one model on this PC is marked as recommended, Parakeet V3; the first setup suggests it whenever it knows the chosen languages.

#### Scenario: FastFlowLM is listed only when it is installed

<!-- rule: Z3-155 -->

- **WHEN** Handy starts and FastFlowLM is not installed, or Windows blocks it
- **THEN** The FastFlowLM model is not in the list; when the program is installed while Handy runs, the model appears after the next start.
- **NEVER** A model that cannot start is offered.

#### Scenario: A chosen FastFlowLM model that is gone counts as unknown

<!-- rule: Z3-157 -->

- **WHEN** The FastFlowLM model is the chosen one, but the program was not found at the start of Handy or is blocked
- **THEN** The model counts as unknown, so it is not used and whoever asks for it gets "not found".
- **NEVER** Handy tries to start a missing program at every take.

#### Scenario: The own API shows the address it uses

<!-- rule: Z3-156 -->

- **WHEN** The model "API Transcription" is shown, in the list or alone
- **THEN** Its description shows the stored address, or says to set one when there is none.
- **NEVER** An old address is shown, or the list and the page of the model show different texts.

### Requirement: A model card tells what the model can do

Every model card SHALL show size, languages, accuracy and speed in the same way, as far as they are known, so that two models can be compared before a download.

#### Scenario: Size, languages and translation stand under the name

<!-- rule: K1-079 -->

- **WHEN** A model card is shown
- **THEN** Under the name stand its size, its languages and, only for models that can do it, "Translate to English", with a dot between them; languages that are not known are left out together with their dot, and an unknown size reads "Unknown size".

#### Scenario: A model for one language names that language

<!-- rule: Z3-314 -->

- **WHEN** A model knows exactly one language
- **THEN** Its card names that language, for example "English Only"; with several it says "Multi-language".
- **NEVER** An English-only model looks like one for all languages.

#### Scenario: A language Handy has no name for is shown by its code

<!-- rule: Z3-315 -->

- **WHEN** A model's only language is not in Handy's language list
- **THEN** Its code is shown.
- **NEVER** The card shows an empty name.

#### Scenario: All models are rated on one scale

<!-- rule: H6-100 -->

- **WHEN** Model cards show speed and accuracy
- **THEN** All rated models use the same scale from 0 to 1, shown as bars, so two cards can be compared; own Whisper files, Hugging Face versions and the own speech server have no rating and show no bars.
- **NEVER** A model rated only against its own family.

#### Scenario: Accuracy and speed are bars of five parts

<!-- rule: K1-078 -->

- **WHEN** Accuracy and speed of a model are shown on its card
- **THEN** Each is a bar of five parts, filled to the nearest fifth (0.92 = 5 of 5, 0.64 = 3 of 5), never under 0 or over 5, and is read out as 'Accuracy 5/5'.

#### Scenario: Sizes from 1024 MB on are shown in GB

<!-- rule: Z2-248 -->

- **WHEN** a model is 1024 MB or larger
- **THEN** Its size is shown in GB, with one decimal below 10 GB and none from there on.

#### Scenario: Smaller sizes are shown in MB

<!-- rule: Z2-249 -->

- **WHEN** a model is smaller than 1024 MB
- **THEN** Its size is shown in MB, with one decimal below 100 MB and none from there on.

#### Scenario: Marks show in use, switching and custom

<!-- rule: K1-081 -->

- **WHEN** A model card is shown
- **THEN** It has the marks that fit now: "Active" with a tick for the model in use, "Switching..." with a turning sign, and "Custom" for a model the user added.

#### Scenario: The Models page carries no recommended mark

<!-- rule: Z8-198 -->

- **WHEN** the Models page is shown
- **THEN** No card carries a "Recommended" mark; the recommendation only decides what the first setup suggests.

#### Scenario: Moonshine V2 Medium is shown as an English-only model

<!-- rule: K1-047 -->

- **WHEN** The card of Moonshine V2 Medium is shown
- **THEN** It says 192 MB and English only, offers no translation, and the model is loaded from blob.handy.computer.
- **NEVER** Somebody downloads it to dictate in another language.

#### Scenario: An own model has a general description

<!-- rule: G-474 -->

- **WHEN** an own Whisper file is listed
- **THEN** Its description reads "Not officially supported" in the language of the app.

### Requirement: One press on a model card does the next useful thing

A press on a card of the Models page SHALL download, use or open the settings of the model, depending on its state, and SHALL do nothing while the model is busy.

#### Scenario: A press on a model that is not downloaded starts the download

<!-- rule: G-107 -->

- **WHEN** On the Models page the card of a model that is not downloaded is clicked
- **THEN** Its download starts.

#### Scenario: A press on the model in use opens its settings

<!-- rule: G-108 -->

- **WHEN** the card of the model in use is clicked
- **THEN** Its settings page opens; the model is not loaded again.

#### Scenario: A press on a busy card does nothing

<!-- rule: G-106 -->

- **WHEN** The card of a model that is being downloaded, unpacked or switched to is clicked
- **THEN** Nothing happens.

#### Scenario: Download, Use this model, or neither

<!-- rule: K1-084 -->

- **WHEN** A model on the Models page is not being downloaded, unpacked or switched to
- **THEN** A model not on the PC has Download, one on the PC has 'Use this model', the one in use has neither.

#### Scenario: A card shows exactly one state

<!-- rule: Z8-177 -->

- **WHEN** a model is being unpacked, downloaded or switched to
- **THEN** The card shows exactly one state, first match in this order: unpacking, downloading, switching, in use, on the PC, to download. The Parakeet V3 card also shows in use while one of its Hugging Face versions is the chosen model.
- **NEVER** A downloading model shows a Use button.

#### Scenario: The Tab key reaches every card that can be used

<!-- rule: K1-080 -->

- **WHEN** The model cards are walked through with the Tab key
- **THEN** Cards that can be used, opened or downloaded get the focus; one that is downloading, unpacking or being switched to does not.

#### Scenario: Engines without files have no Delete button

<!-- rule: Z8-172 -->

- **WHEN** the card of an engine without files on this PC is shown (FLM, API, NVIDIA, OpenRouter, STT server)
- **THEN** It has no Delete button.
- **NEVER** A Delete button that cannot delete anything.

#### Scenario: A model that is not on the PC has no Delete button

<!-- rule: G-111 -->

- **WHEN** a model is not downloaded, or its page gives no delete action
- **THEN** There is no delete button on the card.

### Requirement: The gear of a card opens the settings of that model

Every card on the Models page that is not busy with a download, unpacking or switching SHALL have a gear that leads straight to the settings that matter for this model.

#### Scenario: The gear leads to the settings of this model

<!-- rule: Z8-184 -->

- **WHEN** The gear on a card of the Models page is pressed
- **THEN** The page with the settings of this model opens at the right place: Language on General for Whisper, SenseVoice and FastFlowLM, the service's own fields for online engines, the versions window for Parakeet, and Speakers for every other model on this PC.

#### Scenario: An online service opens at its own fields

<!-- rule: G-510 -->

- **WHEN** The gear on the card of API Transcription, NVIDIA or OpenRouter is pressed
- **THEN** Providers opens at that service's own fields.

#### Scenario: The own speech server opens at its address

<!-- rule: G-508 -->

- **WHEN** the gear of the STT server's card is pressed
- **THEN** The STT server page opens at its address.

#### Scenario: Moonshine opens the Speakers page

<!-- rule: G-509 -->

- **WHEN** The gear on the card of a model without a language setting, such as Moonshine, is pressed
- **THEN** The Speakers page opens.

### Requirement: Downloaded and available models stand apart

The Models page SHALL show the models on this PC, running downloads and the engines that need no file under "Downloaded Models" and all others under "Available to Download", with the model in use first.

#### Scenario: A running download stays under Downloaded Models

<!-- rule: Z8-190 -->

- **WHEN** The models are divided into "Downloaded Models" and "Available to Download"
- **THEN** Own model files, downloaded models, engines that need no file (online services, the own speech server, FastFlowLM) and models that are being downloaded or unpacked are under "Downloaded Models"; all others are under "Available to Download".
- **NEVER** A running download jumps to the other list or cannot be found.

#### Scenario: The model in use is first, own files are last

<!-- rule: Z8-191 -->

- **WHEN** "Downloaded Models" is shown
- **THEN** The model in use is first, own model files are last, and all others stand between them.

#### Scenario: Nothing left to download: the second section is gone

<!-- rule: Z8-199 -->

- **WHEN** every model that fits is already on the PC
- **THEN** The section "Available to Download" is left out together with its title.

#### Scenario: While the list is read, a turning circle is shown

<!-- rule: Z8-192 -->

- **WHEN** The window has opened and the list of models was not read yet
- **THEN** The list counts as loading, and the Models page shows only a turning circle.
- **NEVER** A message that there are no models flashes up.

#### Scenario: Unload time, speakers and backup models are on the same page

<!-- rule: Z8-200 -->

- **WHEN** The Models page is open, with any language filter
- **THEN** The idle-unload setting, the speakers model and the backup models are on it.

### Requirement: The model list can be filtered by language

The Models page SHALL let the user pick a language and then show only the models that know it.

#### Scenario: Only models that name the language are shown

<!-- rule: Z8-189 -->

- **WHEN** A language is chosen in the filter
- **THEN** Only models that name this language in their list are shown, in both sections; the language list closes and its search is empty again.

#### Scenario: All Languages brings every model back

<!-- rule: Z8-194 -->

- **WHEN** "All Languages" is chosen in the filter
- **THEN** Every model is shown again and the list closes.

#### Scenario: The filter button names the chosen language

<!-- rule: Z8-176 -->

- **WHEN** the filter button is shown
- **THEN** It says "All Languages" or the name of the chosen language.

#### Scenario: The chosen entry is marked in the list

<!-- rule: K3-204 -->

- **WHEN** The language list of the filter is open
- **THEN** The entry in use ("All languages" or one language) is marked.

#### Scenario: The search box is ready for typing at once

<!-- rule: Z8-174 -->

- **WHEN** the language list of the filter opens
- **THEN** The search box has the focus at once.

#### Scenario: The search looks inside the English names

<!-- rule: Z8-175 -->

- **WHEN** the languages of the filter are listed
- **THEN** Automatic detection is not among them; the search looks inside the English names, small or capital letters alike.

#### Scenario: Enter takes the first match

<!-- rule: G-258 -->

- **WHEN** Enter is pressed in the language search of the filter
- **THEN** The first match is chosen.

#### Scenario: Escape closes the list and keeps the filter

<!-- rule: Z8-193 -->

- **WHEN** Escape is pressed in the language search of the filter
- **THEN** The list closes, the search is cleared and the filter stays as it was.

#### Scenario: A click elsewhere closes the list

<!-- rule: Z8-173 -->

- **WHEN** the language list of the filter is open and the user clicks elsewhere
- **THEN** It closes and the typed search is cleared.

#### Scenario: No match in the search is said in words

<!-- rule: Z8-195 -->

- **WHEN** the typed language is not in the list
- **THEN** A line says that nothing was found.

### Requirement: A download shows how far it is

From the press on Download until the model is ready, its card SHALL show the progress of this download and nothing that cannot be used yet.

#### Scenario: The card shows 0 % at once after the press

<!-- rule: Z5-183 -->

- **WHEN** Download is pressed
- **THEN** The card shows 0 % at once, before the server answers.
- **NEVER** A dead button for seconds, pressed twice.

#### Scenario: The card shows progress, speed and Cancel

<!-- rule: G-110 -->

- **WHEN** A model is being downloaded
- **THEN** Its card shows the percentage, the speed and a Cancel button in place of its other actions.

#### Scenario: Whole percent, and MB/s with one decimal

<!-- rule: K1-082 -->

- **WHEN** A model is downloading
- **THEN** The card shows whole percent and the speed in MB/s with one decimal; no speed is shown while it is not known or 0.

#### Scenario: Progress is reported about 10 times a second

<!-- rule: H3-036 -->

- **WHEN** A model is downloading
- **THEN** Progress is reported at most about 10 times a second.
- **NEVER** The window is flooded with events.

#### Scenario: Unknown size: the bar waits at 0 % and ends at 100 %

<!-- rule: K1-063 -->

- **WHEN** The server does not say how large the model is
- **THEN** The bar stays at 0 % while the loaded bytes are counted, and goes to 100 % at the end.
- **NEVER** The page divides by zero.

#### Scenario: 100 % is always reported before unpacking

<!-- rule: K1-064 -->

- **WHEN** The last byte of a model arrived and it is not yet checked or unpacked
- **THEN** 100 % is reported once, even when the last report was held back by the limit of 10 a second.
- **NEVER** The bar stops at 98 % while the model is unpacked.

#### Scenario: After the download the card says that it unpacks

<!-- rule: Z5-200 -->

- **WHEN** a downloaded model is being unpacked
- **THEN** The card says that it unpacks, and nothing after the end of the attempt brings that back.
- **NEVER** A bar that stands still at 100 %.

#### Scenario: Unpacking shows no percent and no Cancel

<!-- rule: K1-083 -->

- **WHEN** A downloaded model is being unpacked
- **THEN** The card shows a moving bar and 'Extracting...', without percent and without Cancel, as unpacking cannot be stopped.
- **NEVER** A Cancel button that does nothing.

#### Scenario: The state of one model is never mixed with another

<!-- rule: Z5-190 -->

- **WHEN** Several models are being downloaded or unpacked
- **THEN** Each card and page shows the state and the progress of its own model only.

### Requirement: The shown speed is steady and true

The speed of a download SHALL be calm enough to read, SHALL never be below zero, and SHALL not count a part of a built-in model that was on the disk before.

#### Scenario: The speed is in MB per second and never negative

<!-- rule: Z5-194 -->

- **WHEN** the speed of a download is shown
- **THEN** It is in MB (1024 x 1024 bytes) per second and never below 0.

#### Scenario: The speed changes at most twice a second

<!-- rule: Z5-193 -->

- **WHEN** progress comes many times a second
- **THEN** The shown speed changes at most twice a second.
- **NEVER** A figure that cannot be read.

#### Scenario: A jump of the connection shows up gradually

<!-- rule: Z5-195 -->

- **WHEN** the speed of a connection jumps
- **THEN** The shown speed follows slowly: four parts old, one part new.

#### Scenario: The part already on the disk does not count as speed

<!-- rule: Z5-192 -->

- **WHEN** The download of a built-in model goes on from a part that is already on the disk
- **THEN** The part already there does not count as speed.
- **NEVER** Hundreds of MB/s in the first second.

### Requirement: The footer shows downloads on every page

While a model is being downloaded, the footer SHALL show it on every page of the app.

#### Scenario: One download: bar and speed

<!-- rule: K6-042 -->

- **WHEN** one model is downloading and any page is open
- **THEN** The bar in the footer shows its share between 0 and 100 percent and the speed in MB/s; before the first speed is known the word "Downloading..." stands there.
- **NEVER** The bar runs past its end or stands still although data comes.

#### Scenario: Several downloads: one small bar each, without speed

<!-- rule: K2-157 -->

- **WHEN** Several models are being downloaded at the same time
- **THEN** Each one has a small bar of its own, with its share in percent when the mouse rests on it; no speed is shown.

#### Scenario: The bar never leaves its frame

<!-- rule: K2-155 -->

- **WHEN** The server sends more or less data than it announced during a model download
- **THEN** The bar in the footer stays between 0 and 100 %.
- **NEVER** A bar that runs out of its frame.

#### Scenario: No download, no bar

<!-- rule: G-532 -->

- **WHEN** nothing is downloading
- **THEN** The footer has no progress bar.

### Requirement: An interrupted download goes on from where it stopped

When a download is cancelled, breaks off or Handy is closed in the middle of it, Handy SHALL keep the part that has arrived, and at the next try it SHALL ask only for what is missing, if the server allows that.

#### Scenario: Only the missing bytes are asked for

<!-- rule: K1-059 -->

- **WHEN** Download is pressed for a model of which a part is on the disk
- **THEN** Only the missing bytes are asked for, from the end of that part, and the first report to the page already has its size.
- **NEVER** A cut-off download of 1 GB starts from zero, or the speed shown at the start is far too high.

#### Scenario: New bytes are added behind the old part

<!-- rule: K1-062 -->

- **WHEN** The server continues a download from the asked place
- **THEN** The new bytes are added at the end of the part, and the bar goes on from the percentage reached before.
- **NEVER** The part is overwritten and the finished model is damaged.

#### Scenario: A server that cannot resume starts the file from zero

<!-- rule: D-286 -->

- **WHEN** A part is on the disk and the server does not support resuming but sends the whole file
- **THEN** The part is thrown away and the download starts from zero.
- **NEVER** The whole file is added behind the old part, which gives a broken model.

#### Scenario: A part of an earlier download survives a restart

<!-- rule: Z3-163 -->

- **WHEN** A download was interrupted earlier and Handy starts again
- **THEN** The part is still there; the card offers Download as for every other model, and the download goes on from that part.
- **NEVER** The part is thrown away at the start.

#### Scenario: 60 seconds without data end the download

<!-- rule: D-287 -->

- **WHEN** No data arrives for 60 s during a download
- **THEN** The download ends and can be started again, the log says "Download stalled", and the part stays.
- **NEVER** The bar stands still for ever.

#### Scenario: A slow download has no total time limit

<!-- rule: H3-035 -->

- **WHEN** A large model is downloaded over a slow line, or its server cannot be reached
- **THEN** The download fails after 15 s without a connection; a download that is running has no total time limit, however slow it is.
- **NEVER** A large model is cut off on a slow line.

#### Scenario: An error of the server leaves the part alone

<!-- rule: K1-060 -->

- **WHEN** The download server answers with an error code
- **THEN** The download ends with that code as the reason in the log, Download can be pressed again, and a part already on the disk stays.
- **NEVER** An error page is written to the model file.

#### Scenario: A complete model with an old part beside it is not loaded again

<!-- rule: D-413 -->

- **WHEN** A usable model has an old .partial beside it and download is pressed
- **THEN** The part is removed and the model counts as downloaded.
- **NEVER** The whole model downloaded again.

### Requirement: Cancel stops one download at once

Cancel SHALL end the chosen download immediately, keep its part for later and leave every other download alone.

#### Scenario: Cancel works while the server is silent

<!-- rule: F-219 -->

- **WHEN** Cancel is pressed while the server sends nothing
- **THEN** The download stops at once and keeps the partial file.
- **NEVER** It waits for the limit of 60 s.

#### Scenario: Cancel works between two parts of the data

<!-- rule: Z3-150 -->

- **WHEN** Cancel is pressed between two parts of a model download
- **THEN** The download ends at the next look, without waiting for more data.
- **NEVER** The cancel is missed and the download runs on.

#### Scenario: The part stays after Cancel

<!-- rule: D-289 -->

- **WHEN** A download is cancelled
- **THEN** The part stays so it can be resumed.

#### Scenario: Cancel in the last moment still counts

<!-- rule: H3-039 -->

- **WHEN** Cancel is pressed while the last bytes of a model arrive
- **THEN** The model is not unpacked or installed; exactly one "cancelled" event is sent.
- **NEVER** A cancelled model appears in the list.

#### Scenario: Other downloads go on

<!-- rule: Z3-180 -->

- **WHEN** Cancel is pressed on one of several model downloads
- **THEN** Only that download stops; other downloads go on; the "cancelled" message comes from the download itself, once.
- **NEVER** Two end messages, or another download changes.

#### Scenario: The bar goes when the download has really ended

<!-- rule: Z5-186 -->

- **WHEN** Cancel is pressed on a download
- **THEN** The bar goes only when the backend says that the attempt ended.
- **NEVER** It goes and comes back with the next progress.

#### Scenario: After Cancel the card offers Download again

<!-- rule: Z5-205 -->

- **WHEN** the backend says that a download was cancelled
- **THEN** The card offers Download again, without an error.

#### Scenario: Download works at once after a cancelled download

<!-- rule: K1-067 -->

- **WHEN** A download was cancelled
- **THEN** The model no longer counts as downloading before the 'cancelled' event goes out, so Download works at once.
- **NEVER** The next press on Download is refused as 'already downloading'.

#### Scenario: A late report does not bring the bar back

<!-- rule: Z5-204 -->

- **WHEN** a download was cancelled and a late progress of it arrives
- **THEN** The bar does not come back.
- **NEVER** A bar that never moves again.

#### Scenario: Cancelled and complete at the same moment: the first end counts

<!-- rule: Z5-203 -->

- **WHEN** a download is cancelled just as it was completed
- **THEN** The first end counts.
- **NEVER** A complete model shown as cancelled.

#### Scenario: Cancel on a download that just ended is no error

<!-- rule: Z3-181 -->

- **WHEN** Cancel is pressed for a model that is not downloading (it just ended)
- **THEN** Success is returned and only a log warning is written.
- **NEVER** The user sees an error.

#### Scenario: A failed Cancel leaves the bar in place

<!-- rule: Z5-187 -->

- **WHEN** a download cannot be cancelled
- **THEN** The bar stays, as the download goes on.

### Requirement: A model is downloaded by one download at a time

Handy SHALL refuse a second download of the same model while the first one runs, without disturbing the first.

#### Scenario: A second download of the same model is refused

<!-- rule: F-220 -->

- **WHEN** Download is asked for a model that is already being downloaded
- **THEN** The second call is refused.
- **NEVER** Two writers in one file.

#### Scenario: Asking again does not set the bar back to zero

<!-- rule: G-089 -->

- **WHEN** a model that is already downloading is asked for again
- **THEN** Its progress is not set back to zero.

#### Scenario: The refused call leaves the running bar alone

<!-- rule: Z5-184 -->

- **WHEN** A second download of the same model is refused, or the call for it fails
- **THEN** The bar of the running download stays as it is.
- **NEVER** The bar vanishes while the download goes on.

#### Scenario: A model without an address cannot be downloaded

<!-- rule: K1-057 -->

- **WHEN** A download is asked for a model without an address (own file, FastFlowLM, own API) or with an unknown id
- **THEN** It ends at once with a reason and one error event; nothing is written, and the model does not stay marked as downloading.

### Requirement: Every download ends in one clear state

Whether a download succeeds, fails or is cancelled, Handy SHALL report one end for it, and the model SHALL no longer count as busy afterwards.

#### Scenario: A failed download reports one error and is no longer busy

<!-- rule: F-221 -->

- **WHEN** A running download ends with an error, at whatever step
- **THEN** Exactly one "model-download-error" event is sent and the model no longer counts as downloading.
- **NEVER** A card goes on downloading for ever.

#### Scenario: After any end a new download is possible

<!-- rule: Z3-179 -->

- **WHEN** A download ends in any way
- **THEN** The model no longer counts as downloading, and a new download can be started when the model is not on the PC.
- **NEVER** The card stays busy and Download is refused.

#### Scenario: Bar, speed and unpacking go together at the end

<!-- rule: Z5-198 -->

- **WHEN** a download is complete
- **THEN** Bar, speed and "unpacking" go together.
- **NEVER** The card stays at 100 %.

#### Scenario: A finished model can be used at once

<!-- rule: Z5-199 -->

- **WHEN** a download is complete
- **THEN** The list is read again, so the model can be used at once.
- **NEVER** It can be used only after the page is opened again.

#### Scenario: Between unpacking and the end the model still counts as busy

<!-- rule: Z5-201 -->

- **WHEN** unpacking is done but the attempt has not ended yet
- **THEN** Only "unpacking" goes; the download still counts as running.
- **NEVER** Download is offered for a moment.

#### Scenario: A second report of the same end changes nothing

<!-- rule: Z5-197 -->

- **WHEN** the end of the same attempt is reported twice
- **THEN** The second report changes nothing.

#### Scenario: A failed unpacking gives one error and frees the model

<!-- rule: Z3-151 -->

- **WHEN** Unpacking a model fails at any step
- **THEN** The model no longer counts as being unpacked; only the one download error is reported.
- **NEVER** The model shows "unpacking" until a restart, or the user gets two errors.

#### Scenario: A failed unpacking of another model leaves the model in use alone

<!-- rule: Z5-202 -->

- **WHEN** unpacking of a model that is not the chosen one fails
- **THEN** The state shown for the model in use does not change.

#### Scenario: The log of a failed download names every cause

<!-- rule: M3-016 -->

- **WHEN** the download of a model fails
- **THEN** The log gets one error line with the id of the model and every cause that is known, for example that the name of the server was not found, the connection was refused or the certificate was not accepted.
- **NEVER** The log only says that a request failed, so a proxy fault cannot be told from a server fault.

### Requirement: An old download never disturbs a new one of the same model

When the user starts a download again, reports that still arrive from the earlier try SHALL be ignored.

#### Scenario: The clean-up of the old try leaves the new one alone

<!-- rule: Z3-178 -->

- **WHEN** A cancelled download cleans up after the user already started it again
- **THEN** The new download keeps its cancel button and its state.
- **NEVER** The new download cannot be cancelled or looks stopped.

#### Scenario: A late end of the old try is ignored

<!-- rule: Z5-196 -->

- **WHEN** Progress, an error or the end of an earlier try is reported while a new download of the same model runs
- **THEN** The report is ignored and the new download stays visible.
- **NEVER** The new download is shown as failed or finished.

#### Scenario: The speed of the new try starts from nothing

<!-- rule: G-092 -->

- **WHEN** A cancelled download is started again and progress of the old try still arrives
- **THEN** The old progress is ignored, and the speed of the new try starts from nothing.
- **NEVER** The shown speed makes a false jump.

#### Scenario: The new try counts as downloading from its first progress on

<!-- rule: G-167 -->

- **WHEN** a new download attempt reports progress just after the old attempt's end was handled
- **THEN** The model still counts as downloading.
- **NEVER** A progress bar next to a Download button.

#### Scenario: Reports of the running try are always used

<!-- rule: Z5-170 -->

- **WHEN** Progress of the running download arrives
- **THEN** It is shown; only reports of an earlier try count as old.
- **NEVER** The running download stops moving.

### Requirement: Only complete models count as downloaded

A model SHALL appear as downloaded only when all of it is on the disk, checked and unpacked; an interruption at any point SHALL never leave a half model that looks ready.

#### Scenario: A file of the wrong size is thrown away

<!-- rule: F-216 -->

- **WHEN** A download has ended and the size differs from the one the server announced
- **THEN** The partial file is deleted and an error is given.
- **NEVER** The next try resumes a broken file.

#### Scenario: A one-file model gets its name only when complete

<!-- rule: D-415 -->

- **WHEN** A single-file model is downloaded
- **THEN** It gets its real name only when complete.

#### Scenario: An unpacked model appears only when complete

<!-- rule: D-290 -->

- **WHEN** A model archive is unpacked
- **THEN** The model folder appears only when complete.
- **NEVER** A half-unpacked model listed.

#### Scenario: A failed unpacking leaves no half model

<!-- rule: F-222 -->

- **WHEN** Unpacking a model fails
- **THEN** The temporary folder is removed and an error is given.
- **NEVER** A half model counts as ready.

#### Scenario: Unpacked, but the archive cannot be removed: not reported as ready

<!-- rule: D-414 -->

- **WHEN** A model is unpacked but its archive cannot be deleted
- **THEN** The download ends with an error instead of "finished", as the model would not count as downloaded.
- **NEVER** A model is shown as ready and then cannot be loaded.

#### Scenario: A model with a part beside it does not count as downloaded

<!-- rule: D-280 -->

- **WHEN** A model file exists and the part of a download lies beside it
- **THEN** The model does not count as downloaded.
- **NEVER** A half model is loaded.

#### Scenario: A file or folder of the wrong kind does not count

<!-- rule: Z3-162 -->

- **WHEN** A folder has the name of a one-file model, or a file the name of a folder model
- **THEN** The model counts as not downloaded.
- **NEVER** It is offered and fails to load.

#### Scenario: A file or folder in the way is replaced

<!-- rule: Z3-152 -->

- **WHEN** A folder lies where a downloaded model file must go (or a file where a folder must go)
- **THEN** It is removed and the model is put there.
- **NEVER** Every new download fails at the last step.

#### Scenario: The rest of a cut-off unpacking goes at the next start

<!-- rule: D-416 -->

- **WHEN** Handy starts after an unpacking was cut off
- **THEN** The half-unpacked folder is removed.

#### Scenario: Deleting one model leaves the unpacking of another alone

<!-- rule: Z3-160 -->

- **WHEN** A model is deleted while another one is being unpacked
- **THEN** The half-unpacked folder of the other model is left alone; such folders are removed only at the start of Handy.
- **NEVER** The running unpacking loses its folder.

#### Scenario: The clean-up spares a model that is being unpacked now

<!-- rule: Z3-161 -->

- **WHEN** The clean-up of cut-off unpackings meets a model that is being unpacked now
- **THEN** Its folder stays.

### Requirement: Only a complete model is loaded

Before a model is read into memory, Handy SHALL check that it is known, complete and not being replaced, and SHALL otherwise give a clear error.

#### Scenario: Unknown model: Model not found

<!-- rule: Z3-173 -->

- **WHEN** A model that is not in the list is to be loaded
- **THEN** An error "Model not found" with its id is given.

#### Scenario: No files: Model not available

<!-- rule: Z3-174 -->

- **WHEN** A model without files is to be loaded
- **THEN** An error "Model not available" is given and nothing is read.
- **NEVER** A missing file is opened.

#### Scenario: Being downloaded: currently downloading

<!-- rule: Z3-175 -->

- **WHEN** A model is to be loaded while it is downloaded again
- **THEN** An error "currently downloading" is given.
- **NEVER** A file that is being replaced is loaded.

#### Scenario: Incomplete file: Complete model file not found

<!-- rule: Z3-176 -->

- **WHEN** A one-file model is to be loaded and its file is gone, is a folder, or has a .partial beside it
- **THEN** An error "Complete model file not found" is given.
- **NEVER** A half model is loaded.

#### Scenario: A folder with its archive still there is refused

<!-- rule: D-424 -->

- **WHEN** A model folder is loaded while its archive is still there
- **THEN** It is refused with the error "Complete model directory not found".
- **NEVER** A half model loaded.

### Requirement: The list agrees with the files on the disk

The state shown for a model SHALL follow what is really on the disk, and a download that runs or has just ended SHALL never be hidden by an older look at the files.

#### Scenario: A download that ends during a look at the files wins

<!-- rule: Z3-165 -->

- **WHEN** A download starts or ends, or a Hugging Face model is added, while the files are being read
- **THEN** The newer state stays and the older result of the file check is dropped.
- **NEVER** A model that was just downloaded is shown as missing.

#### Scenario: A running download keeps its state

<!-- rule: Z3-164 -->

- **WHEN** The files are read again while a model downloads
- **THEN** The state of the downloading model is not changed.
- **NEVER** Its card jumps back to "not downloaded".

#### Scenario: Online engines and FastFlowLM keep their state

<!-- rule: Z3-159 -->

- **WHEN** The state of the model files is read again
- **THEN** Online models and FastFlowLM keep their state.
- **NEVER** After a delete of another model they are shown as not downloaded.

#### Scenario: A chosen model that left the list is no longer chosen

<!-- rule: F-224 -->

- **WHEN** Handy starts and the chosen model is no longer in the list, for example because the own Whisper file or the folder of the Hugging Face version was removed
- **THEN** The choice is cleared, and a downloaded model on this PC takes its place if there is one.
- **NEVER** Every take fails on a model that no longer exists.

#### Scenario: A fresh list replaces the old one

<!-- rule: Z5-172 -->

- **WHEN** the model list was read
- **THEN** It replaces the old one and an earlier error goes.

#### Scenario: An unreadable list does not empty the page

<!-- rule: Z5-175 -->

- **WHEN** the model list cannot be read
- **THEN** The models known before stay listed.
- **NEVER** The list is emptied.

#### Scenario: The page stops loading also after an error

<!-- rule: Z5-176 -->

- **WHEN** reading the list ended, also with an error
- **THEN** The page stops showing that it loads.
- **NEVER** An endless spinner.

#### Scenario: Reloading the window keeps a running download visible

<!-- rule: Z5-173 -->

- **WHEN** the window is loaded again while a model downloads
- **THEN** That model still shows as downloading.
- **NEVER** A Download button for a model that is being fetched.

#### Scenario: A download that just started keeps its bar

<!-- rule: Z5-174 -->

- **WHEN** the list is read while the first progress of a new download is still on its way
- **THEN** A model with known progress keeps its bar; one without progress that the backend does not download loses it.
- **NEVER** The bar flickers away, or stays for ever.

#### Scenario: A download that ends while the window starts is not missed

<!-- rule: Z5-208 -->

- **WHEN** the window starts while a download runs or fails
- **THEN** The window listens for reports before it reads the first state.
- **NEVER** The end of a download is missed and its bar stays.

#### Scenario: The first picture of the models is complete

<!-- rule: Z5-209 -->

- **WHEN** The window starts
- **THEN** The list, the chosen model and the answer whether the first setup is needed are all there before the models count as ready.

#### Scenario: A model deleted elsewhere leaves this window too

<!-- rule: Z5-206 -->

- **WHEN** A model is deleted from another place, for example another window
- **THEN** List and chosen model are read again.

### Requirement: Deleting a model asks first and frees its space

Handy SHALL delete a model only after the user confirmed it, and SHALL then remove everything of it from the disk.

#### Scenario: The answer No keeps the model

<!-- rule: G-256 -->

- **WHEN** Delete model is answered with No
- **THEN** The model stays; nothing is deleted before the question is answered.

#### Scenario: The question tells when it is the model in use

<!-- rule: Z8-186 -->

- **WHEN** Delete is pressed on the card of a model on the Models page
- **THEN** For the model in use the question says that it is in use; for another model it is the plain question. Both name the model.

#### Scenario: Files and unfinished parts are gone from the disk

<!-- rule: K1-066 -->

- **WHEN** A downloaded model is deleted
- **THEN** Its folder with everything in it, or its one file, is gone from the disk, and so is a part of an unfinished download.
- **NEVER** The space is not free although the list says 'not downloaded'.

#### Scenario: An unfinished Hugging Face model goes with its folder

<!-- rule: D-422 -->

- **WHEN** An added Hugging Face model is deleted before it was complete
- **THEN** Its unfinished folder goes too.

#### Scenario: Added models leave the list, built-in ones can be downloaded again

<!-- rule: D-423 -->

- **WHEN** A custom or added model is deleted
- **THEN** It leaves the list; a built-in model stays listed as not downloaded.

#### Scenario: A deleted model is no longer the chosen one

<!-- rule: Z5-188 -->

- **WHEN** a model was deleted
- **THEN** List and chosen model are read again, so a deleted model is no longer the chosen one.

#### Scenario: Nothing to delete is an error

<!-- rule: D-296 -->

- **WHEN** Deleting is asked for a model that has no files
- **THEN** The error "No model files found to delete" is returned.

### Requirement: Own Whisper files are found in the models folder

A Whisper file with the ending .bin that the user puts into the models folder SHALL be listed as a model of its own from the next start on, without any further setup, unless its name already belongs to a built-in model.

#### Scenario: A new .bin file is listed after a restart

<!-- rule: D-283 -->

- **WHEN** A user puts a Whisper .bin in the models folder
- **THEN** After a restart it is listed as an own model; its id is the file name without .bin.

#### Scenario: The shown name is made from the file name

<!-- rule: K1-055 -->

- **WHEN** An own Whisper file is listed
- **THEN** Its name is made from the file name: - and _ become spaces and each word starts with a capital (my-custom-model.bin = My Custom Model).

#### Scenario: The size on the card is the size of the file

<!-- rule: K1-056 -->

- **WHEN** An own Whisper file is listed
- **THEN** The size on its card is the size of the file in whole MB; if the size cannot be read, the model is listed all the same.

#### Scenario: Folders and hidden files are left out

<!-- rule: K1-052 -->

- **WHEN** The models folder holds a sub-folder with a name ending in .bin, or a file whose name starts with a dot
- **THEN** Neither is listed as a model; the other .bin files are.
- **NEVER** A model that cannot be loaded is offered.

#### Scenario: A built-in model is not listed twice

<!-- rule: D-284 -->

- **WHEN** A .bin with the name of a built-in model is found
- **THEN** It is not listed a second time as a custom model.

#### Scenario: No models folder yet is no error

<!-- rule: K1-051 -->

- **WHEN** Handy looks for the user's own Whisper files and there is no models folder yet
- **THEN** No own model is listed and the start goes on without an error.

#### Scenario: A model that comes with the program does not replace the user's file

<!-- rule: D-279 -->

- **WHEN** A model comes with the program and the user has a file with that name
- **THEN** The user's file stays.

### Requirement: Built-in models are found again after an update

An update SHALL keep the file or folder name under which each built-in model is stored, so that a model the user downloaded once is never downloaded again.

#### Scenario: Whisper Small stays ggml-small.bin

<!-- rule: D-297 -->

- **WHEN** An update is installed and Whisper Small was downloaded before
- **THEN** It is still found under the name ggml-small.bin.
- **NEVER** It is downloaded again, or the old file stays unused on the disk.

#### Scenario: Whisper Medium stays whisper-medium-q4_1.bin

<!-- rule: D-298 -->

- **WHEN** An update is installed and Whisper Medium was downloaded before
- **THEN** It is still found under the name whisper-medium-q4_1.bin.
- **NEVER** It is downloaded again, or the old file stays unused on the disk.

#### Scenario: Whisper Large V3 Turbo stays ggml-large-v3-turbo.bin

<!-- rule: D-299 -->

- **WHEN** An update is installed and Whisper Large V3 Turbo was downloaded before
- **THEN** It is still found under the name ggml-large-v3-turbo.bin.
- **NEVER** It is downloaded again, or the old file stays unused on the disk.

#### Scenario: Whisper Large V3 stays ggml-large-v3-q5_0.bin

<!-- rule: D-300 -->

- **WHEN** An update is installed and Whisper Large V3 was downloaded before
- **THEN** It is still found under the name ggml-large-v3-q5_0.bin.
- **NEVER** It is downloaded again, or the old file stays unused on the disk.

#### Scenario: Breeze ASR stays breeze-asr-q5_k.bin

<!-- rule: D-301 -->

- **WHEN** An update is installed and Breeze ASR was downloaded before
- **THEN** It is still found under the name breeze-asr-q5_k.bin.
- **NEVER** It is downloaded again, or the old file stays unused on the disk.

#### Scenario: Parakeet V2 stays parakeet-tdt-0.6b-v2-int8

<!-- rule: D-302 -->

- **WHEN** An update is installed and Parakeet V2 was downloaded before
- **THEN** It is still found under the name parakeet-tdt-0.6b-v2-int8.
- **NEVER** It is downloaded again, or the old folder stays unused on the disk.

#### Scenario: Parakeet V3 stays parakeet-tdt-0.6b-v3-int8

<!-- rule: D-303 -->

- **WHEN** An update is installed and Parakeet V3 was downloaded before
- **THEN** It is still found under the name parakeet-tdt-0.6b-v3-int8.
- **NEVER** It is downloaded again, or the old folder stays unused on the disk.

#### Scenario: Moonshine Base stays moonshine-base

<!-- rule: D-304 -->

- **WHEN** An update is installed and Moonshine Base was downloaded before
- **THEN** It is still found under the name moonshine-base.
- **NEVER** It is downloaded again, or the old folder stays unused on the disk.

#### Scenario: Moonshine V2 Tiny stays moonshine-tiny-streaming-en

<!-- rule: H2-077 -->

- **WHEN** An update is installed and Moonshine V2 Tiny was downloaded before
- **THEN** It is still found under the name moonshine-tiny-streaming-en.
- **NEVER** It is downloaded again, or the old folder stays unused on the disk.

#### Scenario: Moonshine V2 Small stays moonshine-small-streaming-en

<!-- rule: H2-078 -->

- **WHEN** An update is installed and Moonshine V2 Small was downloaded before
- **THEN** It is still found under the name moonshine-small-streaming-en.
- **NEVER** It is downloaded again, or the old folder stays unused on the disk.

#### Scenario: Moonshine V2 Medium stays moonshine-medium-streaming-en

<!-- rule: H2-079 -->

- **WHEN** An update is installed and Moonshine V2 Medium was downloaded before
- **THEN** It is still found under the name moonshine-medium-streaming-en.
- **NEVER** It is downloaded again, or the old folder stays unused on the disk.

#### Scenario: SenseVoice stays sense-voice-int8

<!-- rule: D-305 -->

- **WHEN** An update is installed and SenseVoice was downloaded before
- **THEN** It is still found under the name sense-voice-int8.
- **NEVER** It is downloaded again, or the old folder stays unused on the disk.

#### Scenario: The chosen model stays chosen because the ids never change

<!-- rule: M3-015 -->

- **WHEN** an update is installed and one of the built-in models or services was the chosen one
- **THEN** It is still the chosen one, because the ids stay the same: small, medium, turbo, large, breeze-asr, parakeet-tdt-0.6b-v2, parakeet-tdt-0.6b-v3, moonshine-base, moonshine-tiny-streaming-en, moonshine-small-streaming-en, moonshine-medium-streaming-en, sense-voice-int8, flm-whisper-v3-turbo, api-whisper, nvidia-riva, openrouter-transcription and stt-server.
- **NEVER** After an update no model is chosen, or another one than before.

### Requirement: One card stands for all Parakeet versions

The Models page SHALL show Parakeet versions from Hugging Face through the Parakeet V3 card, so that the list stays short and the version in use can always be seen.

#### Scenario: Hugging Face versions have no cards of their own

<!-- rule: Z8-180 -->

- **WHEN** Parakeet versions from Hugging Face are on the PC
- **THEN** They have no cards of their own on the Models page; they are chosen in the versions window, which the settings of a Parakeet card open.
- **NEVER** The list fills with versions.

#### Scenario: The gear of a Parakeet card opens the versions window

<!-- rule: G-255 -->

- **WHEN** The settings of a Parakeet model are opened from its card
- **THEN** The window with the Parakeet versions opens instead of a settings page.
- **NEVER** The settings of a version cannot be reached.

#### Scenario: The V3 card stands for the version in use

<!-- rule: Z8-181 -->

- **WHEN** a Parakeet version from Hugging Face is the model in use
- **THEN** The Parakeet V3 card stands for it: it is marked as in use and is the first of "Downloaded Models", also when V3 itself is not downloaded.
- **NEVER** No card is marked as in use.

#### Scenario: The V3 card names the version in use

<!-- rule: G-498 -->

- **WHEN** A Hugging Face version of Parakeet is in use
- **THEN** The Parakeet V3 card is shown as in use and names that version, for example "In use as ...".
- **NEVER** The user cannot see which version is in use.

#### Scenario: The V3 card has no Delete button while it stands for another version

<!-- rule: H2-073 -->

- **WHEN** The V3 card stands for a Hugging Face version in use
- **THEN** The card is first in the list and has no Delete button; added versions are deleted in the versions window.
- **NEVER** Delete removes V3 although the user means the version in use.

#### Scenario: A download of V3 itself stays visible

<!-- rule: Z8-182 -->

- **WHEN** the V3 card stands for a Hugging Face version while V3 itself is downloaded or unpacked
- **THEN** The card shows that progress instead of "in use".
- **NEVER** A download that cannot be seen or cancelled.

### Requirement: The versions window offers built-in and better Parakeet versions

In the window with the Parakeet versions the user SHALL be able to download and use every version and to delete the added ones, and SHALL find two better versions suggested.

#### Scenario: V3 comes first, then V2

<!-- rule: Z3-310 -->

- **WHEN** The window with the Parakeet versions is opened
- **THEN** V3 is listed first and then V2; one that Handy does not know is left out.
- **NEVER** The window fails when a version is missing.

#### Scenario: Two better versions are suggested with their size

<!-- rule: H2-074 -->

- **WHEN** the Parakeet versions window opens
- **THEN** Two known better versions are offered with their size: "Parakeet Ultra" (640 MB) and "Parakeet Ultra, full precision" (2.4 GB).

#### Scenario: Add also starts the download

<!-- rule: G-514 -->

- **WHEN** a suggested Hugging Face version was not added yet
- **THEN** "Add and download" is offered; pressing it adds the version and starts its download.

#### Scenario: The new version is in the list before its download starts

<!-- rule: Z3-313 -->

- **WHEN** A Hugging Face version was added
- **THEN** The model list is loaded again before the download starts, so its row can show the progress.
- **NEVER** The download runs unseen.

#### Scenario: A version that cannot be added shows the reason

<!-- rule: Z3-312 -->

- **WHEN** A Hugging Face version cannot be added (no network, no such repository, wrong or missing files)
- **THEN** The reason is shown, no download starts and Add can be pressed again.
- **NEVER** The button stays busy.

#### Scenario: One row downloads while the others can be used

<!-- rule: H2-075 -->

- **WHEN** a Parakeet version is downloading
- **THEN** Its row shows the percentage and Cancel; the other rows can still be used.

#### Scenario: Use is offered for every version on the PC

<!-- rule: G-260 -->

- **WHEN** a version is on the PC and not in use
- **THEN** Use is offered; the version in use shows a mark instead.

#### Scenario: Only added versions can be deleted here

<!-- rule: G-513 -->

- **WHEN** a built-in Parakeet version is listed in the versions window
- **THEN** It has no delete button there; only added Hugging Face versions do.

#### Scenario: The answer No keeps the version

<!-- rule: G-259 -->

- **WHEN** deleting a Parakeet version is answered with No
- **THEN** It stays.

#### Scenario: An added suggestion is not listed twice

<!-- rule: Z3-311 -->

- **WHEN** A suggested Hugging Face version was added
- **THEN** It is shown only in its suggested place, not a second time among the added ones.
- **NEVER** The same version is listed twice.

#### Scenario: Size and repository tell versions apart

<!-- rule: K4-124 -->

- **WHEN** The Parakeet versions are listed
- **THEN** Each has its size and, when it comes from Hugging Face, the name of its repository, without "hf://" in front.
- **NEVER** Two versions with the same name cannot be told apart.

#### Scenario: Escape closes the window, not the download

<!-- rule: K4-123 -->

- **WHEN** The window with the Parakeet versions is open and Escape is pressed
- **THEN** The window closes; a download that runs goes on.
- **NEVER** A download is stopped because the window was closed.

#### Scenario: A click outside closes the window

<!-- rule: K4-125 -->

- **WHEN** The window with the Parakeet versions is open and the user clicks outside it
- **THEN** It closes; a click inside it does not close it.

#### Scenario: The speakers model is offered below the Parakeet versions

<!-- rule: M3-017 -->

- **WHEN** the window with the Parakeet versions is open
- **THEN** The speakers model stands below the versions and the Hugging Face search, with its state and the same buttons and choices as on the Speakers page.
- **NEVER** Somebody who picks a Parakeet version does not learn that Handy can also tell speakers apart.

### Requirement: Parakeet models can be searched on Hugging Face

The user SHALL be able to search Hugging Face for Parakeet models or name a repository directly, without leaving Handy.

#### Scenario: Only Parakeet models are searched

<!-- rule: Z6-224 -->

- **WHEN** the user searches Hugging Face, also with an empty field
- **THEN** Only Parakeet models are searched; an empty field lists the most used ones.

#### Scenario: At most 40 models come, most downloaded first

<!-- rule: Z6-225 -->

- **WHEN** Hugging Face is searched
- **THEN** At most 40 repositories marked as ONNX models come, the most downloaded first.

#### Scenario: A typed owner/name is always in the list

<!-- rule: G-254 -->

- **WHEN** A repository name in the form owner/name is typed in the search
- **THEN** The most downloaded Parakeet models are listed, and the typed repository is added at the top if it is not among them, whether it exists or not; any other text is only searched for.

#### Scenario: Downloads and size are shown only when they are known

<!-- rule: Z7-278 -->

- **WHEN** a repository is listed
- **THEN** Its number of downloads is shown when it is known and its size only after a check that found it usable.
- **NEVER** '0 downloads' for a typed name.

#### Scenario: The name of a model opens its page in the browser

<!-- rule: K3-181 -->

- **WHEN** The name of a found repository is clicked
- **THEN** Its page on huggingface.co opens in the browser, not inside Handy.
- **NEVER** Handy's own window shows a web page and cannot go back.

#### Scenario: A search without a result says so

<!-- rule: Z7-277 -->

- **WHEN** a search finds nothing
- **THEN** A line says so; before the first search nothing is shown.

#### Scenario: A failed search gives the reason and keeps the old list

<!-- rule: Z7-272 -->

- **WHEN** the search on Hugging Face fails
- **THEN** A message gives the reason and the old list stays.
- **NEVER** The list is emptied and says that nothing was found.

#### Scenario: A search ends after 20 seconds without an answer

<!-- rule: Z6-226 -->

- **WHEN** Hugging Face does not answer a search
- **THEN** It fails after 20 s with a reason.
- **NEVER** The search runs for ever.

#### Scenario: Repositories with unusual names are left out

<!-- rule: Z6-227 -->

- **WHEN** Hugging Face returns a repository with an unusual name
- **THEN** It is not listed, as only names of letters, digits, hyphens, dots and underscores are used.

#### Scenario: A model without a download count is still listed

<!-- rule: Z6-361 -->

- **WHEN** a found repository has no download count
- **THEN** It is listed with 0.
- **NEVER** It is left out.

### Requirement: A Hugging Face model is checked before it can be added

A repository found or typed in the search SHALL be checked before it can be added, and only one that Handy can run SHALL be offered for adding; otherwise Handy SHALL say what is missing.

#### Scenario: An unchecked repository offers only Check

<!-- rule: Z7-279 -->

- **WHEN** a repository is listed that was not checked
- **THEN** Only Check is offered; Add comes after a check that found it usable.
- **NEVER** A model that cannot run is downloaded.

#### Scenario: A model that cannot run is marked with the reason

<!-- rule: G-511 -->

- **WHEN** a checked repository cannot run in Handy
- **THEN** It is marked with the reason and cannot be added.

#### Scenario: Not usable is a clear answer, not an error

<!-- rule: Z6-216 -->

- **WHEN** A repository was read but Handy cannot use it
- **THEN** The check succeeds with the answer "not compatible": the missing part is named, no files are listed and the size is 0.
- **NEVER** The model is offered for download.

#### Scenario: The shown size covers only the files Handy needs

<!-- rule: Z6-215 -->

- **WHEN** a repository is checked
- **THEN** The download size is the sum of the files Handy takes, in MB, rounded up.
- **NEVER** The size of the whole repository is shown.

#### Scenario: Several repositories can be checked at the same time

<!-- rule: Z7-273 -->

- **WHEN** Check is pressed for a repository
- **THEN** Only its line shows a spinner; other lines can be checked at the same time.

#### Scenario: A failed check gives the reason and can be repeated

<!-- rule: Z7-274 -->

- **WHEN** a check fails (no connection, unknown repository)
- **THEN** A message gives the reason and the Check button comes back.
- **NEVER** The line stays marked as not usable.

#### Scenario: Hugging Face unreachable is not the same as not usable

<!-- rule: Z7-210 -->

- **WHEN** Hugging Face cannot be reached or the repository does not exist
- **THEN** The check ends with the reason, which is also logged.
- **NEVER** The model is called not usable.

#### Scenario: A missing or private repository is an error with its reason

<!-- rule: Z6-231 -->

- **WHEN** the repository does not exist, is private, or Hugging Face is down
- **THEN** The check fails with the HTTP reason.
- **NEVER** It is shown as "no usable files".

#### Scenario: Spaces around a pasted name do no harm

<!-- rule: Z7-212 -->

- **WHEN** a repository name is pasted with spaces around it
- **THEN** The spaces are removed before the check.

#### Scenario: A name that is not owner/name is refused without a request

<!-- rule: Z6-230 -->

- **WHEN** A check is asked for a name that is not in the form owner/name
- **THEN** The error says that it is not a Hugging Face repository name, and nothing is requested.

### Requirement: Handy picks the Parakeet files it can run

From a repository Handy SHALL take only the files its own Parakeet engine needs, prefer the small versions, and refuse a repository in which one of them is missing.

#### Scenario: The small int8 files are preferred

<!-- rule: D-425 -->

- **WHEN** A repository has both the full and the int8 files of a model
- **THEN** The int8 files are downloaded.
- **NEVER** Gigabytes downloaded without need.

#### Scenario: Full-size weights in a second file come along

<!-- rule: H5-026 -->

- **WHEN** a Hugging Face repository has only the full-size Parakeet files and keeps the weights in a second file
- **THEN** That file is downloaded too.
- **NEVER** The model is listed as ready and fails to load.

#### Scenario: No encoder and decoder: refused with the file names

<!-- rule: K3-216 -->

- **WHEN** A repository has no pair of Parakeet encoder and decoder files (neither int8 nor full)
- **THEN** It is refused and the message names the two files that are looked for.
- **NEVER** Gigabytes are downloaded and then nothing can be read.

#### Scenario: No vocab.txt: refused with the file name

<!-- rule: K3-219 -->

- **WHEN** A repository has no vocab.txt
- **THEN** It is refused before the download and the missing file is named.

#### Scenario: The model's own audio preparation file is used when it has one

<!-- rule: K3-217 -->

- **WHEN** A repository brings its own audio preparation file (nemo128.onnx)
- **THEN** That one is used, not the one of Handy's own model.
- **NEVER** The model reads sound that was prepared for another model.

#### Scenario: A missing audio preparation file is taken from the built-in Parakeet

<!-- rule: Z6-212 -->

- **WHEN** A Hugging Face model has no audio preparation file (nemo128.onnx) and its name or a base model it declares says Parakeet TDT 0.6B or Parakeet Ultra
- **THEN** The model is usable, with the file of Handy's own Parakeet.
- **NEVER** A usable model is refused, or a model of another family gets a file that does not fit.

#### Scenario: Another family without that file is refused

<!-- rule: K3-218 -->

- **WHEN** A repository has no nemo128.onnx, and neither its name nor a base model it declares says Parakeet TDT 0.6B or Parakeet Ultra
- **THEN** It is refused with a text that says so.
- **NEVER** A model is added that gives nonsense.

#### Scenario: The answer tells when a file is borrowed

<!-- rule: Z6-214 -->

- **WHEN** a repository is checked and its preprocessor would come from another one
- **THEN** The answer says so in preprocessor_from_base, and the log notes it.

#### Scenario: Base models are read in every form Hugging Face uses

<!-- rule: Z6-228 -->

- **WHEN** the model card names one base model as text or several as a list
- **THEN** Both forms are read, and the base_model tags too.
- **NEVER** An Ultra model is refused because of the form.

#### Scenario: A base model tag is reduced to owner/name

<!-- rule: Z6-229 -->

- **WHEN** a tag says "base_model:finetune:owner/name"
- **THEN** Only owner/name is taken.

#### Scenario: Capitals in the name make no difference

<!-- rule: Z6-213 -->

- **WHEN** the repository name is written with capitals
- **THEN** It is recognised all the same.

#### Scenario: Files in a subfolder are not used

<!-- rule: Z6-234 -->

- **WHEN** a repository keeps its model files in a subfolder
- **THEN** They are not found and it is not usable.

### Requirement: Adding a Hugging Face model starts its download

A usable model SHALL be added with one press and downloaded like every other model, and SHALL stay in the list, complete or not, until it is deleted.

#### Scenario: The model is added, listed and downloaded by one press

<!-- rule: Z7-275 -->

- **WHEN** "Add and download" is pressed for a usable repository
- **THEN** It is added, the model list is read again and its download starts by itself.
- **NEVER** The model is added but the user has to look for its download.

#### Scenario: One model is added at a time

<!-- rule: G-512 -->

- **WHEN** a repository is being added
- **THEN** No second one can be added at the same time.

#### Scenario: A model that is already there is marked as added

<!-- rule: Z7-280 -->

- **WHEN** a checked repository is already in Handy
- **THEN** 'Added' is shown in place of the Add button.

#### Scenario: A model that cannot be added shows the reason

<!-- rule: Z7-276 -->

- **WHEN** a repository cannot be added
- **THEN** A message gives the reason, no download starts and the buttons work again.

#### Scenario: Missing or wrong files: nothing is added

<!-- rule: X-077 -->

- **WHEN** a Hugging Face model with missing or wrong files is added
- **THEN** It is refused with the reason and nothing is added.

#### Scenario: A model that was just added cannot be used yet

<!-- rule: Z3-172 -->

- **WHEN** A Hugging Face model was just added
- **THEN** It is listed as not downloaded.
- **NEVER** It can be chosen without files.

#### Scenario: Adding a listed model again changes nothing

<!-- rule: Z3-170 -->

- **WHEN** A Hugging Face model that is already listed is added again
- **THEN** The listed model is returned; its files and file list are not touched.
- **NEVER** A downloaded model is reset to not downloaded.

#### Scenario: An added model survives a restart before its download

<!-- rule: Z3-171 -->

- **WHEN** A Hugging Face model is added but not downloaded
- **THEN** Its file list with sizes and check sums is written to its folder first, so it is still listed after a restart and can be downloaded later.
- **NEVER** It disappears at the restart.

#### Scenario: An unfinished download survives a restart

<!-- rule: D-421 -->

- **WHEN** Handy starts with an unfinished Hugging Face download
- **THEN** It is still listed and can be resumed.

#### Scenario: A lost file list: add the model again

<!-- rule: D-420 -->

- **WHEN** The folder of an unfinished Hugging Face model has lost its file list (handy-hf.json) and Download is pressed
- **THEN** The download ends with an error that says to add the model again.

### Requirement: A Hugging Face model arrives file by file and appears as a whole

A Hugging Face model with several files SHALL be downloaded as one model with one progress bar, and SHALL appear only when every file is there and checked.

#### Scenario: The model folder appears in one step

<!-- rule: D-419 -->

- **WHEN** All files of a Hugging Face model are there and checked
- **THEN** The model folder appears under its real name in one step.
- **NEVER** A folder with only some of the files is listed as a model.

#### Scenario: One bar runs over all files

<!-- rule: K1-050 -->

- **WHEN** A Hugging Face model with several files is downloading
- **THEN** One bar runs over all files together, reported at most 10 times a second, and goes to 100 % after the last file was checked.
- **NEVER** The bar jumps back to 0 with every file.

#### Scenario: After a break the bar starts at what is already there

<!-- rule: K1-048 -->

- **WHEN** The download of a Hugging Face model goes on after a cancel or a restart
- **THEN** The bar starts at the size of the files that are already complete, not at 0; a file with another size than announced does not count.

#### Scenario: A file that had arrived completely is not asked for again

<!-- rule: D-417 -->

- **WHEN** A file of a Hugging Face model had arrived completely before a break but was not yet put in place
- **THEN** It is checked and used without asking the server again.

#### Scenario: Without resuming only that one file starts from zero

<!-- rule: D-418 -->

- **WHEN** The Hugging Face server does not support resuming
- **THEN** That file starts from zero.

#### Scenario: A refused file ends the download and keeps the others

<!-- rule: K1-049 -->

- **WHEN** Hugging Face answers a file request with an error (moved, blocked, too many requests)
- **THEN** The download ends with an error that names the file and the HTTP code; the files loaded so far stay for the next try.
- **NEVER** An error page is saved as part of the model.

### Requirement: Every Hugging Face file is checked before it is used

Handy SHALL compare the size of each file, and its SHA-256 checksum where Hugging Face gives one, before the file becomes part of a model.

#### Scenario: Size and checksum must both match

<!-- rule: F-233 -->

- **WHEN** A file of a Hugging Face model has arrived
- **THEN** Its size must be the announced one and, when Hugging Face gives a SHA-256 checksum, that must match too; a small file without a checksum is checked by its size only.

#### Scenario: A file with a wrong checksum is deleted

<!-- rule: F-227 -->

- **WHEN** A file from Hugging Face does not match its SHA-256 checksum
- **THEN** The file is refused and deleted, and the download fails.

#### Scenario: A file with a wrong size is deleted

<!-- rule: F-401 -->

- **WHEN** A Hugging Face part has the wrong size at its end
- **THEN** It is deleted and an error is given.
- **NEVER** The next try resumes a broken part.

#### Scenario: An unusable checksum is ignored, not held against the file

<!-- rule: Z6-235 -->

- **WHEN** Hugging Face lists a checksum that is not 64 hex digits
- **THEN** It is left out and only the size is checked.
- **NEVER** Every download of that file fails.

#### Scenario: The spelling of a checksum does not matter

<!-- rule: Z6-223 -->

- **WHEN** A checksum is written in capital letters or has bytes that begin with a zero
- **THEN** It is compared correctly, and a right file passes.
- **NEVER** A right file is refused because of the way its checksum is written.

#### Scenario: Large files are checked without filling the memory

<!-- rule: Z6-222 -->

- **WHEN** a file of several hundred MB is checked
- **THEN** It is read in pieces of 1 MB.
- **NEVER** The whole file is held in memory.

### Requirement: A Hugging Face model is tied to one version

Handy SHALL download the own files of a Hugging Face model from the version that was current when the model was added, so that later changes in the repository cannot mix into it. Only a file list stored without a version SHALL use the newest one.

#### Scenario: Every file comes from the version seen when adding

<!-- rule: Z6-218 -->

- **WHEN** A file of the own repository of a model is downloaded, and the commit of the model is stored
- **THEN** It comes from the commit seen when the model was added.
- **NEVER** Two versions of a repository are mixed.

#### Scenario: The checked list is the list that is downloaded

<!-- rule: Z6-233 -->

- **WHEN** the files of a repository are listed
- **THEN** The list is of the same commit that will be downloaded.

#### Scenario: No version named: the check fails

<!-- rule: Z6-232 -->

- **WHEN** Hugging Face names no commit
- **THEN** The check fails.
- **NEVER** The model is added without a fixed version.

#### Scenario: The borrowed audio preparation file is fixed in the app

<!-- rule: H5-027 -->

- **WHEN** the audio preprocessor is borrowed from the built-in Parakeet for another export
- **THEN** It comes from one fixed commit and its size and checksum are fixed in the app.
- **NEVER** A later change in that repository changes what users download.

#### Scenario: Only the borrowed file comes from another repository

<!-- rule: Z6-360 -->

- **WHEN** a file belongs to the model itself
- **THEN** It comes from the repository and commit of the model; only a borrowed file comes from its own source.
- **NEVER** The model file is fetched from the repository of the preprocessor.

#### Scenario: A malformed source for a file gives no request

<!-- rule: Z6-219 -->

- **WHEN** The stored file list names another source for a file, and it is not in the form owner/name@commit
- **THEN** No address is made and the download fails with that file named.
- **NEVER** A request goes to a made-up address.

#### Scenario: A model stored without a version uses the newest one

<!-- rule: Z6-217 -->

- **WHEN** The stored file list of a model has no valid commit, as from an older version of Handy
- **THEN** Its files come from "main", the newest version.
- **NEVER** The download address has an empty part.

#### Scenario: Only a real commit id gets into an address

<!-- rule: Z6-220 -->

- **WHEN** A commit id is read from Hugging Face or from a stored file list
- **THEN** Only 7 to 64 hex digits count.
- **NEVER** A path piece gets into the address.

#### Scenario: Add reads the repository again and ties the model to that version

<!-- rule: M3-018 -->

- **WHEN** a Hugging Face repository changed after it was checked, and Add is pressed for it
- **THEN** Handy reads and checks the repository again, and the new model is tied to the version of that moment; if Handy cannot run that version, nothing is added and the reason is shown.
- **NEVER** The file list of the earlier check is used for files that have changed since.

### Requirement: Added Hugging Face models are found again

A model from Hugging Face SHALL keep its place, its name and its origin across restarts and updates.

#### Scenario: Folder and id are hf-owner--name

<!-- rule: D-293 -->

- **WHEN** A Hugging Face model is stored
- **THEN** Its folder and id are hf-owner--name.
- **NEVER** Downloaded models not found after an update.

#### Scenario: Downloaded versions are listed after a restart

<!-- rule: D-291 -->

- **WHEN** Handy starts with downloaded Hugging Face models
- **THEN** Folders with a name that begins with "hf-" and a valid file list (handy-hf.json) are listed.
- **NEVER** A folder of another origin is listed.

#### Scenario: A renamed folder is not listed

<!-- rule: F-229 -->

- **WHEN** A model folder was renamed, or its file list belongs to another repository
- **THEN** It is not listed.

#### Scenario: The name shows where the model comes from

<!-- rule: Z6-221 -->

- **WHEN** a Hugging Face model is listed
- **THEN** It is named by the repository name without the owner, followed by "(Hugging Face)".

#### Scenario: Size over all files, no ratings

<!-- rule: Z3-166 -->

- **WHEN** A Parakeet model from Hugging Face is listed
- **THEN** Its name is made from the repository, its size from all its files (rounded up to MB), and it shows no accuracy and speed scores.

#### Scenario: The address of the model leads to Hugging Face

<!-- rule: Z3-167 -->

- **WHEN** A Parakeet model from Hugging Face is listed
- **THEN** It carries its hf:// address, so its download goes to Hugging Face and the versions window can show the repository.
- **NEVER** The download asks the built-in server.

#### Scenario: An added model can be taken off the list

<!-- rule: Z3-168 -->

- **WHEN** A Parakeet model from Hugging Face is listed
- **THEN** It counts as added by the user, so deleting it takes it off the list.
- **NEVER** It stays listed for ever.

### Requirement: Names from outside never lead out of the models folder

For models from Hugging Face, Handy SHALL accept only a plain repository name (owner/name), SHALL take only the fixed file names the model needs, and SHALL ignore a stored file list that has a folder or ".." in a name, so that a download writes only into the folders of its own model.

#### Scenario: A file name with a path is refused

<!-- rule: F-225 -->

- **WHEN** the stored file list of a Hugging Face model has a name with a folder or ".." in it when its download starts
- **THEN** The download is refused before any file is fetched; from the list on Hugging Face itself only the fixed file names the model needs are taken, and other names are ignored.
- **NEVER** A file is written into a folder that such a name points to.

#### Scenario: Only owner/name with plain characters is accepted

<!-- rule: F-231 -->

- **WHEN** A repository name from the user is used
- **THEN** Only owner/name passes, each part made of up to 96 letters, digits, hyphens, underscores or dots and not just "." or "..", and it gives a safe folder name.

#### Scenario: A bad repository name is refused before anything is written

<!-- rule: Z3-169 -->

- **WHEN** A repository name that is not owner/name is added
- **THEN** It is refused before anything is written.
- **NEVER** A folder is made outside the models folder.

#### Scenario: A stored list with a bad name is ignored

<!-- rule: D-294 -->

- **WHEN** A stored file list (handy-hf.json) holds a bad repository name or a file name with a path
- **THEN** The whole list is ignored.
- **NEVER** A path outside the folder of the model is used.
