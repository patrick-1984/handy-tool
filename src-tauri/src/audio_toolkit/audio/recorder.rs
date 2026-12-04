use std::{
    collections::VecDeque,
    io::Error,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};

use cpal::{
    Device, Sample, SizedSample,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

use super::visualizer::{BarMeter, RoomFloor, TOO_QUIET_ABOVE_FLOOR_DB};
use crate::audio_toolkit::audio::mixer::{self, Downmix, SlaveRing, mix_into};
use crate::audio_toolkit::{
    VoiceActivityDetector,
    audio::{
        AudioVisualiser, ClosedChunk, FrameResampler, OpusChunkWriter, StartParams, glue_chunks,
    },
    constants,
    vad::{self, VadFrame},
};

/// Live preview callback: all kept audio of the take so far, and whether this
/// update ends an utterance (speech stopped, or the take was paused).
type SegmentCb = Arc<Mutex<Option<Arc<dyn Fn(Vec<f32>, bool) + Send + Sync + 'static>>>>;

/// What the overlay shows besides the spectrum levels.
#[derive(Clone, Copy, Debug, Default)]
pub struct MicState {
    /// The microphone is live (a cold one is not until it has warmed up).
    pub live: bool,
    /// Voice-like sound too quiet to be kept was heard just now.
    pub too_quiet: bool,
}

/// Spectrum levels for the overlay, and the microphone's state.
type LevelCb = Arc<dyn Fn(Vec<f32>, MicState) + Send + Sync + 'static>;
/// Reports a cold-started microphone's measured warm-up, in ms, with the name of
/// the device it was measured on (each microphone keeps its own measurements).
type WarmupCb = Arc<dyn Fn(&str, u32) + Send + Sync + 'static>;
/// The same report inside the worker, the device already filled in.
type WarmupReport = Arc<dyn Fn(u32) + Send + Sync + 'static>;

/// A microphone that takes longer than this from open to its first audio was
/// idle ("cold") - the only kind that fades in.
const COLD_START_MIN: Duration = Duration::from_millis(250);
/// 50 ms levels measured after a cold start (3 s) to find its warm-up.
const WARMUP_MEASURE_WINDOWS: usize = 60;
/// Below this a cold microphone is still sending digital silence (~ -100 dBFS):
/// a working one always has some noise. This PC's Realtek input sent 0.5 s of
/// exact zeros after a replug, then faded in.
const SILENT_SAMPLE: f32 = 1e-5;
const SILENT_DB: f32 = -100.0;
/// No room is this loud between words (speech is): a "floor" above it means
/// the warm-up measurement heard only speech and is not used.
const ROOM_MAX_DB: f32 = -45.0;
/// A cold microphone still silent this long after its first audio is shown as
/// live anyway (a muted one would otherwise say "Starting mic..." forever).
const SILENT_GIVE_UP: Duration = Duration::from_secs(3);

/// "Too quiet": a frame (30 ms) sounds a little like a voice at this speech
/// probability or more - the detector itself keeps frames only above 0.3.
const QUIET_PROB_MIN: f32 = 0.08;
/// ...and stands this far above the room's noise floor (the sound bars' threshold
/// anchor too, so they agree with the hint).
const QUIET_ABOVE_FLOOR_DB: f32 = TOO_QUIET_ABOVE_FLOOR_DB;
/// Frames looked back over (1.5 s), and how many must be such near-speech (0.7 s).
const QUIET_WINDOW_FRAMES: usize = 50;
const QUIET_NEEDED_FRAMES: usize = 23;
/// After a hint, frames before the next one may come (4.5 s).
const QUIET_COOLDOWN_FRAMES: usize = 150;
/// How long the pill shows the hint.
const QUIET_HINT_SHOWN: Duration = Duration::from_secs(2);

/// How much new speech triggers a live preview update between pauses.
const LIVE_PREVIEW_INTERVAL_SECS: f32 = 1.5;

/// A take paused this long releases the microphone device (the system mic
/// indicator goes out); resuming starts it again.
const PAUSE_RELEASES_MIC_AFTER: Duration = Duration::from_secs(10 * 60);
type ClosedChunkCb = Arc<Mutex<Option<Arc<dyn Fn(ClosedChunk) + Send + Sync + 'static>>>>;

/// File-storage chunking: don't split the `.opus` file before this (~10 min);
/// recordings shorter than this stay a single file. Past it, cut at silence.
const FILE_SOFT_SAMPLES: usize = 10 * 60 * 16_000;
/// Force a file cut even mid-speech (~11 min @ 16 kHz).
const FILE_HARD_SAMPLES: usize = 11 * 60 * 16_000;

/// Transcription segmenting (on-the-fly), in two stages, so even a 10-30 s take
/// is mostly transcribed by the time it stops. Independent of file chunking.
/// All lengths count KEPT speech (what the engine gets), not wall time.
///
/// Below this (~10 s) a segment is never cut: shorter clips lose context and
/// Whisper gets words wrong.
const SEG_MIN_SAMPLES: usize = 10 * 16_000;
/// Stage 1 (10-20 s): cut only at a clear pause - this much rejected input
/// after the speech detector's 450 ms hangover, i.e. ~0.7 s since the last
/// voiced frame (9 frames of 30 ms reach it, 8 do not).
const SEG_PAUSE_REJECTED_SAMPLES: usize = 16_000 / 4;
/// Stage 2 (20-45 s): cut at the first silence the detector reports (~0.48 s).
const SEG_SOFT_SAMPLES: usize = 20 * 16_000;
/// Force a transcription segment cut even mid-speech (~45 s) so an unbroken
/// monologue still streams to the engine.
const SEG_HARD_SAMPLES: usize = 45 * 16_000;

/// Why a transcription segment was cut (logged).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SegmentCut {
    /// 10-20 s of speech and a clear pause.
    Pause,
    /// 20 s of speech or more, at the first silence.
    Soft,
    /// 45 s of unbroken speech.
    Hard,
}

/// Whether to cut the transcription segment now: `kept` samples of speech in
/// it, `rejected` samples of input rejected since the detector last kept a
/// frame, `speech_ended` = the detector reported the end of an utterance on
/// this frame.
fn segment_cut(kept: usize, rejected: usize, speech_ended: bool) -> Option<SegmentCut> {
    if kept == 0 {
        None
    } else if kept >= SEG_HARD_SAMPLES {
        Some(SegmentCut::Hard)
    } else if kept >= SEG_SOFT_SAMPLES && speech_ended {
        Some(SegmentCut::Soft)
    } else if kept >= SEG_MIN_SAMPLES && rejected >= SEG_PAUSE_REJECTED_SAMPLES {
        Some(SegmentCut::Pause)
    } else {
        None
    }
}

/// Minimum interval between mic-level callbacks while NOT recording (~16 Hz).
/// The mic can be always-on, so idle spectrum updates are throttled to avoid
/// flooding the event system; recording keeps full rate so the overlay
/// visualizer stays smooth.
const LEVEL_IDLE_INTERVAL: Duration = Duration::from_millis(60);

enum Cmd {
    /// Begin recording. `Some(params)` streams chunked Opus to disk; `None`
    /// records to memory only (legacy / crash-safety-off path).
    Start(Option<StartParams>),
    Stop(mpsc::Sender<Vec<f32>>),
    /// Stop and discard everything (no reply, no files kept).
    Cancel,
    /// Stop taking in audio but keep the take open; `Resume` continues it.
    Pause,
    Resume,
    /// Cut the take's kept audio back to this many samples (undo last word),
    /// then reply, so the caller knows every later live-preview snapshot is cut.
    Cut(usize, usize, mpsc::Sender<()>),
    /// Reply with a copy of the take's kept audio so far (undo last word).
    Snapshot(mpsc::Sender<Vec<f32>>),
    /// Mid-take sound source change: mix this system-audio ring in from now on
    /// (`Some`), or stop mixing one once what it still holds has been mixed (`None`).
    SystemLeg(Option<Arc<Mutex<SlaveRing>>>),
    /// Mid-take sound source change: keep (`true`) or silence the microphone leg.
    MicLeg(bool),
    /// Mid-take microphone change: record from this stream from now on (2.7.0).
    SwapMaster(MasterSwap),
    Shutdown,
}

/// How long a microphone switched in mid-take may take to deliver its first audio.
const CANDIDATE_READY_TIMEOUT: Duration = Duration::from_secs(3);

/// Asks a stream that lives on its own thread to pause or play again.
enum ProducerCmd {
    Pause(mpsc::Sender<Result<(), String>>),
    Play(mpsc::Sender<Result<(), String>>),
}

/// A capture stream owned by its own thread (`cpal::Stream` cannot change
/// threads). Dropping this closes the stream and waits for its thread.
pub struct StreamProducer {
    ctl_tx: Option<mpsc::Sender<ProducerCmd>>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl StreamProducer {
    fn ask(&self, make: fn(mpsc::Sender<Result<(), String>>) -> ProducerCmd) -> Result<(), String> {
        let (tx, rx) = mpsc::channel();
        self.ctl_tx
            .as_ref()
            .ok_or("stream closed")?
            .send(make(tx))
            .map_err(|_| "stream closed".to_string())?;
        rx.recv_timeout(Duration::from_secs(2))
            .map_err(|_| "the stream did not answer".to_string())?
    }
}

impl Drop for StreamProducer {
    fn drop(&mut self) {
        // The thread waits on this channel; closing it ends the thread and the stream.
        self.ctl_tx.take();
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// The stream a take records from: the one opened with the recorder, or one
/// switched in during a take.
enum CaptureStream {
    Local(cpal::Stream),
    Producer(StreamProducer),
}

impl CaptureStream {
    fn pause(&self) -> Result<(), String> {
        match self {
            CaptureStream::Local(s) => s.pause().map_err(|e| e.to_string()),
            CaptureStream::Producer(p) => p.ask(ProducerCmd::Pause),
        }
    }

    fn play(&self) -> Result<(), String> {
        match self {
            CaptureStream::Local(s) => s.play().map_err(|e| e.to_string()),
            CaptureStream::Producer(p) => p.ask(ProducerCmd::Play),
        }
    }
}

/// A microphone opened for a mid-take switch and already delivering audio; the
/// take is unchanged until it is committed with [`AudioRecorder::commit_master`].
pub struct MasterCandidate {
    producer: StreamProducer,
    rx: mpsc::Receiver<Vec<f32>>,
    rate: u32,
    device: Device,
    errored: Arc<AtomicBool>,
}

struct MasterSwap {
    producer: StreamProducer,
    rx: mpsc::Receiver<Vec<f32>>,
    rate: u32,
    /// The candidate's own fault flag: checked before the old stream is let go.
    errored: Arc<AtomicBool>,
    /// Who decides first: the consumer taking it (SWAP_TAKEN) or the caller
    /// giving up waiting (SWAP_ABANDONED). Whatever loses goes the other way, so
    /// a late swap can never happen after the caller reported it failed.
    decision: Arc<AtomicU8>,
    reply: mpsc::Sender<Result<(), String>>,
}

const SWAP_PENDING: u8 = 0;
const SWAP_TAKEN: u8 = 1;
const SWAP_ABANDONED: u8 = 2;

/// Which side of the audio graph a capture device sits on: an ordinary input
/// (microphone) or an output endpoint captured via loopback (system audio).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndpointRole {
    Capture,
    RenderLoopback,
}

pub struct AudioRecorder {
    device: Option<Device>,
    cmd_tx: Option<mpsc::Sender<Cmd>>,
    /// Set by the CPAL error callback when the stream faults (device unplugged,
    /// endpoint invalidated, driver reset). The callback must stay trivial, so it
    /// only does a relaxed store - exactly like `first_buffer_seen`. Callers check
    /// `stream_faulted()` before REUSING an already-open recorder; without it a
    /// dead stream is silently kept and every later take returns no audio while
    /// the overlay still says "recording".
    stream_errored: Arc<AtomicBool>,
    /// Set by the worker when it could not negotiate a config, build the stream,
    /// or start it. Distinct from `stream_errored`, which only fires once a stream
    /// EXISTS and then faults: an arm failure means no stream was ever built, so the
    /// error callback can never fire and `stream_errored` stays false forever.
    /// Without this an always-on arm failure leaves is_open=true and every later
    /// take silently records nothing until the app restarts.
    arm_errored: Arc<AtomicBool>,
    /// The system-audio (loopback) leg, when one is open. The ring is shared with the
    /// owner thread's audio callback; the consumer pulls from it per master frame.
    sys_ring: Arc<Mutex<SlaveRing>>,
    sys_errored: Arc<AtomicBool>,
    sys_kill_tx: Option<mpsc::Sender<()>>,
    sys_handle: Option<std::thread::JoinHandle<()>>,
    /// Linear gain applied to the system leg before mixing.
    sys_gain: f32,
    /// Configured system-leg lag in ms; sizes the ring at arm time.
    sys_delay_ms: i32,
    worker_handle: Option<std::thread::JoinHandle<()>>,
    vad: Option<Arc<Mutex<Box<dyn vad::VoiceActivityDetector>>>>,
    level_cb: Option<LevelCb>,
    warmup_cb: Option<WarmupCb>,
    /// How long after its first audio a cold-started microphone counts as live.
    warmup_ms: Arc<AtomicU32>,
    /// Watch for speech too quiet to be kept (the "Too quiet" hint).
    quiet_hint: Arc<AtomicBool>,
    segment_cb: SegmentCb,
    closed_chunk_cb: ClosedChunkCb,
}

impl AudioRecorder {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        Ok(AudioRecorder {
            device: None,
            cmd_tx: None,
            stream_errored: Arc::new(AtomicBool::new(false)),
            arm_errored: Arc::new(AtomicBool::new(false)),
            sys_ring: Arc::new(Mutex::new(SlaveRing::new())),
            sys_errored: Arc::new(AtomicBool::new(false)),
            sys_kill_tx: None,
            sys_handle: None,
            sys_gain: 1.0,
            sys_delay_ms: 100,
            worker_handle: None,
            vad: None,
            level_cb: None,
            warmup_cb: None,
            warmup_ms: Arc::new(AtomicU32::new(0)),
            quiet_hint: Arc::new(AtomicBool::new(false)),
            segment_cb: Arc::new(Mutex::new(None)),
            closed_chunk_cb: Arc::new(Mutex::new(None)),
        })
    }

    pub fn with_vad(mut self, vad: Box<dyn VoiceActivityDetector>) -> Self {
        self.vad = Some(Arc::new(Mutex::new(vad)));
        self
    }

    pub fn with_level_callback<F>(mut self, cb: F) -> Self
    where
        F: Fn(Vec<f32>, MicState) + Send + Sync + 'static,
    {
        self.level_cb = Some(Arc::new(cb));
        self
    }

    /// Called once per cold microphone start with the device's name and its
    /// measured warm-up (ms).
    pub fn with_warmup_callback<F>(mut self, cb: F) -> Self
    where
        F: Fn(&str, u32) + Send + Sync + 'static,
    {
        self.warmup_cb = Some(Arc::new(cb));
        self
    }

    /// How long a cold start's first audio must age before the levels report
    /// the microphone as live (0 = at once). Set before `open()`.
    pub fn set_warmup_ms(&self, ms: u32) {
        self.warmup_ms.store(ms, Ordering::Relaxed);
    }

    /// Whether takes watch for speech too quiet to be kept. Read per frame.
    pub fn set_quiet_hint(&self, on: bool) {
        self.quiet_hint.store(on, Ordering::Relaxed);
    }

    /// Set the live preview callback: it fires every ~1.5 s of new speech and at
    /// each speech→silence boundary (or pause), with all kept audio of the take so
    /// far and whether the utterance just ended.
    pub fn set_segment_callback<F>(&self, cb: F)
    where
        F: Fn(Vec<f32>, bool) + Send + Sync + 'static,
    {
        *self.segment_cb.lock().unwrap() = Some(Arc::new(cb));
    }

    /// Clear the segment callback.
    pub fn clear_segment_callback(&self) {
        *self.segment_cb.lock().unwrap() = None;
    }

    /// Set a callback that fires each time a recording chunk is finalized
    /// (including the final chunk on stop). Receives the chunk's index, file
    /// path, and PCM samples (for background transcription).
    pub fn set_closed_chunk_callback<F>(&self, cb: F)
    where
        F: Fn(ClosedChunk) + Send + Sync + 'static,
    {
        *self.closed_chunk_cb.lock().unwrap() = Some(Arc::new(cb));
    }

    /// Clear the closed-chunk callback.
    pub fn clear_closed_chunk_callback(&self) {
        *self.closed_chunk_cb.lock().unwrap() = None;
    }

    /// Open the system-audio (loopback) leg alongside an already-open microphone.
    ///
    /// `cpal::Stream` is `!Send` on 0.16 (it holds a raw HANDLE), so the stream has to
    /// be built, played and dropped on ONE thread. This spawns a thread that does
    /// exactly that and then blocks until the kill channel closes - it never touches
    /// the pipeline itself, it only feeds the ring.
    ///
    /// Downmix is `FrontPair`, not the mean: a 5.1 endpoint carries a stereo meeting
    /// in FL/FR and a 6-channel mean is ~9.5 dB down, enough for the VAD to discard
    /// the far end as noise.
    pub fn open_system_audio(&mut self, device: Device) -> Result<(), Box<dyn std::error::Error>> {
        if self.sys_kill_tx.is_some() {
            return Ok(()); // already open
        }
        // Size the ring to the configured alignment BEFORE the callback can push to
        // it. The target is the delay, so this is the one place it can be applied.
        if let Ok(mut r) = self.sys_ring.lock() {
            *r = SlaveRing::with_target(mixer::target_from_delay_ms(self.sys_delay_ms));
        }
        let ring = Arc::clone(&self.sys_ring);
        let errored = Arc::clone(&self.sys_errored);
        errored.store(false, Ordering::Release);

        let (kill_tx, kill_rx) = mpsc::channel::<()>();
        let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(1);

        let handle = std::thread::spawn(move || {
            // Everything fallible reports through `ready_tx` exactly once; a panic
            // here would abort the PROCESS (Cargo.toml sets panic = "abort").
            let built = (|| -> Result<(cpal::Stream, u32, usize), String> {
                let config =
                    AudioRecorder::get_preferred_config_for(&device, EndpointRole::RenderLoopback)
                        .map_err(|e| format!("config: {e}"))?;
                let rate = config.sample_rate().0;
                let channels = config.channels() as usize;
                let stream = AudioRecorder::build_system_stream(
                    &device,
                    &config,
                    Arc::clone(&ring),
                    channels,
                    rate,
                    Arc::clone(&errored),
                )
                .map_err(|e| format!("build: {e}"))?;
                stream.play().map_err(|e| format!("play: {e}"))?;
                Ok((stream, rate, channels))
            })();

            match built {
                Ok((stream, rate, channels)) => {
                    log::info!(
                        "System audio capture open: {} Hz, {} channels",
                        rate,
                        channels
                    );
                    let _ = ready_tx.send(Ok(()));
                    // Hold the stream alive until close(). recv() returns the moment
                    // the sender drops, so teardown is immediate with no polling.
                    let _ = kill_rx.recv();
                    drop(stream);
                }
                Err(e) => {
                    errored.store(true, Ordering::Release);
                    let _ = ready_tx.send(Err(e));
                }
            }
        });

        // Bounded wait: the caller must learn about an arm failure BEFORE the take
        // starts, otherwise the overlay says "recording" over a leg that does not
        // exist. WASAPI Initialize is normally well under 100 ms.
        match ready_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => {
                self.sys_kill_tx = Some(kill_tx);
                self.sys_handle = Some(handle);
                Ok(())
            }
            Ok(Err(e)) => {
                let _ = handle.join();
                Err(Error::new(
                    std::io::ErrorKind::Other,
                    format!("system audio capture failed to start ({e})"),
                )
                .into())
            }
            Err(_) => {
                // Do NOT join here. The thread is stalled inside a COM call by
                // definition - that is why the timeout fired - so joining it would
                // block the caller unboundedly while it holds the recording-manager
                // locks, which is exactly what the timeout exists to prevent.
                // Dropping the kill sender lets the thread tear its own stream down
                // and exit if the call ever returns; it owns everything it touches.
                drop(kill_tx);
                self.sys_errored.store(true, Ordering::Release);
                Err(Error::new(
                    std::io::ErrorKind::TimedOut,
                    "system audio capture did not start within 3s",
                )
                .into())
            }
        }
    }

    /// Tear down the system-audio leg. Safe to call when it was never opened.
    pub fn close_system_audio(&mut self) {
        drop(self.sys_kill_tx.take());
        if let Some(h) = self.sys_handle.take() {
            let _ = h.join();
        }
        if let Ok(mut r) = self.sys_ring.lock() {
            r.clear();
        }
    }

    /// Set the linear gain applied to the system leg before mixing. Must be called
    /// before `open()`, since the consumer captures it at spawn time.
    pub fn set_system_audio_gain(&mut self, gain: f32) {
        self.sys_gain = gain;
    }

    /// Set how far the system leg lags the microphone, in milliseconds. Must be
    /// called before `open_system_audio()`, which is what sizes the ring.
    pub fn set_system_audio_delay_ms(&mut self, delay_ms: i32) {
        self.sys_delay_ms = delay_ms;
    }

    /// The shared system-audio ring, for the consumer to pull from.
    pub fn system_ring(&self) -> Arc<Mutex<SlaveRing>> {
        Arc::clone(&self.sys_ring)
    }

    /// True when the system-audio leg failed to arm or has faulted.
    pub fn system_audio_faulted(&self) -> bool {
        self.sys_errored.load(Ordering::Acquire)
    }

    /// Add the system-audio leg to a take in progress (a sound source change while
    /// recording). Only for a microphone master: the leg is opened as usual and the
    /// consumer starts mixing it from its next frame. Nothing captured before this
    /// call reaches the take - `open_system_audio` starts the ring empty.
    pub fn attach_system_audio(
        &mut self,
        device: Device,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.cmd_tx.is_none() {
            return Err(
                Error::new(std::io::ErrorKind::NotConnected, "recorder is not open").into(),
            );
        }
        self.open_system_audio(device)?;
        if let Err(e) = self.send(Cmd::SystemLeg(Some(Arc::clone(&self.sys_ring)))) {
            self.close_system_audio();
            return Err(e);
        }
        Ok(())
    }

    /// Remove the system-audio leg from a take in progress. The stream stops now,
    /// but the ring is NOT cleared: it is a delay line, so it still holds far-end
    /// audio captured before the switch, and the consumer keeps mixing it until it
    /// runs dry - the switch loses nothing. The recorder moves on to a new ring, so
    /// a leg attached again before that never resets the one still draining.
    pub fn detach_system_audio(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.send(Cmd::SystemLeg(None))?;
        drop(self.sys_kill_tx.take());
        if let Some(h) = self.sys_handle.take() {
            let _ = h.join();
        }
        self.sys_ring = Arc::new(Mutex::new(SlaveRing::new()));
        Ok(())
    }

    /// Keep or silence the microphone leg of a take in progress (System audio
    /// chosen while a microphone-driven take records: the microphone stays the
    /// clock, only its sound is left out).
    pub fn set_microphone_leg(&self, on: bool) -> Result<(), Box<dyn std::error::Error>> {
        self.send(Cmd::MicLeg(on))
    }

    /// Opens `device` on its own thread for a mid-take switch and waits until it
    /// delivers audio. Nothing about the take changes yet; dropping the result
    /// closes it again.
    pub fn open_master_candidate(
        device: Device,
        role: EndpointRole,
    ) -> Result<MasterCandidate, String> {
        let (sample_tx, rx) = mpsc::channel::<Vec<f32>>();
        let (ready_tx, ready_rx) = mpsc::channel::<Result<u32, String>>();
        let (ctl_tx, ctl_rx) = mpsc::channel::<ProducerCmd>();
        let errored = Arc::new(AtomicBool::new(false));
        let errored_cb = Arc::clone(&errored);
        let thread_device = device.clone();
        let handle = std::thread::Builder::new()
            .name("capture-switch".into())
            .spawn(move || {
                let config = match AudioRecorder::get_preferred_config_for(&thread_device, role) {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e.to_string()));
                        return;
                    }
                };
                let rate = config.sample_rate().0;
                let channels = config.channels() as usize;
                let seen = Arc::new(AtomicBool::new(false));
                let stream = match AudioRecorder::build_any_stream(
                    &thread_device,
                    &config,
                    sample_tx,
                    channels,
                    Instant::now(),
                    Arc::clone(&seen),
                    Arc::new(AtomicU64::new(0)),
                    errored_cb,
                    role,
                ) {
                    Ok(s) => s,
                    Err(e) => {
                        let _ = ready_tx.send(Err(e));
                        return;
                    }
                };
                if let Err(e) = stream.play() {
                    let _ = ready_tx.send(Err(e.to_string()));
                    return;
                }
                // Ready only once audio flows: a device that opens but stays silent
                // must not replace one that works.
                let deadline = Instant::now() + CANDIDATE_READY_TIMEOUT;
                while !seen.load(Ordering::Acquire) {
                    if Instant::now() >= deadline {
                        let _ = ready_tx.send(Err("no audio from it within 3 s".into()));
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                let _ = ready_tx.send(Ok(rate));
                while let Ok(cmd) = ctl_rx.recv() {
                    match cmd {
                        ProducerCmd::Pause(reply) => {
                            let _ = reply.send(stream.pause().map_err(|e| e.to_string()));
                        }
                        ProducerCmd::Play(reply) => {
                            let _ = reply.send(stream.play().map_err(|e| e.to_string()));
                        }
                    }
                }
                // The owner let go: the stream closes here, on its own thread.
            })
            .map_err(|e| e.to_string())?;
        let mut producer = StreamProducer {
            ctl_tx: Some(ctl_tx),
            handle: Some(handle),
        };
        match ready_rx.recv_timeout(CANDIDATE_READY_TIMEOUT + Duration::from_secs(2)) {
            Ok(Ok(rate)) => Ok(MasterCandidate {
                producer,
                rx,
                rate,
                device,
                errored,
            }),
            Ok(Err(e)) => Err(e),
            Err(_) => {
                // Still negotiating with the device: let the thread finish on its
                // own (it ends as soon as it sees the closed control channel).
                producer.ctl_tx.take();
                producer.handle.take();
                Err("the microphone did not start".into())
            }
        }
    }

    /// Records from `candidate` from now on, in the same take: what the previous
    /// microphone still had queued is kept, nothing else of the take changes.
    pub fn commit_master(&mut self, candidate: MasterCandidate) -> Result<(), String> {
        let tx = self.cmd_tx.as_ref().ok_or("the recorder is not open")?;
        let (reply_tx, reply_rx) = mpsc::channel();
        let MasterCandidate {
            producer,
            rx,
            rate,
            device,
            errored,
        } = candidate;
        let decision = Arc::new(AtomicU8::new(SWAP_PENDING));
        tx.send(Cmd::SwapMaster(MasterSwap {
            producer,
            rx,
            rate,
            errored: Arc::clone(&errored),
            decision: Arc::clone(&decision),
            reply: reply_tx,
        }))
        .map_err(|_| "the recorder has stopped".to_string())?;
        let outcome = match reply_rx.recv_timeout(Duration::from_secs(5)) {
            Ok(outcome) => outcome,
            Err(_) => {
                if decision
                    .compare_exchange(
                        SWAP_PENDING,
                        SWAP_ABANDONED,
                        Ordering::SeqCst,
                        Ordering::SeqCst,
                    )
                    .is_ok()
                {
                    return Err("the recorder did not take the new microphone".into());
                }
                // The consumer took it just now: its answer is on the way.
                reply_rx
                    .recv()
                    .map_err(|_| "the recorder has stopped".to_string())?
            }
        };
        outcome?;
        self.device = Some(device);
        // Faults of the retired stream must not count against the new one.
        self.stream_errored = errored;
        Ok(())
    }

    /// The name of the device the take records from (None while closed).
    pub fn device_name(&self) -> Option<String> {
        self.device.as_ref().and_then(|d| d.name().ok())
    }

    /// Open a capture stream. `role` says whether `device` is an ordinary input
    /// (microphone) or an output endpoint to be captured via loopback (system audio);
    /// the two negotiate their config completely differently.
    pub fn open(
        &mut self,
        device: Option<Device>,
        role: EndpointRole,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.worker_handle.is_some() {
            return Ok(()); // already open
        }

        // T-113 (finding 9): timestamp `open()` itself — the caller
        // (`start_microphone_stream`) only times the SYNCHRONOUS portion up
        // to the worker-thread spawn (near-instant: it's just a channel setup
        // + `thread::spawn` dispatch), which made "mic-ready" inaccurate —
        // the worker hadn't done any device negotiation yet. The two new log
        // lines below (config negotiated, stream playing) measure from THIS
        // point, decomposing on-demand mic-open latency into stages that
        // were previously invisible.
        let open_start = Instant::now();

        let (sample_tx, sample_rx) = mpsc::channel::<Vec<f32>>();
        let (cmd_tx, cmd_rx) = mpsc::channel::<Cmd>();

        let host = crate::audio_toolkit::get_cpal_host();
        let device = match device {
            Some(dev) => dev,
            None => host
                .default_input_device()
                .ok_or_else(|| Error::new(std::io::ErrorKind::NotFound, "No input device found"))?,
        };

        let thread_device = device.clone();
        let vad = self.vad.clone();
        // Move the optional level callback into the worker thread
        let level_cb = self.level_cb.clone();
        let warmup_cb = self.warmup_cb.clone();
        let warmup_ms = Arc::clone(&self.warmup_ms);
        let quiet_hint = Arc::clone(&self.quiet_hint);
        let segment_cb = self.segment_cb.clone();
        let closed_chunk_cb = self.closed_chunk_cb.clone();

        // T-113 (finding 9, audio-thread discipline): the CPAL data callback
        // must stay trivial — no logging/formatting/allocation on the audio
        // thread (CLAUDE.md's audio-callback discipline). It only stores a
        // flag + elapsed-nanos-since-`stream_start` into these atomics; the
        // CONSUMER thread (`run_consumer`, below) does the actual one-shot
        // `debug!` log after observing the flag. Previously the callback
        // called `log::debug!` directly on its first invocation, which
        // violated that discipline.
        let first_buffer_seen = Arc::new(AtomicBool::new(false));
        let first_buffer_nanos = Arc::new(AtomicU64::new(0));
        let first_buffer_seen_cb = Arc::clone(&first_buffer_seen);
        let first_buffer_nanos_cb = Arc::clone(&first_buffer_nanos);
        let stream_errored_cb = Arc::clone(&self.stream_errored);
        let arm_errored_worker = Arc::clone(&self.arm_errored);
        // A fresh open starts healthy - clear any fault from a previous stream, and
        // any arm failure from a previous open.
        self.stream_errored.store(false, Ordering::Relaxed);
        self.arm_errored.store(false, Ordering::Relaxed);

        // Only pass the ring when a system leg is actually open: `None` makes
        // apply_system_mix a no-op and leaves the microphone path untouched.
        let sys_ring_for_consumer = if self.sys_kill_tx.is_some() {
            Some(Arc::clone(&self.sys_ring))
        } else {
            None
        };
        let sys_gain = self.sys_gain;

        // The worker reports whether the stream actually started, so a device that
        // refuses to open (Windows microphone privacy switched off answers
        // E_ACCESSDENIED) fails the take instead of "recording" silence.
        let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

        let worker = std::thread::spawn(move || {
            // Cargo.toml sets panic = "abort", so ANY panic on this worker kills the
            // whole process with no log line. A render endpoint reaches this path on
            // its first call (it advertises no input configs - probe-verified), so a
            // negotiation failure has to be an error the caller can observe.
            let config = match AudioRecorder::get_preferred_config_for(&thread_device, role) {
                Ok(c) => c,
                Err(e) => {
                    log::error!("Capture device config negotiation failed: {e}");
                    arm_errored_worker.store(true, Ordering::Release);
                    let _ = ready_tx.send(Err(e.to_string()));
                    return;
                }
            };
            let config_negotiated_in = open_start.elapsed();
            log::debug!(
                "T-113: recorder worker config negotiated {:?} after open() was called",
                config_negotiated_in
            );

            let sample_rate = config.sample_rate().0;
            let channels = config.channels() as usize;
            // The warm-up measured on this open belongs to this device.
            let device_name = thread_device.name().unwrap_or_default();
            let warmup_cb: Option<WarmupReport> =
                warmup_cb.map(|cb| Arc::new(move |ms: u32| cb(&device_name, ms)) as WarmupReport);

            log::info!(
                "Using device: {:?}\nSample rate: {}\nChannels: {}\nFormat: {:?}",
                thread_device.name(),
                sample_rate,
                channels,
                config.sample_format()
            );

            // T-113: one-shot timestamp for stream-start→first-CPAL-buffer,
            // decoded by run_consumer from the atomics above. Combined with
            // start_microphone_stream()'s own "Microphone stream initialized
            // in {:?}" (which covers device negotiation up through here),
            // this decomposes the on-demand mic-open latency into "getting
            // the device ready" vs "device ready but CPAL hasn't delivered
            // audio yet".
            let stream_start = Instant::now();
            let stream = match AudioRecorder::build_any_stream(
                &thread_device,
                &config,
                sample_tx,
                channels,
                stream_start,
                Arc::clone(&first_buffer_seen_cb),
                Arc::clone(&first_buffer_nanos_cb),
                Arc::clone(&stream_errored_cb),
                role,
            ) {
                Ok(s) => s,
                Err(e) => {
                    log::error!("Capture stream construction failed: {e}");
                    arm_errored_worker.store(true, Ordering::Release);
                    let _ = ready_tx.send(Err(e));
                    return;
                }
            };

            if let Err(e) = stream.play() {
                log::error!("Capture stream failed to start: {e}");
                arm_errored_worker.store(true, Ordering::Release);
                let _ = ready_tx.send(Err(e.to_string()));
                return;
            }
            let _ = ready_tx.send(Ok(()));
            let stream_playing_in = open_start.elapsed();
            log::debug!(
                "T-113: recorder worker ready (stream playing) {:?} after open() was called",
                stream_playing_in
            );

            // keep the stream alive while we process samples
            run_consumer(
                CaptureStream::Local(stream),
                sample_rate,
                vad,
                sample_rx,
                cmd_rx,
                level_cb,
                warmup_cb,
                warmup_ms,
                quiet_hint,
                segment_cb,
                closed_chunk_cb,
                first_buffer_seen,
                first_buffer_nanos,
                config_negotiated_in,
                stream_playing_in,
                sys_ring_for_consumer,
                sys_gain,
            );
            // stream is dropped here, after run_consumer returns
        });

        // Bounded wait for the stream to start (normally well under 300 ms, even
        // from a cold device). A timeout is NOT a failure: a Bluetooth headset
        // switching profile can take seconds and then records normally.
        match ready_rx.recv_timeout(Duration::from_secs(3)) {
            Ok(Ok(())) => {}
            Ok(Err(e)) => {
                // The worker has already returned; nothing is left running.
                let _ = worker.join();
                return Err(Error::new(stream_error_kind(&e), e).into());
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {
                log::warn!("Capture stream did not report ready within 3s; continuing");
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                let _ = worker.join();
                return Err(Error::new(
                    std::io::ErrorKind::Other,
                    "capture worker exited before the stream started",
                )
                .into());
            }
        }

        self.device = Some(device);
        self.cmd_tx = Some(cmd_tx);
        self.worker_handle = Some(worker);

        Ok(())
    }

    /// Begin recording. If `params` is `Some`, the recording is also streamed to
    /// crash-safe Opus chunk files in `params.dir` (see [`OpusChunkWriter`]).
    pub fn start(&self, params: Option<StartParams>) -> Result<(), Box<dyn std::error::Error>> {
        // A recorder with no `cmd_tx` was never opened, or has been closed. Sending
        // nothing and returning Ok() reports a recording that does not exist:
        // `try_start_recording` reads this as success, the overlay says "recording",
        // and the take comes back empty. Fail loudly instead.
        let tx = self
            .cmd_tx
            .as_ref()
            .ok_or_else(|| Error::new(std::io::ErrorKind::NotConnected, "recorder is not open"))?;
        tx.send(Cmd::Start(params))?;
        Ok(())
    }

    pub fn stop(&self) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        // Check BEFORE creating the channel. Previously `resp_tx` was constructed
        // first, so when `cmd_tx` was `None` nothing consumed it, the sender stayed
        // alive in this scope, and `resp_rx.recv()` blocked the calling thread
        // forever - a hard hang, not an empty result.
        let tx = self
            .cmd_tx
            .as_ref()
            .ok_or_else(|| Error::new(std::io::ErrorKind::NotConnected, "recorder is not open"))?;
        let (resp_tx, resp_rx) = mpsc::channel();
        tx.send(Cmd::Stop(resp_tx))?;
        Ok(resp_rx.recv()?) // wait for the samples (and for chunk gluing to finish)
    }

    /// Stop recording and discard all audio + chunk files for this take.
    pub fn cancel(&self) -> Result<(), Box<dyn std::error::Error>> {
        let tx = self
            .cmd_tx
            .as_ref()
            .ok_or_else(|| Error::new(std::io::ErrorKind::NotConnected, "recorder is not open"))?;
        tx.send(Cmd::Cancel)?;
        Ok(())
    }

    fn send(&self, cmd: Cmd) -> Result<(), Box<dyn std::error::Error>> {
        let tx = self
            .cmd_tx
            .as_ref()
            .ok_or_else(|| Error::new(std::io::ErrorKind::NotConnected, "recorder is not open"))?;
        tx.send(cmd)?;
        Ok(())
    }

    /// Stop taking in audio without ending the take.
    pub fn pause(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.send(Cmd::Pause)
    }

    /// Continue a paused take.
    pub fn resume(&self) -> Result<(), Box<dyn std::error::Error>> {
        self.send(Cmd::Resume)
    }

    /// Queue the removal of the take's kept samples `from..to`. Commands run in
    /// order, so once queued the cut lands before any later Stop; the receiver
    /// gets a message when it has been made.
    pub fn send_cut(
        &self,
        from: usize,
        to: usize,
    ) -> Result<mpsc::Receiver<()>, Box<dyn std::error::Error>> {
        let (tx, rx) = mpsc::channel();
        self.send(Cmd::Cut(from, to, tx))?;
        Ok(rx)
    }

    /// A copy of the take's kept audio so far.
    pub fn snapshot(&self) -> Result<Vec<f32>, Box<dyn std::error::Error>> {
        let (tx, rx) = mpsc::channel();
        self.send(Cmd::Snapshot(tx))?;
        Ok(rx.recv_timeout(Duration::from_secs(1))?)
    }

    /// True when the CPAL error callback has reported a fault on the current
    /// stream. Consult this before reusing an open recorder.
    pub fn stream_faulted(&self) -> bool {
        // The SLAVE counts too. Without it, unplugging the playback endpoint in mixed
        // mode leaves a dead loopback leg attached: the microphone stays healthy, the
        // reuse check says "fine", and every later take records only the user's own
        // voice while the UI still reports system audio is being captured.
        self.stream_errored.load(Ordering::Relaxed)
            || self.arm_errored.load(Ordering::Acquire)
            || self.sys_errored.load(Ordering::Acquire)
    }

    pub fn close(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        // Tear the system-audio leg down first: it is independent of the consumer
        // thread, and leaving it running would hold the endpoint open forever.
        self.close_system_audio();
        if let Some(tx) = self.cmd_tx.take() {
            let _ = tx.send(Cmd::Shutdown);
        }
        if let Some(h) = self.worker_handle.take() {
            let _ = h.join();
        }
        self.device = None;
        Ok(())
    }

    /// Builds the input stream for whatever sample format `config` has.
    #[allow(clippy::too_many_arguments)]
    fn build_any_stream(
        device: &cpal::Device,
        config: &cpal::SupportedStreamConfig,
        sample_tx: mpsc::Sender<Vec<f32>>,
        channels: usize,
        stream_start: Instant,
        first_buffer_seen: Arc<AtomicBool>,
        first_buffer_nanos: Arc<AtomicU64>,
        stream_errored: Arc<AtomicBool>,
        role: EndpointRole,
    ) -> Result<cpal::Stream, String> {
        macro_rules! build {
            ($t:ty) => {
                AudioRecorder::build_stream::<$t>(
                    device,
                    config,
                    sample_tx,
                    channels,
                    stream_start,
                    first_buffer_seen,
                    first_buffer_nanos,
                    stream_errored,
                    role,
                )
                .map_err(|e| e.to_string())
            };
        }
        match config.sample_format() {
            cpal::SampleFormat::U8 => build!(u8),
            cpal::SampleFormat::I8 => build!(i8),
            cpal::SampleFormat::I16 => build!(i16),
            cpal::SampleFormat::I32 => build!(i32),
            cpal::SampleFormat::F32 => build!(f32),
            // panic = "abort" (Cargo.toml) makes any panic here a silent
            // whole-process death, and a loopback MASTER reaches this path in
            // system-audio-only mode.
            other => Err(format!("unsupported sample format {other:?}")),
        }
    }

    fn build_stream<T>(
        device: &cpal::Device,
        config: &cpal::SupportedStreamConfig,
        sample_tx: mpsc::Sender<Vec<f32>>,
        channels: usize,
        stream_start: Instant,
        first_buffer_seen: Arc<AtomicBool>,
        first_buffer_nanos: Arc<AtomicU64>,
        stream_errored: Arc<AtomicBool>,
        role: EndpointRole,
    ) -> Result<cpal::Stream, cpal::BuildStreamError>
    where
        T: Sample + SizedSample + Send + 'static,
        f32: cpal::FromSample<T>,
    {
        // A render endpoint opened as the MASTER (system-audio-only mode) must fold
        // the same way the mixed slave does. The plain mean puts a 5.1 endpoint
        // carrying its meeting in FL/FR about 9.5 dB down - quiet enough for the VAD
        // to discard the far end as noise rather than merely sound faint.
        let downmix = match role {
            EndpointRole::RenderLoopback => Downmix::FrontPair,
            EndpointRole::Capture => Downmix::Mean,
        };
        let mut output_buffer = Vec::new();

        let stream_cb = move |data: &[T], _: &cpal::InputCallbackInfo| {
            // T-113 (finding 9): the audio callback stays trivial — two
            // atomic stores, nothing else; no logging, formatting, or any
            // other non-trivial work happens here. The CONSUMER thread
            // (`run_consumer`) emits the actual one-shot `debug!` after
            // observing `first_buffer_seen`.
            //
            // Adversarial-review finding 9: the timestamp is stored BEFORE
            // the flag is published, and the publish/observe pair uses
            // Release/Acquire rather than Relaxed on both sides. With
            // Relaxed on both, there is no happens-before relationship
            // between the two independent atomics, so the consumer thread
            // could observe `first_buffer_seen == true` before
            // `first_buffer_nanos`'s store became visible to it and log a
            // bogus 0ns startup latency. This callback is only ever invoked
            // from CPAL's single dedicated audio thread, so a plain
            // load-check + two stores (no `swap`/CAS) is safe — nothing else
            // ever writes these atomics concurrently with this callback.
            if !first_buffer_seen.load(Ordering::Relaxed) {
                first_buffer_nanos
                    .store(stream_start.elapsed().as_nanos() as u64, Ordering::Relaxed);
                first_buffer_seen.store(true, Ordering::Release);
            }
            output_buffer.clear();

            if channels == 1 {
                // Direct conversion without intermediate Vec
                output_buffer.extend(data.iter().map(|&sample| sample.to_sample::<f32>()));
            } else {
                // Convert to mono directly
                let frame_count = data.len() / channels;
                output_buffer.reserve(frame_count);

                let mut scratch: Vec<f32> = Vec::with_capacity(channels);
                for frame in data.chunks_exact(channels) {
                    scratch.clear();
                    scratch.extend(frame.iter().map(|&sample| sample.to_sample::<f32>()));
                    output_buffer.push(downmix.fold(&scratch, channels));
                }
            }

            // A closed receiver means this stream is being retired (or the
            // recorder closed): nothing to do, and no logging on the audio thread.
            let _ = sample_tx.send(output_buffer.clone());
        };

        device.build_input_stream(
            &config.clone().into(),
            stream_cb,
            move |err| {
                // Audio-callback discipline: one relaxed store, nothing else.
                stream_errored.store(true, Ordering::Relaxed);
                log::error!("Stream error: {}", err);
            },
            None,
        )
    }

    /// Which side of the audio graph a capture device sits on.
    ///
    /// A WASAPI *render* endpoint opened for input gives loopback capture (cpal ORs
    /// `AUDCLNT_STREAMFLAGS_LOOPBACK` automatically), but it advertises no INPUT
    /// configs at all - probe-verified on real hardware: `supported_input_configs`
    /// returns 0 ranges and `default_input_config()` errors. Its only buildable
    /// config is the endpoint's own output mix format.
    /// Build the loopback capture stream. Its callback does the minimum the repo's
    /// audio-thread discipline allows: fold to mono, resample, push into the ring, and
    /// one relaxed store on error. No logging on the happy path, no allocation beyond
    /// a reusable scratch buffer.
    fn build_system_stream(
        device: &cpal::Device,
        config: &cpal::SupportedStreamConfig,
        ring: Arc<Mutex<SlaveRing>>,
        channels: usize,
        in_rate: u32,
        errored: Arc<AtomicBool>,
    ) -> Result<cpal::Stream, cpal::BuildStreamError> {
        // The loopback leg arrives at the endpoint's mix rate (48 kHz in practice) and
        // must reach the pipeline's 16 kHz; the ring is defined in 16 kHz samples, so
        // the conversion happens here on the owner thread.
        let mut resampler = FrameResampler::new(
            in_rate as usize,
            constants::WHISPER_SAMPLE_RATE as usize,
            Duration::from_millis(30),
        );
        let mut mono: Vec<f32> = Vec::with_capacity(4096);
        let err_cb = Arc::clone(&errored);

        device.build_input_stream(
            &config.clone().into(),
            move |data: &[f32], _: &cpal::InputCallbackInfo| {
                mono.clear();
                let ch = channels.max(1);
                for frame in data.chunks_exact(ch) {
                    mono.push(Downmix::FrontPair.fold(frame, ch));
                }
                resampler.push(&mono, |out| {
                    if let Ok(mut r) = ring.lock() {
                        r.push(out);
                    }
                });
            },
            move |e| {
                err_cb.store(true, Ordering::Relaxed);
                log::error!("System audio stream error: {e}");
            },
            None,
        )
    }

    pub fn get_preferred_config_for(
        device: &cpal::Device,
        role: EndpointRole,
    ) -> Result<cpal::SupportedStreamConfig, Box<dyn std::error::Error>> {
        match role {
            EndpointRole::Capture => Self::get_preferred_config(device),
            EndpointRole::RenderLoopback => {
                // Do NOT run the 16 kHz preference scan here: WASAPI shared mode
                // delivers the endpoint's mix format regardless of what is asked for.
                // FrameResampler already handles 48k->16k for ordinary microphones.
                Ok(device.default_output_config()?)
            }
        }
    }

    fn get_preferred_config(
        device: &cpal::Device,
    ) -> Result<cpal::SupportedStreamConfig, Box<dyn std::error::Error>> {
        let supported_configs = device.supported_input_configs()?;
        let mut best_config: Option<cpal::SupportedStreamConfigRange> = None;

        // Try to find a config that supports 16kHz, prioritizing better formats
        for config_range in supported_configs {
            if config_range.min_sample_rate().0 <= constants::WHISPER_SAMPLE_RATE
                && config_range.max_sample_rate().0 >= constants::WHISPER_SAMPLE_RATE
            {
                match best_config {
                    None => best_config = Some(config_range),
                    Some(ref current) => {
                        // Prioritize F32 > I16 > I32 > others
                        let score = |fmt: cpal::SampleFormat| match fmt {
                            cpal::SampleFormat::F32 => 4,
                            cpal::SampleFormat::I16 => 3,
                            cpal::SampleFormat::I32 => 2,
                            _ => 1,
                        };

                        if score(config_range.sample_format()) > score(current.sample_format()) {
                            best_config = Some(config_range);
                        }
                    }
                }
            }
        }

        if let Some(config) = best_config {
            return Ok(config.with_sample_rate(cpal::SampleRate(constants::WHISPER_SAMPLE_RATE)));
        }

        // If no config supports 16kHz, fall back to default
        Ok(device.default_input_config()?)
    }
}

/// Tracks a recording: the Opus file chunk(s) written for storage (cut at
/// ~10 min) and the transcription segments cut at silence (~20-45 s) that are
/// handed to the background transcription pipeline. File chunking and
/// transcription segmenting are fully independent — the segments are what get
/// transcribed on the fly; the file chunks are just durable storage.
struct ChunkState {
    dir: PathBuf,
    ts: u64,
    // --- Opus file storage (~10-min chunks) ---
    /// 1-based index of the current (open) file chunk.
    file_index: usize,
    writer: Option<OpusChunkWriter>,
    file_samples: usize,
    closed_paths: Vec<PathBuf>,
    /// False after a write error (disk full) — recording continues without files.
    enabled: bool,
    // --- transcription segments (on-the-fly) ---
    /// 0-based index of the next transcription segment (for ordered join).
    seg_index: usize,
    seg_pcm: Vec<f32>,
    seg_samples: usize,
    /// Audio that came in since the last segment cut, kept or not (for the
    /// stop log: how much of it the detector kept).
    seg_in_samples: usize,
    /// Input rejected since the detector last kept a frame (the pause so far,
    /// after its hangover). Reset by every kept frame.
    seg_rejected: usize,
}

impl ChunkState {
    fn start(dir: PathBuf, ts: u64) -> Self {
        let mut s = Self {
            dir,
            ts,
            file_index: 0,
            writer: None,
            file_samples: 0,
            closed_paths: Vec::new(),
            enabled: true,
            seg_index: 0,
            seg_pcm: Vec::new(),
            seg_samples: 0,
            seg_in_samples: 0,
            seg_rejected: 0,
        };
        s.open_next_file();
        s
    }

    fn chunk_path(&self, index: usize) -> PathBuf {
        self.dir
            .join(format!("handy-{}-chunk-{}.opus", self.ts, index))
    }

    fn full_path(&self) -> PathBuf {
        self.dir.join(format!("handy-{}.opus", self.ts))
    }

    fn open_next_file(&mut self) {
        self.file_index += 1;
        self.file_samples = 0;
        if !self.enabled {
            self.writer = None;
            return;
        }
        let path = self.chunk_path(self.file_index);
        match OpusChunkWriter::create(&path) {
            Ok(w) => self.writer = Some(w),
            Err(e) => {
                log::warn!("Failed to start recording chunk {:?}: {}", path, e);
                self.writer = None;
                self.enabled = false;
            }
        }
    }

    /// Feed a frame of speech: write it to the current Opus file and accumulate
    /// it into the current transcription segment.
    fn push_speech(&mut self, samples: &[f32]) {
        if let Some(w) = self.writer.as_mut() {
            if w.write_frame(samples).is_err() {
                log::warn!("Opus chunk write failed (disk full?); disabling chunk recording");
                self.writer = None;
                self.enabled = false;
            }
        }
        self.file_samples += samples.len();
        self.seg_pcm.extend_from_slice(samples);
        self.seg_samples += samples.len();
        self.seg_rejected = 0;
    }

    /// Finalize the current Opus file chunk (rename temp→final) and open the
    /// next one. Storage only — does not touch transcription segments.
    fn close_file_chunk(&mut self) {
        if let Some(w) = self.writer.take() {
            match w.finalize() {
                Ok(p) => self.closed_paths.push(p),
                Err(e) => log::warn!("Failed to finalize file chunk {}: {}", self.file_index, e),
            }
        }
        self.open_next_file();
    }

    /// Take the current transcription segment's PCM for background transcription.
    fn take_segment(&mut self) -> ClosedChunk {
        let index = self.seg_index;
        let pcm = std::mem::take(&mut self.seg_pcm);
        self.seg_index += 1;
        self.seg_samples = 0;
        self.seg_in_samples = 0;
        ClosedChunk { index, pcm }
    }

    /// Discard the in-progress file and delete all finalized chunk files for
    /// this take (used on cancel).
    fn discard_all(&mut self) {
        if let Some(w) = self.writer.take() {
            w.discard();
        }
        for p in self.closed_paths.drain(..) {
            let _ = std::fs::remove_file(&p);
        }
    }
}

/// Process one resampled 16 kHz frame: run VAD, then feed every active sink —
/// the full-recording PCM accumulator, the current Opus chunk (if chunked), the
/// live-segment callback (if set), and chunk cuts at silence (if chunked). These
/// are independent: e.g. Live mode with crash-safe recording both emits live
/// segments AND writes Opus chunks.
///
/// NOTE: `out_buf` accumulates the whole recording. A future optimization can
/// skip this in pure-chunked mode (transcription there is per-chunk), bounding
/// memory for very long recordings.
/// What the consumer mixes into each master frame: the system-audio leg (when one is
/// attached) and whether the microphone leg is heard. Set at open; a sound source
/// change during a take changes it through `Cmd::SystemLeg` / `Cmd::MicLeg`.
struct LiveMix {
    /// The system-audio leg's ring, or `None` for a plain microphone take - which is
    /// what keeps the default path byte-identical.
    sys_ring: Option<Arc<Mutex<SlaveRing>>>,
    /// Legs removed mid-take, oldest first: each is still pulled until it runs dry,
    /// so the far end it buffered before the switch (its delay) still reaches the
    /// take. A leg attached meanwhile waits behind them (its ring keeps filling), so
    /// the audio from before and after a quick off-and-on switch arrives in order,
    /// neither lost nor laid over each other.
    draining: Vec<Arc<Mutex<SlaveRing>>>,
    /// False while the microphone leg is left out (System audio chosen mid-take).
    mic_on: bool,
    /// Linear gain applied to the system leg before mixing.
    sys_gain: f32,
}

impl LiveMix {
    fn new(sys_ring: Option<Arc<Mutex<SlaveRing>>>, sys_gain: f32) -> Self {
        Self {
            sys_ring,
            draining: Vec::new(),
            mic_on: true,
            sys_gain,
        }
    }

    /// Mix the legs into a master frame, in place.
    ///
    /// Every frame goes through here, including the ones drained at `Cmd::Stop`:
    /// keeping it in ONE place is what stops the stop-path quietly delivering unmixed
    /// audio. With no system leg and the microphone on this is a no-op and the master
    /// frame is untouched - which is what makes "mixed mode with nothing playing is
    /// bit-identical to mic-only" true.
    fn apply(&mut self, frame: &mut [f32], scratch: &mut Vec<f32>) {
        if !self.mic_on {
            frame.fill(0.0);
        }
        while let Some(ring) = self.draining.first().cloned() {
            let Ok(mut r) = ring.lock() else {
                self.draining.remove(0);
                continue;
            };
            if r.is_empty() {
                drop(r);
                self.draining.remove(0);
                continue;
            }
            r.pull(frame.len(), scratch);
            mix_into(frame, scratch, self.sys_gain);
            return;
        }
        let Some(ring) = self.sys_ring.clone() else {
            return;
        };
        let Ok(mut r) = ring.lock() else { return };
        r.pull(frame.len(), scratch);
        mix_into(frame, scratch, self.sys_gain);
    }

    /// `Cmd::SystemLeg`: a new ring is mixed from now on (after any still
    /// draining); `None` lets the current one drain first.
    fn set_system(&mut self, ring: Option<Arc<Mutex<SlaveRing>>>) {
        match ring {
            Some(ring) => {
                if self
                    .sys_ring
                    .as_ref()
                    .is_some_and(|r| Arc::ptr_eq(r, &ring))
                {
                    return;
                }
                // The same ring sent back while it drains: it simply stays attached.
                self.draining.retain(|r| !Arc::ptr_eq(r, &ring));
                if let Some(old) = self.sys_ring.replace(ring) {
                    self.draining.push(old);
                }
            }
            None => {
                if let Some(old) = self.sys_ring.take() {
                    self.draining.push(old);
                }
            }
        }
    }

    /// The microphone leg's sound is left out (its frames still clock the take).
    fn mic_muted(&self) -> bool {
        !self.mic_on
    }

    /// Everything still buffered, in order: the draining legs, then the attached
    /// one (`Cmd::Stop` flushes it as the take's tail).
    fn drain_all(&mut self) -> Vec<f32> {
        let mut tail = Vec::new();
        for ring in self.draining.iter().chain(self.sys_ring.iter()) {
            if let Ok(mut r) = ring.lock() {
                tail.extend(r.drain());
            }
        }
        tail
    }

    /// A ring still draining from a mid-take switch belongs to that take only.
    fn end_take(&mut self) {
        self.draining.clear();
    }
}

/// At stop, up to this much audio the speech detector had rejected since it
/// last kept a frame is kept after all. The detector needs two voiced frames in
/// a row to start keeping audio again after a pause, and it can misjudge speech
/// at a normal level: a take stopped ~2 s after a pause lost those 2 s from both
/// its file and its text (2.0.4, confirmed by the user).
const STOP_TAIL_KEEP_SAMPLES: usize = 3 * 16_000;
/// The detector's frame: 30 ms at 16 kHz, what the FrameResampler hands out
/// (and the only size Silero accepts).
const VAD_FRAME_SAMPLES: usize = 480;
/// A rejected frame counts as sound at most this far below the take's own
/// speech level. No separate noise floor: one learnt from the gaps between
/// words is poisoned by a word the detector missed there (and a microphone
/// that sends digital zeros between words has no room noise to learn), while
/// noise more than this far below the speech is excluded by this rule anyway.
const STOP_TAIL_BELOW_SPEECH_DB: f32 = 15.0;
/// ...never below this (dBFS)...
const STOP_TAIL_SOUND_DBFS: f32 = -50.0;
/// ...or, before the take has kept any speech, from this level.
const STOP_TAIL_NO_SPEECH_DBFS: f32 = -40.0;
/// Only kept frames the detector was this sure of set the speech level - not
/// the hangover it keeps after speech, which is mostly the room.
const STOP_TAIL_SPEECH_PROB: f32 = 0.5;
/// The tail is kept only when it holds this much CONTINUOUS sound: speech runs
/// for hundreds of milliseconds, a key click or a cough does not, and a take
/// that ends in silence gets no extra audio (on which Whisper can invent words).
const STOP_TAIL_MIN_RUN_SAMPLES: usize = 16_000 / 4;

/// What the speech detector rejected since it last kept a frame (the newest
/// STOP_TAIL_KEEP_SAMPLES of it, each frame with its level), for a stop to
/// keep, and the take's speech level, to tell speech from noise.
#[derive(Default)]
struct StopTail {
    /// Each rejected frame with its level (dBFS).
    frames: VecDeque<(Vec<f32>, f32)>,
    samples: usize,
    /// Highest speech probability among the rejected frames (for the log).
    max_prob: f32,
    /// Running level of the kept frames the detector was sure were speech (dB).
    speech_db: Option<f32>,
}

impl StopTail {
    /// The detector kept a frame at `level_db` (speech probability `prob`):
    /// what it rejected before is not a tail, and a frame it was sure of
    /// updates the speech level.
    fn kept(&mut self, level_db: f32, prob: Option<f32>) {
        self.clear_frames();
        if prob.is_some_and(|p| p >= STOP_TAIL_SPEECH_PROB) {
            self.speech_db = Some(match self.speech_db {
                Some(db) => db + 0.05 * (level_db - db),
                None => level_db,
            });
        }
    }

    /// The detector rejected `frame` (at `level_db`).
    fn rejected(&mut self, frame: &[f32], level_db: f32, prob: Option<f32>) {
        self.frames.push_back((frame.to_vec(), level_db));
        self.samples += frame.len();
        while self.samples > STOP_TAIL_KEEP_SAMPLES {
            match self.frames.pop_front() {
                Some((old, _)) => self.samples -= old.len(),
                None => break,
            }
        }
        if let Some(p) = prob {
            self.max_prob = self.max_prob.max(p);
        }
    }

    /// The longest run of consecutive rejected frames loud enough to be
    /// speech, in samples.
    fn longest_sound_run(&self) -> usize {
        let threshold = sound_threshold_db(self.speech_db);
        let (mut run, mut longest) = (0, 0);
        for (frame, level) in &self.frames {
            run = if *level >= threshold {
                run + frame.len()
            } else {
                0
            };
            longest = longest.max(run);
        }
        longest
    }

    /// The rejected audio, oldest first, and empties the tail.
    fn take(&mut self) -> Vec<f32> {
        let out = self
            .frames
            .iter()
            .flat_map(|(f, _)| f.iter().copied())
            .collect();
        self.clear_frames();
        out
    }

    fn clear_frames(&mut self) {
        self.frames.clear();
        self.samples = 0;
        self.max_prob = 0.0;
    }

    /// A new take (or a pause/resume boundary): nothing carries over.
    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// The level from which a rejected frame counts as sound, given the take's
/// speech level (None before it has kept any speech).
fn sound_threshold_db(speech_db: Option<f32>) -> f32 {
    match speech_db {
        Some(db) => (db - STOP_TAIL_BELOW_SPEECH_DB).max(STOP_TAIL_SOUND_DBFS),
        None => STOP_TAIL_NO_SPEECH_DBFS,
    }
}

/// Whether a stop keeps the rejected tail: it holds enough continuous sound.
fn keep_stop_tail(longest_sound_run: usize) -> bool {
    longest_sound_run >= STOP_TAIL_MIN_RUN_SAMPLES
}

/// The level of `samples` in dBFS (-120 for silence).
fn level_dbfs(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return -120.0;
    }
    let mean_sq = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
    10.0 * mean_sq.max(1e-12).log10()
}

/// Notices someone speaking too quietly to be heard: frames that sound a
/// little like a voice (speech probability from QUIET_PROB_MIN, below the
/// detector's own threshold) and stand out from the room's noise floor, but are
/// not kept - for about 0.7 s within 1.5 s. Silence and steady noise sit at the
/// floor; music and typing score far lower as speech.
#[derive(Default)]
struct QuietDetector {
    /// Tracks the quiet frames: follows the level down at once, rises slowly.
    floor: RoomFloor,
    recent: VecDeque<bool>,
    near: usize,
    cooldown: usize,
}

impl QuietDetector {
    /// Takes one frame; true when the hint should show now.
    fn observe(&mut self, level_db: f32, kept: bool, prob: f32) -> bool {
        let floor_db = self.floor.observe(level_db);
        let near = !kept && prob >= QUIET_PROB_MIN && level_db >= floor_db + QUIET_ABOVE_FLOOR_DB;
        self.recent.push_back(near);
        self.near += near as usize;
        if self.recent.len() > QUIET_WINDOW_FRAMES {
            self.near -= self.recent.pop_front().unwrap_or(false) as usize;
        }
        if self.cooldown > 0 {
            self.cooldown -= 1;
            return false;
        }
        if self.near >= QUIET_NEEDED_FRAMES {
            self.cooldown = QUIET_COOLDOWN_FRAMES;
            self.recent.clear();
            self.near = 0;
            return true;
        }
        false
    }
}

/// The level (dBFS) of each 50 ms of a cold start's first 3 s.
struct WarmupMeter {
    window: usize,
    sum_sq: f64,
    count: usize,
    levels: Vec<f32>,
}

impl WarmupMeter {
    fn new(sample_rate: u32) -> Self {
        Self {
            window: (sample_rate as usize / 20).max(1),
            sum_sq: 0.0,
            count: 0,
            levels: Vec::with_capacity(WARMUP_MEASURE_WINDOWS),
        }
    }

    /// Takes in audio; returns the levels once, when the 3 s are complete.
    fn push(&mut self, samples: &[f32]) -> Option<Vec<f32>> {
        if self.levels.len() >= WARMUP_MEASURE_WINDOWS {
            return None;
        }
        for &s in samples {
            self.sum_sq += s as f64 * s as f64;
            self.count += 1;
            if self.count == self.window {
                let rms = (self.sum_sq / self.count as f64).sqrt();
                self.levels.push((20.0 * rms.max(1e-6).log10()) as f32);
                self.sum_sq = 0.0;
                self.count = 0;
                if self.levels.len() == WARMUP_MEASURE_WINDOWS {
                    return Some(self.levels.clone());
                }
            }
        }
        None
    }
}

/// How long a cold-started microphone took to reach its normal level, in ms,
/// from the level of each 50 ms since its first audio: from its first sound
/// (digital silence before it is not counted - the pill waits for sound anyway)
/// to the start of the first half-second that stays within 6 dB of the room's
/// noise floor (the second-quietest 50 ms of the later half; the quietest
/// could be a one-off dropout). A Realtek input was seen starting 15-20 dB
/// quiet and fading in; the first words spoken into that were dropped as noise.
///
/// The floor is the room between words, not a typical level: with speech in
/// the later half, a "typical" level is a speech level, and the room noise
/// before the first word (a microphone that is plainly live) read as a fade-in
/// - a Logitech BRIO measured 1.8 s of "warm-up" that was only the pause
/// before the user spoke (2026-10-12).
///
/// None when the 3 s say nothing either way, and nothing is recorded: a
/// microphone that stayed silent, or a later half with no sign of the room
/// (its quietest level louder than any room, or too seldom heard - speech
/// throughout). A guess there would teach the pill a wait that is not real,
/// or a 0 that hides a real fade-in.
fn warmup_from_levels(levels: &[f32]) -> Option<u32> {
    let sound = levels.iter().position(|&l| l > SILENT_DB)?;
    let levels = &levels[sound..];
    // Dropouts of digital silence are not the room.
    let mut later: Vec<f32> = levels[levels.len() / 2..]
        .iter()
        .copied()
        .filter(|&l| l > SILENT_DB)
        .collect();
    if later.is_empty() {
        return None;
    }
    later.sort_by(f32::total_cmp);
    let floor = later[1.min(later.len() - 1)];
    let at_floor = later.iter().filter(|&&l| l <= floor + 6.0).count();
    if floor > ROOM_MAX_DB || at_floor * 5 < later.len() {
        return None;
    }
    // Settled = the start of a full half-second (10 windows) at the room's
    // level; never settling within the 3 s says nothing reliable.
    let settled = levels
        .windows(10)
        .position(|run| run.iter().all(|&l| l >= floor - 6.0))?;
    Some(settled as u32 * 50)
}

#[allow(clippy::too_many_arguments)]
fn process_frame(
    samples: &[f32],
    recording: bool,
    vad: &Option<Arc<Mutex<Box<dyn vad::VoiceActivityDetector>>>>,
    chunk: &mut Option<ChunkState>,
    out_buf: &mut Vec<f32>,
    segment_start_idx: &mut usize,
    segment_cb: &SegmentCb,
    closed_chunk_cb: &ClosedChunkCb,
    stop_tail: &mut StopTail,
) {
    if !recording {
        return;
    }
    if let Some(chunk) = chunk.as_mut() {
        chunk.seg_in_samples += samples.len();
    }

    // Run VAD and append the speech samples while the lock is held (the speech
    // slice borrows the VAD guard). Defer cut/segment side effects until after
    // the lock is released.
    let speech_ended;
    {
        if let Some(vad_arc) = vad {
            let level_db = level_dbfs(samples);
            let mut det = vad_arc.lock().unwrap();
            let kept = match det.push_frame(samples).unwrap_or(VadFrame::Speech(samples)) {
                VadFrame::Speech(buf) => {
                    out_buf.extend_from_slice(buf);
                    if let Some(chunk) = chunk.as_mut() {
                        chunk.push_speech(buf);
                    }
                    true
                }
                VadFrame::Noise => false,
            };
            let prob = det.last_probability();
            if kept {
                stop_tail.kept(level_db, prob);
            } else {
                stop_tail.rejected(samples, level_db, prob);
                if let Some(chunk) = chunk.as_mut() {
                    chunk.seg_rejected += samples.len();
                }
            }
            speech_ended = det.speech_ended();
        } else {
            out_buf.extend_from_slice(samples);
            if let Some(chunk) = chunk.as_mut() {
                chunk.push_speech(samples);
            }
            speech_ended = false;
        }
    }

    if let Some(chunk) = chunk.as_mut() {
        // File storage: cut the .opus file at the first silence after ~10 min
        // (hard cut at 11 min). Storage only — no transcription tied to this.
        let file_cut = (chunk.file_samples >= FILE_SOFT_SAMPLES && speech_ended)
            || chunk.file_samples >= FILE_HARD_SAMPLES;
        if file_cut && chunk.file_samples > 0 {
            chunk.close_file_chunk();
        }

        // Transcription: cut a segment (see segment_cut: a clear pause after
        // 10 s of speech, any silence after 20 s, forced at 45 s) and hand it
        // to the background transcription pipeline, so it is transcribed WHILE
        // recording continues and stop has little left to do.
        if let Some(reason) = segment_cut(chunk.seg_samples, chunk.seg_rejected, speech_ended) {
            log::info!(
                "Transcription segment cut ({reason:?}): {} ms of speech, pause {} ms",
                chunk.seg_samples * 1000 / 16_000,
                chunk.seg_rejected * 1000 / 16_000
            );
            let seg = chunk.take_segment();
            if let Some(cb) = closed_chunk_cb.lock().unwrap().as_ref() {
                cb(seg);
            }
        }
    }

    // Live transcription: emit accumulated audio as a segment (no-op if no
    // segment callback is set, i.e. outside Live mode).
    let should_emit = if speech_ended && *segment_start_idx < out_buf.len() {
        true
    } else if *segment_start_idx < out_buf.len() {
        let samples_since_last = out_buf.len() - *segment_start_idx;
        samples_since_last as f32 / 16000.0 >= LIVE_PREVIEW_INTERVAL_SECS
    } else {
        false
    };
    if should_emit {
        if let Some(cb) = segment_cb.lock().unwrap().as_ref() {
            let all_audio = out_buf.clone();
            if !all_audio.is_empty() {
                cb(all_audio, speech_ended);
            }
        }
        *segment_start_idx = out_buf.len();
    }
}

/// Send the bars' levels to the overlay: at full rate while a take records,
/// throttled while idle (the always-on mic would otherwise flood the event system).
fn emit_level(
    level_cb: &Option<LevelCb>,
    buckets: Vec<f32>,
    taking: bool,
    last_level_emit: &mut Option<Instant>,
    quiet_until: Option<Instant>,
    live: bool,
) {
    let Some(cb) = level_cb else { return };
    let now = Instant::now();
    if taking || last_level_emit.map_or(true, |t| now.duration_since(t) >= LEVEL_IDLE_INTERVAL) {
        *last_level_emit = Some(now);
        let too_quiet = quiet_until.is_some_and(|until| now < until);
        cb(buckets, MicState { live, too_quiet });
    }
}

/// Classify a capture-stream start failure. Windows answers E_ACCESSDENIED
/// (0x80070005) when microphone access is switched off in its privacy settings;
/// the message text is localized, the HRESULT is not.
fn stream_error_kind(message: &str) -> std::io::ErrorKind {
    let m = message.to_ascii_lowercase();
    if m.contains("0x80070005") || m.contains("e_accessdenied") {
        std::io::ErrorKind::PermissionDenied
    } else {
        std::io::ErrorKind::Other
    }
}

#[allow(clippy::too_many_arguments)]
fn run_consumer(
    // Paused for a long pause (releases the device), replaced by a mid-take
    // microphone switch.
    mut stream: CaptureStream,
    in_sample_rate: u32,
    vad: Option<Arc<Mutex<Box<dyn vad::VoiceActivityDetector>>>>,
    mut sample_rx: mpsc::Receiver<Vec<f32>>,
    cmd_rx: mpsc::Receiver<Cmd>,
    level_cb: Option<LevelCb>,
    warmup_cb: Option<WarmupReport>,
    warmup_ms: Arc<AtomicU32>,
    quiet_hint: Arc<AtomicBool>,
    segment_cb: SegmentCb,
    closed_chunk_cb: ClosedChunkCb,
    // T-113 (finding 9): the audio callback (`build_stream`'s `stream_cb`)
    // only stores into these atomics — trivial, lock-free, no logging. This
    // consumer thread does the actual one-shot `debug!` once it observes the
    // flag, keeping the log call entirely off the audio thread.
    first_buffer_seen: Arc<AtomicBool>,
    first_buffer_nanos: Arc<AtomicU64>,
    // Precomputed on the worker thread, NOT re-measured here: reading
    // `open_start.elapsed()` from this loop would fold in a `process_frame` pass
    // and a loop turn, contaminating the very number this exists to report.
    config_negotiated_in: Duration,
    stream_playing_in: Duration,
    // The system-audio leg, when mixing. `None` for a plain microphone take, which is
    // what keeps the default path byte-identical.
    sys_ring: Option<Arc<Mutex<SlaveRing>>>,
    sys_gain: f32,
) {
    // The legs mixed into each frame; a mid-take source change updates it.
    let mut live_mix = LiveMix::new(sys_ring, sys_gain);
    // Reused across every frame so the hot path allocates nothing.
    let mut mix_buf: Vec<f32> = Vec::with_capacity(1024);
    let mut mix_scratch: Vec<f32> = Vec::with_capacity(1024);
    let mut frame_resampler = FrameResampler::new(
        in_sample_rate as usize,
        constants::WHISPER_SAMPLE_RATE as usize,
        Duration::from_millis(30),
    );

    let mut processed_samples = Vec::<f32>::new();
    let mut recording = false;
    // A paused take stays open (`recording` stays true) but takes in no audio.
    let mut paused = false;
    let mut paused_since: Option<Instant> = None;
    // True once a long pause has stopped the device (PAUSE_RELEASES_MIC_AFTER).
    let mut mic_released = false;
    let mut segment_start_idx: usize = 0;
    // When chunked Opus recording is active this is `Some`; otherwise we
    // accumulate full PCM in `processed_samples` (live / crash-safety-off).
    let mut chunk_state: Option<ChunkState> = None;

    // ---------- sound bars setup ---------------------------------------- //
    // The pill's sound bars show what is RECORDED: the 16 kHz frames after the legs
    // are mixed - the microphone, the system audio, or both. (They used to be read
    // from the master device's own input before the mix, so with Microphone + system
    // audio they showed the microphone alone.) Their height is each frame's level
    // above the room, as the "Too quiet" hint measures it (see BarMeter).
    // 16 bars, low to high pitch, in the middle of the pill.
    const BUCKETS: usize = 16;
    const WINDOW_SIZE: usize = 512;
    let mut bars = BarMeter::new(
        AudioVisualiser::new(
            constants::WHISPER_SAMPLE_RATE,
            WINDOW_SIZE,
            BUCKETS,
            400.0,  // vocal_min_hz
            4000.0, // vocal_max_hz
        )
        // A voice has most of its energy low: measured over 12 of this PC's takes,
        // the right half of the bars averaged 0.01-0.03 against 0.23-0.28 on the left.
        // +8 dB per octave above 500 Hz evens that out, so every bar takes part.
        .with_tilt(8.0, 500.0),
    );
    // Last time the level callback fired while idle (see LEVEL_IDLE_INTERVAL).
    let mut last_level_emit: Option<Instant> = None;
    // T-113 (finding 9): one-shot — only the FIRST loop iteration after the
    // audio callback flags `first_buffer_seen` logs the stream-start→
    // first-buffer latency; every later iteration is steady-state and not
    // interesting for start-latency.
    let mut first_buffer_logged = false;
    // Known at the first audio: whether this was a cold start (COLD_START_MIN).
    // Only a cold start is measured for its warm-up, and only its levels say
    // "not live yet": while it still sends digital silence, and then until its
    // expected fade-in has passed since its first sound.
    let mut cold_start: Option<bool> = None;
    let mut first_audio_at: Option<Instant> = None;
    let mut first_sound_at: Option<Instant> = None;
    let mut warmup_meter = WarmupMeter::new(in_sample_rate);
    // The "Too quiet" hint: near-speech the detector drops, and until when the
    // pill says so.
    let mut quiet = QuietDetector::default();
    let mut quiet_until: Option<Instant> = None;
    // What the detector rejected since it last kept a frame (see StopTail).
    let mut stop_tail = StopTail::default();

    loop {
        // Acquire pairs with the callback's Release publish (finding 9): this
        // guarantees the `first_buffer_nanos` store above is visible here
        // once the flag reads true, never a stale/default 0ns.
        if !first_buffer_logged && first_buffer_seen.load(Ordering::Acquire) {
            first_buffer_logged = true;
            let to_first_buffer = Duration::from_nanos(first_buffer_nanos.load(Ordering::Relaxed));
            // INFO, not debug: release builds log at INFO, so a debug! line here can
            // never reach the users whose capture latency we are trying to measure.
            // One line, once per open, with every phase broken out.
            log::info!(
                "capture-latency: open->config {:?} | config->playing {:?} | playing->first-buffer {:?} | TOTAL open->audio {:?}",
                config_negotiated_in,
                stream_playing_in.saturating_sub(config_negotiated_in),
                to_first_buffer,
                stream_playing_in + to_first_buffer
            );
        }

        // Bounded wait: commands (Stop/Cancel/Shutdown) must be processed even
        // when NO audio is flowing (e.g. the input stream died mid-recording) —
        // a blocking recv here would make stop_recording() hang forever.
        let raw = match sample_rx.recv_timeout(Duration::from_millis(100)) {
            Ok(s) => Some(s),
            Err(mpsc::RecvTimeoutError::Timeout) => None, // fall through to commands
            Err(mpsc::RecvTimeoutError::Disconnected) => break, // stream closed
        };

        if let Some(raw) = raw {
            // ---------- cold-start warm-up ------------------------------- //
            let first_at = *first_audio_at.get_or_insert_with(Instant::now);
            let cold = *cold_start.get_or_insert_with(|| {
                let to_first = Duration::from_nanos(first_buffer_nanos.load(Ordering::Acquire));
                stream_playing_in + to_first >= COLD_START_MIN
            });
            if cold {
                if let Some(levels) = warmup_meter.push(&raw) {
                    let warmup = warmup_from_levels(&levels);
                    let shown: Vec<String> = levels.iter().map(|l| format!("{l:.0}")).collect();
                    let measured = match warmup {
                        Some(ms) => format!("{ms} ms"),
                        None => "not measurable (no room noise heard), not kept".to_string(),
                    };
                    log::info!(
                        "Microphone warm-up after a cold start: {measured} (dBFS per 50 ms: {})",
                        shown.join(" ")
                    );
                    if let (Some(cb), Some(ms)) = (&warmup_cb, warmup) {
                        cb(ms);
                    }
                }
            }
            if first_sound_at.is_none() && raw.iter().any(|s| s.abs() > SILENT_SAMPLE) {
                first_sound_at = Some(Instant::now());
            }
            // A microphone left out mid-take has nothing left to warm up.
            let mic_muted = live_mix.mic_muted();
            let live = mic_muted
                || !cold
                || first_sound_at.is_some_and(|at| {
                    at.elapsed() >= Duration::from_millis(warmup_ms.load(Ordering::Relaxed) as u64)
                })
                || first_at.elapsed() >= SILENT_GIVE_UP;

            // ---------- pipeline ----------------------------------------- //
            // "Too quiet" is about the user's voice: not while the microphone is left out.
            let watch_quiet =
                recording && !paused && !mic_muted && quiet_hint.load(Ordering::Relaxed);
            let mut mixed_levels: Option<Vec<f32>> = None;
            frame_resampler.push(&raw, &mut |frame: &[f32]| {
                mix_buf.clear();
                mix_buf.extend_from_slice(frame);
                live_mix.apply(&mut mix_buf, &mut mix_scratch);
                let level_db = level_dbfs(&mix_buf);
                if let Some(levels) = bars.push(&mix_buf, level_db) {
                    mixed_levels = Some(levels);
                }
                let kept_before = processed_samples.len();
                process_frame(
                    &mix_buf,
                    recording && !paused,
                    &vad,
                    &mut chunk_state,
                    &mut processed_samples,
                    &mut segment_start_idx,
                    &segment_cb,
                    &closed_chunk_cb,
                    &mut stop_tail,
                );
                if watch_quiet {
                    let kept = processed_samples.len() > kept_before;
                    let prob = vad
                        .as_ref()
                        .and_then(|v| v.lock().ok().and_then(|d| d.last_probability()));
                    if let Some(prob) = prob {
                        if quiet.observe(level_db, kept, prob) {
                            quiet_until = Some(Instant::now() + QUIET_HINT_SHOWN);
                            log::info!(
                                "Too quiet: voice-like sound the speech detector is not keeping (floor {:.0} dBFS)",
                                quiet.floor.db()
                            );
                        }
                    }
                }
            });
            if let Some(buckets) = mixed_levels {
                emit_level(
                    &level_cb,
                    buckets,
                    recording && !paused,
                    &mut last_level_emit,
                    quiet_until,
                    live,
                );
            }
        } else if recording && !paused && bars.height() > 0.0 {
            // A playback device recorded on its own delivers nothing at all while
            // nothing plays: the bars drop flat instead of holding the last sound.
            bars.drop_to_flat();
            emit_level(
                &level_cb,
                vec![0.0; BUCKETS],
                true,
                &mut last_level_emit,
                quiet_until,
                false,
            );
        }

        // A long pause releases the device, so the system mic indicator goes out.
        if let Some(since) = paused_since {
            if !mic_released && since.elapsed() >= PAUSE_RELEASES_MIC_AFTER {
                match stream.pause() {
                    Ok(()) => {
                        mic_released = true;
                        log::info!("Take paused for 10 min: microphone released until resumed");
                    }
                    Err(e) => log::warn!("Could not release the microphone during a pause: {e}"),
                }
            }
        }

        // non-blocking check for a command
        while let Ok(cmd) = cmd_rx.try_recv() {
            match cmd {
                Cmd::Start(params) => {
                    // The slave ring is a ~100ms delay line that the loopback leg has
                    // been filling since it armed - i.e. since BEFORE the key was
                    // pressed. Without this clear every mixed take opens with up to two
                    // seconds of audio captured before the press: a transcript bug and a
                    // privacy regression at once. The master's own resampler is reset
                    // just below for exactly the same reason.
                    live_mix.end_take();
                    if let Some(ring) = live_mix.sys_ring.as_ref() {
                        if let Ok(mut r) = ring.lock() {
                            r.clear();
                        }
                    }
                    processed_samples.clear();
                    segment_start_idx = 0;
                    recording = true;
                    paused = false;
                    paused_since = None;
                    quiet = QuietDetector::default();
                    quiet_until = None;
                    stop_tail.reset();
                    if mic_released {
                        let _ = stream.play();
                        mic_released = false;
                    }
                    // Flat bars; the room's floor heard so far is kept, so speech
                    // already under way at the press is not taken for the room.
                    bars.start_take();
                    // Drop pre-press audio buffered in the resampler (always-on
                    // mic feeds it continuously) — the take starts at the press.
                    frame_resampler.reset();
                    if let Some(v) = &vad {
                        v.lock().unwrap().reset();
                    }
                    chunk_state = params.map(|p| ChunkState::start(p.dir, p.ts));
                }
                Cmd::Stop(reply_tx) => {
                    recording = false;
                    // Audio queued while the take was paused is not part of it.
                    let drain = !paused;
                    paused = false;
                    paused_since = None;
                    if mic_released {
                        let _ = stream.play();
                        mic_released = false;
                    }

                    // Drain any audio chunks captured but not yet consumed.
                    while let Ok(remaining) = sample_rx.try_recv() {
                        frame_resampler.push(&remaining, &mut |frame: &[f32]| {
                            mix_buf.clear();
                            mix_buf.extend_from_slice(frame);
                            live_mix.apply(&mut mix_buf, &mut mix_scratch);
                            process_frame(
                                &mix_buf,
                                drain,
                                &vad,
                                &mut chunk_state,
                                &mut processed_samples,
                                &mut segment_start_idx,
                                &segment_cb,
                                &closed_chunk_cb,
                                &mut stop_tail,
                            )
                        });
                    }
                    frame_resampler.finish(&mut |frame: &[f32]| {
                        mix_buf.clear();
                        mix_buf.extend_from_slice(frame);
                        live_mix.apply(&mut mix_buf, &mut mix_scratch);
                        process_frame(
                            &mix_buf,
                            drain,
                            &vad,
                            &mut chunk_state,
                            &mut processed_samples,
                            &mut segment_start_idx,
                            &segment_cb,
                            &closed_chunk_cb,
                            &mut stop_tail,
                        )
                    });

                    // Flush the slave leg's own tail. The ring is a delay line, so
                    // when the master stops it still holds far-end audio captured
                    // during the take that no master frame will ever pull. It is mixed
                    // against silence (the mic really has stopped) and goes through the
                    // VAD like any other frame, so a sentence the other participant was
                    // still finishing is not truncated.
                    {
                        let tail = live_mix.drain_all();
                        if !tail.is_empty() {
                            mix_buf.clear();
                            mix_buf.resize(tail.len(), 0.0);
                            mix_into(&mut mix_buf, &tail, live_mix.sys_gain);
                            // In detector-sized frames (the last one padded with
                            // silence): Silero refuses any other size, and a refused
                            // frame was kept unexamined.
                            let mixed = std::mem::take(&mut mix_buf);
                            for part in mixed.chunks(VAD_FRAME_SAMPLES) {
                                let mut frame = part.to_vec();
                                frame.resize(VAD_FRAME_SAMPLES, 0.0);
                                process_frame(
                                    &frame,
                                    drain,
                                    &vad,
                                    &mut chunk_state,
                                    &mut processed_samples,
                                    &mut segment_start_idx,
                                    &segment_cb,
                                    &closed_chunk_cb,
                                    &mut stop_tail,
                                );
                            }
                            mix_buf = mixed;
                        }
                    }

                    live_mix.end_take();

                    // Audio the VAD is still holding back (voiced frames in an
                    // unconfirmed onset) - the newest part of `stop_tail`.
                    let pending = vad.as_ref().and_then(|v| v.lock().unwrap().flush());
                    // Words the detector had not (yet) accepted when stop came:
                    // keep its rejected tail (<= 3 s) if it holds continuous
                    // sound at a speech level, else just the held-back onset
                    // frames, as before.
                    let tail_ms = stop_tail.samples * 1000 / 16_000;
                    let run = stop_tail.longest_sound_run();
                    let run_ms = run * 1000 / 16_000;
                    let max_prob = stop_tail.max_prob;
                    let speech_db = stop_tail.speech_db;
                    let rescued = drain && keep_stop_tail(run);
                    let tail = if rescued {
                        Some(stop_tail.take())
                    } else {
                        pending
                    };
                    if let Some(tail) = tail {
                        processed_samples.extend_from_slice(&tail);
                        if let Some(chunk) = chunk_state.as_mut() {
                            chunk.push_speech(&tail);
                        }
                    }
                    if vad.is_some() {
                        let since_cut = chunk_state.as_ref().map(|c| {
                            (
                                c.seg_in_samples * 1000 / 16_000,
                                c.seg_samples * 1000 / 16_000,
                            )
                        });
                        log::info!(
                            "Stop: {} the last {tail_ms} ms the speech detector had rejected \
                             (longest run of sound {run_ms} ms, speech level {}, highest speech \
                             probability {max_prob:.2}){}",
                            if rescued { "kept" } else { "did not keep" },
                            speech_db.map_or("unknown".to_string(), |db| format!("{db:.0} dBFS")),
                            since_cut
                                .map(|(heard, kept)| format!(
                                    "; since the last cut {heard} ms heard, {kept} ms kept"
                                ))
                                .unwrap_or_default()
                        );
                    }
                    stop_tail.reset();

                    // Hand off the final transcription segment (the tail speech),
                    // so the last bit transcribes too.
                    if let Some(chunk) = chunk_state.as_mut() {
                        if chunk.seg_samples > 0 {
                            let seg = chunk.take_segment();
                            if let Some(cb) = closed_chunk_cb.lock().unwrap().as_ref() {
                                cb(seg);
                            }
                        }
                    }

                    // Finalize the Opus file storage + produce the full file.
                    if let Some(mut chunk) = chunk_state.take() {
                        if chunk.file_samples > 0 {
                            // Finalize the current file (this also opens a fresh,
                            // empty writer, discarded just below).
                            chunk.close_file_chunk();
                        }
                        if let Some(w) = chunk.writer.take() {
                            // Drop the empty trailing writer's temp file.
                            w.discard();
                        }
                        let full = chunk.full_path();
                        if chunk.closed_paths.len() == 1 {
                            // Recording under ~10 min never hit a file cut: the
                            // single chunk IS the recording — rename it to the full
                            // name so there's no redundant `-chunk-1` file.
                            if let Err(e) = std::fs::rename(&chunk.closed_paths[0], &full) {
                                log::warn!(
                                    "Failed to finalize single-chunk recording {:?}: {}",
                                    full,
                                    e
                                );
                            }
                        } else if !chunk.closed_paths.is_empty() {
                            // Multi-chunk (>10 min): keep the chunk files and glue
                            // a full copy alongside them.
                            if let Err(e) = glue_chunks(&chunk.closed_paths, &full) {
                                log::warn!("Failed to glue chunks into {:?}: {}", full, e);
                            }
                        }
                    }

                    let _ = reply_tx.send(std::mem::take(&mut processed_samples));
                }
                Cmd::Cancel => {
                    recording = false;
                    paused = false;
                    paused_since = None;
                    if mic_released {
                        let _ = stream.play();
                        mic_released = false;
                    }
                    if let Some(mut chunk) = chunk_state.take() {
                        chunk.discard_all();
                    }
                    // Same reason as Cmd::Start: otherwise a cancelled take's far-end
                    // audio leaks into whatever take comes next.
                    live_mix.end_take();
                    if let Some(ring) = live_mix.sys_ring.as_ref() {
                        if let Ok(mut r) = ring.lock() {
                            r.clear();
                        }
                    }
                    processed_samples.clear();
                    segment_start_idx = 0;
                    stop_tail.reset();
                }
                Cmd::Pause => {
                    if recording && !paused {
                        paused = true;
                        paused_since = Some(Instant::now());
                        // Keep what the VAD was still holding back, so the last word
                        // before the pause is not lost...
                        if let Some(vad_arc) = &vad {
                            if let Some(tail) = vad_arc.lock().unwrap().flush() {
                                processed_samples.extend_from_slice(&tail);
                                if let Some(chunk) = chunk_state.as_mut() {
                                    chunk.push_speech(&tail);
                                }
                            }
                        }
                        // A stop after the pause must not reach back across it.
                        stop_tail.reset();
                        // ...and let a live preview settle on it: the utterance ended.
                        if segment_start_idx < processed_samples.len() {
                            if let Some(cb) = segment_cb.lock().unwrap().as_ref() {
                                cb(processed_samples.clone(), true);
                            }
                            segment_start_idx = processed_samples.len();
                        }
                    }
                }
                Cmd::Resume => {
                    if paused {
                        paused = false;
                        paused_since = None;
                        if mic_released {
                            if let Err(e) = stream.play() {
                                log::warn!("Could not restart the microphone after a pause: {e}");
                            }
                            mic_released = false;
                        }
                        // Continue as a fresh start of speech, like Cmd::Start: nothing
                        // buffered during the pause may leak into the take.
                        live_mix.end_take();
                        if let Some(ring) = live_mix.sys_ring.as_ref() {
                            if let Ok(mut r) = ring.lock() {
                                r.clear();
                            }
                        }
                        frame_resampler.reset();
                        bars.start_take();
                        if let Some(v) = &vad {
                            v.lock().unwrap().reset();
                        }
                        stop_tail.reset();
                    }
                }
                Cmd::Cut(from, to, done) => {
                    cut_kept(&mut processed_samples, &mut segment_start_idx, from, to);
                    let _ = done.send(());
                }
                Cmd::Snapshot(reply) => {
                    let _ = reply.send(processed_samples.clone());
                }
                Cmd::SystemLeg(ring) => {
                    log::info!(
                        "Sound source changed during the take: system audio {}",
                        if ring.is_some() { "added" } else { "removed" }
                    );
                    live_mix.set_system(ring);
                }
                Cmd::SwapMaster(swap) => {
                    let MasterSwap {
                        producer,
                        rx,
                        rate,
                        errored,
                        decision,
                        reply,
                    } = swap;
                    if decision
                        .compare_exchange(
                            SWAP_PENDING,
                            SWAP_TAKEN,
                            Ordering::SeqCst,
                            Ordering::SeqCst,
                        )
                        .is_err()
                    {
                        // The caller gave up waiting and reported it: keep the old one.
                        continue;
                    }
                    if errored.load(Ordering::Relaxed) {
                        let _ = reply.send(Err("the new microphone failed as it started".into()));
                        continue;
                    }
                    // 1. The old microphone stops: nothing more reaches its channel.
                    drop(std::mem::replace(
                        &mut stream,
                        CaptureStream::Producer(producer),
                    ));
                    // 2. What it still had queued belongs to the take, through its own
                    //    resampler (it knows the old rate), down to the last partial frame.
                    let keep = recording && !paused;
                    let mut feed = |frame: &[f32]| {
                        mix_buf.clear();
                        mix_buf.extend_from_slice(frame);
                        live_mix.apply(&mut mix_buf, &mut mix_scratch);
                        process_frame(
                            &mix_buf,
                            keep,
                            &vad,
                            &mut chunk_state,
                            &mut processed_samples,
                            &mut segment_start_idx,
                            &segment_cb,
                            &closed_chunk_cb,
                            &mut stop_tail,
                        )
                    };
                    while let Ok(remaining) = sample_rx.try_recv() {
                        frame_resampler.push(&remaining, &mut feed);
                    }
                    frame_resampler.finish(&mut feed);
                    // 3. The new microphone from now on. What it captured while it was
                    //    being opened came before this point and is left out.
                    sample_rx = rx;
                    // Bounded: it keeps capturing meanwhile, a buffer every few ms.
                    for _ in 0..1_000 {
                        if sample_rx.try_recv().is_err() {
                            break;
                        }
                    }
                    frame_resampler = FrameResampler::new(
                        rate as usize,
                        constants::WHISPER_SAMPLE_RATE as usize,
                        Duration::from_millis(30),
                    );
                    // Another microphone, another room level.
                    bars.reset();
                    // Already delivering audio: no "Starting mic" wait, and its
                    // warm-up is not measured (that is for a cold open).
                    cold_start = Some(false);
                    if mic_released {
                        if let Err(e) = stream.pause() {
                            log::warn!(
                                "Could not keep the new microphone released during the pause: {e}"
                            );
                        }
                    }
                    log::info!("Microphone switched during the take ({rate} Hz)");
                    let _ = reply.send(Ok(()));
                }
                Cmd::MicLeg(on) => {
                    log::info!(
                        "Sound source changed during the take: microphone {}",
                        if on { "heard" } else { "left out" }
                    );
                    live_mix.mic_on = on;
                    bars.reset();
                }
                Cmd::Shutdown => return,
            }
        }
    }
}

/// Remove `from..to` from the kept audio (undo last word): what was recorded
/// after `to` moves up to `from`, and the next live snapshot reads from there.
fn cut_kept(samples: &mut Vec<f32>, segment_start: &mut usize, from: usize, to: usize) {
    let to = to.min(samples.len());
    if from < to {
        samples.drain(from..to);
        *segment_start = (*segment_start).min(from);
    }
}

#[cfg(test)]
mod stop_tail_tests {
    use super::{
        STOP_TAIL_KEEP_SAMPLES, StopTail, VAD_FRAME_SAMPLES, keep_stop_tail, level_dbfs,
        sound_threshold_db,
    };

    /// A 30 ms frame at `db` dBFS.
    fn frame(db: f32) -> Vec<f32> {
        vec![10f32.powf(db / 20.0); VAD_FRAME_SAMPLES]
    }

    /// The detector kept `n` frames at `db` with speech probability `prob`.
    fn keep(tail: &mut StopTail, db: f32, prob: f32, n: usize) {
        for _ in 0..n {
            tail.kept(level_dbfs(&frame(db)), Some(prob));
        }
    }

    /// The detector rejected `n` frames at `db`.
    fn reject(tail: &mut StopTail, db: f32, n: usize) {
        for _ in 0..n {
            let f = frame(db);
            tail.rejected(&f, level_dbfs(&f), Some(0.05));
        }
    }

    #[test]
    fn speech_the_detector_rejected_before_stop_is_kept() {
        // The 2.0.4 report: speech kept, a pause, then ~2 s of speech at the
        // same level the detector never accepted, then stop.
        let mut tail = StopTail::default();
        keep(&mut tail, -28.0, 0.9, 200);
        reject(&mut tail, -120.0, 20); // the pause: digital zeros from the mic
        reject(&mut tail, -29.0, 66); // ~2 s of speech
        assert!(keep_stop_tail(tail.longest_sound_run()));
        assert_eq!(tail.take().len(), 86 * VAD_FRAME_SAMPLES);
        assert_eq!(tail.samples, 0);
    }

    #[test]
    fn a_word_missed_mid_take_does_not_block_the_final_rescue() {
        let mut tail = StopTail::default();
        keep(&mut tail, -28.0, 0.9, 100);
        reject(&mut tail, -120.0, 10);
        reject(&mut tail, -29.0, 30); // a word the detector missed mid-take
        reject(&mut tail, -120.0, 10);
        keep(&mut tail, -28.0, 0.9, 100); // speech resumes
        reject(&mut tail, -120.0, 10);
        reject(&mut tail, -29.0, 40); // missed again just before stop
        assert!(keep_stop_tail(tail.longest_sound_run()));
    }

    #[test]
    fn a_take_that_ends_in_silence_or_clicks_gets_nothing() {
        let mut tail = StopTail::default();
        keep(&mut tail, -28.0, 0.9, 200);
        reject(&mut tail, -75.0, 60); // 1.8 s of quiet room
        assert!(!keep_stop_tail(tail.longest_sound_run()));
        // Typing before the stop: many loud clicks, but never 250 ms on end.
        for _ in 0..20 {
            reject(&mut tail, -20.0, 2);
            reject(&mut tail, -120.0, 2);
        }
        assert!(!keep_stop_tail(tail.longest_sound_run()));
    }

    #[test]
    fn steady_room_noise_is_not_sound() {
        // Speech at -28 dBFS in a -45 dBFS room: sound starts at -43.
        let mut tail = StopTail::default();
        reject(&mut tail, -45.0, 30); // the room before speaking
        keep(&mut tail, -28.0, 0.9, 200);
        keep(&mut tail, -45.0, 0.1, 15); // hangover over the room
        reject(&mut tail, -45.0, 90); // 2.7 s of the room, then stop
        assert!(!keep_stop_tail(tail.longest_sound_run()));
        // The hangover over the room did not lower the speech level.
        assert!((tail.speech_db.unwrap() - -28.0).abs() < 0.5);
        // Speech rejected in that room is still kept.
        reject(&mut tail, -30.0, 40);
        assert!(keep_stop_tail(tail.longest_sound_run()));
    }

    #[test]
    fn thresholds() {
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        assert!(close(sound_threshold_db(Some(-28.0)), -43.0));
        assert!(close(sound_threshold_db(Some(-40.0)), -50.0));
        assert!(close(sound_threshold_db(None), -40.0));
    }

    #[test]
    fn a_take_that_starts_straight_into_rejected_speech_is_still_kept() {
        // Nothing kept yet: sound is judged against -40 dBFS.
        let mut tail = StopTail::default();
        reject(&mut tail, -30.0, 40);
        assert!(keep_stop_tail(tail.longest_sound_run()));
    }

    #[test]
    fn only_audio_after_the_last_kept_frame_and_at_most_three_seconds() {
        let mut tail = StopTail::default();
        reject(&mut tail, -28.0, 30);
        keep(&mut tail, -28.0, 0.9, 1); // the detector accepted speech: no tail
        assert_eq!(tail.samples, 0);
        reject(&mut tail, -28.0, 200); // 6 s rejected
        assert!(tail.samples <= STOP_TAIL_KEEP_SAMPLES);
        assert!(tail.samples > STOP_TAIL_KEEP_SAMPLES - VAD_FRAME_SAMPLES);
    }

    #[test]
    fn reset_forgets_the_speech_level_too() {
        let mut tail = StopTail::default();
        keep(&mut tail, -28.0, 0.9, 5);
        reject(&mut tail, -28.0, 5);
        tail.reset();
        assert!(tail.speech_db.is_none());
        assert_eq!(tail.samples, 0);
    }
}

#[cfg(test)]
mod cut_tests {
    use super::cut_kept;

    #[test]
    fn a_cut_keeps_what_was_recorded_after_it() {
        let mut samples: Vec<f32> = (0..10).map(|i| i as f32).collect();
        let mut segment_start = 8;
        cut_kept(&mut samples, &mut segment_start, 3, 6);
        assert_eq!(samples, vec![0.0, 1.0, 2.0, 6.0, 7.0, 8.0, 9.0]);
        assert_eq!(segment_start, 3);
    }

    #[test]
    fn a_cut_past_the_end_or_empty_is_clamped() {
        let mut samples: Vec<f32> = (0..5).map(|i| i as f32).collect();
        let mut segment_start = 5;
        cut_kept(&mut samples, &mut segment_start, 3, 99);
        assert_eq!(samples, vec![0.0, 1.0, 2.0]);
        assert_eq!(segment_start, 3);
        cut_kept(&mut samples, &mut segment_start, 2, 2);
        cut_kept(&mut samples, &mut segment_start, 7, 9);
        assert_eq!(samples, vec![0.0, 1.0, 2.0]);
    }
}

#[cfg(test)]
mod quiet_tests {
    use super::{QUIET_COOLDOWN_FRAMES, QuietDetector};

    /// Feeds `n` frames; returns on which frame (1-based) the hint fired.
    fn feed(d: &mut QuietDetector, n: usize, level: f32, kept: bool, prob: f32) -> Option<usize> {
        (1..=n).find(|_| d.observe(level, kept, prob))
    }

    #[test]
    fn quiet_speech_above_the_room_noise_is_noticed() {
        let mut d = QuietDetector::default();
        assert_eq!(feed(&mut d, 30, -62.0, false, 0.02), None); // room noise
        assert_eq!(feed(&mut d, 40, -45.0, false, 0.15), Some(23)); // ~0.7 s of near-speech
    }

    #[test]
    fn noise_speech_that_is_kept_and_unvoiced_sound_are_not() {
        let mut d = QuietDetector::default();
        assert_eq!(feed(&mut d, 30, -62.0, false, 0.02), None);
        assert_eq!(feed(&mut d, 100, -25.0, true, 0.9), None); // normal speech, kept
        assert_eq!(feed(&mut d, 100, -40.0, false, 0.01), None); // typing / music
        assert_eq!(feed(&mut d, 100, -61.0, false, 0.2), None); // at the noise floor
    }

    #[test]
    fn it_waits_before_saying_it_again() {
        let mut d = QuietDetector::default();
        feed(&mut d, 30, -62.0, false, 0.02);
        assert!(feed(&mut d, 40, -45.0, false, 0.15).is_some());
        assert_eq!(
            feed(&mut d, QUIET_COOLDOWN_FRAMES, -45.0, false, 0.15),
            None
        );
        assert!(feed(&mut d, 40, -45.0, false, 0.15).is_some());
    }
}

#[cfg(test)]
mod segment_cut_tests {
    use super::{SegmentCut, segment_cut};

    const S: usize = 16_000;
    /// One detector frame (30 ms).
    const FRAME: usize = 480;

    #[test]
    fn under_ten_seconds_of_speech_is_never_cut() {
        assert_eq!(segment_cut(9 * S, 2 * S, true), None);
        assert_eq!(segment_cut(0, 10 * S, false), None);
    }

    #[test]
    fn between_ten_and_twenty_seconds_only_a_clear_pause_cuts() {
        // speech_ended alone (0.48 s after the last word) is not enough yet.
        assert_eq!(segment_cut(12 * S, 0, true), None);
        // 8 rejected frames after the hangover: ~0.69 s since the last word.
        assert_eq!(segment_cut(12 * S, 8 * FRAME, false), None);
        // The 9th: ~0.72 s.
        assert_eq!(
            segment_cut(12 * S, 9 * FRAME, false),
            Some(SegmentCut::Pause)
        );
    }

    #[test]
    fn from_twenty_seconds_the_first_silence_cuts() {
        assert_eq!(segment_cut(21 * S, 0, true), Some(SegmentCut::Soft));
        assert_eq!(segment_cut(21 * S, 0, false), None);
    }

    #[test]
    fn forty_five_seconds_of_unbroken_speech_is_cut() {
        assert_eq!(segment_cut(45 * S, 0, false), Some(SegmentCut::Hard));
    }
}

#[cfg(test)]
mod warmup_tests {
    use super::{WARMUP_MEASURE_WINDOWS, WarmupMeter, warmup_from_levels};

    #[test]
    fn a_steady_microphone_needs_no_warm_up() {
        assert_eq!(warmup_from_levels(&[-60.0; 60]), Some(0));
    }

    #[test]
    fn a_fade_in_is_measured_until_the_level_settles() {
        // 0.5 s near-silent, then rising, settled from 0.7 s (like a cold Realtek start).
        let mut levels = vec![-77.0; 10];
        levels.extend([-70.0, -68.0, -63.0, -61.0]);
        levels.extend(vec![-60.0; 46]);
        assert_eq!(warmup_from_levels(&levels), Some(600));
    }

    #[test]
    fn speech_after_the_fade_in_does_not_hide_it() {
        let mut levels = vec![-78.0; 16];
        for i in 0..44 {
            levels.push(if i % 4 < 2 { -20.0 } else { -60.0 });
        }
        assert_eq!(warmup_from_levels(&levels), Some(800));
    }

    #[test]
    fn digital_silence_before_the_first_sound_is_not_counted() {
        // This PC's Realtek input after a replug (log, 2026-09-27): 0.5 s of exact
        // zeros, 0.5 s at -74 dBFS, then the room at about -62, then speech.
        let mut levels = vec![-120.0; 10];
        levels.extend(vec![-74.0; 10]);
        levels.extend(vec![-62.0; 30]);
        levels.extend([
            -13.0, -17.0, -38.0, -21.0, -14.0, -16.0, -21.0, -26.0, -41.0, -30.0,
        ]);
        assert_eq!(warmup_from_levels(&levels), Some(500));
    }

    /// A Logitech BRIO after a driver update (log, 2026-10-12 22:07 UTC): the room
    /// at about -80 dBFS for 1.8 s, then speech with pauses back to the room.
    /// The microphone was live from its first audio; the old reference (a speech
    /// level) measured 1800 ms.
    #[test]
    fn the_pause_before_the_first_word_is_not_a_warm_up() {
        let levels = [
            -76.0, -70.0, -68.0, -80.0, -81.0, -81.0, -81.0, -82.0, -81.0, -73.0, -65.0, -64.0,
            -64.0, -66.0, -66.0, -67.0, -68.0, -72.0, -71.0, -65.0, -58.0, -46.0, -61.0, -73.0,
            -77.0, -75.0, -70.0, -71.0, -71.0, -72.0, -79.0, -80.0, -81.0, -83.0, -81.0, -81.0,
            -52.0, -36.0, -39.0, -34.0, -33.0, -40.0, -46.0, -29.0, -24.0, -24.0, -32.0, -31.0,
            -36.0, -41.0, -34.0, -38.0, -54.0, -41.0, -32.0, -32.0, -37.0, -46.0, -43.0, -34.0,
        ];
        assert_eq!(warmup_from_levels(&levels), Some(0));
    }

    #[test]
    fn a_dropout_of_digital_silence_does_not_hide_a_fade_in() {
        let mut levels = vec![-77.0; 10];
        levels.extend([-70.0, -68.0, -63.0, -61.0]);
        levels.extend(vec![-60.0; 46]);
        levels[30] = -120.0;
        levels[31] = -120.0;
        assert_eq!(warmup_from_levels(&levels), Some(600));
    }

    /// Speech from start to end of the later half, with no room heard: as
    /// likely the pause before the first word as a fade-in - not measured.
    #[test]
    fn speech_without_any_room_noise_is_not_measured() {
        let mut levels = vec![-80.0; 30];
        levels.extend(vec![-30.0; 30]);
        assert_eq!(warmup_from_levels(&levels), None);
    }

    #[test]
    fn a_microphone_that_stays_silent_is_not_measured() {
        assert_eq!(warmup_from_levels(&[-120.0; 60]), None);
    }

    #[test]
    fn the_meter_reports_once_after_three_seconds() {
        let mut meter = WarmupMeter::new(16_000);
        let second = vec![0.001f32; 16_000];
        assert!(meter.push(&second).is_none());
        assert!(meter.push(&second).is_none());
        let levels = meter.push(&second).expect("3 s measured");
        assert_eq!(levels.len(), WARMUP_MEASURE_WINDOWS);
        assert!((levels[0] + 60.0).abs() < 0.1);
        assert!(meter.push(&second).is_none());
    }
}

#[cfg(test)]
mod stream_error_tests {
    use super::stream_error_kind;
    use std::io::ErrorKind;

    #[test]
    fn access_denied_hresult_means_permission_denied_in_any_language() {
        assert_eq!(
            stream_error_kind("Access is denied. (0x80070005)"),
            ErrorKind::PermissionDenied
        );
        assert_eq!(
            stream_error_kind("Odmowa dostępu. (0x80070005)"),
            ErrorKind::PermissionDenied
        );
        assert_eq!(
            stream_error_kind("E_ACCESSDENIED"),
            ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn other_stream_errors_are_not_permission_denied() {
        assert_eq!(
            stream_error_kind("The device is in use. (0x8889000A)"),
            ErrorKind::Other
        );
    }
}

#[cfg(test)]
mod live_mix_tests {
    use super::{LiveMix, SlaveRing};
    use std::sync::{Arc, Mutex};

    fn ring_with(samples: &[f32]) -> Arc<Mutex<SlaveRing>> {
        let mut ring = SlaveRing::new();
        ring.push(samples);
        Arc::new(Mutex::new(ring))
    }

    /// Mix one 480-sample frame of constant `mic`.
    fn frame(mix: &mut LiveMix, mic: f32) -> Vec<f32> {
        let mut f = vec![mic; 480];
        let mut scratch = Vec::new();
        mix.apply(&mut f, &mut scratch);
        f
    }

    #[test]
    fn a_microphone_take_is_left_bit_identical() {
        let mut mix = LiveMix::new(None, 1.0);
        let mut f: Vec<f32> = (0..480).map(|i| (i as f32 / 480.0) - 0.5).collect();
        let before = f.clone();
        mix.apply(&mut f, &mut Vec::new());
        assert_eq!(f, before);
    }

    #[test]
    fn leaving_the_microphone_out_keeps_only_the_system_audio() {
        let mut mix = LiveMix::new(Some(ring_with(&[0.25; 480])), 1.0);
        mix.mic_on = false;
        assert_eq!(frame(&mut mix, 0.5), vec![0.25; 480]);
        // With nothing playing that is silence, not the microphone.
        assert_eq!(frame(&mut mix, 0.5), vec![0.0; 480]);
    }

    #[test]
    fn system_audio_added_mid_take_is_mixed_from_the_next_frame() {
        let mut mix = LiveMix::new(None, 1.0);
        assert_eq!(frame(&mut mix, 0.1), vec![0.1; 480]);
        mix.set_system(Some(ring_with(&[0.25; 480])));
        let mixed = frame(&mut mix, 0.1);
        assert!(mixed.iter().all(|s| (s - 0.35).abs() < 1e-6));
    }

    #[test]
    fn the_sound_bars_read_the_mix_not_the_microphone() {
        use super::super::visualizer::{AudioVisualiser, BarMeter};
        use super::level_dbfs;
        // A quiet microphone (-70 dBFS) and system audio playing at about -23 dBFS.
        let tone: Vec<f32> = (0..480 * 40)
            .map(|i| 0.1 * (i as f32 * 2.0 * std::f32::consts::PI * 300.0 / 16_000.0).sin())
            .collect();
        let mut mix = LiveMix::new(Some(ring_with(&tone)), 1.0);
        let meter = || BarMeter::new(AudioVisualiser::new(16_000, 512, 16, 400.0, 4000.0));
        let (mut of_mix, mut of_mic) = (meter(), meter());
        let quiet_mic = vec![0.000_3f32; 480];
        // The room first, so both meters know the floor.
        for _ in 0..10 {
            of_mic.push(&quiet_mic, level_dbfs(&quiet_mic));
            of_mix.push(&quiet_mic, level_dbfs(&quiet_mic));
        }
        for _ in 0..20 {
            let mut f = quiet_mic.clone();
            mix.apply(&mut f, &mut Vec::new());
            of_mix.push(&f, level_dbfs(&f));
            of_mic.push(&quiet_mic, level_dbfs(&quiet_mic));
        }
        // What used to drive the bars with Microphone + system audio: the microphone
        // alone, flat while the other side talks. What is recorded moves them.
        assert!(of_mic.height() < 0.05, "{}", of_mic.height());
        assert!(of_mix.height() > 0.6, "{}", of_mix.height());
    }

    #[test]
    fn system_audio_removed_mid_take_drains_what_it_buffered_first() {
        // 1.5 frames buffered before the switch: none of it may be lost.
        let ring = ring_with(&[0.5; 720]);
        let mut mix = LiveMix::new(Some(Arc::clone(&ring)), 1.0);
        mix.set_system(None);
        let first = frame(&mut mix, 0.0);
        let second = frame(&mut mix, 0.0);
        let delivered: f32 = first.iter().chain(second.iter()).sum();
        assert!((delivered - 0.5 * 720.0).abs() < 1e-3);
        // Then the leg is gone and the microphone is all that is left.
        assert_eq!(frame(&mut mix, 0.1), vec![0.1; 480]);
        assert!(mix.sys_ring.is_none() && mix.draining.is_empty());
    }

    #[test]
    fn adding_system_audio_again_while_it_drains_plays_both_in_order() {
        // Off and on again within the delay: what the old leg buffered comes first,
        // then the new leg's audio - none lost, none laid over the other.
        let mut mix = LiveMix::new(Some(ring_with(&[0.5; 960])), 1.0);
        mix.set_system(None);
        mix.set_system(Some(ring_with(&[0.25; 960])));
        assert_eq!(frame(&mut mix, 0.0), vec![0.5; 480]);
        assert_eq!(frame(&mut mix, 0.0), vec![0.5; 480]);
        assert_eq!(frame(&mut mix, 0.0), vec![0.25; 480]);
        assert_eq!(frame(&mut mix, 0.0), vec![0.25; 480]);
        assert!(mix.sys_ring.is_some() && mix.draining.is_empty());
    }

    #[test]
    fn the_same_leg_sent_back_while_it_drains_stays_attached() {
        let ring = ring_with(&[0.5; 960]);
        let mut mix = LiveMix::new(Some(Arc::clone(&ring)), 1.0);
        mix.set_system(None);
        mix.set_system(Some(Arc::clone(&ring)));
        assert!(mix.draining.is_empty());
        assert!(mix.sys_ring.as_ref().is_some_and(|r| Arc::ptr_eq(r, &ring)));
    }

    #[test]
    fn the_stop_tail_keeps_the_order_of_the_legs() {
        let mut mix = LiveMix::new(Some(ring_with(&[0.5; 3])), 1.0);
        mix.set_system(None);
        mix.set_system(Some(ring_with(&[0.25; 2])));
        assert_eq!(mix.drain_all(), vec![0.5, 0.5, 0.5, 0.25, 0.25]);
    }

    #[test]
    fn a_draining_leg_ends_with_its_take_but_an_attached_one_stays() {
        let mut mix = LiveMix::new(Some(ring_with(&[0.5; 960])), 1.0);
        mix.end_take();
        assert!(
            mix.sys_ring.is_some(),
            "the open mixed leg serves the next take"
        );
        mix.set_system(None);
        mix.end_take();
        assert!(mix.sys_ring.is_none() && mix.draining.is_empty());
    }

    #[test]
    fn removing_a_leg_that_is_not_there_changes_nothing() {
        let mut mix = LiveMix::new(None, 1.0);
        mix.set_system(None);
        assert!(mix.draining.is_empty());
        assert_eq!(frame(&mut mix, 0.2), vec![0.2; 480]);
    }
}

#[cfg(test)]
mod swap_tests {
    use super::*;

    /// A stream "owned" by a thread that only answers pause/play. It holds the
    /// sending side of its channel like a real stream: dropping it closes it.
    fn fake_producer(sender: Option<mpsc::Sender<Vec<f32>>>) -> StreamProducer {
        let (ctl_tx, ctl_rx) = mpsc::channel::<ProducerCmd>();
        let handle = std::thread::spawn(move || {
            let _sender = sender;
            while let Ok(cmd) = ctl_rx.recv() {
                match cmd {
                    ProducerCmd::Pause(reply) | ProducerCmd::Play(reply) => {
                        let _ = reply.send(Ok(()));
                    }
                }
            }
        });
        StreamProducer {
            ctl_tx: Some(ctl_tx),
            handle: Some(handle),
        }
    }

    fn spawn_consumer(
        rate: u32,
        rx: mpsc::Receiver<Vec<f32>>,
        sender: mpsc::Sender<Vec<f32>>,
    ) -> (mpsc::Sender<Cmd>, std::thread::JoinHandle<()>) {
        let (cmd_tx, cmd_rx) = mpsc::channel();
        let handle = std::thread::spawn(move || {
            run_consumer(
                CaptureStream::Producer(fake_producer(Some(sender))),
                rate,
                None,
                rx,
                cmd_rx,
                None,
                None,
                Arc::new(AtomicU32::new(0)),
                Arc::new(AtomicBool::new(false)),
                Arc::new(Mutex::new(None)),
                Arc::new(Mutex::new(None)),
                Arc::new(AtomicBool::new(true)),
                Arc::new(AtomicU64::new(0)),
                Duration::ZERO,
                Duration::ZERO,
                None,
                1.0,
            );
        });
        (cmd_tx, handle)
    }

    /// Waits until every command sent before it has been handled.
    fn barrier(cmd: &mpsc::Sender<Cmd>) -> Vec<f32> {
        let (tx, rx) = mpsc::channel();
        cmd.send(Cmd::Snapshot(tx)).unwrap();
        rx.recv_timeout(Duration::from_secs(3)).unwrap()
    }

    fn swap(
        producer: StreamProducer,
        rx: mpsc::Receiver<Vec<f32>>,
        rate: u32,
        errored: bool,
        decision: u8,
    ) -> (MasterSwap, mpsc::Receiver<Result<(), String>>) {
        let (reply_tx, reply_rx) = mpsc::channel();
        (
            MasterSwap {
                producer,
                rx,
                rate,
                errored: Arc::new(AtomicBool::new(errored)),
                decision: Arc::new(AtomicU8::new(decision)),
                reply: reply_tx,
            },
            reply_rx,
        )
    }

    fn stop(cmd: mpsc::Sender<Cmd>, consumer: std::thread::JoinHandle<()>) -> Vec<f32> {
        let (stop_tx, stop_rx) = mpsc::channel();
        cmd.send(Cmd::Stop(stop_tx)).unwrap();
        let kept = stop_rx.recv_timeout(Duration::from_secs(3)).unwrap();
        cmd.send(Cmd::Shutdown).unwrap();
        consumer.join().unwrap();
        kept
    }

    #[test]
    fn a_microphone_switched_mid_take_keeps_both_parts_of_the_take() {
        let (tx1, rx1) = mpsc::channel();
        let (cmd, consumer) = spawn_consumer(16_000, rx1, tx1.clone());
        cmd.send(Cmd::Start(None)).unwrap();
        barrier(&cmd);
        // 1 s from the first microphone (16 kHz), queued when the switch comes.
        tx1.send(vec![0.5; 16_000]).unwrap();

        // The new microphone runs at 48 kHz; what it captured while it was being
        // opened is from before the switch and must be left out.
        let (tx2, rx2) = mpsc::channel();
        tx2.send(vec![0.9; 4_800]).unwrap();
        let (sw, reply) = swap(fake_producer(None), rx2, 48_000, false, SWAP_PENDING);
        cmd.send(Cmd::SwapMaster(sw)).unwrap();
        assert_eq!(reply.recv_timeout(Duration::from_secs(3)).unwrap(), Ok(()));
        // The old channel is gone: the retired stream can add nothing more.
        assert!(tx1.send(vec![0.5; 160]).is_err());
        // 1 s from the new microphone; Stop drains whatever is still queued.
        tx2.send(vec![0.25; 48_000]).unwrap();
        let kept = stop(cmd, consumer);

        // Both seconds are in the take, at 16 kHz (resampler edges aside).
        assert!(
            (31_000..=34_000).contains(&kept.len()),
            "kept {} samples",
            kept.len()
        );
        let first = kept
            .iter()
            .take(15_000)
            .filter(|s| (**s - 0.5).abs() < 0.05);
        assert!(
            first.count() > 14_000,
            "the first microphone's second is kept"
        );
        let second = kept
            .iter()
            .rev()
            .take(14_000)
            .filter(|s| (**s - 0.25).abs() < 0.05);
        assert!(
            second.count() > 13_000,
            "the new microphone's second is kept"
        );
        // Nothing of the 0.9 audio captured before the switch.
        assert!(kept.iter().all(|s| *s < 0.8));
    }

    #[test]
    fn a_swap_given_up_or_already_faulted_keeps_the_old_microphone() {
        let (tx1, rx1) = mpsc::channel();
        let (cmd, consumer) = spawn_consumer(16_000, rx1, tx1.clone());
        cmd.send(Cmd::Start(None)).unwrap();
        barrier(&cmd);

        // The caller gave up waiting: the swap must not happen later.
        let (_tx2, rx2) = mpsc::channel();
        let (sw, reply) = swap(fake_producer(None), rx2, 48_000, false, SWAP_ABANDONED);
        cmd.send(Cmd::SwapMaster(sw)).unwrap();
        barrier(&cmd);
        assert!(reply.try_recv().is_err(), "no answer: nobody waits for it");
        assert!(
            tx1.send(vec![0.5; 1_600]).is_ok(),
            "still the old microphone"
        );

        // A candidate that faulted right after starting is refused.
        let (_tx3, rx3) = mpsc::channel();
        let (sw, reply) = swap(fake_producer(None), rx3, 48_000, true, SWAP_PENDING);
        cmd.send(Cmd::SwapMaster(sw)).unwrap();
        assert!(reply.recv_timeout(Duration::from_secs(3)).unwrap().is_err());
        assert!(
            tx1.send(vec![0.5; 1_600]).is_ok(),
            "still the old microphone"
        );

        let kept = stop(cmd, consumer);
        // Both pieces from the old microphone (the last frame may be padded).
        assert!((3_200..=3_840).contains(&kept.len()), "kept {}", kept.len());
        assert!(kept.iter().all(|s| *s < 0.8));
    }

    #[test]
    fn a_retired_stream_closes_with_its_owner() {
        let producer = fake_producer(None);
        assert_eq!(producer.ask(ProducerCmd::Pause), Ok(()));
        // Dropping it ends the thread (joins), so a switch never leaks a stream.
        drop(producer);
    }
}
