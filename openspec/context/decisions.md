# Decisions

These are choices that look odd, slow or easy to simplify, but were made on purpose, most of them after
something had gone wrong. Changing one needs the maintainer's yes and an edit in this file.

## take-lifecycle

- **A take keeps the settings it started with.** Mode and engine are fixed when recording starts and used at
  stop. Changing a setting in the middle used to send the take down a path nobody had prepared, and it was
  lost. (0.30.0)
- **Any recording key finishes a running take, whichever key started it.** Pressing Transcribe in a Transcribe
  & Submit take used to do nothing but beep. The recorder is stopped under the key that started it; under the
  other one the microphone would stay on. (0.60.0)
- **Cancel delivers nothing, but keeps the words in History by default.** It works the same from the
  shortcut, the tray, the app and the command line. Throwing the take away is a choice in the settings.
  (0.63.0)
- **Cancel marks the take "deliver nothing" before it asks for the stop.** A key press that finishes the take
  may already be waiting in line; marked later, the cancelled text would still be pasted. (0.63.0)

## audio-capture

- **The microphone opens before the speech model starts loading.** Both need the same lock; in the other
  order the first words were lost while the model loaded. (0.41.0)
- **When the microphone and the PC's sound are recorded together, the microphone sets the pace.** An idle
  playback device delivers nothing at all, so a take that waited for it would hang. (1.6.0)
- **Drift between the two clocks is corrected in 10 ms steps, in quiet moments.** Many tiny corrections click
  and confuse the speech detection. (1.6.0)
- **Surround sound is taken from the front pair only.** Averaging all channels makes a call that plays in
  stereo so quiet that it is dropped as noise. (1.6.0)
- **A playback device that is missing or not clear is an error, not a guess.** The wrong device would record
  perfect silence, and nobody notices until the call is over. (1.6.0)
- **"Mute while recording" works only when the microphone alone is recorded.** With the PC's sound in the take
  it would mute what is being recorded. This is checked where the muting happens, because a restored settings
  file can hold both. (1.6.0)
- **The warm-up time is measured for each microphone, and the shortest of five cold starts counts.** A pause
  before the first word looks like a slow microphone; an average kept the message up for no reason. (2.2.0)
- **At stop, up to 3 seconds that the speech detection had rejected are kept if they sound like speech.** Soft
  last words were lost. The test compares with the loudness of the take itself, not with learnt background
  noise, because words missed earlier would spoil that measure. (2.0.5)
- **A microphone picked during a take is opened before the old one is closed.** The other way round, a
  microphone that does not open ended the recording. (2.7.0)

## music-playback-control

- **Handy pauses what is playing now, not a player the user picks.** Only players that Windows lists as playing are
  asked to pause, and only what Handy paused itself, and what is still paused, continues. (2.9.0)
- **Pause and Play are sent by name, never as a media key.** The key is a toggle and would start music the user
  had paused. (2.9.0)
- **Music is paused only when the microphone alone is recorded.** With the PC's sound in the take, Handy would
  pause what is being recorded. (2.9.0)
- **Music continues one second after the recording, not after the text.** The stop sound is over by then, and a
  long transcription must not keep the room silent. (2.9.0)
- **The level of a player is written to a file before it is lowered.** Windows keeps that level across restarts;
  after a crash the player would stay silent. (2.9.0)

## recording-durability

- **Audio is written to disk while you speak, in small pieces that can be read on their own.** After a crash
  only the last torn piece is missing. (0.11.0)
- **A take whose transcription failed is always kept, however short.** The audio is then the only copy of the
  words. (2.2.0)
- **A take's text file is written from the text that already exists.** Watching the recordings folder instead
  transcribed every take twice. (2.3.0)
- **A text file next to a recording is replaced or deleted only if it still holds exactly Handy's text.** It
  may be a note of the user's, or edited by hand. (2.3.0)

## take-transcription

- **Pieces for the speech engine and files on disk are cut independently.** Files last about 10 minutes, pieces
  end at a pause. When both used the same cut, a normal take was not transcribed until it was over. (0.11.2)
- **A piece holds at least 10 seconds of speech before it may be cut.** Shorter clips give the engine too
  little context and cost words. (2.2.0)
- **Stop waits until every piece is transcribed, not for a fixed time.** A limit of 30 seconds silently lost
  text on slow PCs. The 15 minutes in the code only guard against waiting for ever. (0.11.1)
- **Local transcriptions run one after the other behind one lock.** A second call at the same time fails at
  once and leaves a hole in the text.
- **One second of silence is added to the audio before a local engine reads it, for Whisper too.** Without it
  the last word is dropped when the audio ends suddenly. It is done in one place, not by the callers. (0.24.0,
  Whisper since 2.0.5)

## live-text

- **The preview is delivered only up to where it is settled; the rest is read again.** The last seconds of a
  preview often end in the middle of a word. If a reading failed or came back empty, the whole take is read
  again. (2.0.0, 2.8.1)
- **A stretch of speech counts as settled only if it holds a likely number of words.** Short clips sometimes
  come back empty, and the words in them were gone. (2.0.0)
- **Preview updates and "Undo last word" wait in one line, and none is dropped.** The preview runs a little
  behind the speech: a dropped update left out the last words before a pause, and an early undo would remove
  the wrong word. (1.11.0)

## transcription-failover

- **After one failure the rest of the take goes straight to the next model.** Trying the failed one again for
  every piece would mean one long wait after another. (2.4.0)
- **A switch is told once, and History names the model that did the work.** The user has to know when the audio
  went to a different service. (2.4.0)

## engine-selection

- **An online engine can be chosen before it is set up.** The setup needs it to be chosen first; checking it
  too early made it impossible to pick. (0.20.1)
- **"CPU only" never uses the graphics card, and an unknown card number is caught before loading.** The engine
  itself reports success in such a case while doing something else. (0.42.0)
- **Only the original model manager may stop the watcher that unloads idle models.** It used to stop when any
  temporary copy went away, and models stayed in memory for ever. (0.52.2)

## model-library

- **Every download attempt has its own identity.** A cancelled attempt that ends late must not remove or
  finish the files of the new one. (0.44.0)
- **Leftovers of unpacking are cleaned up only at startup.** Later, the same folder may belong to an unpacking
  that is still running. (0.45.0)
- **Handy brings the sound preparation step for Parakeet models itself.** Newer exports leave that file out,
  and they were refused as incomplete. (2.4.1)

## npu-engine-flm

- **FLM is started in its speech-only mode, and "ready" is read from its model list.** Newer versions refuse
  Whisper as the main model and have no health address any more. (0.38.0)
- **After a failed start, FLM is left alone for a minute.** Otherwise every take waits for the same failure.
  (0.38.0)
- **FLM's output is watched after the start, and an empty answer counts as an error.** The server looks
  healthy even when its speech model did not load. (0.46.0)
- **A leftover FLM is ended only if its command line is exactly Handy's.** Other programs use FLM too. (0.53.0)
- **Looking for FLM never runs it.** Running it opened a console window for a moment, and a blocked program
  looked as if it were there. (1.0.2)

## online-engines

- **OpenRouter and NVIDIA get the audio only after the take has ended.** Sent during the take, one network
  problem tore the text apart. (OpenRouter 0.23.0, NVIDIA 2.8.0)
- **Only the NVIDIA engine uses HTTP/2; everything else is held at HTTP/1.1.** The build option that NVIDIA
  needs would otherwise move all other connections as well. (2.8.0)

## stt-server

- **The text comes from pieces sent during the take; only the request for speakers sends the whole take.**
  Speaker names fit together only if one request hears everything. (2.5.0)

## speaker-diarization

- **The speaker model is the full-precision file, not the smaller one.** The built-in runtime cannot run the
  small one, and on a processor the large one is faster too. (2.5.2)
- **Speakers "after each take" use only models on this PC.** An online one would be sent every take a second
  time without being asked. (2.5.0)

## language-and-translation

- **With "Auto", no language is sent to a server.** Handy used to name English, and Whisper then translated
  other languages into English. (2.7.1)

## transcript-shaping

- **A repeated word is cleaned up only from the fourth time on, one of one or two letters from the third.**
  "Very, very good" is normal speech. The end of a sentence is never crossed. (0.38.0)
- **Text added before or after goes only into the delivered text, not into History.** Paste Last adds it when
  it pastes, so it would be there twice. (1.5.0)
- **A very short take that is only a stock phrase such as "Thank you." is not pasted.** Whisper makes these up
  from a brief noise. The text stays in History, and Paste Last still inserts it. (2.1.2)

## post-processing

- **The dictated words are sent as marked data, with a rule the user's prompt cannot remove.** Otherwise a
  dictated question is answered instead of cleaned up. (0.39.0)
- **"Disable thinking" is sent only in the form each kind of provider knows.** Strict servers refuse a request
  with a field they do not know. (0.39.0)

## text-delivery

- **The old clipboard comes back only after a delay.** Remote sessions fetch the clipboard late; putting it
  back at once made them paste the old text. For a remote window the longer remote delay always wins. (0.29.0,
  2.1.2)
- **The old clipboard comes back only if Handy's text is still on it.** Whatever the user copied in the
  meantime is newer and stays. Handy also knows its own leftover text, so that it is never kept as "the old
  clipboard" and put back for ever. (1.1.0)
- **With "Don't Modify Clipboard", a failed paste leaves the clipboard alone too.** The message points to
  History and Paste Last instead. (1.1.0)
- **Paste Last takes the text from memory; History is only for the time after a restart.** History is
  written in the background, so a quick press would insert the take before. (0.57.0)
- **Paste Last pastes when its keys are let go.** Keys still held down turn Ctrl+V into a different shortcut.
  (0.58.0, 0.59.0)
- **Handy never switches to typing by itself for remote desktops.** Version 1.2.0 did: the text arrived
  garbled and Enter came too early. (1.3.0)
- **For a remote window, Enter always waits a moment after the paste.** The pasted text is still on its way
  when the key arrives. (1.3.0)
- **The window in front is checked again before every step.** People switch windows while a take is being
  processed, and text or Enter must not land in the wrong one. (1.3.0)
- **On Windows, delivery runs outside the window thread, and only the clean-up of tray and pill goes back to
  it.** Delivery waits for up to seconds and would freeze the app. (0.56.0)

## jumper

- **Window and field are checked right before every key that is sent.** If they do not match, delivery stops;
  it never pastes on a guess. (0.41.0)
- **The field may belong to another process than its window.** Some chat apps are built like that and were
  refused. The check for password fields therefore asks the process that owns the field. (0.61.0)
- **A delivery never empties a slot.** Slots used to work only once, and people had to set them again after
  every take. (0.40.0)
- **The focus goes back only if the user has not switched windows.** Whoever moved on must not be pulled back.
  (0.31.0)
- **Window titles are not stored, only a fingerprint of them.** Titles contain names of people and documents.
  (0.42.0)
- **If several windows match, delivery does not choose.** Only a jump the user asks for may take the one on
  top. (0.42.0)
- **After an automatic Enter the focus stays for about 100 ms.** Going back at once lost the Enter. (0.53.0)
- **After a jump to a remote window the check is repeated for up to 250 ms.** Its inner field needs a moment to
  settle. The window must stay in front all the time and is never brought forward a second time. (0.56.0)

## shortcuts

- **An update never rewrites a saved shortcut.** Only missing ones are added; what "Reset" goes back to may
  change. (0.30.0, 1.4.0)
- **No default shortcut uses Ctrl+Alt with a letter or the space bar.** Windows reports AltGr as Ctrl+Alt, so
  such a shortcut takes a character away from many European keyboards. The Jumper's digits are the one
  exception. Tests guard this. (1.4.0)
- **On Windows, Alt in a shortcut means the left Alt key.** With AltGr counted in, typing an accented letter
  started shortcuts. (2.8.0)
- **A shortcut that Handy did not register is never unregistered.** Removing goes by key combination and would
  take away another action that uses the same keys. (1.7.0)
- **Cancel, Pause and Undo exist as shortcuts only during a take.** The rest of the time their keys belong to
  the other programs. (1.10.0)
- **On Linux with X11, letting go of push-to-talk counts only after 40 ms.** Key repeat sends false releases,
  which cut a take into many. (0.39.0)
- **Handy carries its own copy of the shortcut library, with one change.** While a key is held, the original
  checks for the release without a pause and keeps one processor core busy; the copy waits 10 ms between
  checks. (2.1.0)

## remote-shortcut-keeper

- **The keyboard hook exists only while a remote session has the keyboard.** The rest of the time Handy does
  not need to see keys. (2.1.0)
- **The hook is put back in front whenever a second passes without a key reaching it.** Some remote desktop
  programs install theirs again every 15 to 35 seconds, and the newest one gets the keys first. (2.1.4)
- **Keys that are down when the hook starts count as unknown and block shortcuts until they are let go.**
  Windows cannot tell which of them are really held, and a wrong guess starts an action nobody asked for.
  (2.1.0)
- **The hook does no slow work: no logging, no reading of settings.** Windows silently removes hooks that
  answer late. (2.1.0)
- **The log names only the kept shortcuts.** Ordinary typing must never end up in a log file. (2.1.3)

## keyboard-typer

- **The text to type lives only in memory.** It is often a password. (0.12.0)

## recording-overlay

- **The audio thread never asks a window anything; it reads a flag of its own.** Asking the window froze the
  app when a take was cancelled. (0.52.1)
- **The pill's page confirms that it was shown, and Handy repeats the message until it does.** After hours
  without use the first message can get lost. (2.8.0)
- **The pill is placed in physical pixels.** With screens of different scaling, scaled numbers put it in the
  wrong place. (2.8.0)
- **The progress figure slows down near the end, but never stands still or goes back.** Waiting at 99% looked
  like a hang. 100% means that the text is ready. (2.0.0, 2.0.4)
- **On Wayland there is no live text box.** There an app cannot say where its window goes. (2.0.1)

## history-library

- **The totals still count recordings that were cleaned up, but not those deleted by hand.** Clean-up is
  housekeeping; deleting means that nothing should be left. (1.5.0)
- **Text length is counted in characters, not words.** Chinese and Japanese have no spaces between words.
  (1.5.0)
- **Recordings over 10 minutes are rewritten into one stream before they play.** They are stored as several
  streams in one file, and the built-in player stops after the first. (2.3.1)

## history-retention

- **Only files that Handy made are ever deleted or renamed.** People keep their own notes in the same folder.
  (0.10.0)
- **Clean-up removes the audio and keeps the text.** Text takes no space, and it is what people come back for.
  (1.5.0)

## video-capture

- **One window, one take, one yes.** Windows only, no screens, and a choice is never stored: a forgotten choice
  would capture something private in a later take. (2.9.0)
- **The yellow border of Windows stays.** It is the sign that a window is being captured. (2.9.0)
- **FFmpeg is a separate program that Handy looks for or downloads on a click.** It is not in the installer; one
  fixed archive is accepted, checked by its SHA-256. (2.9.0)
- **The video is encoded on the processor, with two threads and below normal priority.** Neither the graphics
  driver nor the take is strained. (2.9.0)
- **The video file can be read up to the point where it breaks off.** FFmpeg writes it in short parts and closes
  it by itself when Handy is gone. (2.9.0)
- **The video has no sound.** The recording leaves pauses out, so it would not stay in step with the picture.
  (2.9.0)

## visual-notes

- **Pictures and video are files in a folder of their own, not rows in the database.** The history database and
  the backups stay as they were. (2.9.0)
- **The clean-up by number or age never takes a picture from an entry that stays.** Only the user deletes them. (2.9.0)
- **Handy brings no vision model and runs none.** It asks the provider the user has set up, on this PC or on
  another one, and the settings name the host. (2.9.0)
- **The answer of the model is streamed.** Many servers go on computing after Handy has hung up on a request that
  is not. (2.9.0)

## file-transcription

- **An update waits for a running file, and a file does not start during an update.** The part that knows
  whether a take is running knows nothing about files, so the updater asks separately. Otherwise the app would
  close in the middle of one. (2.0.0)

## watched-folders

- **Only files that appear after watching was switched on are transcribed.** Nobody expects a folder full of
  old recordings to be worked through. (0.36.0)
- **Folders have their own place for a loaded model, beside the one for dictation.** Swapping one place back
  and forth made the end of a take hang. (0.48.0)
- **An online model works on folders only if it is the dictation model or was picked for folders.** Otherwise a
  whole folder would leave the PC, and maybe cost money, without a clear choice. (2.2.1)

## app-navigation

- **In help mode the first click only ends help mode.** Asking what a control does must not change it. (2.0.0)
- **The built-in Back and Forward of the web view are always blocked.** They would leave the app's page; Handy
  has its own. (2.7.0)

## first-start-setup

- **Shortcuts are not registered before the setup has ended.** Registered earlier, each one was then reported
  as taken by another program. (2.0.0)
- **A chosen online engine counts as a model only once its address and key are there.** Otherwise a new user
  skips the model step and has nothing that can transcribe. (0.43.0, 0.54.0)

## guided-setups

- **With an online model, the setup shows live text as off but does not save that.** The user's own choice has
  to be back when a model on this PC is used again. (2.0.1)

## settings-store

- **A stored choice is never renamed or removed from the code, even when the app no longer offers it.** Old
  settings files and backups still hold it, and the whole file is read in one go. (1.0.0)
- **Settings are moved to a new form before anything is written.** An early write would drop the old fields
  that the move still needs. (0.54.0)

## backup-restore

- **Restoring settings or History needs a restart.** The running app holds its settings in memory and would
  write over the restored file. (0.25.0)

## install-and-startup

- **The program is still called `handy` and its identifier `pr.handy`, although the app is Handy Tool.** The
  place of settings, models and History depends on them, and so do scripts. (0.30.0)
- **There is one installer type for Windows, for one user and without administrator rights.** The updater can
  only replace that one; a second type would leave two copies on the PC. (1.0.0)
- **A portable copy does not touch the Windows autostart unless the user agrees.** It would switch off or
  redirect the autostart of an installed copy. (1.0.1)
- **The Visual C++ runtime files ship beside the program.** On a fresh PC they are missing and Handy did not
  start. (1.0.4)
- **The Vulkan graphics library is loaded at first use, not at startup.** On a PC without a Vulkan driver,
  Windows refused to start Handy at all; now it uses the processor. (2.1.4)
- **The installer of an update waits until the program file is free.** Handy may still be closing, above all
  with a large model loaded. (2.0.2)
- **The installer registers a quiet uninstall command.** Without it winget reported success and removed
  nothing. (2.0.3)
- **The oldest macOS version is 10.15.** The Whisper engine uses functions that older versions do not have.
  (1.0.3)

## app-updates

- **"Update now" skips the time window, but never the check for a running take or the signature.** The user
  asks for an earlier update, not for a lost take. (1.0.0)
- **The daily check is noted before the network is used.** A crash or a dead proxy would otherwise turn into
  endless tries. (1.0.0)
- **The time of the daily check is spread without any generated identifier.** One in the update code would look
  like tracking to everybody who reads it. (1.0.2)
- **The expected version is noted before the installer runs and compared at the next start.** Handy has to
  close for the installer and cannot see it fail. (1.6.2)

## network-proxy

- **Servers on this PC are never reached through the proxy.** A company proxy cannot reach them. (2.2.2)
- **"Automatically detect settings" alone is not followed.** It is on by default in Windows and would cost
  every PC a search before the first connection. (2.2.2)

## local-mcp-server

- **Keys for providers can be set through the server but are never sent back.** Callers only learn whether a
  key is there. (0.20.0)

## model-testing

- **The judge gets its instructions and all answers in one user message.** Small local models often ignore the
  separate system message and then judge without the answers. (0.17.0)

## token-count

- **Counts from OpenAI-style servers are corrected with a second request of one token.** Such servers add
  hidden tokens of their own to every request. (0.13.0)

## diagnostics

- **At the normal log level only the length of a text is logged, never the text.** People send their logs to
  get help. (1.0.0)
- **Old logs are compressed, and the newest 20 are kept for up to 30 days.** Before 1.0.0 they piled up for
  ever; compressed, more of the past fits into less space. (2.4.1)

## docs-consistency

- **The pages in `docs/` give the way to a setting in words, not in screenshots.** Pictures go out of date
  without a sign; words can be compared with the app's labels, and a script does that. (1.0.0)

## release-delivery

- **Builds are not tuned to the processor of the build machine.** Tuned ones crash on older PCs. (0.40.0)
- **The jobs that build the app get no keys; only one approved job signs.** Building runs all the code
  in the repository, contributions included. (1.6.2)
- **A release starts as a pre-release and becomes "Latest" only after its files were checked.** Handy asks the
  latest release for updates, so an empty one would stop updates for everybody. (1.6.2)
- **A signature that installed copies would not accept stops the release.** They trust one key only, and every
  other check would pass. (1.6.2)
- **All jobs build the commit that was published, not what the tag points to now.** A tag can be moved while a
  release waits for approval. (1.6.2)
- **The Rust version is fixed.** A newer one changed its folders, and the Windows build stopped. Move on
  together with the speech runtime library. (2.7.0)
