use crate::audio_toolkit::{
    AudioRecorder, ClosedChunk, EndpointRole, SileroVad, StartParams, list_input_devices,
    resolve_system_audio_device, vad::SmoothedVad,
};
use crate::helpers::clamshell;
use crate::settings::{AppSettings, CaptureSource, get_settings};
use crate::utils;
use log::{debug, error, info, warn};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering as AtomicOrdering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::Manager;

fn set_mute(mute: bool) {
    // Expected behavior:
    // - Windows: works on most systems using standard audio drivers.
    // - Linux: works on many systems (PipeWire, PulseAudio, ALSA),
    //   but some distros may lack the tools used.
    // - macOS: works on most standard setups via AppleScript.
    // If unsupported, fails silently.

    #[cfg(target_os = "windows")]
    {
        unsafe {
            use windows::Win32::{
                Media::Audio::{
                    Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator,
                    eMultimedia, eRender,
                },
                System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx},
            };

            macro_rules! unwrap_or_return {
                ($expr:expr) => {
                    match $expr {
                        Ok(val) => val,
                        Err(_) => return,
                    }
                };
            }

            // Initialize the COM library for this thread.
            // If already initialized (e.g., by another library like Tauri), this does nothing.
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);

            let all_devices: IMMDeviceEnumerator =
                unwrap_or_return!(CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL));
            let default_device =
                unwrap_or_return!(all_devices.GetDefaultAudioEndpoint(eRender, eMultimedia));
            let volume_interface = unwrap_or_return!(
                default_device.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None)
            );

            let _ = volume_interface.SetMute(mute, std::ptr::null());
        }
    }

    #[cfg(target_os = "linux")]
    {
        use std::process::Command;

        let mute_val = if mute { "1" } else { "0" };
        let amixer_state = if mute { "mute" } else { "unmute" };

        // Try multiple backends to increase compatibility
        // 1. PipeWire (wpctl)
        if Command::new("wpctl")
            .args(["set-mute", "@DEFAULT_AUDIO_SINK@", mute_val])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return;
        }

        // 2. PulseAudio (pactl)
        if Command::new("pactl")
            .args(["set-sink-mute", "@DEFAULT_SINK@", mute_val])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
        {
            return;
        }

        // 3. ALSA (amixer)
        let _ = Command::new("amixer")
            .args(["set", "Master", amixer_state])
            .output();
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        let script = format!(
            "set volume output muted {}",
            if mute { "true" } else { "false" }
        );
        let _ = Command::new("osascript").args(["-e", &script]).output();
    }
}

const WHISPER_SAMPLE_RATE: usize = 16000;

/* ──────────────────────────────────────────────────────────────── */

#[derive(Clone, Debug)]
pub enum RecordingState {
    Idle,
    Recording { binding_id: String },
}

#[derive(Clone, Debug)]
pub enum MicrophoneMode {
    AlwaysOn,
    OnDemand,
}

/// Which legs an open capture stream records.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Legs {
    /// The stream that clocks the take: the microphone, or the playback device when
    /// System audio was opened on its own.
    pub master: EndpointRole,
    /// A system-audio leg is mixed into the microphone.
    pub system: bool,
    /// The microphone is heard (false: left out mid-take, or not opened at all).
    pub mic_on: bool,
}

impl Legs {
    /// What `start_microphone_stream` opens for `source`.
    pub fn opened_for(source: CaptureSource) -> Self {
        match source {
            CaptureSource::Microphone => Legs {
                master: EndpointRole::Capture,
                system: false,
                mic_on: true,
            },
            CaptureSource::SystemAudio => Legs {
                master: EndpointRole::RenderLoopback,
                system: false,
                mic_on: false,
            },
            CaptureSource::MicrophoneAndSystemAudio => Legs {
                master: EndpointRole::Capture,
                system: true,
                mic_on: true,
            },
        }
    }

    /// The legs that record `want` for the rest of a take without reopening its
    /// master, or `None` when that cannot be done.
    ///
    /// A microphone master can carry every source: the system leg is added or
    /// removed, and System audio leaves the microphone's sound out while its frames
    /// keep clocking the take - so nothing is lost, duplicated or resampled
    /// differently at the switch, and VAD and chunking run on as before. A playback
    /// device master (a take started with System audio alone) cannot: hearing the
    /// microphone would mean a second clocked input mid-take, so the change waits
    /// for the next take.
    pub fn switched_to(self, want: CaptureSource) -> Option<Self> {
        if self == Legs::opened_for(want) {
            return Some(self);
        }
        if self.master != EndpointRole::Capture {
            return None;
        }
        Some(Legs {
            master: EndpointRole::Capture,
            system: want != CaptureSource::Microphone,
            mic_on: want != CaptureSource::SystemAudio,
        })
    }
}

/// When a sound source change takes effect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceSwitch {
    /// Now: no take is running, or the take in progress switched.
    Now,
    /// The take in progress keeps its source; the next take uses the new one.
    NextTake,
}

/// Why a take did not start. Only the cases the UI reports differently are told apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartFailure {
    /// No input device exists, so there is nothing to record from.
    NoMicrophone,
    /// Windows privacy settings deny this app the microphone.
    MicrophoneBlocked,
    /// The microphone exists but its stream would not start.
    MicrophoneError,
    Other,
}

/// Why the microphone could not be opened, kept apart from every other start
/// failure so `try_start_recording` can tell the overlay what happened.
#[derive(Debug)]
enum MicOpenError {
    NoInputDevice,
    Blocked,
    Failed(String),
}

impl std::fmt::Display for MicOpenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MicOpenError::NoInputDevice => f.write_str("No input device found"),
            MicOpenError::Blocked => f.write_str("Microphone access is blocked by Windows"),
            MicOpenError::Failed(e) => write!(f, "Failed to open recorder: {e}"),
        }
    }
}

impl std::error::Error for MicOpenError {}

/* ──────────────────────────────────────────────────────────────── */

fn create_audio_recorder(
    vad_path: &str,
    app_handle: &tauri::AppHandle,
) -> Result<AudioRecorder, anyhow::Error> {
    let silero = SileroVad::new(vad_path, 0.3)
        .map_err(|e| anyhow::anyhow!("Failed to create SileroVad: {}", e))?;
    let smoothed_vad = SmoothedVad::new(Box::new(silero), 15, 15, 2);

    // Recorder with VAD plus a spectrum-level callback that forwards updates to
    // the frontend.
    let recorder = AudioRecorder::new()
        .map_err(|e| anyhow::anyhow!("Failed to create AudioRecorder: {}", e))?
        .with_vad(Box::new(smoothed_vad))
        .with_level_callback({
            let app_handle = app_handle.clone();
            move |levels, state| {
                utils::emit_levels(&app_handle, &levels, state.live, state.too_quiet);
            }
        })
        .with_warmup_callback({
            let app_handle = app_handle.clone();
            move |device, ms| record_mic_warmup(&app_handle, device, ms)
        });

    Ok(recorder)
}

/// Keep a cold start's measured warm-up under the microphone it was measured
/// on; that microphone's next cold starts wait for it once enough were
/// measured (see `AppSettings::applied_mic_warmup_ms`). Off the audio thread.
fn record_mic_warmup(app_handle: &tauri::AppHandle, device: &str, ms: u32) {
    if device.is_empty() {
        return;
    }
    let app_handle = app_handle.clone();
    let device = device.to_string();
    std::thread::spawn(move || {
        // A synchronized read-modify-write: a plain one could put back a
        // setting another thread changed meanwhile.
        let mut kept = 0;
        crate::settings::update_settings(&app_handle, |settings| {
            let measured = settings
                .mic_warmup_by_device
                .entry(device.clone())
                .or_default();
            measured.push(ms.min(crate::settings::MIC_WARMUP_MAX_MS));
            let excess = measured
                .len()
                .saturating_sub(crate::settings::MIC_WARMUP_KEPT);
            measured.drain(..excess);
            kept = measured.len();
        });
        info!(
            "Microphone warm-up for '{device}': {ms} ms ({kept} of {} cold starts measured)",
            crate::settings::MIC_WARMUP_KEPT
        );
    });
}

/// The name a microphone's warm-up measurements are kept under: the name of the
/// device that will be opened ("" when there is none - nothing is measured).
fn warmup_device_key(device: Option<&cpal::Device>) -> String {
    use cpal::traits::DeviceTrait;
    device.and_then(|d| d.name().ok()).unwrap_or_default()
}

/* ──────────────────────────────────────────────────────────────── */

#[derive(Clone)]
pub struct AudioRecordingManager {
    state: Arc<Mutex<RecordingState>>,
    mode: Arc<Mutex<MicrophoneMode>>,
    app_handle: tauri::AppHandle,

    recorder: Arc<Mutex<Option<AudioRecorder>>>,
    is_open: Arc<Mutex<bool>>,
    is_recording: Arc<Mutex<bool>>,
    did_mute: Arc<Mutex<bool>>,
    /// Bumped each time a take ends in on-demand mode; a pending "close the warm
    /// microphone" timer only acts if no later take has ended since it started.
    warm_generation: Arc<AtomicU64>,
    /// The take in progress is paused (see toggle_pause).
    paused: Arc<AtomicBool>,
    /// Bumped when a take starts (under the state lock): which take an undo cut
    /// belongs to, so a cut from an ended take never lands in a later one.
    take_seq: Arc<AtomicU64>,
    /// The legs the open stream records now; `None` while it is closed.
    legs: Arc<Mutex<Option<Legs>>>,
    /// The open stream no longer matches the settings: a take switched its source
    /// mid-way, or a source, device, gain or delay change arrived during a take. It
    /// is reopened once the take has ended (and, at the latest, before the next).
    streams_stale: Arc<AtomicBool>,
}

impl AudioRecordingManager {
    /* ---------- construction ------------------------------------------------ */

    pub fn new(app: &tauri::AppHandle) -> Result<Self, anyhow::Error> {
        let settings = get_settings(app);
        let mode = if settings.always_on_microphone {
            MicrophoneMode::AlwaysOn
        } else {
            MicrophoneMode::OnDemand
        };

        let manager = Self {
            state: Arc::new(Mutex::new(RecordingState::Idle)),
            mode: Arc::new(Mutex::new(mode.clone())),
            app_handle: app.clone(),

            recorder: Arc::new(Mutex::new(None)),
            is_open: Arc::new(Mutex::new(false)),
            is_recording: Arc::new(Mutex::new(false)),
            did_mute: Arc::new(Mutex::new(false)),
            warm_generation: Arc::new(AtomicU64::new(0)),
            paused: Arc::new(AtomicBool::new(false)),
            take_seq: Arc::new(AtomicU64::new(0)),
            legs: Arc::new(Mutex::new(None)),
            streams_stale: Arc::new(AtomicBool::new(false)),
        };

        // Always-on?  Open immediately. A microphone that cannot start (blocked in
        // Windows privacy settings, held exclusively, unplugged) must not stop the
        // app from starting: the stream is marked faulted and the next take opens
        // it again and shows why it can't.
        if matches!(mode, MicrophoneMode::AlwaysOn) {
            if let Err(e) = manager.start_microphone_stream() {
                error!(
                    "Always-on microphone failed to open at startup: {e}; retrying at the next take"
                );
            }
        }

        Ok(manager)
    }

    /* ---------- helper methods --------------------------------------------- */

    fn get_effective_microphone_device(&self, settings: &AppSettings) -> Option<cpal::Device> {
        // Check if we're in clamshell mode and have a clamshell microphone configured
        let use_clamshell_mic = if let Ok(is_clamshell) = clamshell::is_clamshell() {
            is_clamshell && settings.clamshell_microphone.is_some()
        } else {
            false
        };

        let device_name = if use_clamshell_mic {
            settings.clamshell_microphone.as_ref().unwrap()
        } else {
            settings.selected_microphone.as_ref()?
        };

        // Find the device by name
        match list_input_devices() {
            Ok(devices) => devices
                .into_iter()
                .find(|d| d.name == *device_name)
                .map(|d| d.device),
            Err(e) => {
                debug!("Failed to list devices, using default: {}", e);
                None
            }
        }
    }

    /* ---------- microphone life-cycle -------------------------------------- */

    /// Applies mute if mute_while_recording is enabled and stream is open
    pub fn apply_mute(&self) {
        let settings = get_settings(&self.app_handle);
        let mut did_mute_guard = self.did_mute.lock().unwrap();

        // should_mute_output(), not the raw flag: muting the default render endpoint
        // is exactly what a system-audio capture is listening to, so honouring the
        // mute there records pure silence. Enforcing it HERE (rather than only in the
        // UI or the setter) is what survives a hand-edited settings_store.json and a
        // backup.rs restore of a pre-1.6.0 store, neither of which goes through a
        // command.
        if settings.should_mute_output() && *self.is_open.lock().unwrap() {
            set_mute(true);
            *did_mute_guard = true;
            debug!("Mute applied");
        }
    }

    /// Removes mute if it was applied
    pub fn remove_mute(&self) {
        let mut did_mute_guard = self.did_mute.lock().unwrap();
        if *did_mute_guard {
            set_mute(false);
            *did_mute_guard = false;
            debug!("Mute removed");
        }
    }

    pub fn start_microphone_stream(&self) -> Result<(), anyhow::Error> {
        let mut open_flag = self.is_open.lock().unwrap();
        if *open_flag {
            // "Already active" is only safe if the stream is still HEALTHY. The CPAL
            // error callback fires on device unplug, endpoint invalidation and driver
            // resets, and nothing used to clear `is_open` when it did - so a faulted
            // stream stayed cached and every subsequent take recorded nothing while
            // the overlay still said "recording". Reopen instead.
            let faulted = self
                .recorder
                .lock()
                .ok()
                .and_then(|r| r.as_ref().map(|rec| rec.stream_faulted()))
                .unwrap_or(false);
            if !faulted {
                debug!("Microphone stream already active");
                return Ok(());
            }
            warn!("Microphone stream faulted since it was opened; reopening");
            if let Ok(mut r) = self.recorder.lock() {
                if let Some(rec) = r.as_mut() {
                    let _ = rec.close();
                }
            }
            *open_flag = false;
        }

        let start_time = Instant::now();

        // Don't mute immediately - caller will handle muting after audio feedback
        let mut did_mute_guard = self.did_mute.lock().unwrap();
        *did_mute_guard = false;

        let vad_path = self
            .app_handle
            .path()
            .resolve(
                "resources/models/silero_vad_v4.onnx",
                tauri::path::BaseDirectory::Resource,
            )
            .map_err(|e| anyhow::anyhow!("Failed to resolve VAD path: {}", e))?;
        let mut recorder_opt = self.recorder.lock().unwrap();

        if recorder_opt.is_none() {
            *recorder_opt = Some(create_audio_recorder(
                vad_path.to_str().unwrap(),
                &self.app_handle,
            )?);
        }

        // Get the selected device from settings, considering clamshell mode
        let settings = get_settings(&self.app_handle);
        // The system default is resolved HERE, once, so the warm-up wait is looked
        // up for exactly the device that open() gets (it would otherwise resolve
        // the default again, and the default can change in between).
        let selected_device = self.get_effective_microphone_device(&settings).or_else(|| {
            use cpal::traits::HostTrait;
            crate::audio_toolkit::get_cpal_host().default_input_device()
        });

        let source = settings.effective_capture_source();

        if let Some(rec) = recorder_opt.as_mut() {
            rec.set_warmup_ms(
                settings.applied_mic_warmup_ms(&warmup_device_key(selected_device.as_ref())),
            );
            rec.set_system_audio_gain(settings.system_audio_gain);
            rec.set_system_audio_delay_ms(settings.system_audio_delay_ms);
            // Mixed: arm the SLAVE first. The consumer thread captures the ring at
            // spawn time inside the master's open(), so arming the slave afterwards
            // would leave the consumer holding None and silently mixing nothing.
            if source == CaptureSource::MicrophoneAndSystemAudio {
                let dev = resolve_system_audio_device(settings.system_audio_device.as_deref())
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                rec.open_system_audio(dev)
                    .map_err(|e| anyhow::anyhow!("Failed to open system audio: {}", e))?;
            }

            // The microphone leg is opened for every source except SystemAudio-only.
            if source != CaptureSource::SystemAudio {
                if let Err(e) = rec.open(selected_device, EndpointRole::Capture) {
                    // The slave may already be running (mixed mode arms it first). An
                    // early return here leaves it holding the endpoint open with
                    // is_open still false, so stop_microphone_stream() skips cleanup
                    // and the NEXT take - even one the user switched back to plain
                    // Microphone - inherits a live system ring.
                    rec.close_system_audio();
                    // open() reports NotFound only when there is no input device at
                    // all, and PermissionDenied when Windows privacy blocks the
                    // microphone; keep them distinguishable so the overlay can say so.
                    let kind = e.downcast_ref::<std::io::Error>().map(|io| io.kind());
                    return Err(match kind {
                        Some(std::io::ErrorKind::NotFound) => MicOpenError::NoInputDevice,
                        Some(std::io::ErrorKind::PermissionDenied) => MicOpenError::Blocked,
                        _ => MicOpenError::Failed(e.to_string()),
                    }
                    .into());
                }
            } else {
                // System-audio ONLY: the loopback endpoint is the master clock, so it
                // is opened through the ordinary path and drives the pipeline itself.
                let dev = resolve_system_audio_device(settings.system_audio_device.as_deref())
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                rec.open(Some(dev), EndpointRole::RenderLoopback)
                    .map_err(|e| anyhow::anyhow!("Failed to open system audio: {}", e))?;
            }
        }

        *self.legs.lock().unwrap() = Some(Legs::opened_for(source));
        self.streams_stale.store(false, AtomicOrdering::SeqCst);
        *open_flag = true;
        info!(
            "Microphone stream initialized in {:?}",
            start_time.elapsed()
        );
        Ok(())
    }

    pub fn stop_microphone_stream(&self) {
        let mut open_flag = self.is_open.lock().unwrap();
        if !*open_flag {
            return;
        }

        let mut did_mute_guard = self.did_mute.lock().unwrap();
        if *did_mute_guard {
            set_mute(false);
        }
        *did_mute_guard = false;

        if let Some(rec) = self.recorder.lock().unwrap().as_mut() {
            // If still recording, stop first.
            if *self.is_recording.lock().unwrap() {
                let _ = rec.stop();
                *self.is_recording.lock().unwrap() = false;
            }
            let _ = rec.close();
        }

        *self.legs.lock().unwrap() = None;
        self.streams_stale.store(false, AtomicOrdering::SeqCst);
        *open_flag = false;
        debug!("Microphone stream stopped");
    }

    /// Re-open the capture streams so a changed capture source, playback device or
    /// gain takes effect.
    ///
    /// Without this, `start_microphone_stream`'s "already active" early return means
    /// an ALWAYS-ON user who switches to System audio keeps recording their
    /// microphone - the setting is persisted, the UI agrees with itself, and the next
    /// take silently captures the wrong thing. On-demand is affected too whenever the
    /// stream happens to be open. Mirrors what `update_selected_device` already does
    /// for the microphone picker.
    pub fn update_capture_source(&self) {
        // Held throughout, so a take cannot start while the streams are reopened.
        let state = self.state.lock().unwrap();
        if !matches!(*state, RecordingState::Idle) {
            // Never reopen mid-take: stop_microphone_stream discards the samples the
            // recorder is holding, which would silently destroy the take in progress.
            info!("Capture settings changed while recording; they apply to the next take");
            self.streams_stale.store(true, AtomicOrdering::SeqCst);
            return;
        }
        self.reopen_capture_streams();
    }

    /// Apply a changed sound source (Settings, the shortcut or the pill's menu).
    ///
    /// With no take running the streams are reopened as `update_capture_source`
    /// does. During a take whose master is the microphone the take itself switches
    /// (see [`Legs::switched_to`]); otherwise the take keeps its source and the next
    /// one uses the new source.
    pub fn apply_capture_source(&self) -> SourceSwitch {
        let state = self.state.lock().unwrap();
        if matches!(*state, RecordingState::Idle) {
            self.reopen_capture_streams();
            return SourceSwitch::Now;
        }
        let want = get_settings(&self.app_handle).effective_capture_source();
        match self.switch_take_source(want) {
            Ok(true) => SourceSwitch::Now,
            Ok(false) => {
                info!(
                    "Sound source changed during a take it cannot switch; it applies to the next take"
                );
                self.streams_stale.store(true, AtomicOrdering::SeqCst);
                SourceSwitch::NextTake
            }
            Err(e) => {
                warn!(
                    "Could not switch the take in progress to {want:?}: {e}; it applies to the next take"
                );
                self.streams_stale.store(true, AtomicOrdering::SeqCst);
                SourceSwitch::NextTake
            }
        }
    }

    /// Switch the take in progress to `want`. Ok(false) when its master cannot carry
    /// it. Called with the state lock held, so the take cannot end meanwhile.
    fn switch_take_source(&self, want: CaptureSource) -> Result<bool, anyhow::Error> {
        let Some(legs) = *self.legs.lock().unwrap() else {
            return Ok(false);
        };
        let Some(target) = legs.switched_to(want) else {
            return Ok(false);
        };
        if target == legs {
            return Ok(true);
        }
        {
            let mut rec = self.recorder.lock().unwrap();
            let rec = rec
                .as_mut()
                .ok_or_else(|| anyhow::anyhow!("recorder not available"))?;
            // Add the system leg before the microphone is left out and remove it after
            // the microphone is heard again, so the take never has a moment with
            // neither.
            if target.system && !legs.system {
                let settings = get_settings(&self.app_handle);
                let dev = resolve_system_audio_device(settings.system_audio_device.as_deref())
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
                rec.attach_system_audio(dev)
                    .map_err(|e| anyhow::anyhow!("Failed to open system audio: {e}"))?;
            }
            if target.mic_on != legs.mic_on {
                rec.set_microphone_leg(target.mic_on)
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
            }
            if legs.system && !target.system {
                rec.detach_system_audio()
                    .map_err(|e| anyhow::anyhow!("{e}"))?;
            }
        }
        *self.legs.lock().unwrap() = Some(target);
        // Mid-take legs are not what a fresh open makes: reopen after the take.
        self.streams_stale.store(true, AtomicOrdering::SeqCst);
        // Muting the playback device would silence the system audio now recorded;
        // back on the microphone alone, Mute while recording applies again.
        if target.system {
            self.remove_mute();
        } else {
            self.apply_mute();
        }
        info!("Take switched to {want:?}");
        Ok(true)
    }

    /// Close and reopen the capture streams for the current settings. The caller
    /// holds the state lock with no take running.
    fn reopen_capture_streams(&self) {
        let was_open = *self.is_open.lock().unwrap();
        self.stop_microphone_stream();
        if was_open || matches!(*self.mode.lock().unwrap(), MicrophoneMode::AlwaysOn) {
            if let Err(e) = self.start_microphone_stream() {
                error!("Failed to reopen capture streams after a source change: {e}");
            }
        }
    }

    /// After a take: reopen streams it left stale (see `streams_stale`), off the
    /// caller's thread so the transcription is not held up.
    fn reconcile_after_take(&self) {
        if !self.streams_stale.load(AtomicOrdering::SeqCst) {
            return;
        }
        let manager = self.clone();
        std::thread::spawn(move || {
            let state = manager.state.lock().unwrap();
            if matches!(*state, RecordingState::Idle)
                && manager.streams_stale.load(AtomicOrdering::SeqCst)
            {
                manager.reopen_capture_streams();
            }
        });
    }

    /* ---------- mode switching --------------------------------------------- */

    pub fn update_mode(&self, new_mode: MicrophoneMode) -> Result<(), anyhow::Error> {
        // `self.mode` is a std::sync::Mutex, which is NOT reentrant: relocking it on
        // this thread deadlocks. Read the current mode and release the guard in one
        // scope, so every path below reaches the final write with nothing held.
        // Previously the guard was dropped only inside the AlwaysOn->OnDemand `if`,
        // so an AlwaysOn->OnDemand switch while RECORDING deadlocked, and so did the
        // `_ => {}` arm (any no-op or same-mode call).
        let cur_mode = { self.mode.lock().unwrap().clone() };

        match (cur_mode, &new_mode) {
            (MicrophoneMode::AlwaysOn, MicrophoneMode::OnDemand) => {
                let idle = matches!(*self.state.lock().unwrap(), RecordingState::Idle);
                if idle {
                    self.stop_microphone_stream();
                }
            }
            (MicrophoneMode::OnDemand, MicrophoneMode::AlwaysOn) => {
                self.start_microphone_stream()?;
            }
            _ => {}
        }

        *self.mode.lock().unwrap() = new_mode;
        Ok(())
    }

    /* ---------- recording --------------------------------------------------- */

    /// Build the chunked-Opus recording target for a new recording, or `None`
    /// when crash-safe recording is disabled. Chunk files use the caller-provided
    /// recording timestamp (`handy-{ts}-chunk-N.opus`); in-progress chunks carry
    /// a `-temp` suffix so startup recovery can tell them apart from finalized
    /// ones. The same `ts` is used by the history layer to point at the glued
    /// `handy-{ts}.opus`.
    fn chunk_target_for_new_recording(&self, ts: u64) -> Option<StartParams> {
        let settings = get_settings(&self.app_handle);
        if !settings.crash_resilient_recording {
            return None;
        }
        let app_data_dir = crate::portable::resolve_app_data_dir(&self.app_handle).ok()?;
        Some(StartParams {
            dir: app_data_dir.join("recordings"),
            ts,
        })
    }

    pub fn try_start_recording(&self, binding_id: &str, ts: u64) -> Result<(), StartFailure> {
        // T-113: split the on-demand mic-open cost (suspect #2 — CPAL device
        // negotiation can cost seconds on some hardware) from the recorder's
        // own start() dispatch (near-instant: it just sends a Cmd to the
        // already-running worker thread).
        let t0 = Instant::now();
        let mut state = self.state.lock().unwrap();

        if let RecordingState::Idle = *state {
            // Ensure microphone is open in on-demand mode.
            //
            // ALWAYS-ON also has to be checked here. Its stream is opened once at
            // startup and never reopened, so a stream that faulted since then (device
            // unplugged, driver reset, endpoint invalidated) was reused for every
            // later take - recording silence while the overlay said "recording". The
            // fault check lives in start_microphone_stream, which always-on never
            // called; calling it here is a no-op when the stream is healthy and a
            // reopen when it is not.
            // Streams left stale by a change during the last take, or opened for
            // another source than the settings now name (a restored backup), are
            // reopened first: an open stream is otherwise reused as it is.
            if *self.is_open.lock().unwrap() {
                let want =
                    Legs::opened_for(get_settings(&self.app_handle).effective_capture_source());
                if self.streams_stale.load(AtomicOrdering::SeqCst)
                    || *self.legs.lock().unwrap() != Some(want)
                {
                    info!("Capture streams do not match the settings; reopening before the take");
                    self.stop_microphone_stream();
                }
            }
            let on_demand = matches!(*self.mode.lock().unwrap(), MicrophoneMode::OnDemand);
            let faulted = !on_demand
                && self
                    .recorder
                    .lock()
                    .ok()
                    .and_then(|r| r.as_ref().map(|rec| rec.stream_faulted()))
                    .unwrap_or(false);
            // An always-on stream that never opened (no microphone, or one blocked,
            // at startup) is opened here too; start_microphone_stream is a no-op
            // for a stream that is open and healthy.
            let never_opened = !on_demand && !*self.is_open.lock().unwrap();
            if on_demand || faulted || never_opened {
                if faulted {
                    warn!("Always-on microphone stream faulted; reopening before the take");
                } else if never_opened {
                    info!("Always-on microphone is not open; opening it for the take");
                }
                if let Err(e) = self.start_microphone_stream() {
                    error!("Failed to open microphone stream: {e}");
                    return Err(match e.downcast_ref::<MicOpenError>() {
                        Some(MicOpenError::NoInputDevice) => StartFailure::NoMicrophone,
                        Some(MicOpenError::Blocked) => StartFailure::MicrophoneBlocked,
                        Some(MicOpenError::Failed(_)) => StartFailure::MicrophoneError,
                        None => StartFailure::Other,
                    });
                }
            }
            debug!(
                "T-113: try_start_recording mic-ready after {:?}",
                t0.elapsed()
            );

            let target = self.chunk_target_for_new_recording(ts);
            let settings = get_settings(&self.app_handle);
            crate::overlay::set_quiet_hint_box(settings.too_quiet_hint_box);
            if let Some(rec) = self.recorder.lock().unwrap().as_ref() {
                rec.set_quiet_hint(settings.too_quiet_hint);
                if rec.start(target).is_ok() {
                    self.paused.store(false, AtomicOrdering::SeqCst);
                    *self.is_recording.lock().unwrap() = true;
                    self.take_seq.fetch_add(1, AtomicOrdering::SeqCst);
                    crate::take_events::accepted(
                        self.take_seq.load(AtomicOrdering::SeqCst),
                        self.legs.lock().ok().and_then(|legs| *legs),
                    );
                    *state = RecordingState::Recording {
                        binding_id: binding_id.to_string(),
                    };
                    debug!(
                        "Recording started for binding {binding_id} (try_start_recording total {:?})",
                        t0.elapsed()
                    );
                    return Ok(());
                }
            }
            error!("Recorder not available");
            Err(StartFailure::Other)
        } else {
            Err(StartFailure::Other)
        }
    }

    /// The microphone setting changed. With no take running an open stream is
    /// reopened on the new device. During a take the new microphone is opened
    /// first and then switched in, so the same take carries on with it (2.7.0;
    /// before, the take was lost). If it cannot be, the take keeps its
    /// microphone and the new one is used from the next take.
    pub fn update_selected_device(&self) -> Result<SourceSwitch, anyhow::Error> {
        let take = {
            let state = self.state.lock().unwrap();
            if matches!(*state, RecordingState::Idle) {
                if *self.is_open.lock().unwrap() {
                    self.stop_microphone_stream();
                    self.start_microphone_stream()?;
                }
                return Ok(SourceSwitch::Now);
            }
            self.take_seq.load(AtomicOrdering::SeqCst)
        };
        match self.switch_take_microphone(take) {
            Ok(switch) => Ok(switch),
            Err(e) => {
                warn!(
                    "Could not switch the take in progress to the new microphone: {e}; it applies to the next take"
                );
                self.streams_stale.store(true, AtomicOrdering::SeqCst);
                Ok(SourceSwitch::NextTake)
            }
        }
    }

    /// The microphone the open stream records from (the effective one: on a
    /// closed MacBook that can be the clamshell microphone, not the selected one).
    pub fn active_microphone_name(&self) -> Option<String> {
        self.recorder
            .lock()
            .ok()
            .and_then(|r| r.as_ref().and_then(|rec| rec.device_name()))
    }

    /// Opens the selected microphone and, if take `take` is still the one
    /// running on a microphone, records the rest of it from there.
    fn switch_take_microphone(&self, take: u64) -> Result<SourceSwitch, anyhow::Error> {
        // A take recording system audio alone has no microphone to switch.
        let master_is_mic = matches!(
            *self.legs.lock().unwrap(),
            Some(Legs {
                master: EndpointRole::Capture,
                ..
            })
        );
        if !master_is_mic {
            self.streams_stale.store(true, AtomicOrdering::SeqCst);
            return Ok(SourceSwitch::NextTake);
        }
        let settings = get_settings(&self.app_handle);
        let device = self
            .get_effective_microphone_device(&settings)
            .or_else(|| {
                use cpal::traits::HostTrait;
                crate::audio_toolkit::get_cpal_host().default_input_device()
            })
            .ok_or_else(|| anyhow::anyhow!("no microphone found"))?;
        // Opened without any lock held: a slow device must not hold up Stop.
        let candidate = AudioRecorder::open_master_candidate(device, EndpointRole::Capture)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        // Committed under the state lock into whatever take runs NOW: the one it
        // was opened for or, if that ended and another started meanwhile (on the
        // old microphone), that one - it was started after the choice was made.
        let state = self.state.lock().unwrap();
        if matches!(*state, RecordingState::Idle) {
            // No take any more: the next one opens the new device.
            self.streams_stale.store(true, AtomicOrdering::SeqCst);
            return Ok(SourceSwitch::Now);
        }
        if self.take_seq.load(AtomicOrdering::SeqCst) != take {
            info!("Another take started while the new microphone opened; switching that one");
        }
        let still_mic = matches!(
            *self.legs.lock().unwrap(),
            Some(Legs {
                master: EndpointRole::Capture,
                ..
            })
        );
        if !still_mic {
            self.streams_stale.store(true, AtomicOrdering::SeqCst);
            return Ok(SourceSwitch::NextTake);
        }
        let mut rec = self.recorder.lock().unwrap();
        let rec = rec
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("recorder not available"))?;
        rec.commit_master(candidate)
            .map_err(|e| anyhow::anyhow!("{e}"))?;
        drop(state);
        info!("Take switched to the newly selected microphone");
        Ok(SourceSwitch::Now)
    }

    pub fn stop_recording(&self, binding_id: &str) -> Option<Vec<f32>> {
        let mut state = self.state.lock().unwrap();

        match *state {
            RecordingState::Recording {
                binding_id: ref active,
            } if active == binding_id => {
                *state = RecordingState::Idle;
                let take = self.take_seq.load(AtomicOrdering::SeqCst);
                drop(state);

                let samples = if let Some(rec) = self.recorder.lock().unwrap().as_ref() {
                    match rec.stop() {
                        Ok(buf) => buf,
                        Err(e) => {
                            error!("stop() failed: {e}");
                            Vec::new()
                        }
                    }
                } else {
                    error!("Recorder not available");
                    Vec::new()
                };

                *self.is_recording.lock().unwrap() = false;
                crate::take_events::ended(take, crate::take_events::TakeEnd::Stopped);

                // In on-demand mode turn the mic off again
                if matches!(*self.mode.lock().unwrap(), MicrophoneMode::OnDemand) {
                    self.release_microphone_after_take();
                }
                self.reconcile_after_take();

                // Pad if very short
                let s_len = samples.len();
                // debug!("Got {} samples", s_len);
                if s_len < WHISPER_SAMPLE_RATE && s_len > 0 {
                    let mut padded = samples;
                    padded.resize(WHISPER_SAMPLE_RATE * 5 / 4, 0.0);
                    Some(padded)
                } else {
                    Some(samples)
                }
            }
            _ => None,
        }
    }
    pub fn is_recording(&self) -> bool {
        matches!(
            *self.state.lock().unwrap(),
            RecordingState::Recording { .. }
        )
    }

    /// Pause or resume the take in progress. Returns the new paused state, or
    /// None when nothing is recording.
    pub fn toggle_pause(&self) -> Option<bool> {
        let _state = self.state.lock().unwrap();
        if !matches!(*_state, RecordingState::Recording { .. }) {
            return None;
        }
        let pause = !self.paused.load(AtomicOrdering::SeqCst);
        let rec = self.recorder.lock().unwrap();
        let rec = rec.as_ref()?;
        let sent = if pause { rec.pause() } else { rec.resume() };
        if let Err(e) = sent {
            error!(
                "Failed to {} the recording: {e}",
                if pause { "pause" } else { "resume" }
            );
            return None;
        }
        self.paused.store(pause, AtomicOrdering::SeqCst);
        crate::take_events::paused(self.take_seq.load(AtomicOrdering::SeqCst), pause);
        Some(pause)
    }

    /// The take in progress (or the last one), for [`Self::cut_recording`].
    pub fn take_id(&self) -> u64 {
        self.take_seq.load(AtomicOrdering::SeqCst)
    }

    /// Remove kept samples `from..to` from take `take` while it records (undo
    /// last word); what was recorded after `to` stays. True when the cut was
    /// queued ahead of the take's Stop, so the audio stop_recording returns has
    /// it. False when that take has stopped (or another started): the caller
    /// must make the cut in the stopped audio itself. The check and the queueing
    /// happen under the state lock, which stop_recording takes to end the take,
    /// so there is no moment in between; the reply is awaited outside the locks.
    pub fn cut_recording(&self, from: usize, to: usize, take: u64) -> bool {
        let reply = {
            let state = self.state.lock().unwrap();
            if !matches!(*state, RecordingState::Recording { .. })
                || self.take_seq.load(AtomicOrdering::SeqCst) != take
            {
                return false;
            }
            match self
                .recorder
                .lock()
                .unwrap()
                .as_ref()
                .map(|r| r.send_cut(from, to))
            {
                Some(Ok(reply)) => reply,
                Some(Err(e)) => {
                    error!("Failed to cut the recording back: {e}");
                    return false;
                }
                None => return false,
            }
        };
        // Queued: it lands before the take's Stop even if this wait times out,
        // so it is not made a second time.
        if reply
            .recv_timeout(std::time::Duration::from_secs(1))
            .is_err()
        {
            warn!("Undo cut: no reply within 1 s (it is still made before the take ends)");
        }
        true
    }

    /// The take in progress's kept audio so far (undo last word).
    pub fn snapshot_recording(&self) -> Option<Vec<f32>> {
        if !self.is_recording() {
            return None;
        }
        let rec = self.recorder.lock().unwrap();
        match rec.as_ref()?.snapshot() {
            Ok(samples) => Some(samples),
            Err(e) => {
                error!("Failed to read the recording so far: {e}");
                None
            }
        }
    }

    /// Set a callback that fires when VAD detects a speech→silence boundary during recording.
    /// Used for progressive/live transcription.
    pub fn set_on_segment_callback<F>(&self, cb: F)
    where
        F: Fn(Vec<f32>, bool) + Send + Sync + 'static,
    {
        if let Some(rec) = self.recorder.lock().unwrap().as_ref() {
            rec.set_segment_callback(cb);
        }
    }

    /// Clear the segment callback.
    pub fn clear_segment_callback(&self) {
        if let Some(rec) = self.recorder.lock().unwrap().as_ref() {
            rec.clear_segment_callback();
        }
    }

    /// Set a callback that fires when a recording chunk is finalized (including
    /// the final chunk on stop). Used by the chunked transcription pipeline.
    pub fn set_on_chunk_callback<F>(&self, cb: F)
    where
        F: Fn(ClosedChunk) + Send + Sync + 'static,
    {
        if let Some(rec) = self.recorder.lock().unwrap().as_ref() {
            rec.set_closed_chunk_callback(cb);
        }
    }

    /// Clear the closed-chunk callback.
    pub fn clear_on_chunk_callback(&self) {
        if let Some(rec) = self.recorder.lock().unwrap().as_ref() {
            rec.clear_closed_chunk_callback();
        }
    }

    /// Cancel any ongoing recording without returning audio samples. Discards
    /// the in-progress chunk and any finalized chunk files for this take.
    pub fn cancel_recording(&self) {
        let mut state = self.state.lock().unwrap();

        if let RecordingState::Recording { .. } = *state {
            *state = RecordingState::Idle;
            let take = self.take_seq.load(AtomicOrdering::SeqCst);
            drop(state);

            if let Some(rec) = self.recorder.lock().unwrap().as_ref() {
                let _ = rec.cancel(); // Discard audio + chunk files
            }

            *self.is_recording.lock().unwrap() = false;
            crate::take_events::ended(take, crate::take_events::TakeEnd::Cancelled);

            // In on-demand mode turn the mic off again
            if matches!(*self.mode.lock().unwrap(), MicrophoneMode::OnDemand) {
                self.release_microphone_after_take();
            }
            self.reconcile_after_take();
        }
    }

    /// On-demand mode closes the microphone after each take — unless the user chose
    /// to keep it warm for a few minutes, so the next take starts without the
    /// ~0.75 s wake-up of an idle device (the system mic indicator stays on
    /// meanwhile). The delayed close holds the state lock, which try_start_recording
    /// holds for its whole start, so it can never close the stream under a take.
    fn release_microphone_after_take(&self) {
        let minutes = get_settings(&self.app_handle).mic_keep_warm_minutes;
        let generation = self.warm_generation.fetch_add(1, AtomicOrdering::SeqCst) + 1;
        if minutes == 0 {
            self.stop_microphone_stream();
            return;
        }
        let manager = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(u64::from(minutes) * 60));
            let state = manager.state.lock().unwrap();
            if manager.warm_generation.load(AtomicOrdering::SeqCst) == generation
                && matches!(*state, RecordingState::Idle)
                && matches!(*manager.mode.lock().unwrap(), MicrophoneMode::OnDemand)
            {
                manager.stop_microphone_stream();
                debug!("Warm microphone closed after {minutes} min idle");
            }
        });
    }

    /// Close a microphone kept warm after a take right away (the setting was
    /// switched off). No-op while recording or in always-on mode.
    pub fn release_warm_microphone(&self) {
        let state = self.state.lock().unwrap();
        self.warm_generation.fetch_add(1, AtomicOrdering::SeqCst);
        if matches!(*state, RecordingState::Idle)
            && matches!(*self.mode.lock().unwrap(), MicrophoneMode::OnDemand)
        {
            self.stop_microphone_stream();
        }
    }
}

#[cfg(test)]
mod source_switch_tests {
    use super::{EndpointRole, Legs};
    use crate::settings::CaptureSource::{self, *};

    const ALL: [CaptureSource; 3] = [Microphone, SystemAudio, MicrophoneAndSystemAudio];

    #[test]
    fn a_microphone_driven_take_switches_to_any_source_and_keeps_its_clock() {
        for start in [Microphone, MicrophoneAndSystemAudio] {
            for want in ALL {
                let legs = Legs::opened_for(start).switched_to(want).unwrap();
                assert_eq!(legs.master, EndpointRole::Capture, "{start:?} -> {want:?}");
                assert_eq!(legs.system, want != Microphone, "{start:?} -> {want:?}");
                assert_eq!(legs.mic_on, want != SystemAudio, "{start:?} -> {want:?}");
            }
        }
    }

    #[test]
    fn switching_back_to_the_starting_source_restores_the_opened_legs() {
        let opened = Legs::opened_for(Microphone);
        let back = opened
            .switched_to(SystemAudio)
            .and_then(|l| l.switched_to(MicrophoneAndSystemAudio))
            .and_then(|l| l.switched_to(Microphone));
        assert_eq!(back, Some(opened));
    }

    #[test]
    fn a_take_started_on_system_audio_alone_waits_for_the_next_take() {
        let legs = Legs::opened_for(SystemAudio);
        assert_eq!(legs.switched_to(Microphone), None);
        assert_eq!(legs.switched_to(MicrophoneAndSystemAudio), None);
        assert_eq!(
            legs.switched_to(SystemAudio),
            Some(legs),
            "nothing to change"
        );
    }

    #[test]
    fn mid_take_system_audio_is_not_what_a_fresh_open_makes() {
        // Why the streams are reopened after such a take: a fresh System audio take
        // is clocked by the playback device, not by a silenced microphone.
        let switched = Legs::opened_for(Microphone)
            .switched_to(SystemAudio)
            .unwrap();
        assert_ne!(switched, Legs::opened_for(SystemAudio));
    }
}
