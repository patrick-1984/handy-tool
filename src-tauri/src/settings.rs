use log::{debug, warn};
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use specta::Type;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::AppHandle;
use tauri_plugin_store::StoreExt;

pub const APPLE_INTELLIGENCE_PROVIDER_ID: &str = "apple_intelligence";
// Referenced only in the macOS-gated default provider entry below.
#[allow(dead_code)]
pub const APPLE_INTELLIGENCE_DEFAULT_MODEL_ID: &str = "Apple Intelligence";

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum PortableAutostartConsent {
    #[default]
    NeverAsked,
    Granted,
    Declined,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

// Custom deserializer to handle both old numeric format (1-5) and new string format ("trace", "debug", etc.)
impl<'de> Deserialize<'de> for LogLevel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct LogLevelVisitor;

        impl<'de> Visitor<'de> for LogLevelVisitor {
            type Value = LogLevel;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a string or integer representing log level")
            }

            fn visit_str<E: de::Error>(self, value: &str) -> Result<LogLevel, E> {
                match value.to_lowercase().as_str() {
                    "trace" => Ok(LogLevel::Trace),
                    "debug" => Ok(LogLevel::Debug),
                    "info" => Ok(LogLevel::Info),
                    "warn" => Ok(LogLevel::Warn),
                    "error" => Ok(LogLevel::Error),
                    _ => Err(E::unknown_variant(
                        value,
                        &["trace", "debug", "info", "warn", "error"],
                    )),
                }
            }

            fn visit_u64<E: de::Error>(self, value: u64) -> Result<LogLevel, E> {
                match value {
                    1 => Ok(LogLevel::Trace),
                    2 => Ok(LogLevel::Debug),
                    3 => Ok(LogLevel::Info),
                    4 => Ok(LogLevel::Warn),
                    5 => Ok(LogLevel::Error),
                    _ => Err(E::invalid_value(de::Unexpected::Unsigned(value), &"1-5")),
                }
            }
        }

        deserializer.deserialize_any(LogLevelVisitor)
    }
}

impl From<LogLevel> for tauri_plugin_log::LogLevel {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Trace => tauri_plugin_log::LogLevel::Trace,
            LogLevel::Debug => tauri_plugin_log::LogLevel::Debug,
            LogLevel::Info => tauri_plugin_log::LogLevel::Info,
            LogLevel::Warn => tauri_plugin_log::LogLevel::Warn,
            LogLevel::Error => tauri_plugin_log::LogLevel::Error,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct ShortcutBinding {
    pub id: String,
    pub name: String,
    pub description: String,
    pub default_binding: String,
    pub current_binding: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct LLMPrompt {
    pub id: String,
    pub name: String,
    pub prompt: String,
}

/// An image attached to a saved model prompt, persisted as a base64 data URL so
/// it survives restarts as part of the prompt library.
#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct NamedImage {
    pub name: String,
    pub data_url: String,
}

/// A named, reusable text entry — a saved model or judge prompt for the
/// model-testing tool.
#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct NamedText {
    pub id: String,
    pub name: String,
    pub text: String,
    /// Optional attached image (model prompts only; judge prompts leave this
    /// `None`). Persisted so a saved prompt restores its picture.
    #[serde(default)]
    pub image: Option<NamedImage>,
}

/// A saved model-testing preset: a model prompt paired with a judge prompt.
/// Presets reference the saved prompts that make them up (so selecting a preset
/// also selects its parts in the prompt pickers); the raw-text fields are kept
/// as a fallback for pre-0.18 presets and when a referenced prompt is deleted.
#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct ModelTestPreset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub model_prompt_id: Option<String>,
    #[serde(default)]
    pub judge_prompt_id: Option<String>,
    #[serde(default)]
    pub model_prompt: String,
    #[serde(default)]
    pub judge_prompt: String,
}

/// The model-testing prompt library: separately-saved model and judge prompts,
/// plus combined presets (a model prompt + judge prompt under one name).
#[derive(Serialize, Deserialize, Debug, Clone, Type, Default)]
pub struct ModelTestLibrary {
    #[serde(default)]
    pub model_prompts: Vec<NamedText>,
    #[serde(default)]
    pub judge_prompts: Vec<NamedText>,
    #[serde(default)]
    pub presets: Vec<ModelTestPreset>,
}

fn default_live_text_width() -> u32 {
    460
}

fn default_live_text_font_size() -> u32 {
    15
}

fn default_pill_scale() -> u32 {
    100
}

fn default_progress_glow() -> u32 {
    100
}

fn default_live_text_lines() -> u32 {
    6
}

/// How the pill shows the transcription's progress.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProgressStyle {
    /// A thin cyan line along the pill's bottom.
    #[default]
    Line,
    /// A glowing light running round the pill's edge.
    Ring,
    /// A thin light circling the pill's edge, one lap every 1.6 s.
    Lap,
}

/// Transcribe a file: where the text goes.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum FileTextSave {
    /// A pop-up asks each time a file is picked.
    #[default]
    Ask,
    /// In `files_folder` (Handy's own folder unless another is chosen).
    HandyFolder,
    /// Next to the recording, in its own folder.
    NextToFile,
    /// Not saved; still shown to copy and kept in the list.
    DontSave,
}

/// Files › several files: what goes between the parts of the combined text.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum BatchSeparator {
    /// The parts follow each other on the next line.
    None,
    /// One empty line between parts.
    #[default]
    BlankLine,
    /// A divider line ("---") between parts, with empty lines around it.
    Divider,
}

/// Files › several files: how the combined text is put together.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
pub struct FileBatchOptions {
    #[serde(default)]
    pub separator: BatchSeparator,
    /// "1. ", "2. "... before each part.
    #[serde(default)]
    pub numbered: bool,
    /// The file's name on its own line above its part.
    #[serde(default)]
    pub names: bool,
}

/// A page pinned to the sidebar (2.7.0).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type)]
pub struct SidebarShortcut {
    pub id: String,
    /// The page (a sidebar section id).
    pub section: String,
    /// The History tab, for a pinned History tab.
    #[serde(default)]
    pub history_tab: Option<String>,
    /// The user's name for it; None shows the page's own (translated) name.
    #[serde(default)]
    pub name: Option<String>,
    /// One of the Appearance page's icons, by key.
    #[serde(default = "default_shortcut_icon")]
    pub icon: String,
    /// Shown under More instead of in the Shortcuts section.
    #[serde(default)]
    pub in_more: bool,
}

fn default_shortcut_icon() -> String {
    "pin".to_string()
}

/// How the sidebar is arranged (Advanced › Appearance). Empty = the default
/// sidebar; ids the app does not know (yet or any more) are ignored.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Type, Default)]
pub struct SidebarLayout {
    /// Sidebar entries in the order shown (missing ones keep their default place).
    #[serde(default)]
    pub order: Vec<String>,
    /// Entries shown under the collapsed More button.
    #[serde(default)]
    pub in_more: Vec<String>,
    /// Pinned pages, in the order shown.
    #[serde(default)]
    pub shortcuts: Vec<SidebarShortcut>,
}

/// Most shortcuts kept, and the longest name.
pub const MAX_SIDEBAR_SHORTCUTS: usize = 50;
pub const MAX_SHORTCUT_NAME_CHARS: usize = 60;

impl SidebarLayout {
    /// A layout safe to store: names trimmed and capped (empty = the page's
    /// own name), duplicate ids and entries dropped, at most 50 shortcuts.
    pub fn sanitized(self) -> SidebarLayout {
        let mut seen = std::collections::HashSet::new();
        let dedup = |list: Vec<String>, seen: &mut std::collections::HashSet<String>| {
            list.into_iter()
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty() && seen.insert(id.clone()))
                .collect::<Vec<_>>()
        };
        let order = dedup(self.order, &mut seen);
        let mut seen_more = std::collections::HashSet::new();
        let in_more = dedup(self.in_more, &mut seen_more);
        let mut ids = std::collections::HashSet::new();
        let mut targets = std::collections::HashSet::new();
        let shortcuts = self
            .shortcuts
            .into_iter()
            .filter(|s| !s.id.trim().is_empty() && !s.section.trim().is_empty())
            .filter(|s| ids.insert(s.id.clone()))
            // One shortcut per page: pinning is a toggle.
            .filter(|s| targets.insert((s.section.clone(), s.history_tab.clone())))
            .take(MAX_SIDEBAR_SHORTCUTS)
            .map(|mut s| {
                s.name = s
                    .name
                    .map(|n| {
                        n.trim()
                            .chars()
                            .take(MAX_SHORTCUT_NAME_CHARS)
                            .collect::<String>()
                    })
                    .filter(|n| !n.is_empty());
                s
            })
            .collect();
        SidebarLayout {
            order,
            in_more,
            shortcuts,
        }
    }
}

fn default_true() -> bool {
    true
}

/// Measured warm-ups kept per microphone; the pill waits only once this many
/// cold starts of that microphone were measured.
pub const MIC_WARMUP_KEPT: usize = 5;
/// Added to the measured warm-up, so a start is safely covered.
const MIC_WARMUP_MARGIN_MS: u32 = 100;
/// Longest wait the pill ever puts before a take.
pub const MIC_WARMUP_MAX_MS: u32 = 3000;

/// A registered LLM provider. This single registry powers token counting, LLM
/// post-processing, and the model-testing tool. Post-processing and the tester
/// reference a provider by its stable `id` (surfaced in the UI as "#1", "#2",
/// …); editing a provider here updates everywhere that references it.
///
/// `kind` selects the API dialect and the token-counting strategy:
/// - `anthropic`          — Anthropic Messages API (+ dedicated count_tokens)
/// - `gemini`             — Google Gemini (+ dedicated countTokens)
/// - `openai_local`       — bundled tiktoken; token counting only (no chat)
/// - `openai_compatible`  — OpenAI `/chat/completions` (FLM, LM Studio, Ollama…)
/// - `openrouter`         — OpenAI-compatible **with real per-request cost**
/// - `apple_intelligence` — on-device Apple model (macOS ARM only)
#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct LlmProvider {
    /// Stable unique id; never changes once assigned, even if `name` changes.
    pub id: String,
    pub kind: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    /// User-facing display label.
    pub name: String,
    #[serde(default)]
    pub base_url: String,
    /// Whether the UI lets the user edit `base_url` (false for `openai_local`).
    #[serde(default)]
    pub allow_base_url_edit: bool,
    #[serde(default)]
    pub api_key: String,
    pub model: String,
    /// Provider/model supports OpenAI-style JSON-schema structured output.
    #[serde(default)]
    pub supports_structured_output: bool,
    /// Cost in USD per 1,000,000 input tokens. Ignored when `reports_cost()`
    /// (OpenRouter returns the real charge) or for free/local providers.
    #[serde(default)]
    pub cost_input_per_million: f64,
    /// Cost in USD per 1,000,000 output tokens.
    #[serde(default)]
    pub cost_output_per_million: f64,
    /// Providers sharing a non-empty group run serially against each other when
    /// `sequential` is set (e.g. all FLM services share one model loader).
    #[serde(default)]
    pub concurrency_group: String,
    /// When true, do not run concurrently with others in `concurrency_group`.
    #[serde(default)]
    pub sequential: bool,
    /// When true, the user-entered cost is frozen: the automatic OpenRouter
    /// price lookup on model change will not overwrite it.
    #[serde(default)]
    pub persist_price: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "lowercase")]
pub enum OverlayPosition {
    None,
    Top,
    Bottom,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum ModelUnloadTimeout {
    Never,
    Immediately,
    Min2,
    Min5,
    Min10,
    Min15,
    Hour1,
    /// User-defined duration; the value lives in `model_unload_custom_seconds`.
    Custom,
    Sec5, // Debug mode only
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum PasteMethod {
    CtrlV,
    Direct,
    None,
    ShiftInsert,
    CtrlShiftV,
    ExternalScript,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum ClipboardHandling {
    DontModify,
    CopyToClipboard,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum AutoSubmitKey {
    Enter,
    CtrlEnter,
    CmdEnter,
}

/// Extra wait before the original clipboard is restored after a paste.
/// Remote sessions (Citrix/RDP) fetch clipboard data on demand AFTER the paste
/// keystroke arrives; restoring too early hands them the pre-recording content.
///
/// The picker offers the shared delay scale (off, 100 ms steps to 1 s, then
/// 1.5 s / 2 s). `Ms2500` and `Ms5000` are LEGACY: they predate that scale and
/// are no longer offered as new choices, but they are retained **permanently**
/// and must never be deleted. An unknown enum string aborts the whole
/// `AppSettings` deserialization, and both load paths react to that by
/// overwriting `settings_store.json` with defaults — wiping bindings, LLM
/// provider API keys, the MCP token and the Jumper slots. A migration cannot
/// rescue a removal either: `ensure_*` runs *after* the parse that already
/// failed, and `backup.rs` can restore a pre-migration store at any later date.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum ClipboardRestoreDelay {
    None,
    Ms100,
    Ms200,
    Ms250,
    Ms300,
    Ms400,
    Ms500,
    Ms600,
    Ms700,
    Ms800,
    Ms900,
    Ms1000,
    Ms1500,
    Ms2000,
    /// Legacy (pre-scale), retained for backward compatibility. See above.
    Ms2500,
    /// Legacy (pre-scale), retained for backward compatibility. See above.
    Ms5000,
}

impl Default for ClipboardRestoreDelay {
    fn default() -> Self {
        ClipboardRestoreDelay::None
    }
}

impl ClipboardRestoreDelay {
    /// Extra milliseconds added on top of the base ~50 ms settle time.
    pub fn to_ms(self) -> u64 {
        match self {
            ClipboardRestoreDelay::None => 0,
            ClipboardRestoreDelay::Ms100 => 100,
            ClipboardRestoreDelay::Ms200 => 200,
            ClipboardRestoreDelay::Ms250 => 250,
            ClipboardRestoreDelay::Ms300 => 300,
            ClipboardRestoreDelay::Ms400 => 400,
            ClipboardRestoreDelay::Ms500 => 500,
            ClipboardRestoreDelay::Ms600 => 600,
            ClipboardRestoreDelay::Ms700 => 700,
            ClipboardRestoreDelay::Ms800 => 800,
            ClipboardRestoreDelay::Ms900 => 900,
            ClipboardRestoreDelay::Ms1000 => 1000,
            ClipboardRestoreDelay::Ms1500 => 1500,
            ClipboardRestoreDelay::Ms2000 => 2000,
            ClipboardRestoreDelay::Ms2500 => 2500,
            ClipboardRestoreDelay::Ms5000 => 5000,
        }
    }
}

/// Extra delay inserted BEFORE the auto-submit key (Enter) when a "Transcribe &
/// Submit" — or any anchored auto-submit — delivery had to JUMP the foreground
/// to reach its target, added on top of the fixed ~50 ms base. A freshly
/// activated window (especially an RDP/Citrix session) may still be committing
/// the pasted text when the base 50 ms Enter fires, so the submit is missed.
/// It applies ONLY on a real jump (target was not already foreground), so the
/// already-focused case keeps its current snappiness. `None` reproduces the
/// pre-0.53 behavior. Windows-only in effect (the Jumper is Windows-only).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum JumperSubmitDelay {
    None,
    Ms100,
    Ms200,
    /// Off the 100 ms scale but kept: it is the shipped default.
    Ms250,
    Ms300,
    Ms400,
    Ms500,
    Ms600,
    Ms700,
    Ms800,
    Ms900,
    Ms1000,
    Ms1500,
    Ms2000,
}

impl Default for JumperSubmitDelay {
    fn default() -> Self {
        JumperSubmitDelay::Ms300
    }
}

impl JumperSubmitDelay {
    /// Extra milliseconds added on top of the base ~50 ms pre-submit settle.
    pub fn to_ms(self) -> u64 {
        match self {
            JumperSubmitDelay::None => 0,
            JumperSubmitDelay::Ms100 => 100,
            JumperSubmitDelay::Ms200 => 200,
            JumperSubmitDelay::Ms250 => 250,
            JumperSubmitDelay::Ms300 => 300,
            JumperSubmitDelay::Ms400 => 400,
            JumperSubmitDelay::Ms500 => 500,
            JumperSubmitDelay::Ms600 => 600,
            JumperSubmitDelay::Ms700 => 700,
            JumperSubmitDelay::Ms800 => 800,
            JumperSubmitDelay::Ms900 => 900,
            JumperSubmitDelay::Ms1000 => 1000,
            JumperSubmitDelay::Ms1500 => 1500,
            JumperSubmitDelay::Ms2000 => 2000,
        }
    }
}

/// Extra wait AFTER a jump activates the target window and BEFORE the paste
/// keystroke fires. `begin_delivery` already settles a fixed ~60 ms after
/// activation, but a freshly-activated window — especially an RDP/Citrix
/// session — may still be transitioning (completing activation / moving
/// focus) when the Ctrl+V lands, so the paste is swallowed or goes nowhere.
///
/// Like [`JumperSubmitDelay`], it applies ONLY on a real jump (target was not
/// already foreground), so the already-focused case keeps its snappiness.
/// `None` reproduces the pre-0.55 behavior. Windows-only in effect.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum JumperPasteDelay {
    None,
    Ms100,
    Ms200,
    /// Off the 100 ms scale but kept: it is the shipped default.
    Ms250,
    Ms300,
    Ms400,
    Ms500,
    Ms600,
    Ms700,
    Ms800,
    Ms900,
    Ms1000,
    Ms1500,
    Ms2000,
}

impl Default for JumperPasteDelay {
    fn default() -> Self {
        JumperPasteDelay::Ms300
    }
}

impl JumperPasteDelay {
    /// Extra milliseconds waited on top of the fixed ~60 ms post-activation
    /// settle, before the paste keystroke, on a real jump.
    pub fn to_ms(self) -> u64 {
        match self {
            JumperPasteDelay::None => 0,
            JumperPasteDelay::Ms100 => 100,
            JumperPasteDelay::Ms200 => 200,
            JumperPasteDelay::Ms250 => 250,
            JumperPasteDelay::Ms300 => 300,
            JumperPasteDelay::Ms400 => 400,
            JumperPasteDelay::Ms500 => 500,
            JumperPasteDelay::Ms600 => 600,
            JumperPasteDelay::Ms700 => 700,
            JumperPasteDelay::Ms800 => 800,
            JumperPasteDelay::Ms900 => 900,
            JumperPasteDelay::Ms1000 => 1000,
            JumperPasteDelay::Ms1500 => 1500,
            JumperPasteDelay::Ms2000 => 2000,
        }
    }
}

/// Remote desktop sessions settle much slower than local windows, so the
/// remote-target delays default higher than the local ones.
fn default_jumper_submit_delay_remote() -> JumperSubmitDelay {
    JumperSubmitDelay::Ms600
}
fn default_jumper_paste_delay_remote() -> JumperPasteDelay {
    JumperPasteDelay::Ms600
}

/// Default classifier substrings for remote-desktop jump targets. Chosen from
/// the real identities RDP/Citrix clients present (msrdc, mstsc, Citrix.*),
/// deliberately NOT matching local terminals/browsers. User-editable.
fn default_jumper_remote_match_strings() -> Vec<String> {
    vec![
        "msrdc".to_string(),
        "mstsc".to_string(),
        "Citrix".to_string(),
    ]
}

/// Classify a jump target as a REMOTE desktop session: true when ANY of the
/// user's `match_strings` appears (case-insensitively) as a substring of the
/// target's app name, top-level window class, or focused-control class. An
/// empty match list is never remote. Pure + Windows-agnostic so it's directly
/// unit-testable; the delivery path and the anchor-status builder both call it.
pub fn is_remote_target(
    app: &str,
    window_class: &str,
    control_class: &str,
    match_strings: &[String],
) -> bool {
    let app = app.to_ascii_lowercase();
    let window_class = window_class.to_ascii_lowercase();
    let control_class = control_class.to_ascii_lowercase();
    match_strings.iter().any(|raw| {
        let needle = raw.trim().to_ascii_lowercase();
        !needle.is_empty()
            && (app.contains(&needle)
                || window_class.contains(&needle)
                || control_class.contains(&needle))
    })
}

/// What a recording shortcut ADDITIONALLY does to the anchor when pressed —
/// configured separately for the idle press (nothing running) and the finish
/// press (a transcription is in progress), per flow. `None` (default) keeps
/// the anchor completely out of the flow.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum AnchorAction {
    /// Do nothing with the anchor.
    None,
    /// Idle press: jump to the anchor now. Finish press: deliver this
    /// transcription INTO the anchor (verified anchored delivery).
    Jump,
    /// Anchor the currently focused field.
    Set,
    /// Clear the anchor.
    Clear,
}

impl Default for AnchorAction {
    fn default() -> Self {
        AnchorAction::None
    }
}

/// What the "Transcribe & Submit" shortcut does when pressed with no active recording.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SubmitIdleBehavior {
    /// Start a normal recording (mirrors the Transcribe shortcut on stop).
    StartNormal,
    /// Ignore the press — act only as a finisher for a recording already running.
    DoNothing,
    /// Start a recording that pastes + submits (Enter) when stopped.
    StartAndSubmit,
}

impl Default for SubmitIdleBehavior {
    fn default() -> Self {
        SubmitIdleBehavior::StartNormal
    }
}

/// What the cancel affordances do to the take in progress. Governs EVERY
/// cancel entry point — the Escape/`cancel` shortcut, the tray "Cancel" item,
/// the in-app cancel command and `handy --cancel` — because they all funnel
/// through [`crate::utils::cancel_current_operation`].
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum CancelBehavior {
    /// Throw the take away: the recorder is cancelled, the audio is discarded,
    /// nothing is transcribed and nothing is saved. (Behavior before 0.63.0.)
    DiscardRecording,
    /// Finish the take exactly like a normal Transcribe press — transcribe it
    /// and persist it to history — but deliver NOTHING: no paste, no clipboard
    /// engagement of any kind, no submit key, and no Jumper anchor/jump action
    /// (neither the on-finish action nor the deferred post-take action). The
    /// "Paste Last Transcription" buffer is deliberately left untouched too.
    FinishSilently,
}

impl Default for CancelBehavior {
    fn default() -> Self {
        CancelBehavior::FinishSilently
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum RecordingRetentionPeriod {
    Never,
    PreserveLimit,
    Days3,
    Weeks2,
    Months3,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptionMode {
    Live,
    PostRecording,
}

/// Advanced > Proxy: how Handy reaches the internet (Windows; elsewhere the
/// system's proxy as before).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProxyMode {
    /// Windows' proxy settings (static proxy, bypass list, PAC script), as
    /// browsers use them.
    #[default]
    System,
    /// `proxy_host`:`proxy_port`, except `proxy_bypass`.
    Manual,
    /// Straight to the internet.
    Off,
}

/// How Handy signs in to a proxy that asks.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum ProxyAuth {
    /// The Windows account (NTLM / Negotiate), as browsers do.
    #[default]
    Windows,
    /// `proxy_username` and `proxy_password` (Basic, NTLM or Negotiate).
    Password,
}

/// What the live text box above the recording overlay shows.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum LiveTextMode {
    /// One line: the newest words.
    #[default]
    LastWords,
    /// The whole take so far: the box grows as text arrives (up to a limit,
    /// past which the oldest lines scroll away).
    FullText,
}

/// UI appearance mode. `System` follows the OS `prefers-color-scheme` (and
/// keeps tracking it live); `Light` and `Dark` force one of Handy's two
/// palettes regardless of subsequent OS theme changes. Defaults to `System`
/// so existing installs are unaffected until the user opts into a forced mode.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    System,
    Light,
    Dark,
}

impl Default for Theme {
    fn default() -> Self {
        Theme::System
    }
}

/// How the Translator's folder-batch work shares the (single-tenant) engine
/// with live dictation.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum TranslatorPriority {
    /// Live dictation preempts: batch pauses at the next segment boundary the
    /// moment a recording starts and resumes when the pipeline is idle again.
    LiveFirst,
    /// Batch keeps the engine while recording; live segment texts queue behind
    /// batch segments (delivery still completes, just later). Batch always
    /// yields during stop-processing so the final pass is never starved.
    FolderFirst,
    /// First come, first served: the file being transcribed finishes its
    /// segments, but the next queued file waits until live work is done.
    Fifo,
}

/// One watched folder for the Translator batch tool.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Type)]
pub struct TranslatorFolder {
    pub path: String,
    pub enabled: bool,
}

/// Persisted identity of a jump-slot target. Window handles are random per
/// boot, so what survives a restart is the DESCRIPTION of the target —
/// re-resolved against live windows when the app starts (and lazily on use).
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Type)]
pub struct SavedJumpSlot {
    /// Executable stem ("chrome", "Citrix.DesktopViewer.App").
    pub app: String,
    /// Top-level window class.
    pub window_class: String,
    /// Focused-control class captured with the slot.
    pub control_class: String,
    /// Cursor position captured with the slot (T-301). `#[serde(default)]` so
    /// pre-0.48 stores (no cursor) deserialize to `None`.
    #[serde(default)]
    pub cursor: Option<SavedCursor>,
}

/// Coordinate mode for Jumper cursor restore (T-301).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
pub enum CursorMode {
    /// Restore to the same fraction of the anchor window's CLIENT area — same
    /// UI spot even after the window moves/resizes or changes monitor DPI.
    #[default]
    AppRelative,
    /// Restore to the same absolute (physical, virtual-screen) monitor pixel.
    ScreenAbsolute,
}

/// A cursor position captured alongside a jump-slot anchor (T-301). Stored in
/// BOTH representations so restore can pick the best available:
///  - `abs_x/abs_y`: absolute physical pixel in virtual-screen space
///    (ScreenAbsolute mode, and the fallback when the window can't be resolved).
///  - `norm_x/norm_y`: fraction (0..1) of the anchor window's CLIENT area at
///    capture (AppRelative) — resolution/DPI-independent, so it lands on the
///    same UI spot after the window moves or rescales. `None` if the client
///    rect was unavailable at capture.
///
/// NOTE (per Codex T-301 review): NO monitor-identity fields — a persisted
/// monitor RECT is not stable identity; restore instead clamps to the nearest
/// CURRENTLY-present monitor. All coords are PHYSICAL virtual-screen pixels
/// (requires verified Per-Monitor-V2 DPI awareness at restore time).
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Type)]
pub struct SavedCursor {
    pub abs_x: i32,
    pub abs_y: i32,
    pub norm_x: Option<f64>,
    pub norm_y: Option<f64>,
    pub mode: CursorMode,
}

/// A frozen snapshot of the settings fields that affect HOW a transcription
/// job's audio is turned into text — model, language, translation, custom
/// words, and the custom-word fuzzy-match threshold — taken once and held
/// constant for the rest of a multi-segment job (T-108). Building this via
/// `AppSettings::transcription_policy_snapshot` and threading it through a
/// job's segments (instead of re-reading live settings per segment) prevents
/// a mid-job settings change from producing a sidecar assembled from
/// incompatible modes (e.g. half translated, half not).
///
/// `word_correction_threshold` (T-108 follow-up finding) governs the
/// Levenshtein/Soundex fuzzy match in `audio_toolkit::text::apply_custom_words`
/// and therefore affects EVERY segment's custom-word output exactly like
/// `custom_words` itself does — omitting it left a mid-job change to the
/// threshold (Advanced > Custom Words) able to make some segments of the same
/// job correct words the others didn't, the identical inconsistency this
/// snapshot exists to prevent for every other policy field.
///
/// This is the DATA half of T-108 only. Wiring `managers/translator.rs`'s
/// per-tick `get_settings` re-reads (and `TranscriptionManager::transcribe`'s
/// own internal settings re-read) to snapshot once at job start and hold this
/// value for every segment is cross-file work tracked as a follow-up in the
/// T-108 ticket — those files are owned by a different concurrent workstream.
// Not yet constructed outside this file's own tests (see follow-up above) —
// `#[allow(dead_code)]` prevents a dead-code warning until translator.rs is
// wired up to call `transcription_policy_snapshot`.
#[allow(dead_code)]
// `f64` doesn't implement `Eq` (NaN breaks reflexivity), so this can only
// derive `PartialEq`, not `Eq`, once `word_correction_threshold` joins the
// struct — `==` comparisons (used by the tests below) still work fine via
// `PartialEq`.
#[derive(Debug, Clone, PartialEq)]
pub struct TranscriptionPolicySnapshot {
    pub model: String,
    pub language: String,
    pub translate_to_english: bool,
    pub custom_words: Vec<String>,
    pub word_correction_threshold: f64,
}

/// Where "Transcribe again with speakers" tells the speakers apart.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum SpeakersSource {
    /// This PC when its speakers model is downloaded, else the STT server.
    #[default]
    Auto,
    /// The speakers model on this PC.
    Local,
    /// The Custom STT server.
    SttServer,
}

/// What goes between two takes when recordings are combined.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum CombineSeparator {
    /// An empty line (paragraphs).
    #[default]
    BlankLine,
    /// A line break.
    NewLine,
    /// A space (one running text).
    Space,
}

/// What a Custom STT server take pastes when speakers are on.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum SttServerPaste {
    /// The plain text (the speaker text is kept in History).
    #[default]
    Text,
    /// The text with speakers, one `A: ...` paragraph per turn.
    Speakers,
}

/// Which OpenRouter endpoint the OpenRouter transcription engine uses.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum OpenRouterTranscriptionRoute {
    /// Dedicated `/audio/transcriptions` JSON endpoint (Whisper-style models).
    Stt,
    /// Chat `/chat/completions` with an `input_audio` part (audio-capable LLMs).
    Chat,
}

impl Default for OpenRouterTranscriptionRoute {
    fn default() -> Self {
        OpenRouterTranscriptionRoute::Stt
    }
}

/// Audio container sent to remote (OpenRouter) transcription. Opus is ~10×
/// smaller than WAV — light on bandwidth — but support varies by model.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum TranscriptionAudioFormat {
    Wav,
    Opus,
}

impl Default for TranscriptionAudioFormat {
    fn default() -> Self {
        TranscriptionAudioFormat::Opus
    }
}

fn default_transcription_mode() -> TranscriptionMode {
    TranscriptionMode::PostRecording
}

fn default_transcription_mode_ptt() -> TranscriptionMode {
    TranscriptionMode::Live
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardImplementation {
    Tauri,
    HandyKeys,
}

impl Default for KeyboardImplementation {
    fn default() -> Self {
        // Default to HandyKeys only on macOS where it's well-tested.
        // Windows and Linux use Tauri by default (handy-keys not sufficiently tested yet).
        #[cfg(target_os = "macos")]
        return KeyboardImplementation::HandyKeys;
        #[cfg(not(target_os = "macos"))]
        return KeyboardImplementation::Tauri;
    }
}

impl Default for ModelUnloadTimeout {
    fn default() -> Self {
        ModelUnloadTimeout::Never
    }
}

impl Default for PasteMethod {
    fn default() -> Self {
        // Default to CtrlV for macOS and Windows, Direct for Linux
        #[cfg(target_os = "linux")]
        return PasteMethod::Direct;
        #[cfg(not(target_os = "linux"))]
        return PasteMethod::CtrlV;
    }
}

impl Default for ClipboardHandling {
    fn default() -> Self {
        ClipboardHandling::DontModify
    }
}

impl Default for AutoSubmitKey {
    fn default() -> Self {
        AutoSubmitKey::Enter
    }
}

impl ModelUnloadTimeout {
    pub fn to_minutes(self) -> Option<u64> {
        match self {
            ModelUnloadTimeout::Never => None,
            ModelUnloadTimeout::Immediately => Some(0), // Special case for immediate unloading
            ModelUnloadTimeout::Min2 => Some(2),
            ModelUnloadTimeout::Min5 => Some(5),
            ModelUnloadTimeout::Min10 => Some(10),
            ModelUnloadTimeout::Min15 => Some(15),
            ModelUnloadTimeout::Hour1 => Some(60),
            ModelUnloadTimeout::Custom => None, // duration lives in model_unload_custom_seconds
            ModelUnloadTimeout::Sec5 => Some(0), // Special case for debug - handled separately
        }
    }

    /// Idle seconds before unloading; `None` = never unload. `custom_seconds`
    /// supplies the user-defined duration for the `Custom` variant.
    pub fn to_seconds(self, custom_seconds: u64) -> Option<u64> {
        match self {
            ModelUnloadTimeout::Never => None,
            ModelUnloadTimeout::Immediately => Some(0), // Special case for immediate unloading
            ModelUnloadTimeout::Sec5 => Some(5),
            ModelUnloadTimeout::Custom => Some(custom_seconds.max(1)),
            _ => self.to_minutes().map(|m| m * 60),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SoundTheme {
    Marimba,
    Pop,
    Custom,
}

impl SoundTheme {
    fn as_str(&self) -> &'static str {
        match self {
            SoundTheme::Marimba => "marimba",
            SoundTheme::Pop => "pop",
            SoundTheme::Custom => "custom",
        }
    }

    pub fn to_start_path(&self) -> String {
        format!("resources/{}_start.wav", self.as_str())
    }

    pub fn to_stop_path(&self) -> String {
        format!("resources/{}_stop.wav", self.as_str())
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum TypingTool {
    Auto,
    Wtype,
    Kwtype,
    Dotool,
    Ydotool,
    Xdotool,
}

impl Default for TypingTool {
    fn default() -> Self {
        TypingTool::Auto
    }
}

/* still handy for composing the initial JSON in the store ------------- */
#[derive(Serialize, Deserialize, Debug, Clone, Type)]
pub struct AppSettings {
    pub bindings: HashMap<String, ShortcutBinding>,
    /// VESTIGIAL — no backend logic reads this (PTT behavior is keyed purely off
    /// the `transcribe_ptt` binding id). Kept for settings-file compatibility.
    pub push_to_talk: bool,
    pub audio_feedback: bool,
    #[serde(default = "default_audio_feedback_volume")]
    pub audio_feedback_volume: f32,
    #[serde(default = "default_sound_theme")]
    pub sound_theme: SoundTheme,
    #[serde(default = "default_start_hidden")]
    pub start_hidden: bool,
    /// Open the app on the page that was open when it was closed.
    #[serde(default = "default_true")]
    pub reopen_last_page: bool,
    #[serde(default = "default_autostart_enabled")]
    pub autostart_enabled: bool,
    #[serde(default)]
    pub portable_autostart_consent: PortableAutostartConsent,
    #[serde(default = "default_automatic_update_checks")]
    pub automatic_update_checks: bool,
    #[serde(default = "default_automatic_silent_updates")]
    pub automatic_silent_updates: bool,
    #[serde(default = "default_silent_update_time_local")]
    pub silent_update_time_local: String,
    #[serde(default = "default_silent_update_jitter_minutes")]
    pub silent_update_jitter_minutes: u16,
    #[serde(default = "default_typing_start_delay_secs")]
    pub typing_start_delay_secs: u32,
    #[serde(default = "default_typing_key_delay_ms")]
    pub typing_key_delay_ms: u32,
    /// Deliver by TYPING rather than pasting when the target is a remote
    /// desktop session. A clipboard paste method necessarily puts the
    /// transcript on the local clipboard, and RDP clipboard redirection then
    /// copies it to the REMOTE machine's clipboard — where Handy cannot reach
    /// it, and where the remote clipboard history keeps it permanently.
    /// Typing never touches either clipboard. Windows-only in effect.
    /// Characters per batch when typing directly. One `SendInput` carrying a
    /// whole transcript is instant locally but drops characters over RDP;
    /// batching gives the far end time to drain. `0` = never split.
    #[serde(default = "default_typing_chunk_chars")]
    pub typing_chunk_chars: u32,
    /// Pause between typed batches, in milliseconds. `0` restores the old
    /// single-burst behaviour.
    #[serde(default = "default_typing_chunk_delay_ms")]
    pub typing_chunk_delay_ms: u32,
    #[serde(default = "default_model")]
    pub selected_model: String,
    /// Vulkan GPU device selection for local Whisper transcription (T-212).
    /// Sentinel-encoded rather than a parallel accelerator enum: `-1`
    /// (default) = Auto (whisper.cpp's own default: GPU on, device 0 — the
    /// behavior before this setting existed), `-2` = force CPU, `>= 0` = an
    /// explicit Vulkan device index from `list_gpu_devices`. Applied at
    /// Whisper model load (`managers/transcription.rs`); an adapter that
    /// fails to init (disappeared, stale index, driver reordering) falls
    /// back to Auto rather than bricking transcription.
    #[serde(default = "default_transcribe_gpu_device")]
    pub transcribe_gpu_device: i32,
    #[serde(default = "default_always_on_microphone")]
    pub always_on_microphone: bool,
    /// On-demand mode: minutes the microphone stays open after a take so the next
    /// one starts without an idle device's wake-up delay. 0 (default) = close at once.
    #[serde(default)]
    pub mic_keep_warm_minutes: u32,
    /// After a cold start, keep "Starting mic..." on the pill until the microphone
    /// has warmed up: some inputs start 15-20 dB quiet and fade in, and the first
    /// words spoken into that were dropped as noise. The wait is measured.
    #[serde(default = "default_true")]
    pub mic_warmup_wait: bool,
    /// Before 2.2.0: the measured fade-ins of whichever microphone was in use.
    /// No longer read (it mixed microphones and could hold the pause before the
    /// first word); kept so older settings files load unchanged.
    #[serde(default)]
    pub mic_fade_in_measured_ms: Vec<u32>,
    /// The last few measured fade-ins after a cold start, per microphone (keyed
    /// by the device's name), in ms from its first sound, newest last.
    #[serde(default)]
    pub mic_warmup_by_device: HashMap<String, Vec<u32>>,
    /// The pill says "Too quiet" when it hears voice-like sound too quiet for
    /// the speech detector to keep.
    #[serde(default = "default_true")]
    pub too_quiet_hint: bool,
    /// ...in a small box of its own under the pill (the pill keeps its sound
    /// bars) instead of inside the pill.
    #[serde(default = "default_true")]
    pub too_quiet_hint_box: bool,
    /// The recording pill's size, in percent of its normal size (100, 125, 150).
    #[serde(default = "default_pill_scale")]
    pub pill_scale: u32,
    /// How the pill shows the transcription's progress.
    #[serde(default)]
    pub progress_style: ProgressStyle,
    /// How strong the progress glow is, in percent of its normal strength (0-200).
    #[serde(default = "default_progress_glow")]
    pub progress_glow: u32,
    /// Progress Style: line - the line glows like the light around the edge.
    #[serde(default)]
    pub progress_line_glow: bool,
    /// The progress light's colour and glow as "#rrggbb"; empty = the default cyan.
    #[serde(default)]
    pub progress_color: String,
    /// Wider sound bars on the pill (2.5 px bars and gaps: 77.5 px instead of 62).
    #[serde(default)]
    pub sound_bars_wide: bool,
    /// Pause/resume button on the recording overlay, plus the Pause shortcut.
    #[serde(default)]
    pub pause_button_enabled: bool,
    /// Undo-last-word shortcut, active during live takes.
    #[serde(default)]
    pub undo_word_enabled: bool,
    /// Live text box above the recording overlay; while on, every take is live.
    #[serde(default)]
    pub live_text_box_enabled: bool,
    /// What the live text box shows.
    #[serde(default)]
    pub live_text_mode: LiveTextMode,
    /// The live text box fades out a few seconds after you stop talking.
    #[serde(default)]
    pub live_text_fade: bool,
    /// How wide the live text box is, in logical pixels (wider = fewer lines).
    #[serde(default = "default_live_text_width")]
    pub live_text_width: u32,
    /// The live text box's text size, in logical pixels.
    #[serde(default = "default_live_text_font_size")]
    pub live_text_font_size: u32,
    /// "Whole text": how many lines the box shows before the oldest slide out.
    #[serde(default = "default_live_text_lines")]
    pub live_text_lines: u32,
    /// A take without the live text box shows the box at stop, with its
    /// transcript typed in as it comes in (just to watch; delivery is unchanged).
    #[serde(default)]
    pub live_text_after_stop: bool,
    /// Warn next to shortcuts that AltGr can also type (Windows reports AltGr
    /// as Ctrl+Alt).
    #[serde(default = "default_true")]
    pub altgr_warning_enabled: bool,
    /// Shortcut Keeper (Windows): keep the shortcuts in `remote_local_bindings`
    /// on this PC while a Remote Desktop session has the keyboard.
    #[serde(default)]
    pub remote_keys_enabled: bool,
    /// Binding ids Shortcut Keeper keeps on this PC.
    #[serde(default)]
    pub remote_local_bindings: Vec<String>,
    /// You type Chinese, Japanese or Korean: Shortcut Keeper then notes that a
    /// kept Ctrl+Space no longer switches the input method in the remote.
    #[serde(default)]
    pub remote_keys_cjk_input: bool,
    #[serde(default)]
    pub selected_microphone: Option<String>,
    #[serde(default)]
    pub clamshell_microphone: Option<String>,
    #[serde(default)]
    pub selected_output_device: Option<String>,
    #[serde(default = "default_translate_to_english")]
    pub translate_to_english: bool,
    #[serde(default = "default_selected_language")]
    pub selected_language: String,
    #[serde(default = "default_overlay_position")]
    pub overlay_position: OverlayPosition,
    /// UI appearance: System (follows OS), Light, or Dark. Resolved and
    /// applied by the frontend (main window via React; the overlay/floating
    /// windows via a Rust-side push since they have no settings store — see
    /// `apply_theme_to_aux_windows` in lib.rs).
    #[serde(default)]
    pub app_theme: Theme,
    #[serde(default = "default_debug_mode")]
    pub debug_mode: bool,
    #[serde(default = "default_log_level")]
    pub log_level: LogLevel,
    #[serde(default)]
    pub custom_words: Vec<String>,
    #[serde(default)]
    pub model_unload_timeout: ModelUnloadTimeout,
    /// Idle duration in seconds for `ModelUnloadTimeout::Custom`.
    #[serde(default = "default_model_unload_custom_seconds")]
    pub model_unload_custom_seconds: u64,
    #[serde(default = "default_word_correction_threshold")]
    pub word_correction_threshold: f64,
    #[serde(default = "default_history_limit")]
    pub history_limit: usize,
    #[serde(default = "default_recording_retention_period")]
    pub recording_retention_period: RecordingRetentionPeriod,
    /// When true (the default), retention deletes only the AUDIO of an expired
    /// recording and keeps its transcription row forever. The row is marked with
    /// `audio_purged_at` so the UI can show "audio removed" rather than pretending
    /// the file is still playable.
    ///
    /// Defaults to TRUE for existing stores as well as new ones, which IS a
    /// behaviour change on upgrade - deliberately. The change only ever makes
    /// Handy delete LESS of the user's data: someone who upgrades and finds their
    /// transcripts retained has lost nothing, whereas defaulting it off would keep
    /// silently destroying transcripts for every existing user while the setting
    /// that would have saved them sat there switched off. Note the shipped
    /// `default_history_limit()` is 5, so the pre-existing default is aggressive.
    #[serde(default = "default_preserve_transcriptions")]
    pub preserve_transcriptions: bool,

    /// Write each take's transcript to `handy-{ts}.txt` beside its recording,
    /// straight from the text the take already has - the recording is not read
    /// a second time. On by default; it replaces the watched recordings folder
    /// older versions added for you (see `translator_recordings_folder_retired`).
    #[serde(default = "default_true")]
    pub recording_text_file: bool,

    /// Which sound source a take records. See [`CaptureSource`].
    #[serde(default)]
    pub capture_source: CaptureSource,
    /// Friendly name of the playback endpoint captured by loopback. `None` = follow
    /// the CURRENT default playback device, re-resolved per take - which is what
    /// makes a Bluetooth A2DP<->HFP switch survivable, because Windows moves the
    /// default endpoint when a call starts.
    ///
    /// Deliberately NOT `selected_output_device`: that field only chooses where
    /// Handy's own cue sounds play, and the two are routinely different endpoints.
    /// Sharing it would make changing the cue output silently change what is recorded.
    #[serde(default)]
    pub system_audio_device: Option<String>,
    /// Gain applied to the system-audio leg before mixing, as a linear multiplier.
    /// Loopback is post-volume digital audio and a microphone is quiet and analogue,
    /// so the two can legitimately sit 25 dB apart with nothing readable predicting
    /// which way.
    #[serde(default = "default_system_audio_gain")]
    pub system_audio_gain: f32,
    /// How far the system-audio leg lags the microphone, in milliseconds.
    ///
    /// This is the alignment between the two legs, and the right value is HARDWARE:
    /// a USB headset, a Bluetooth link and an HDMI monitor each buffer differently,
    /// and the endpoint driver adds its own. 100 ms suits most setups; a user who
    /// hears the far end arriving late relative to their own voice raises it.
    #[serde(default = "default_system_audio_delay_ms")]
    pub system_audio_delay_ms: i32,
    /// Custom text wrapped around a delivered transcription. Independent per flow
    /// (plain Transcribe vs Transcribe & Submit), because a chat-submit signature
    /// is rarely what you want on ordinary dictation - mirroring how the repo
    /// already splits paste_method / submit_paste_method.
    ///
    /// Applied to the DELIVERED text only, never to the stored history row: the
    /// transcript records what was said, not the boilerplate around it. This also
    /// keeps Paste Last from re-applying affixes to text that already has them.
    #[serde(default)]
    pub output_prefix_enabled: bool,
    #[serde(default)]
    pub output_prefix_text: String,
    #[serde(default = "default_affix_newline")]
    pub output_prefix_newline: bool,
    #[serde(default)]
    pub output_suffix_enabled: bool,
    #[serde(default)]
    pub output_suffix_text: String,
    #[serde(default = "default_affix_newline")]
    pub output_suffix_newline: bool,
    #[serde(default)]
    pub submit_prefix_enabled: bool,
    #[serde(default)]
    pub submit_prefix_text: String,
    #[serde(default = "default_affix_newline")]
    pub submit_prefix_newline: bool,
    #[serde(default)]
    pub submit_suffix_enabled: bool,
    #[serde(default)]
    pub submit_suffix_text: String,
    #[serde(default = "default_affix_newline")]
    pub submit_suffix_newline: bool,

    #[serde(default)]
    pub paste_method: PasteMethod,
    #[serde(default)]
    pub paste_method_ptt: PasteMethod,
    #[serde(default)]
    pub clipboard_handling: ClipboardHandling,
    /// Paste method for the "Paste Last Transcription" shortcut (`paste_last`),
    /// independent of the global one so the manual re-paste can use whatever
    /// works in the target app (e.g. Shift+Insert for a terminal).
    #[serde(default = "default_submit_paste_method")]
    pub paste_last_paste_method: PasteMethod,
    /// Clipboard handling for the "Paste Last Transcription" shortcut — keep the
    /// prior clipboard or leave the transcription on it. Independent of global.
    #[serde(default)]
    pub paste_last_clipboard_handling: ClipboardHandling,
    #[serde(default = "default_auto_submit")]
    pub auto_submit: bool,
    #[serde(default)]
    pub auto_submit_key: AutoSubmitKey,
    #[serde(default = "default_post_process_enabled")]
    pub post_process_enabled: bool,
    /// Unified registry of LLM providers powering token counting,
    /// post-processing, and the model-testing tool. Aliased from the old
    /// `token_count_providers` key so existing configs (and their API keys)
    /// migrate automatically on first load.
    #[serde(default = "default_llm_providers", alias = "token_count_providers")]
    pub llm_providers: Vec<LlmProvider>,
    /// Stable id (into `llm_providers`) of the provider used for
    /// post-processing. Empty when not yet configured.
    #[serde(default)]
    pub post_process_provider_ref: String,
    /// Sampling temperature for post-processing (0.0 = most deterministic).
    #[serde(default = "default_post_process_temperature")]
    pub post_process_temperature: f32,
    #[serde(default = "default_post_process_prompts")]
    pub post_process_prompts: Vec<LLMPrompt>,
    #[serde(default = "default_selected_prompt_id")]
    pub post_process_selected_prompt_id: Option<String>,
    #[serde(default)]
    pub mute_while_recording: bool,
    // Pause what is playing on this PC while a take from the microphone alone is
    // recorded, and let it continue afterwards. Windows only (`music_pause.rs`).
    #[serde(default)]
    pub pause_music_while_recording: bool,
    #[serde(default)]
    pub append_trailing_space: bool,
    #[serde(default = "default_crash_resilient_recording")]
    pub crash_resilient_recording: bool,
    /// Pictures and video of a window during a take (`visual/`). Windows only.
    /// None of these six may reset the profile when its value cannot be read.
    #[serde(default, deserialize_with = "read_or_default")]
    pub video_capture_enabled: bool,
    #[serde(default, deserialize_with = "read_or_default")]
    pub video_capture_auto_stills: bool,
    #[serde(default, deserialize_with = "read_or_default")]
    pub video_capture_record_video: bool,
    /// Pictures per second of the video: 5, 10 or 15.
    #[serde(
        default = "default_video_capture_fps",
        deserialize_with = "read_video_capture_fps"
    )]
    pub video_capture_fps: u32,
    /// The ffmpeg.exe the user chose, if any.
    #[serde(default, deserialize_with = "read_or_default")]
    pub video_capture_ffmpeg_path: Option<String>,
    /// Id (into `llm_providers`) of the provider that describes pictures.
    #[serde(default, deserialize_with = "read_or_default")]
    pub video_capture_describe_provider: Option<String>,
    #[serde(default = "default_app_language")]
    pub app_language: String,
    #[serde(default)]
    pub keyboard_implementation: KeyboardImplementation,
    #[serde(default = "default_show_tray_icon")]
    pub show_tray_icon: bool,
    #[serde(default = "default_paste_delay_ms")]
    pub paste_delay_ms: u64,
    #[serde(default = "default_typing_tool")]
    pub typing_tool: TypingTool,
    pub external_script_path: Option<String>,
    #[serde(default = "default_transcription_mode")]
    pub transcription_mode: TranscriptionMode,
    #[serde(default = "default_transcription_mode_ptt")]
    pub transcription_mode_ptt: TranscriptionMode,
    #[serde(default)]
    pub api_transcription_url: String,
    #[serde(default)]
    pub api_transcription_key: String,
    #[serde(default)]
    pub nvidia_transcription_key: String,
    #[serde(default = "default_nvidia_function_id")]
    pub nvidia_transcription_function_id: String,
    #[serde(default)]
    pub api_transcription_model: String,
    /// T-308: per-provider (LOCAL) language + translate for the OpenAI-compatible
    /// API transcription engine. Global `selected_language`/`translate_to_english`
    /// apply ONLY to engines that can't be custom-configured; these override for
    /// `ApiWhisper`. "auto" behaves as today (normalized, then "en" for the API).
    #[serde(default = "default_selected_language")]
    pub api_transcription_language: String,
    #[serde(default)]
    pub api_transcription_translate_to_english: bool,
    #[serde(default)]
    pub post_process_disable_thinking: bool,
    /// DEPRECATED (T-308): legacy `llm_providers` id that used to supply the
    /// OpenRouter transcription base URL + API key. Kept ONLY as a one-time
    /// migration source into the dedicated fields below; `skip_serializing` so it
    /// is dropped from the store after migration. No production read remains.
    #[serde(default, skip_serializing)]
    pub openrouter_transcription_provider_ref: String,
    /// T-308: dedicated OpenRouter transcription endpoint, independent of the
    /// `llm_providers` registry.
    #[serde(default = "default_openrouter_transcription_url")]
    pub openrouter_transcription_url: String,
    #[serde(default)]
    pub openrouter_transcription_key: String,
    /// Transcription model id (e.g. `openai/whisper-large-v3` or
    /// `google/gemini-2.5-flash`).
    #[serde(default = "default_openrouter_transcription_model")]
    pub openrouter_transcription_model: String,
    #[serde(default)]
    pub openrouter_transcription_route: OpenRouterTranscriptionRoute,
    #[serde(default)]
    pub openrouter_transcription_audio_format: TranscriptionAudioFormat,
    /// T-308: per-provider (LOCAL) language + translate for OpenRouter.
    #[serde(default = "default_selected_language")]
    pub openrouter_transcription_language: String,
    #[serde(default)]
    pub openrouter_transcription_translate_to_english: bool,
    /// Speakers: where History's "Transcribe again with speakers" runs.
    #[serde(default)]
    pub speakers_source: SpeakersSource,
    /// After each take, find its speakers on this PC (in the background,
    /// after the paste) and add them to its History row. Off by default.
    #[serde(default)]
    pub local_speakers_after_take: bool,
    /// With `local_speakers_after_take`: paste the text with speakers, which
    /// waits for them (like the STT server's "What to paste"). Off by default.
    #[serde(default)]
    pub local_speakers_paste: bool,
    /// History › Combine: when several recordings are copied as one text.
    /// Keep each take's Transcribe prefix/suffix around it (default off).
    #[serde(default)]
    pub combine_keep_take_affixes: bool,
    /// What goes between two takes.
    #[serde(default)]
    pub combine_separator: CombineSeparator,
    /// The combined text's own beginning and end.
    #[serde(default)]
    pub combine_prefix_enabled: bool,
    #[serde(default)]
    pub combine_prefix_text: String,
    #[serde(default = "default_affix_newline")]
    pub combine_prefix_newline: bool,
    #[serde(default)]
    pub combine_suffix_enabled: bool,
    #[serde(default)]
    pub combine_suffix_text: String,
    #[serde(default = "default_affix_newline")]
    pub combine_suffix_newline: bool,
    /// Transcription failover: up to two more models (ids), tried in order
    /// when the dictation model cannot transcribe a take (see
    /// managers/failover.rs). Empty = off.
    #[serde(default)]
    pub transcription_fallbacks: Vec<String>,
    /// Custom STT server (engine `SttServer`): an OpenAI-compatible
    /// speech-to-text server on your network or this PC that can also tell
    /// the speakers apart. Base URL including the version prefix, e.g.
    /// `http://192.168.1.10:8000/v1`. Empty = not set up.
    #[serde(default)]
    pub stt_server_url: String,
    /// Optional bearer token.
    #[serde(default)]
    pub stt_server_key: String,
    /// Server model for plain text (`transcribe` on Handy's reference server).
    #[serde(default = "default_stt_server_model")]
    pub stt_server_model: String,
    /// Tell the speakers apart: use `stt_server_speakers_model` instead.
    #[serde(default)]
    pub stt_server_speakers: bool,
    /// Server model for text with speakers (`transcribe-diarize-openai`).
    #[serde(default = "default_stt_server_speakers_model")]
    pub stt_server_speakers_model: String,
    /// With speakers on: paste the plain text or the text with speakers.
    /// History keeps both either way.
    #[serde(default)]
    pub stt_server_paste: SttServerPaste,
    #[serde(default)]
    pub stt_text_prefix_enabled: bool,
    #[serde(default)]
    pub stt_text_prefix_text: String,
    #[serde(default = "default_affix_newline")]
    pub stt_text_prefix_newline: bool,
    #[serde(default)]
    pub stt_text_suffix_enabled: bool,
    #[serde(default)]
    pub stt_text_suffix_text: String,
    #[serde(default = "default_affix_newline")]
    pub stt_text_suffix_newline: bool,
    #[serde(default)]
    pub stt_speakers_prefix_enabled: bool,
    #[serde(default)]
    pub stt_speakers_prefix_text: String,
    #[serde(default = "default_affix_newline")]
    pub stt_speakers_prefix_newline: bool,
    #[serde(default)]
    pub stt_speakers_suffix_enabled: bool,
    #[serde(default)]
    pub stt_speakers_suffix_text: String,
    #[serde(default = "default_affix_newline")]
    pub stt_speakers_suffix_newline: bool,
    /// T-308 one-time migration guard (see `ensure_custom_asr_config`). Absent in
    /// pre-0.54 stores → `false` → migration runs once; fresh installs get `true`.
    #[serde(default)]
    pub custom_asr_config_migrated: bool,
    /// Saved prompts + presets for the model-testing tool.
    #[serde(default)]
    pub model_test_library: ModelTestLibrary,
    /// Expose a localhost MCP + CLI server so the app can be driven by Claude
    /// (app/Code) and the `handy` CLI.
    #[serde(default)]
    pub mcp_server_enabled: bool,
    /// Port the localhost MCP/CLI server binds to (127.0.0.1 only).
    #[serde(default = "default_mcp_port")]
    pub mcp_server_port: u16,
    /// Bearer token guarding the MCP/CLI server. Generated on first enable.
    #[serde(default)]
    pub mcp_server_token: String,
    /// Paste method used by the "Transcribe & Submit" shortcut. Restricted in the
    /// UI to `CtrlV` or `ShiftInsert`.
    #[serde(default = "default_submit_paste_method")]
    pub submit_paste_method: PasteMethod,
    /// Key the "Transcribe & Submit" shortcut always sends after pasting
    /// (`Enter` / `CtrlEnter` / `CmdEnter`), independent of the global `auto_submit`.
    #[serde(default)]
    pub submit_key: AutoSubmitKey,
    /// What the "Transcribe & Submit" shortcut does when pressed with no active
    /// recording.
    #[serde(default)]
    pub submit_idle_behavior: SubmitIdleBehavior,
    /// What every cancel affordance (Escape shortcut, tray "Cancel", the in-app
    /// cancel command, `handy --cancel`) does to the take in progress. Defaults
    /// to [`CancelBehavior::FinishSilently`] — including for stores written
    /// before 0.63.0, which deliberately adopt the new behavior on upgrade.
    #[serde(default)]
    pub cancel_behavior: CancelBehavior,
    /// Clipboard handling for pastes made by the "Transcribe & Submit" shortcut
    /// (independent of the global `clipboard_handling`).
    #[serde(default)]
    pub submit_clipboard_handling: ClipboardHandling,
    /// Extra wait before restoring the original clipboard after a normal paste.
    #[serde(default)]
    pub clipboard_restore_delay: ClipboardRestoreDelay,
    /// Optional override of the restore wait when the delivery target is a
    /// remote-desktop session.
    ///
    /// `None` means "inherit whatever this flow would otherwise use" — which is
    /// why this is an `Option` rather than a bare enum: `ClipboardRestoreDelay::None`
    /// already means *zero milliseconds*, so a plain enum could not express
    /// "leave it alone" and every existing install would have been silently
    /// reset to no delay.
    ///
    /// Exists because RDP/Citrix fetch clipboard data on demand AFTER the paste
    /// keystroke, over a slower channel than a local app. The honest cost of
    /// raising it: the transcript stays on the local clipboard longer, so
    /// clipboard history and managers have a wider window to capture it.
    #[serde(default)]
    pub clipboard_restore_delay_remote: Option<ClipboardRestoreDelay>,
    /// Extra wait before restoring the original clipboard after a
    /// "Transcribe & Submit" paste.
    #[serde(default)]
    pub submit_clipboard_restore_delay: ClipboardRestoreDelay,
    /// Extra pre-submit delay when an anchored auto-submit delivery jumped the
    /// foreground (Windows Jumper). See [`JumperSubmitDelay`]. Default `Ms300`.
    #[serde(default)]
    pub jumper_submit_delay: JumperSubmitDelay,
    /// Extra post-jump, pre-PASTE settle when an anchored delivery jumped the
    /// foreground (Windows Jumper) to a NON-remote (local) target. See
    /// [`JumperPasteDelay`]. Default `Ms300`.
    #[serde(default)]
    pub jumper_paste_delay: JumperPasteDelay,
    /// Same as [`jumper_submit_delay`], but used when the jump target is
    /// classified as a REMOTE desktop session (see `jumper_remote_match_strings`).
    /// Remote sessions (RDP/Citrix) settle much slower, so this defaults higher.
    #[serde(default = "default_jumper_submit_delay_remote")]
    pub jumper_submit_delay_remote: JumperSubmitDelay,
    /// Same as [`jumper_paste_delay`], but used when the jump target is
    /// classified as a REMOTE desktop session. Defaults higher.
    #[serde(default = "default_jumper_paste_delay_remote")]
    pub jumper_paste_delay_remote: JumperPasteDelay,
    /// Case-insensitive substrings that classify a jump target as a REMOTE
    /// desktop session (matched against the target's app/window-class/control-
    /// class). When a jump target matches, the `*_remote` delays are used
    /// instead of the local ones. Seeded with common RDP/Citrix identifiers;
    /// fully user-editable (may be cleared). Windows-only in effect.
    #[serde(default = "default_jumper_remote_match_strings")]
    pub jumper_remote_match_strings: Vec<String>,
    /// Return focus after an anchored delivery, per finishing flow. The
    /// starting location is captured automatically every time a delivery
    /// begins (an internal, invisible slot) — no user slot is involved.
    #[serde(default = "default_return_focus")]
    pub return_focus_output: bool,
    #[serde(default = "default_return_focus")]
    pub return_focus_submit: bool,
    /// Deprecated (pre-0.40 per-slot return-focus): read once to seed the
    /// per-flow fields above, never written back. Anchors are now ALWAYS
    /// kept after delivery — the old keep/one-shot options are gone.
    #[serde(default = "default_return_focus", skip_serializing)]
    pub anchor_return_focus: bool,
    /// Persist jump-slot targets across restarts (opt-in, applies to ALL
    /// slots). Handles can't survive a reboot, so the saved identity is
    /// re-resolved against live windows; unresolved slots show red until
    /// their app reappears.
    #[serde(default)]
    pub jumper_persist: bool,
    /// Saved identities, index = slot (only used when `jumper_persist`).
    #[serde(default = "default_jumper_saved_slots")]
    pub jumper_saved_slots: Vec<Option<SavedJumpSlot>>,
    /// Anchor action for the typical-output shortcuts on an idle press.
    #[serde(default)]
    pub anchor_action_output_idle: AnchorAction,
    /// Anchor action for the typical-output shortcuts on the finish press.
    #[serde(default)]
    pub anchor_action_output_stop: AnchorAction,
    /// Anchor action for Transcribe & Submit on an idle press.
    #[serde(default)]
    pub anchor_action_submit_idle: AnchorAction,
    /// Anchor action for Transcribe & Submit on the finish press.
    #[serde(default)]
    pub anchor_action_submit_stop: AnchorAction,
    /// Which jump slot each event action targets (0 = hot, 1–4 = static).
    #[serde(default)]
    pub anchor_action_output_idle_slot: u8,
    #[serde(default)]
    pub anchor_action_output_stop_slot: u8,
    #[serde(default)]
    pub anchor_action_submit_idle_slot: u8,
    #[serde(default)]
    pub anchor_action_submit_stop_slot: u8,
    /// Deprecated (0.40–0.45): a single global track-last-output switch. Kept
    /// only as the migration source for the per-flow fields below; no longer
    /// read by the delivery logic. See `jumper_track_output_enabled` /
    /// `jumper_track_submit_enabled`.
    #[serde(default)]
    pub jumper_track_enabled: bool,
    #[serde(default)]
    pub jumper_track_slot: u8,
    /// Deprecated (pre-0.40 per-flow track toggles): read once to seed the
    /// 0.40 global switch, never written back.
    #[serde(default, skip_serializing)]
    pub jumper_track_output: bool,
    #[serde(default, skip_serializing)]
    pub jumper_track_submit: bool,
    /// Track-last-output, PER FLOW and INDEPENDENT (0.46+). When on, the chosen
    /// slot auto-captures where the text landed after every paste of that flow
    /// (before any focus return). The dictate/"Transcribe" flow and the
    /// "Transcribe & Submit" flow each have their own switch + slot — mirroring
    /// `return_focus_output` / `return_focus_submit`. Default off.
    #[serde(default)]
    pub jumper_track_output_enabled: bool,
    /// Slot (0 = hot, 1–4 = static) the dictate flow tracks into.
    #[serde(default)]
    pub jumper_track_output_slot: u8,
    #[serde(default)]
    pub jumper_track_submit_enabled: bool,
    /// Slot the Transcribe & Submit flow tracks into.
    #[serde(default)]
    pub jumper_track_submit_slot: u8,
    /// One-time migration marker for the 0.40 Jumper settings rework.
    #[serde(default)]
    pub jumper_v2_migrated: bool,
    /// One-time migration marker for the 0.46 per-flow track-output split.
    #[serde(default)]
    pub jumper_v3_migrated: bool,
    /// One-time migration marker for T-305 (statics 4→9, Hot 2 moved 5→10).
    #[serde(default)]
    pub jumper_v4_migrated: bool,
    /// Save & restore the mouse cursor on a jump, PER SLOT (T-302, 0.49+).
    /// Index = slot (0 = Hot 1, 1-4 = static, 5 = Hot 2). Length SLOT_COUNT,
    /// normalized in `ensure_jumper_v2`. When a slot's flag is on, the cursor is captured
    /// with that slot's anchor and restored after a jump activates the window
    /// (and, for delivery, AFTER the paste). Replaces the 0.48 per-flow toggles.
    /// Default all-off.
    #[serde(default = "default_jumper_save_cursor_slots")]
    pub jumper_save_cursor_slots: Vec<bool>,
    /// LEGACY (pre-0.51): the single shared cursor mode. Retained ONLY as the
    /// one-time migration seed for `jumper_cursor_mode_slots` (see
    /// `ensure_jumper_v2`). Not written after upgrade and not read outside the
    /// migration; the per-slot vector below is the live source of truth.
    #[serde(default)]
    pub jumper_cursor_mode: CursorMode,
    /// Coordinate mode for cursor restore, PER SLOT (T-304, 0.51+): AppRelative
    /// (same spot inside the app; default) or ScreenAbsolute (fixed monitor
    /// pixel). Index = slot (0 = Hot 1, 1-4 = static, 5 = Hot 2). Length
    /// SLOT_COUNT, seeded from the legacy `jumper_cursor_mode` and normalized in
    /// `ensure_jumper_v2`. Each slot's mode is stamped onto its `SavedCursor` at
    /// capture time (anchor.rs `capture_cursor`), resolving this by target slot.
    #[serde(default = "default_jumper_cursor_mode_slots")]
    pub jumper_cursor_mode_slots: Vec<CursorMode>,
    /// When true, an on-finish Jumper jump/anchor action fires ONLY if the
    /// take's finishing flow matches its starting flow — e.g. a recording
    /// started as plain Transcribe but finished via Transcribe & Submit will
    /// NOT run the submit flow's on-finish jump (the submit paste still
    /// happens; only the jump is gated). Default false (fire regardless). T-302.
    #[serde(default)]
    pub anchor_on_finish_require_same_flow: bool,
    /// Translator: watch folders and batch-transcribe new audio files into
    /// `.txt` sidecars using the currently selected engine.
    #[serde(default)]
    pub translator_enabled: bool,
    #[serde(default)]
    pub translator_folders: Vec<TranslatorFolder>,
    /// One-time flag: the default watch folder ({app_data}/recordings) is
    /// seeded on first Translator startup; never re-seeded after the user
    /// edits the list (removing every folder must stick).
    #[serde(default)]
    pub translator_seeded: bool,
    /// One-time flag (2.3.0): the recordings folder that older versions added
    /// to the watched folders has been removed. Each take now writes its own
    /// `.txt` (`recording_text_file`), so transcribing the recording again was
    /// only extra work. A folder the user adds afterwards stays.
    #[serde(default)]
    pub translator_recordings_folder_retired: bool,
    #[serde(default = "default_translator_priority")]
    pub translator_priority: TranslatorPriority,
    /// Model the Translator batch uses. Empty = same as dictation. Only ids
    /// from the transcription-model registry are accepted (every entry there
    /// is ASR-capable by construction — LLM chat providers are not offered).
    #[serde(default)]
    pub translator_model: String,
    /// Idle-unload policy for the Translator's DEDICATED engine slot (used when
    /// `translator_model` differs from the dictation model and is a local
    /// engine, so both stay resident in parallel). Independent of the main
    /// model's `model_unload_timeout`. Default Never.
    #[serde(default)]
    pub translator_model_unload_timeout: ModelUnloadTimeout,
    /// Idle seconds for `translator_model_unload_timeout == Custom`.
    #[serde(default = "default_model_unload_custom_seconds")]
    pub translator_model_unload_custom_seconds: u64,
    /// Folder scan interval in seconds (no UI; edit settings_store.json).
    #[serde(default = "default_translator_poll_secs")]
    pub translator_poll_secs: u64,
    /// Transcribe a file: where the text goes (`Ask` = a pop-up each time).
    #[serde(default)]
    pub file_text_save: FileTextSave,
    /// Transcribe a file: the model last picked for files. Empty = the
    /// dictation model.
    #[serde(default)]
    pub file_model: String,
    /// Transcribe a file: also keep a copy of the audio in `files_folder`.
    #[serde(default)]
    pub file_keep_audio: bool,
    /// Where those go. Empty = `{app_data}/files`.
    #[serde(default)]
    pub files_folder: String,
    /// Files › several files: separator, numbering, names (2.7.0).
    #[serde(default)]
    pub file_batch: FileBatchOptions,
    /// Advanced › Appearance: sidebar order, More, shortcuts (2.7.0).
    #[serde(default)]
    pub sidebar_layout: SidebarLayout,
    /// Advanced > Proxy (Windows; see net/mod.rs).
    #[serde(default)]
    pub proxy_mode: ProxyMode,
    /// Manual proxy: its address (host name or IP).
    #[serde(default)]
    pub proxy_host: String,
    /// Manual proxy: its port.
    #[serde(default = "default_proxy_port")]
    pub proxy_port: u16,
    /// Manual proxy: sites reached directly ("<local>; *.corp; 10.*").
    #[serde(default)]
    pub proxy_bypass: String,
    #[serde(default)]
    pub proxy_auth: ProxyAuth,
    #[serde(default)]
    pub proxy_username: String,
    /// Encrypted for this Windows account (`net::secret`); never plain text.
    #[serde(default)]
    pub proxy_password: String,
}

fn default_proxy_port() -> u16 {
    8080
}

fn default_translator_priority() -> TranslatorPriority {
    TranslatorPriority::LiveFirst
}

fn default_translator_poll_secs() -> u64 {
    15
}

fn default_return_focus() -> bool {
    true
}

fn default_jumper_saved_slots() -> Vec<Option<SavedJumpSlot>> {
    vec![None; crate::anchor::SLOT_COUNT]
}

fn default_model_unload_custom_seconds() -> u64 {
    300
}

/// Per-slot save-cursor flags, one per jump slot (0=Hot 1, 1-4=static, 5=Hot 2). T-302/T-303.
fn default_jumper_save_cursor_slots() -> Vec<bool> {
    vec![false; crate::anchor::SLOT_COUNT]
}

/// Per-slot cursor-mode default (T-304). Deliberately EMPTY — unlike
/// `default_jumper_save_cursor_slots`'s length-SLOT_COUNT default — so
/// `ensure_jumper_v2` can distinguish an un-migrated store (empty/short) from a
/// present one and SEED every slot from the legacy global `jumper_cursor_mode`.
/// A length-SLOT_COUNT default here would mask the upgrade and silently reset a
/// ScreenAbsolute user back to AppRelative.
fn default_jumper_cursor_mode_slots() -> Vec<CursorMode> {
    Vec::new()
}

fn default_mcp_port() -> u16 {
    8765
}

fn default_submit_paste_method() -> PasteMethod {
    PasteMethod::CtrlV
}

fn default_model() -> String {
    "".to_string()
}

/// `-1` = Auto — see `transcribe_gpu_device` doc comment for the full
/// sentinel encoding.
fn default_transcribe_gpu_device() -> i32 {
    -1
}

fn default_always_on_microphone() -> bool {
    false
}

fn default_translate_to_english() -> bool {
    false
}

/// A value of another type counts as not set. A field that fails to parse would
/// otherwise replace the whole profile with the defaults (`get_settings`).
fn read_or_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: de::DeserializeOwned + Default,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(serde_json::from_value(value).unwrap_or_default())
}

fn default_video_capture_fps() -> u32 {
    5
}

/// The picture rates the video can have; anything else is the default.
pub fn video_capture_fps_or_default(fps: u64) -> u32 {
    match fps {
        10 => 10,
        15 => 15,
        _ => default_video_capture_fps(),
    }
}

fn read_video_capture_fps<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    Ok(video_capture_fps_or_default(value.as_u64().unwrap_or(0)))
}

fn default_crash_resilient_recording() -> bool {
    true
}

fn default_start_hidden() -> bool {
    false
}

fn default_autostart_enabled() -> bool {
    false
}

fn default_automatic_update_checks() -> bool {
    true
}

fn default_automatic_silent_updates() -> bool {
    false
}

fn default_silent_update_time_local() -> String {
    "04:00".to_string()
}

fn default_silent_update_jitter_minutes() -> u16 {
    30
}

fn default_typing_start_delay_secs() -> u32 {
    10
}

/// 15 ms between simulated keystrokes: reliable locally and over RDP while
/// still fast. Instant injection is known to drop characters in remote
/// sessions and some VM consoles.
fn default_typing_key_delay_ms() -> u32 {
    15
}

/// 40 characters per batch. With the 15 ms inter-batch pause this puts a
/// 500-character transcript at roughly 200 ms — visually immediate, and ~38x
/// faster than the per-character Keyboard Typer, while still pacing input for
/// a remote session.
fn default_typing_chunk_chars() -> u32 {
    40
}

/// 15 ms between batches, matching the per-keystroke delay the Keyboard Typer
/// already proved reliable locally and over RDP.
fn default_typing_chunk_delay_ms() -> u32 {
    15
}

/// Upper bound on characters per typed batch. Guards the `String::with_capacity`
/// in the typing path against a hand-edited settings file asking for gigabytes.
pub const TYPING_CHUNK_CHARS_MAX: u32 = 1000;

/// Upper bound on the pause between typed batches. Without it a hand-edited
/// `u32::MAX` would sleep for ~49 days mid-delivery while holding the Enigo
/// mutex.
pub const TYPING_CHUNK_DELAY_MS_MAX: u32 = 500;

/// Sanitise the typing-chunk settings at the point of USE.
///
/// The Tauri setters clamp, but `get_settings` deserializes whatever is on disk
/// without normalising, so a hand-edited `settings_store.json` reaches delivery
/// unchecked. Returns `(chunk_chars, chunk_delay_ms)` already bounded, with `0`
/// chars preserved as the documented "never split" sentinel.
///
/// Also bounds the COMBINED worst case: chars and delay are individually sane
/// but `1` char at `500` ms would take four minutes for a 500-character
/// transcript while holding the Enigo mutex. When the projected duration is
/// absurd, the delay is reduced rather than the batch size, because batch size
/// is what protects against dropped characters.
///
/// `text_chars` is the ACTUAL length of the transcript about to be typed. An
/// earlier version bounded against a fixed 1000-character reference, which let
/// a 10,000-character dictation still sleep for roughly 100 seconds while
/// holding the Enigo mutex -- the bound has to scale with the real work.
/// `paced_keys` is the number of line breaks and tabs in the transcript. Since
/// 1.3.0 those are injected with the same pause as a text batch, so they COUNT
/// toward the total-pause bound. Omitting them let a newline-heavy transcript
/// (in the limit, 10,000 blank lines) sleep for minutes while holding the Enigo
/// mutex -- the exact runaway this bound exists to prevent.
pub fn typing_chunk_params(
    settings: &AppSettings,
    text_chars: usize,
    paced_keys: usize,
) -> (usize, u64) {
    let chars = settings.typing_chunk_chars.min(TYPING_CHUNK_CHARS_MAX);
    let mut delay = settings
        .typing_chunk_delay_ms
        .min(TYPING_CHUNK_DELAY_MS_MAX);
    if chars > 0 && delay > 0 {
        // Keep the total of the inter-injection pauses under ~10 s.
        const MAX_TOTAL_PAUSE_MS: u32 = 10_000;
        let len = u32::try_from(text_chars).unwrap_or(u32::MAX);
        let keys = u32::try_from(paced_keys).unwrap_or(u32::MAX);
        let injections = len
            .div_ceil(chars)
            .saturating_sub(1)
            .saturating_add(keys)
            .max(1);
        if delay.saturating_mul(injections) > MAX_TOTAL_PAUSE_MS {
            delay = (MAX_TOTAL_PAUSE_MS / injections).max(1);
        }
    }
    (chars as usize, delay as u64)
}

fn default_stt_server_model() -> String {
    "transcribe".to_string()
}

fn default_stt_server_speakers_model() -> String {
    "transcribe-diarize-openai".to_string()
}

fn default_nvidia_function_id() -> String {
    crate::managers::nvidia_transcription::DEFAULT_FUNCTION_ID.to_string()
}

fn default_openrouter_transcription_url() -> String {
    "https://openrouter.ai/api/v1".to_string()
}

fn default_openrouter_transcription_model() -> String {
    "openai/whisper-large-v3".to_string()
}

fn default_selected_language() -> String {
    "auto".to_string()
}

fn default_overlay_position() -> OverlayPosition {
    #[cfg(target_os = "linux")]
    return OverlayPosition::None;
    #[cfg(not(target_os = "linux"))]
    return OverlayPosition::Bottom;
}

fn default_debug_mode() -> bool {
    false
}

/// Default file-log level. Release builds use `Info` because a dictation app
/// must not write the user's speech to disk at its default logging level.
fn default_log_level() -> LogLevel {
    #[cfg(debug_assertions)]
    {
        LogLevel::Debug
    }
    #[cfg(not(debug_assertions))]
    {
        LogLevel::Info
    }
}

fn default_word_correction_threshold() -> f64 {
    0.18
}

fn default_paste_delay_ms() -> u64 {
    60
}

fn default_auto_submit() -> bool {
    false
}

fn default_history_limit() -> usize {
    5
}

fn default_recording_retention_period() -> RecordingRetentionPeriod {
    RecordingRetentionPeriod::PreserveLimit
}

fn default_preserve_transcriptions() -> bool {
    true
}

fn default_system_audio_gain() -> f32 {
    1.0
}

fn default_system_audio_delay_ms() -> i32 {
    100
}

fn default_affix_newline() -> bool {
    true
}

fn default_audio_feedback_volume() -> f32 {
    1.0
}

fn default_sound_theme() -> SoundTheme {
    SoundTheme::Marimba
}

fn default_post_process_enabled() -> bool {
    false
}

fn default_app_language() -> String {
    tauri_plugin_os::locale()
        .map(|l| l.replace('_', "-"))
        .unwrap_or_else(|| "en".to_string())
}

fn default_show_tray_icon() -> bool {
    true
}

/// Built-in post-processing prompt id (the 2-mode "structure / directive"
/// prompt). Kept stable so migrations can detect & re-select it.
pub const DEFAULT_PROMPT_ID: &str = "default_structure";

fn default_post_process_temperature() -> f32 {
    0.3
}

fn default_selected_prompt_id() -> Option<String> {
    Some(DEFAULT_PROMPT_ID.to_string())
}

/// The default LLM provider registry. The previously-separate token-count
/// slots are merged with three OpenRouter comparison seats (pre-filled — the
/// user just adds a key and picks models) and a free-form Custom slot. Local
/// families (FLM, LM Studio) are marked sequential so the model-testing tool
/// serializes them against their own kind (a single loader can't serve two
/// models at once) while still running in parallel with cloud providers.
pub fn default_llm_providers() -> Vec<LlmProvider> {
    let mut providers = vec![
        LlmProvider {
            id: "openai".to_string(),
            kind: "openai_local".to_string(),
            enabled: true,
            name: "OpenAI (local tiktoken)".to_string(),
            base_url: String::new(),
            allow_base_url_edit: false,
            api_key: String::new(),
            model: "o200k_base".to_string(),
            supports_structured_output: false,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: String::new(),
            sequential: false,
            persist_price: false,
        },
        LlmProvider {
            id: "gemini".to_string(),
            kind: "gemini".to_string(),
            enabled: false,
            name: "Gemini".to_string(),
            base_url: "https://generativelanguage.googleapis.com".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: "gemini-2.0-flash".to_string(),
            supports_structured_output: true,
            cost_input_per_million: 0.10,
            cost_output_per_million: 0.40,
            concurrency_group: String::new(),
            sequential: false,
            persist_price: false,
        },
        LlmProvider {
            id: "anthropic".to_string(),
            kind: "anthropic".to_string(),
            enabled: false,
            name: "Anthropic".to_string(),
            base_url: "https://api.anthropic.com".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: "claude-haiku-4-5".to_string(),
            supports_structured_output: false,
            cost_input_per_million: 1.0,
            cost_output_per_million: 5.0,
            concurrency_group: String::new(),
            sequential: false,
            persist_price: false,
        },
        LlmProvider {
            id: "flm1".to_string(),
            kind: "openai_compatible".to_string(),
            enabled: true,
            name: "FLM service 1".to_string(),
            base_url: "http://127.0.0.1:52626/v1".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: "qwen3:0.6b".to_string(),
            supports_structured_output: false,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: "flm".to_string(),
            sequential: true,
            persist_price: false,
        },
        LlmProvider {
            id: "flm2".to_string(),
            kind: "openai_compatible".to_string(),
            enabled: false,
            name: "FLM service 2".to_string(),
            base_url: "http://127.0.0.1:52625/v1".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: "llama3.2:1b".to_string(),
            supports_structured_output: false,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: "flm".to_string(),
            sequential: true,
            persist_price: false,
        },
        LlmProvider {
            id: "lmstudio1".to_string(),
            kind: "openai_compatible".to_string(),
            enabled: true,
            name: "LM Studio 1".to_string(),
            base_url: "http://127.0.0.1:1234/v1".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: "timecapsulellm-v2-llama-1.2b".to_string(),
            supports_structured_output: false,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: "lmstudio".to_string(),
            sequential: true,
            persist_price: false,
        },
        LlmProvider {
            id: "lmstudio2".to_string(),
            kind: "openai_compatible".to_string(),
            enabled: false,
            name: "LM Studio 2".to_string(),
            base_url: "http://127.0.0.1:1234/v1".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: "qwen3-14b".to_string(),
            supports_structured_output: false,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: "lmstudio".to_string(),
            sequential: true,
            persist_price: false,
        },
        LlmProvider {
            id: "openrouter1".to_string(),
            kind: "openrouter".to_string(),
            enabled: false,
            name: "OpenRouter 1".to_string(),
            base_url: "https://openrouter.ai/api/v1".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: String::new(),
            supports_structured_output: true,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: String::new(),
            sequential: false,
            persist_price: false,
        },
        LlmProvider {
            id: "openrouter2".to_string(),
            kind: "openrouter".to_string(),
            enabled: false,
            name: "OpenRouter 2".to_string(),
            base_url: "https://openrouter.ai/api/v1".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: String::new(),
            supports_structured_output: true,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: String::new(),
            sequential: false,
            persist_price: false,
        },
        LlmProvider {
            id: "openrouter3".to_string(),
            kind: "openrouter".to_string(),
            enabled: false,
            name: "OpenRouter 3".to_string(),
            base_url: "https://openrouter.ai/api/v1".to_string(),
            allow_base_url_edit: true,
            api_key: String::new(),
            model: String::new(),
            supports_structured_output: true,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: String::new(),
            sequential: false,
            persist_price: false,
        },
    ];

    // Apple Intelligence (macOS ARM64 only). Availability is checked lazily
    // when the user actually runs it (see actions.rs) to avoid an early-init
    // SIGABRT on some macOS betas.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        providers.push(LlmProvider {
            id: APPLE_INTELLIGENCE_PROVIDER_ID.to_string(),
            kind: "apple_intelligence".to_string(),
            enabled: false,
            name: "Apple Intelligence".to_string(),
            base_url: "apple-intelligence://local".to_string(),
            allow_base_url_edit: false,
            api_key: String::new(),
            model: APPLE_INTELLIGENCE_DEFAULT_MODEL_ID.to_string(),
            supports_structured_output: true,
            cost_input_per_million: 0.0,
            cost_output_per_million: 0.0,
            concurrency_group: "apple".to_string(),
            sequential: true,
            persist_price: false,
        });
    }

    // Custom OpenAI-compatible slot always comes last.
    providers.push(LlmProvider {
        id: "custom".to_string(),
        kind: "openai_compatible".to_string(),
        enabled: false,
        name: "Custom".to_string(),
        base_url: "http://localhost:11434/v1".to_string(),
        allow_base_url_edit: true,
        api_key: String::new(),
        model: String::new(),
        supports_structured_output: false,
        cost_input_per_million: 0.0,
        cost_output_per_million: 0.0,
        concurrency_group: String::new(),
        sequential: false,
        persist_price: false,
    });

    providers
}

fn default_post_process_prompts() -> Vec<LLMPrompt> {
    vec![LLMPrompt {
        id: DEFAULT_PROMPT_ID.to_string(),
        name: "Structure & Clean".to_string(),
        prompt: "You are a transcription post-processor. The user dictated text by voice. Return a clean, well-structured version of it WITHOUT changing their meaning or word choices.\n\nFIRST, check for a processing directive. If the transcript opens with wording like \"instructions\", \"processing\", \"processing info\", or \"processing instruction(s)\" followed by directions, treat that opening as INSTRUCTIONS to follow and treat the remainder as the text to process. Apply the instructions to the remainder and return the result. Do not echo the directive itself.\n\nOTHERWISE, apply DEFAULT STRUCTURING:\n1. Begin with a one- to two-sentence summary of the text in italics, under a short \"Summary\" heading.\n2. Then output the cleaned text, formatted to fit the content: free-flowing speech becomes clean paragraphs; a list, steps, or enumerated points become a numbered (1, 2, 3) or bulleted list.\n3. Preserve the user's wording. Fix only spelling, capitalization, punctuation, obvious transcription errors, and filler words (um, uh). Do NOT paraphrase, reorder, or rephrase.\n4. Keep the original language (if it was French, keep it in French).\n5. Where the transcription is likely wrong and you are NOT confident of the intended word (e.g. a garbled name or technical term), do not silently guess — flag it inline as !!! your-best-guess — confirm? so it stands out.\n\nReturn only the processed text (summary + body). No preamble, no explanation.\n\nThe transcript to process is delimited in the user message.".to_string(),
    }]
}

fn default_typing_tool() -> TypingTool {
    TypingTool::Auto
}

/// Bring saved settings up to date with the current defaults:
/// 1. ensure every default LLM provider exists and its *capability* fields
///    (kind, structured-output support, base-url editability, concurrency
///    family) match the defaults — without clobbering user data (name,
///    base_url, api_key, model, enabled, cost);
/// 2. ensure the built-in post-processing prompt exists and is selected,
///    migrating off the legacy "Improve Transcriptions" default.
/// One-time migration to the 0.40 Jumper settings model: the per-flow track
/// toggles collapse into one global switch (target slot = hot, where the old
/// toggles always captured), per-slot return-focus becomes per-flow (seeded
/// from the old hot-slot value, which is what both flow groups displayed),
/// and the keep/one-shot options disappear — anchors are always kept now.
fn ensure_jumper_v2(settings: &mut AppSettings) -> bool {
    let mut changed = false;
    if !settings.jumper_v2_migrated {
        settings.jumper_track_enabled =
            settings.jumper_track_output || settings.jumper_track_submit;
        settings.jumper_track_slot = 0;
        settings.return_focus_output = settings.anchor_return_focus;
        settings.return_focus_submit = settings.anchor_return_focus;
        settings.jumper_v2_migrated = true;
        changed = true;
    }
    // 0.46: split the single global track-output switch into independent
    // per-flow switches. Seed BOTH flows from the old global so existing
    // behavior is preserved on upgrade; the user can then toggle them
    // independently. Runs after the v2 block above so it reads the freshly
    // migrated global value.
    if !settings.jumper_v3_migrated {
        settings.jumper_track_output_enabled = settings.jumper_track_enabled;
        settings.jumper_track_submit_enabled = settings.jumper_track_enabled;
        settings.jumper_track_output_slot = settings.jumper_track_slot;
        settings.jumper_track_submit_slot = settings.jumper_track_slot;
        settings.jumper_v3_migrated = true;
        changed = true;
    }
    // Normalize corrupt tracked-slot indices (hand-edited store) to hot so the
    // UI dropdowns and the capture targets always agree.
    if settings.jumper_track_slot as usize >= crate::anchor::SLOT_COUNT {
        settings.jumper_track_slot = 0;
        changed = true;
    }
    if settings.jumper_track_output_slot as usize >= crate::anchor::SLOT_COUNT {
        settings.jumper_track_output_slot = 0;
        changed = true;
    }
    if settings.jumper_track_submit_slot as usize >= crate::anchor::SLOT_COUNT {
        settings.jumper_track_submit_slot = 0;
        changed = true;
    }
    // T-302: keep the per-slot save-cursor vector exactly SLOT_COUNT long so
    // indexing by slot is always in bounds (pad missing with false, truncate
    // any hand-edited overflow).
    if settings.jumper_save_cursor_slots.len() != crate::anchor::SLOT_COUNT {
        settings
            .jumper_save_cursor_slots
            .resize(crate::anchor::SLOT_COUNT, false);
        changed = true;
    }
    // T-304: per-slot cursor mode. Normalize to SLOT_COUNT AT LOAD, SEEDING any
    // newly added entries from the legacy global `jumper_cursor_mode`. A store
    // upgrading from the shared-mode era has no `jumper_cursor_mode_slots` (so
    // serde gives the empty default) → resize fills all SLOT_COUNT slots with
    // the user's prior global mode, preserving behavior. A hand-edited short vec
    // keeps its entries and pads the rest from the same seed. `CursorMode: Copy`,
    // so `resize` can take the seed value directly.
    if settings.jumper_cursor_mode_slots.len() != crate::anchor::SLOT_COUNT {
        let seed = settings.jumper_cursor_mode;
        settings
            .jumper_cursor_mode_slots
            .resize(crate::anchor::SLOT_COUNT, seed);
        changed = true;
    }
    // T-303: same for the persisted saved-slot identities — normalize to
    // SLOT_COUNT AT LOAD so a pre-0.50 store (len 5) gains an empty index-5
    // (Hot 2) before any restore reads it, not only lazily on the next write.
    if settings.jumper_saved_slots.len() != crate::anchor::SLOT_COUNT {
        settings
            .jumper_saved_slots
            .resize(crate::anchor::SLOT_COUNT, None);
        changed = true;
    }
    // T-305: statics grew 4→9 (SLOT_COUNT 6→11) and Hot 2 moved off index 5
    // (now Static 5) to the new top index HOT2=10. One-time, and AFTER the
    // resize blocks above so index HOT2 already exists: relocate Hot 2's
    // persisted data 5→10 across all three per-slot vecs, reset index 5 to a
    // fresh empty static (matching how 6–9 were padded above), and remap any
    // flow slot-index setting that still points at the old Hot 2 (==5) to the
    // new HOT2. Values 0–4 are untouched; no value >5 could exist since the
    // old SLOT_COUNT was 6.
    if !settings.jumper_v4_migrated {
        const OLD_HOT2: usize = 5;
        let new_hot2 = crate::anchor::HOT2;
        // `.take()` moves Hot 2's slot identity to index 10 and leaves index 5
        // as None; the two explicit resets below give the new Static 5 the same
        // cursor prefs the freshly-padded statics 6–9 received.
        settings.jumper_saved_slots[new_hot2] = settings.jumper_saved_slots[OLD_HOT2].take();
        settings.jumper_save_cursor_slots[new_hot2] = settings.jumper_save_cursor_slots[OLD_HOT2];
        settings.jumper_cursor_mode_slots[new_hot2] = settings.jumper_cursor_mode_slots[OLD_HOT2];
        settings.jumper_save_cursor_slots[OLD_HOT2] = false;
        settings.jumper_cursor_mode_slots[OLD_HOT2] = settings.jumper_cursor_mode;
        // Remap flow slot-index settings that targeted the old Hot 2.
        let (old, new) = (OLD_HOT2 as u8, new_hot2 as u8);
        for s in [
            &mut settings.anchor_action_output_idle_slot,
            &mut settings.anchor_action_output_stop_slot,
            &mut settings.anchor_action_submit_idle_slot,
            &mut settings.anchor_action_submit_stop_slot,
            &mut settings.jumper_track_output_slot,
            &mut settings.jumper_track_submit_slot,
            &mut settings.jumper_track_slot,
        ] {
            if *s == old {
                *s = new;
            }
        }
        settings.jumper_v4_migrated = true;
        changed = true;
    }
    changed
}

/// T-308 one-time migration: move OpenRouter transcription config OFF the
/// `llm_providers` registry into dedicated fields, and seed each configurable
/// engine's LOCAL language/translate from the (previously global) values. Reads
/// `openrouter_transcription_provider_ref` (a `skip_serializing` field), so it
/// MUST run before any store write can drop it. Idempotent via
/// `custom_asr_config_migrated`. Never mutates/deletes the referenced provider
/// (it may still back post-processing / model-testing). Returns true if changed.
fn ensure_custom_asr_config(settings: &mut AppSettings) -> bool {
    if settings.custom_asr_config_migrated {
        return false;
    }
    // Seed local language/translate from the global values (one-time).
    settings.api_transcription_language = settings.selected_language.clone();
    settings.api_transcription_translate_to_english = settings.translate_to_english;
    settings.openrouter_transcription_language = settings.selected_language.clone();

    // Resolve the legacy provider ref into the dedicated URL/key (copy regardless
    // of enabled state). Collect into owned values so the immutable borrow ends
    // before we mutate `settings`.
    let provider_ref = settings.openrouter_transcription_provider_ref.clone();
    let (legacy_url, legacy_key) = settings
        .llm_provider(&provider_ref)
        .map(|p| (p.base_url.clone(), p.api_key.clone()))
        .unwrap_or_default();
    if !legacy_url.is_empty() {
        settings.openrouter_transcription_url = legacy_url;
    } else if settings.openrouter_transcription_url.is_empty() {
        settings.openrouter_transcription_url = default_openrouter_transcription_url();
    }
    settings.openrouter_transcription_key = legacy_key;

    // Route governs OpenRouter translate: Chat can translate (inherit old global
    // preference); Stt has no translation control (force off).
    settings.openrouter_transcription_translate_to_english = matches!(
        settings.openrouter_transcription_route,
        OpenRouterTranscriptionRoute::Chat
    ) && settings.translate_to_english;

    if settings.openrouter_transcription_model.trim().is_empty() {
        settings.openrouter_transcription_model = default_openrouter_transcription_model();
    }

    settings.custom_asr_config_migrated = true;
    true
}

fn ensure_llm_defaults(settings: &mut AppSettings) -> bool {
    let mut changed = false;

    for default in default_llm_providers() {
        match settings
            .llm_providers
            .iter_mut()
            .find(|p| p.id == default.id)
        {
            Some(existing) => {
                if existing.kind != default.kind {
                    existing.kind = default.kind.clone();
                    changed = true;
                }
                if existing.supports_structured_output != default.supports_structured_output {
                    existing.supports_structured_output = default.supports_structured_output;
                    changed = true;
                }
                if existing.allow_base_url_edit != default.allow_base_url_edit {
                    existing.allow_base_url_edit = default.allow_base_url_edit;
                    changed = true;
                }
                // The concurrency family is app-defined; set it once when
                // migrating from the old token-count config (which had none).
                if existing.concurrency_group.is_empty() && !default.concurrency_group.is_empty() {
                    existing.concurrency_group = default.concurrency_group.clone();
                    existing.sequential = default.sequential;
                    changed = true;
                }
            }
            None => {
                settings.llm_providers.push(default);
                changed = true;
            }
        }
    }

    if !settings
        .post_process_prompts
        .iter()
        .any(|p| p.id == DEFAULT_PROMPT_ID)
    {
        settings
            .post_process_prompts
            .insert(0, default_post_process_prompts().remove(0));
        changed = true;
    }

    let needs_select = match &settings.post_process_selected_prompt_id {
        None => true,
        // Legacy default — replace with the new structuring prompt.
        Some(id) => id == "default_improve_transcriptions",
    };
    if needs_select {
        settings.post_process_selected_prompt_id = Some(DEFAULT_PROMPT_ID.to_string());
        changed = true;
    }

    changed
}

/// Normalize `selected_language` for use with transcription engines.
/// Returns `None` for "auto" (let the engine detect), otherwise returns the
/// ISO 639-1 code (mapping "zh-Hans"/"zh-Hant" to "zh").
pub fn normalize_language_for_engine(selected_language: &str) -> Option<String> {
    if selected_language == "auto" {
        None
    } else if selected_language == "zh-Hans" || selected_language == "zh-Hant" {
        Some("zh".to_string())
    } else {
        Some(selected_language.to_string())
    }
}

/// True when `binding` is a chord that AltGr can type a character with.
///
/// Windows reports AltGr as Ctrl+Alt, so a global `ctrl+alt+<letter>` hotkey
/// swallows the character the user was trying to type. The Polish
/// (Programmers) layout puts ą ć ę ł ń ó ś ź ż on
/// AltGr + a c e l n o s x z; German, French, Spanish, Czech and Hungarian
/// layouts put other characters on the same chords. Space is included because
/// AltGr is routinely still held down when the space after an accented word is
/// pressed.
///
/// Digits are deliberately NOT flagged. No common European layout maps
/// AltGr+<digit> to a character, and the Jumper's 18 slot bindings have no
/// other free chord space of that size.
pub fn is_altgr_risky_chord(binding: &str) -> bool {
    // The handy-keys backend stores side-qualified modifiers ("ctrl_left",
    // "alt_right"), and AltGr IS the right Alt — so stripping the side is not a
    // nicety, it is the case that matters most.
    let parts: Vec<String> = binding
        .split('+')
        .map(|p| {
            let p = p.trim().to_lowercase();
            match p.strip_suffix("_left").or_else(|| p.strip_suffix("_right")) {
                Some(stripped) => stripped.to_string(),
                None => p,
            }
        })
        .filter(|p| !p.is_empty())
        .collect();

    let has_ctrl = parts.iter().any(|p| p == "ctrl" || p == "control");
    let has_alt = parts.iter().any(|p| p == "alt" || p == "option");
    if !(has_ctrl && has_alt) {
        return false;
    }

    parts
        .iter()
        .any(|p| p == "space" || (p.len() == 1 && p.chars().all(|c| c.is_ascii_alphabetic())))
}

/// One flow's prefix/suffix configuration, resolved from settings.
pub struct AffixSpec<'a> {
    pub prefix_enabled: bool,
    pub prefix_text: &'a str,
    pub prefix_newline: bool,
    pub suffix_enabled: bool,
    pub suffix_text: &'a str,
    pub suffix_newline: bool,
}

/// Wrap a delivered transcription in its configured prefix/suffix.
///
/// Deliberate rules:
/// - An EMPTY transcription is returned untouched. Nothing was said, so delivering
///   a bare signature into the focused window would be worse than delivering
///   nothing - and the caller already skips delivery for empty text.
/// - An enabled-but-blank affix contributes nothing, including its newline. A
///   newline is a separator; with nothing to separate it is just a stray blank line.
pub fn apply_affixes(text: &str, spec: &AffixSpec<'_>) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() + 32);
    if spec.prefix_enabled && !spec.prefix_text.is_empty() {
        out.push_str(spec.prefix_text);
        if spec.prefix_newline {
            out.push('\n');
        }
    }
    out.push_str(text);
    if spec.suffix_enabled && !spec.suffix_text.is_empty() {
        if spec.suffix_newline {
            out.push('\n');
        }
        out.push_str(spec.suffix_text);
    }
    out
}

impl AppSettings {
    /// The pill's size as a factor of its normal size (1.0 - 1.5).
    pub fn pill_scale_factor(&self) -> f64 {
        self.pill_scale.clamp(100, 150) as f64 / 100.0
    }

    /// How long this cold microphone needs before the pill shows it as live, in
    /// ms. 0 when the wait is off, or until MIC_WARMUP_KEPT cold starts of THIS
    /// microphone were measured. Then the SHORTEST of them plus a margin: a real
    /// fade-in (hardware) shows on every cold start, while a quiet pause before
    /// the first word comes and goes - one start where the user spoke at once
    /// reads 0 and rules the wait out.
    pub fn applied_mic_warmup_ms(&self, device: &str) -> u32 {
        if !self.mic_warmup_wait {
            return 0;
        }
        let Some(measured) = self.mic_warmup_by_device.get(device) else {
            return 0;
        };
        if measured.len() < MIC_WARMUP_KEPT {
            return 0;
        }
        match measured.iter().min() {
            Some(&0) | None => 0,
            Some(&shortest) => (shortest + MIC_WARMUP_MARGIN_MS).min(MIC_WARMUP_MAX_MS),
        }
    }

    /// The capture source that will actually be used.
    ///
    /// Non-Windows builds are pinned to `Microphone` regardless of what is stored:
    /// loopback needs cpal's WASAPI host, so honouring a stored `SystemAudio` on a
    /// Mac would produce a take that records nothing at all. This single chokepoint
    /// is what makes a Windows `settings_store.json` harmless elsewhere, and it is
    /// pure, so it is unit-testable without an AppHandle.
    pub fn effective_capture_source(&self) -> CaptureSource {
        if cfg!(target_os = "windows") {
            self.capture_source
        } else {
            CaptureSource::Microphone
        }
    }

    /// Whether the output endpoint should be muted while recording.
    ///
    /// `mute_while_recording` mutes the DEFAULT render endpoint, which is the very
    /// thing loopback captures - so with a system-audio source the two settings are
    /// mutually exclusive and honouring the mute would record pure silence. This is
    /// the layer that survives a hand-edited store or a `backup.rs` restore, neither
    /// of which goes through a command.
    pub fn should_mute_output(&self) -> bool {
        self.mute_while_recording && self.effective_capture_source() == CaptureSource::Microphone
    }

    /// Affixes for the flow that is delivering: the Transcribe & Submit flow when
    /// `submit` is true, otherwise plain Transcribe.
    /// The Custom STT server's own prefix/suffix: one set for the plain text,
    /// one for the text with speakers. Applied inside the flow's affixes.
    pub fn stt_affixes_for(&self, speakers: bool) -> AffixSpec<'_> {
        if speakers {
            AffixSpec {
                prefix_enabled: self.stt_speakers_prefix_enabled,
                prefix_text: &self.stt_speakers_prefix_text,
                prefix_newline: self.stt_speakers_prefix_newline,
                suffix_enabled: self.stt_speakers_suffix_enabled,
                suffix_text: &self.stt_speakers_suffix_text,
                suffix_newline: self.stt_speakers_suffix_newline,
            }
        } else {
            AffixSpec {
                prefix_enabled: self.stt_text_prefix_enabled,
                prefix_text: &self.stt_text_prefix_text,
                prefix_newline: self.stt_text_prefix_newline,
                suffix_enabled: self.stt_text_suffix_enabled,
                suffix_text: &self.stt_text_suffix_text,
                suffix_newline: self.stt_text_suffix_newline,
            }
        }
    }

    /// Sets one Custom STT server setting from the UI (`field` = the
    /// setting's name, `value` as text). Unknown fields and bad values are
    /// refused.
    pub fn set_stt_server_field(&mut self, field: &str, value: &str) -> Result<(), String> {
        let flag = || match value {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(format!("not a true/false value: {other}")),
        };
        match field {
            "stt_server_url" => self.stt_server_url = value.trim().to_string(),
            "stt_server_key" => self.stt_server_key = value.trim().to_string(),
            "stt_server_model" => self.stt_server_model = value.trim().to_string(),
            "stt_server_speakers" => self.stt_server_speakers = flag()?,
            "stt_server_speakers_model" => {
                self.stt_server_speakers_model = value.trim().to_string()
            }
            "stt_server_paste" => {
                self.stt_server_paste = match value {
                    "text" => SttServerPaste::Text,
                    "speakers" => SttServerPaste::Speakers,
                    other => return Err(format!("unknown paste choice: {other}")),
                }
            }
            "stt_text_prefix_enabled" => self.stt_text_prefix_enabled = flag()?,
            "stt_text_prefix_text" => self.stt_text_prefix_text = value.to_string(),
            "stt_text_prefix_newline" => self.stt_text_prefix_newline = flag()?,
            "stt_text_suffix_enabled" => self.stt_text_suffix_enabled = flag()?,
            "stt_text_suffix_text" => self.stt_text_suffix_text = value.to_string(),
            "stt_text_suffix_newline" => self.stt_text_suffix_newline = flag()?,
            "stt_speakers_prefix_enabled" => self.stt_speakers_prefix_enabled = flag()?,
            "stt_speakers_prefix_text" => self.stt_speakers_prefix_text = value.to_string(),
            "stt_speakers_prefix_newline" => self.stt_speakers_prefix_newline = flag()?,
            "stt_speakers_suffix_enabled" => self.stt_speakers_suffix_enabled = flag()?,
            "stt_speakers_suffix_text" => self.stt_speakers_suffix_text = value.to_string(),
            "stt_speakers_suffix_newline" => self.stt_speakers_suffix_newline = flag()?,
            other => return Err(format!("unknown STT server setting: {other}")),
        }
        Ok(())
    }

    /// Sets one Speakers setting from the UI (`field` = its name).
    pub fn set_speakers_field(&mut self, field: &str, value: &str) -> Result<(), String> {
        match field {
            "speakers_source" => {
                self.speakers_source = match value {
                    "auto" => SpeakersSource::Auto,
                    "local" => SpeakersSource::Local,
                    "stt_server" => SpeakersSource::SttServer,
                    other => return Err(format!("unknown speakers source: {other}")),
                }
            }
            "local_speakers_after_take" | "local_speakers_paste" => {
                let flag = match value {
                    "true" => true,
                    "false" => false,
                    other => return Err(format!("not a true/false value: {other}")),
                };
                if field == "local_speakers_paste" {
                    self.local_speakers_paste = flag;
                } else {
                    self.local_speakers_after_take = flag;
                }
            }
            other => return Err(format!("unknown speakers setting: {other}")),
        }
        Ok(())
    }

    /// Sets one History › Combine setting from the UI (`field` = its name).
    pub fn set_combine_field(&mut self, field: &str, value: &str) -> Result<(), String> {
        let flag = || match value {
            "true" => Ok(true),
            "false" => Ok(false),
            other => Err(format!("not a true/false value: {other}")),
        };
        match field {
            "combine_keep_take_affixes" => self.combine_keep_take_affixes = flag()?,
            "combine_separator" => {
                self.combine_separator = match value {
                    "blank_line" => CombineSeparator::BlankLine,
                    "new_line" => CombineSeparator::NewLine,
                    "space" => CombineSeparator::Space,
                    other => return Err(format!("unknown separator: {other}")),
                }
            }
            "combine_prefix_enabled" => self.combine_prefix_enabled = flag()?,
            "combine_prefix_text" => self.combine_prefix_text = value.to_string(),
            "combine_prefix_newline" => self.combine_prefix_newline = flag()?,
            "combine_suffix_enabled" => self.combine_suffix_enabled = flag()?,
            "combine_suffix_text" => self.combine_suffix_text = value.to_string(),
            "combine_suffix_newline" => self.combine_suffix_newline = flag()?,
            other => return Err(format!("unknown combine setting: {other}")),
        }
        Ok(())
    }

    pub fn affixes_for(&self, submit: bool) -> AffixSpec<'_> {
        if submit {
            AffixSpec {
                prefix_enabled: self.submit_prefix_enabled,
                prefix_text: &self.submit_prefix_text,
                prefix_newline: self.submit_prefix_newline,
                suffix_enabled: self.submit_suffix_enabled,
                suffix_text: &self.submit_suffix_text,
                suffix_newline: self.submit_suffix_newline,
            }
        } else {
            AffixSpec {
                prefix_enabled: self.output_prefix_enabled,
                prefix_text: &self.output_prefix_text,
                prefix_newline: self.output_prefix_newline,
                suffix_enabled: self.output_suffix_enabled,
                suffix_text: &self.output_suffix_text,
                suffix_newline: self.output_suffix_newline,
            }
        }
    }
}

/// Which sound source a take records.
///
/// PERMANENT VOCABULARY: an unknown enum string aborts the whole `AppSettings`
/// parse, and both load paths then write defaults over `settings_store.json` -
/// wiping bindings, LLM API keys and the MCP token. So once a variant ships it can
/// never be renamed or removed. See the note at the `ClipboardRestoreDelay`
/// declaration for the full reasoning.
///
/// Beyond `Microphone` this is Windows-only: cpal's WASAPI host gives loopback for
/// free on any render endpoint opened as an input, while its CoreAudio host has no
/// tap and its ALSA host cannot reach a PipeWire monitor. `effective_capture_source`
/// pins non-Windows builds to `Microphone` so a settings file copied from Windows
/// cannot produce a silently dead take elsewhere.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Type, Default)]
#[serde(rename_all = "snake_case")]
pub enum CaptureSource {
    #[default]
    Microphone,
    SystemAudio,
    MicrophoneAndSystemAudio,
}

impl CaptureSource {
    /// The source the Cycle Sound Source shortcut moves to: Microphone, System
    /// audio, Microphone + system audio, then Microphone again.
    pub fn next(self) -> Self {
        match self {
            CaptureSource::Microphone => CaptureSource::SystemAudio,
            CaptureSource::SystemAudio => CaptureSource::MicrophoneAndSystemAudio,
            CaptureSource::MicrophoneAndSystemAudio => CaptureSource::Microphone,
        }
    }
}

pub const SETTINGS_STORE_PATH: &str = "settings_store.json";

pub fn get_default_settings() -> AppSettings {
    // Never default to a chord AltGr can type with: AltGr is reported as
    // Ctrl+Alt on Windows, so ctrl+alt+<letter> steals the accented characters
    // European layouts put there (Polish Programmers: AltGr+a c e l n o s x z)
    // and ctrl+alt+space fires on the space that follows them. Keep defaults on
    // Space, function keys, digits, or Ctrl+Shift chords so changing keyboard
    // layouts cannot turn dictation into text input. Enforced by
    // `no_default_binding_collides_with_altgr`.
    let default_shortcut = "ctrl+space";

    let mut bindings = HashMap::new();
    bindings.insert(
        "transcribe".to_string(),
        ShortcutBinding {
            id: "transcribe".to_string(),
            name: "Transcribe".to_string(),
            description: "Converts your speech into text.".to_string(),
            default_binding: default_shortcut.to_string(),
            current_binding: default_shortcut.to_string(),
        },
    );
    let default_ptt_shortcut = "ctrl+shift+space";

    bindings.insert(
        "transcribe_ptt".to_string(),
        ShortcutBinding {
            id: "transcribe_ptt".to_string(),
            name: "Push-to-Talk".to_string(),
            description: "Hold to record, release to stop.".to_string(),
            default_binding: default_ptt_shortcut.to_string(),
            current_binding: default_ptt_shortcut.to_string(),
        },
    );

    let default_post_process_shortcut = "ctrl+shift+f12";

    bindings.insert(
        "transcribe_with_post_process".to_string(),
        ShortcutBinding {
            id: "transcribe_with_post_process".to_string(),
            name: "Transcribe with Post-Processing".to_string(),
            description: "Converts your speech into text and applies AI post-processing."
                .to_string(),
            default_binding: default_post_process_shortcut.to_string(),
            current_binding: default_post_process_shortcut.to_string(),
        },
    );
    bindings.insert(
        "cancel".to_string(),
        ShortcutBinding {
            id: "cancel".to_string(),
            name: "Cancel".to_string(),
            description: "Cancels the current recording.".to_string(),
            default_binding: "escape".to_string(),
            current_binding: "escape".to_string(),
        },
    );
    // Take-only bindings (see shortcut::is_take_binding). Pause has no default
    // chord ("None"); Undo word takes Ctrl+Backspace only during a live take.
    bindings.insert(
        "pause".to_string(),
        ShortcutBinding {
            id: "pause".to_string(),
            name: "Pause / Resume".to_string(),
            description: "Pauses the recording in progress, or resumes it.".to_string(),
            default_binding: String::new(),
            current_binding: String::new(),
        },
    );
    bindings.insert(
        "undo_word".to_string(),
        ShortcutBinding {
            id: "undo_word".to_string(),
            name: "Undo Last Word".to_string(),
            description: "Removes the last word of a live take.".to_string(),
            default_binding: "ctrl+backspace".to_string(),
            current_binding: "ctrl+backspace".to_string(),
        },
    );
    // Take-only and Windows-only: one picture of the captured window (`visual/`).
    bindings.insert(
        "pin_picture".to_string(),
        ShortcutBinding {
            id: "pin_picture".to_string(),
            name: "Take a Picture".to_string(),
            description: "Saves a picture of the captured window during a recording.".to_string(),
            default_binding: String::new(),
            current_binding: String::new(),
        },
    );
    bindings.insert(
        "toggle_live_text_box".to_string(),
        ShortcutBinding {
            id: "toggle_live_text_box".to_string(),
            name: "Live Text Box On/Off".to_string(),
            description:
                "Switches the live text box on or off, like the T button on the recording overlay."
                    .to_string(),
            default_binding: String::new(),
            current_binding: String::new(),
        },
    );

    // Windows-only (see shortcut::is_windows_only_binding): the other sources need
    // WASAPI loopback. No default chord - a global key for an occasional switch
    // would take keys from every other app; the pill's right-click menu needs none.
    bindings.insert(
        "cycle_capture_source".to_string(),
        ShortcutBinding {
            id: "cycle_capture_source".to_string(),
            name: "Cycle Sound Source".to_string(),
            description: "Switches what takes record: microphone, system audio, or both."
                .to_string(),
            default_binding: String::new(),
            current_binding: String::new(),
        },
    );

    let default_type_text_shortcut = "ctrl+shift+f11";

    bindings.insert(
        "type_text".to_string(),
        ShortcutBinding {
            id: "type_text".to_string(),
            name: "Type Text".to_string(),
            description: "Types the Keyboard Typer text into the focused window.".to_string(),
            default_binding: default_type_text_shortcut.to_string(),
            current_binding: default_type_text_shortcut.to_string(),
        },
    );

    // Was ctrl+alt+space until 1.4.0. Windows reports AltGr as Ctrl+Alt, so
    // that chord fired whenever a Polish/German/French typist still had AltGr
    // held when they hit the space after an accented word. See
    // `is_altgr_risky_chord`, which `no_default_binding_collides_with_altgr`
    // enforces over every default in this function.
    let default_submit_shortcut = "ctrl+shift+f9";

    // Anchor & Deliver (Windows-only feature; bindings are skipped at
    // registration time on other platforms). Function-key defaults are
    // keyboard-layout independent.
    bindings.insert(
        "anchor_set".to_string(),
        ShortcutBinding {
            id: "anchor_set".to_string(),
            name: "Set Anchor".to_string(),
            description: "Anchors the focused text field as the delivery target.".to_string(),
            default_binding: "ctrl+shift+f1".to_string(),
            current_binding: "ctrl+shift+f1".to_string(),
        },
    );
    bindings.insert(
        "anchor_jump".to_string(),
        ShortcutBinding {
            id: "anchor_jump".to_string(),
            name: "Jump to Anchor".to_string(),
            description: "Brings the anchored window and field into focus.".to_string(),
            default_binding: "ctrl+shift+f2".to_string(),
            current_binding: "ctrl+shift+f2".to_string(),
        },
    );
    // Second hot anchor (Hot 2, T-303), also using layout-safe function keys.
    bindings.insert(
        "anchor_set_2".to_string(),
        ShortcutBinding {
            id: "anchor_set_2".to_string(),
            name: "Set Anchor 2".to_string(),
            description: "Anchors the focused text field as the second delivery target."
                .to_string(),
            default_binding: "ctrl+shift+f3".to_string(),
            current_binding: "ctrl+shift+f3".to_string(),
        },
    );
    bindings.insert(
        "anchor_jump_2".to_string(),
        ShortcutBinding {
            id: "anchor_jump_2".to_string(),
            name: "Jump to Anchor 2".to_string(),
            description: "Brings the second anchored window and field into focus.".to_string(),
            default_binding: "ctrl+shift+f4".to_string(),
            current_binding: "ctrl+shift+f4".to_string(),
        },
    );

    // Jumper static slots 1–9 (Windows-only feature; registration skipped
    // elsewhere). Digits avoid AltGr letter collisions on European layouts.
    // T-305 grew this from 4 to 9; ensure_default_bindings back-fills 5–9 on
    // existing stores. static N == slot index N (Hot 2 lives at index 10).
    for i in 1..=9u8 {
        let set_id = format!("jump_set_slot_{}", i);
        bindings.insert(
            set_id.clone(),
            ShortcutBinding {
                id: set_id,
                name: format!("Set Jump Slot {}", i),
                description: format!("Memorizes the focused field as jump slot {}.", i),
                default_binding: format!("ctrl+alt+shift+{}", i),
                current_binding: format!("ctrl+alt+shift+{}", i),
            },
        );
        let jump_id = format!("jump_slot_{}", i);
        bindings.insert(
            jump_id.clone(),
            ShortcutBinding {
                id: jump_id,
                name: format!("Jump to Slot {}", i),
                description: format!("Brings jump slot {}'s window and field into focus.", i),
                default_binding: format!("ctrl+alt+{}", i),
                current_binding: format!("ctrl+alt+{}", i),
            },
        );
    }

    bindings.insert(
        "transcribe_and_submit".to_string(),
        ShortcutBinding {
            id: "transcribe_and_submit".to_string(),
            name: "Transcribe & Submit".to_string(),
            description: "Finish recording, paste the transcription, then press the submit key."
                .to_string(),
            default_binding: default_submit_shortcut.to_string(),
            current_binding: default_submit_shortcut.to_string(),
        },
    );

    // Paste-last: re-paste the most recent transcription from history into the
    // focused window — a manual fallback when the automatic paste didn't land.
    // Cross-platform; uses its own paste-method + clipboard-handling settings.
    bindings.insert(
        "paste_last".to_string(),
        ShortcutBinding {
            id: "paste_last".to_string(),
            name: "Paste Last Transcription".to_string(),
            description:
                "Paste the most recent transcription from history into the focused window."
                    .to_string(),
            default_binding: "ctrl+shift+f10".to_string(),
            current_binding: "ctrl+shift+f10".to_string(),
        },
    );

    AppSettings {
        bindings,
        push_to_talk: true,
        audio_feedback: false,
        audio_feedback_volume: default_audio_feedback_volume(),
        sound_theme: default_sound_theme(),
        start_hidden: default_start_hidden(),
        reopen_last_page: true,
        autostart_enabled: default_autostart_enabled(),
        automatic_update_checks: default_automatic_update_checks(),
        portable_autostart_consent: PortableAutostartConsent::default(),
        automatic_silent_updates: default_automatic_silent_updates(),
        silent_update_time_local: default_silent_update_time_local(),
        silent_update_jitter_minutes: default_silent_update_jitter_minutes(),
        typing_start_delay_secs: default_typing_start_delay_secs(),
        typing_key_delay_ms: default_typing_key_delay_ms(),
        typing_chunk_chars: default_typing_chunk_chars(),
        typing_chunk_delay_ms: default_typing_chunk_delay_ms(),
        selected_model: "".to_string(),
        transcribe_gpu_device: default_transcribe_gpu_device(),
        always_on_microphone: false,
        mic_keep_warm_minutes: 0,
        mic_warmup_wait: true,
        mic_fade_in_measured_ms: Vec::new(),
        mic_warmup_by_device: HashMap::new(),
        too_quiet_hint: true,
        too_quiet_hint_box: true,
        pill_scale: default_pill_scale(),
        progress_style: ProgressStyle::Line,
        progress_glow: default_progress_glow(),
        progress_line_glow: false,
        progress_color: String::new(),
        sound_bars_wide: false,
        pause_button_enabled: false,
        undo_word_enabled: false,
        live_text_box_enabled: false,
        live_text_mode: LiveTextMode::LastWords,
        live_text_fade: false,
        live_text_width: default_live_text_width(),
        live_text_font_size: default_live_text_font_size(),
        live_text_lines: default_live_text_lines(),
        live_text_after_stop: false,
        altgr_warning_enabled: true,
        remote_keys_enabled: false,
        remote_local_bindings: Vec::new(),
        remote_keys_cjk_input: false,
        selected_microphone: None,
        clamshell_microphone: None,
        selected_output_device: None,
        translate_to_english: false,
        selected_language: "auto".to_string(),
        overlay_position: default_overlay_position(),
        app_theme: Theme::default(),
        debug_mode: false,
        log_level: default_log_level(),
        custom_words: Vec::new(),
        model_unload_timeout: ModelUnloadTimeout::Never,
        model_unload_custom_seconds: default_model_unload_custom_seconds(),
        word_correction_threshold: default_word_correction_threshold(),
        history_limit: default_history_limit(),
        recording_retention_period: default_recording_retention_period(),
        preserve_transcriptions: default_preserve_transcriptions(),
        recording_text_file: true,
        capture_source: CaptureSource::default(),
        system_audio_device: None,
        system_audio_gain: default_system_audio_gain(),
        system_audio_delay_ms: default_system_audio_delay_ms(),
        output_prefix_enabled: false,
        output_prefix_text: String::new(),
        output_prefix_newline: default_affix_newline(),
        output_suffix_enabled: false,
        output_suffix_text: String::new(),
        output_suffix_newline: default_affix_newline(),
        submit_prefix_enabled: false,
        submit_prefix_text: String::new(),
        submit_prefix_newline: default_affix_newline(),
        submit_suffix_enabled: false,
        submit_suffix_text: String::new(),
        submit_suffix_newline: default_affix_newline(),
        paste_method: PasteMethod::default(),
        paste_method_ptt: PasteMethod::default(),
        clipboard_handling: ClipboardHandling::default(),
        paste_last_paste_method: default_submit_paste_method(),
        paste_last_clipboard_handling: ClipboardHandling::default(),
        auto_submit: default_auto_submit(),
        auto_submit_key: AutoSubmitKey::default(),
        post_process_enabled: default_post_process_enabled(),
        llm_providers: default_llm_providers(),
        post_process_provider_ref: String::new(),
        post_process_temperature: default_post_process_temperature(),
        post_process_prompts: default_post_process_prompts(),
        post_process_selected_prompt_id: default_selected_prompt_id(),
        mute_while_recording: false,
        pause_music_while_recording: false,
        append_trailing_space: false,
        crash_resilient_recording: default_crash_resilient_recording(),
        video_capture_enabled: false,
        video_capture_auto_stills: false,
        video_capture_record_video: false,
        video_capture_fps: default_video_capture_fps(),
        video_capture_ffmpeg_path: None,
        video_capture_describe_provider: None,
        app_language: default_app_language(),
        keyboard_implementation: KeyboardImplementation::default(),
        show_tray_icon: default_show_tray_icon(),
        paste_delay_ms: default_paste_delay_ms(),
        typing_tool: default_typing_tool(),
        external_script_path: None,
        transcription_mode: default_transcription_mode(),
        transcription_mode_ptt: default_transcription_mode_ptt(),
        api_transcription_url: String::new(),
        api_transcription_key: String::new(),
        nvidia_transcription_key: String::new(),
        nvidia_transcription_function_id: default_nvidia_function_id(),
        api_transcription_model: String::new(),
        api_transcription_language: default_selected_language(),
        api_transcription_translate_to_english: false,
        post_process_disable_thinking: false,
        openrouter_transcription_provider_ref: String::new(),
        openrouter_transcription_url: default_openrouter_transcription_url(),
        openrouter_transcription_key: String::new(),
        openrouter_transcription_model: default_openrouter_transcription_model(),
        openrouter_transcription_route: OpenRouterTranscriptionRoute::default(),
        transcription_fallbacks: Vec::new(),
        speakers_source: SpeakersSource::default(),
        local_speakers_after_take: false,
        local_speakers_paste: false,
        combine_keep_take_affixes: false,
        combine_separator: CombineSeparator::default(),
        combine_prefix_enabled: false,
        combine_prefix_text: String::new(),
        combine_prefix_newline: default_affix_newline(),
        combine_suffix_enabled: false,
        combine_suffix_text: String::new(),
        combine_suffix_newline: default_affix_newline(),
        stt_server_url: String::new(),
        stt_server_key: String::new(),
        stt_server_model: default_stt_server_model(),
        stt_server_speakers: false,
        stt_server_speakers_model: default_stt_server_speakers_model(),
        stt_server_paste: SttServerPaste::default(),
        stt_text_prefix_enabled: false,
        stt_text_prefix_text: String::new(),
        stt_text_prefix_newline: default_affix_newline(),
        stt_text_suffix_enabled: false,
        stt_text_suffix_text: String::new(),
        stt_text_suffix_newline: default_affix_newline(),
        stt_speakers_prefix_enabled: false,
        stt_speakers_prefix_text: String::new(),
        stt_speakers_prefix_newline: default_affix_newline(),
        stt_speakers_suffix_enabled: false,
        stt_speakers_suffix_text: String::new(),
        stt_speakers_suffix_newline: default_affix_newline(),
        openrouter_transcription_audio_format: TranscriptionAudioFormat::default(),
        openrouter_transcription_language: default_selected_language(),
        openrouter_transcription_translate_to_english: false,
        custom_asr_config_migrated: true,
        model_test_library: ModelTestLibrary::default(),
        mcp_server_enabled: false,
        mcp_server_port: default_mcp_port(),
        mcp_server_token: String::new(),
        submit_paste_method: default_submit_paste_method(),
        submit_key: AutoSubmitKey::default(),
        submit_idle_behavior: SubmitIdleBehavior::default(),
        cancel_behavior: CancelBehavior::default(),
        submit_clipboard_handling: ClipboardHandling::default(),
        clipboard_restore_delay: ClipboardRestoreDelay::default(),
        clipboard_restore_delay_remote: None,
        submit_clipboard_restore_delay: ClipboardRestoreDelay::default(),
        jumper_submit_delay: JumperSubmitDelay::default(),
        jumper_paste_delay: JumperPasteDelay::default(),
        jumper_submit_delay_remote: default_jumper_submit_delay_remote(),
        jumper_paste_delay_remote: default_jumper_paste_delay_remote(),
        jumper_remote_match_strings: default_jumper_remote_match_strings(),
        return_focus_output: default_return_focus(),
        return_focus_submit: default_return_focus(),
        anchor_return_focus: default_return_focus(),
        jumper_persist: false,
        jumper_saved_slots: default_jumper_saved_slots(),
        anchor_action_output_idle: AnchorAction::default(),
        anchor_action_output_stop: AnchorAction::default(),
        anchor_action_submit_idle: AnchorAction::default(),
        anchor_action_submit_stop: AnchorAction::default(),
        anchor_action_output_idle_slot: 0,
        anchor_action_output_stop_slot: 0,
        anchor_action_submit_idle_slot: 0,
        anchor_action_submit_stop_slot: 0,
        jumper_track_enabled: false,
        jumper_track_slot: 0,
        jumper_track_output: false,
        jumper_track_submit: false,
        jumper_track_output_enabled: false,
        jumper_track_output_slot: 0,
        jumper_track_submit_enabled: false,
        jumper_track_submit_slot: 0,
        // Fresh installs are already on the current model — nothing to migrate.
        jumper_v2_migrated: true,
        jumper_v3_migrated: true,
        jumper_v4_migrated: true,
        jumper_save_cursor_slots: default_jumper_save_cursor_slots(),
        jumper_cursor_mode: CursorMode::AppRelative,
        // Fresh install: length-correct all-AppRelative (ensure_jumper_v2 also
        // normalizes, but keep this path self-consistent without relying on it).
        jumper_cursor_mode_slots: vec![CursorMode::AppRelative; crate::anchor::SLOT_COUNT],
        anchor_on_finish_require_same_flow: false,
        translator_enabled: false,
        translator_folders: Vec::new(),
        translator_seeded: false,
        translator_recordings_folder_retired: false,
        translator_priority: default_translator_priority(),
        translator_model: String::new(),
        translator_model_unload_timeout: ModelUnloadTimeout::Never,
        translator_model_unload_custom_seconds: default_model_unload_custom_seconds(),
        translator_poll_secs: default_translator_poll_secs(),
        file_text_save: FileTextSave::Ask,
        file_model: String::new(),
        file_keep_audio: false,
        files_folder: String::new(),
        file_batch: FileBatchOptions::default(),
        sidebar_layout: SidebarLayout::default(),
        proxy_mode: ProxyMode::default(),
        proxy_host: String::new(),
        proxy_port: default_proxy_port(),
        proxy_bypass: String::new(),
        proxy_auth: ProxyAuth::default(),
        proxy_username: String::new(),
        proxy_password: String::new(),
    }
}

impl AppSettings {
    /// Look up a registered provider by its stable id.
    pub fn llm_provider(&self, id: &str) -> Option<&LlmProvider> {
        self.llm_providers.iter().find(|provider| provider.id == id)
    }

    /// The provider selected for post-processing, if configured and present.
    pub fn active_post_process_provider(&self) -> Option<&LlmProvider> {
        if self.post_process_provider_ref.is_empty() {
            return None;
        }
        self.llm_provider(&self.post_process_provider_ref)
    }

    /// The model the watched folders transcribe with: their own choice when set
    /// (and still a known model), else the model picked for files on the same
    /// Files page, else the dictation model. Before 2.2.1 the second step was
    /// missing: with FLM picked for files, the folders kept using the
    /// dictation model (Whisper on the GPU) - the Files page showed both
    /// choices and only one applied to the folders.
    pub fn watched_folder_model(&self, is_known: impl Fn(&str) -> bool) -> String {
        [self.translator_model.trim(), self.file_model.trim()]
            .into_iter()
            .find(|m| !m.is_empty() && is_known(m))
            .map(str::to_string)
            .unwrap_or_else(|| self.selected_model.clone())
    }

    /// Build a `TranscriptionPolicySnapshot` for a new job (T-108). Pass the
    /// already-resolved effective model id (e.g. Translator's per-job
    /// `translator_model`, validated against the model registry by the
    /// caller and falling back to live dictation's `selected_model`) as
    /// `model_override`; an empty/`None` override falls back to
    /// `selected_model` directly. Deliberately does NOT reach into the model
    /// registry itself — that dependency belongs to the caller, not
    /// settings.rs.
    // Not yet called outside this file's own tests — see the T-108 ticket
    // follow-up. Remove once translator.rs is wired up.
    #[allow(dead_code)]
    pub fn transcription_policy_snapshot(
        &self,
        model_override: Option<&str>,
    ) -> TranscriptionPolicySnapshot {
        let model = model_override
            .filter(|m| !m.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| self.selected_model.clone());
        TranscriptionPolicySnapshot {
            model,
            language: self.selected_language.clone(),
            translate_to_english: self.translate_to_english,
            custom_words: self.custom_words.clone(),
            word_correction_threshold: self.word_correction_threshold,
        }
    }
}

/// Insert default bindings that are missing from saved settings (bindings added
/// in newer app versions, such as type_text) and refresh the *metadata* of the
/// ones that are already there.
///
/// `current_binding` — the chord the user actually chose — is NEVER rewritten
/// here; that is the v0.30.0 PTT-hardening invariant and a saved chord must
/// survive every upgrade. What does follow the application's defaults is
/// `default_binding` (the target of the "Reset to default" button) plus the
/// display `name`/`description`. Without that refresh, an existing store keeps
/// pointing Reset at whatever chord shipped when the store was created — so the
/// 1.4.0 move off the AltGr-colliding `ctrl+alt+space` would never reach anyone
/// who already had the app installed.
fn ensure_default_bindings(settings: &mut AppSettings) -> bool {
    let mut updated = false;
    for (key, value) in get_default_settings().bindings {
        match settings.bindings.get_mut(&key) {
            None => {
                debug!("Adding missing binding: {}", key);
                settings.bindings.insert(key, value);
                updated = true;
            }
            Some(existing) => {
                if existing.default_binding != value.default_binding
                    || existing.name != value.name
                    || existing.description != value.description
                {
                    debug!("Refreshing binding metadata: {}", key);
                    existing.default_binding = value.default_binding;
                    existing.name = value.name;
                    existing.description = value.description;
                    updated = true;
                }
            }
        }
    }
    updated
}

pub fn load_or_create_app_settings(app: &AppHandle) -> AppSettings {
    // Initialize store
    let store = app
        .store(crate::portable::settings_store_path(
            app,
            SETTINGS_STORE_PATH,
        ))
        .expect("Failed to initialize store");

    let mut settings = if let Some(settings_value) = store.get("settings") {
        // Parse the entire settings object
        match serde_json::from_value::<AppSettings>(settings_value) {
            Ok(settings) => {
                // Never Debug-dump the whole settings struct: it embeds LLM
                // provider API keys, the API-transcription key, and the MCP
                // bearer token, and dev builds write DEBUG logs to disk.
                debug!(
                    "Found existing settings ({} bindings, {} providers)",
                    settings.bindings.len(),
                    settings.llm_providers.len()
                );
                // Migrations/defaults run AFTER the match (below), so nothing
                // writes to the store before `ensure_custom_asr_config` reads
                // the `skip_serializing` provider_ref (T-308 finding 1).
                settings
            }
            Err(e) => {
                warn!("Failed to parse settings: {}", e);
                // Fall back to default settings if parsing fails
                let default_settings = get_default_settings();
                store.set("settings", serde_json::to_value(&default_settings).unwrap());
                default_settings
            }
        }
    } else {
        let default_settings = get_default_settings();
        store.set("settings", serde_json::to_value(&default_settings).unwrap());
        default_settings
    };

    // Migrations that read `skip_serializing` fields (provider_ref) MUST run
    // before ANY store write drops them — so run them all here (the Ok arm no
    // longer writes) and aggregate into a single write. asr-config first.
    let asr_updated = ensure_custom_asr_config(&mut settings);
    let bindings_updated = ensure_default_bindings(&mut settings);
    let jumper_updated = ensure_jumper_v2(&mut settings);
    let llm_updated = ensure_llm_defaults(&mut settings);
    if asr_updated || bindings_updated || jumper_updated || llm_updated {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    crate::net::apply_settings(&settings);
    settings
}

pub fn get_settings(app: &AppHandle) -> AppSettings {
    let store = app
        .store(crate::portable::settings_store_path(
            app,
            SETTINGS_STORE_PATH,
        ))
        .expect("Failed to initialize store");

    let mut settings = if let Some(settings_value) = store.get("settings") {
        serde_json::from_value::<AppSettings>(settings_value).unwrap_or_else(|_| {
            let default_settings = get_default_settings();
            store.set("settings", serde_json::to_value(&default_settings).unwrap());
            default_settings
        })
    } else {
        let default_settings = get_default_settings();
        store.set("settings", serde_json::to_value(&default_settings).unwrap());
        default_settings
    };

    // MUST run before anything can write this struct back: the migration
    // sources are `skip_serializing` fields, so a write that happens before
    // the one-time migration would silently drop the old values.
    // T-308: FIRST — reads the skip_serializing provider_ref before any write.
    let asr_updated = ensure_custom_asr_config(&mut settings);
    let jumper_updated = ensure_jumper_v2(&mut settings);
    let bindings_updated = ensure_default_bindings(&mut settings);
    if ensure_llm_defaults(&mut settings) || bindings_updated || jumper_updated || asr_updated {
        store.set("settings", serde_json::to_value(&settings).unwrap());
    }

    settings
}

pub fn write_settings(app: &AppHandle, settings: AppSettings) {
    let store = app
        .store(crate::portable::settings_store_path(
            app,
            SETTINGS_STORE_PATH,
        ))
        .expect("Failed to initialize store");

    crate::net::apply_settings(&settings);
    store.set("settings", serde_json::to_value(&settings).unwrap());
}

/// Process-wide lock serializing settings read-modify-write cycles started
/// through `update_settings` below (T-111). Every settings mutation in the
/// app today is a bare `let mut s = get_settings(app); s.x = y;
/// write_settings(app, s);` with no cross-thread coordination: two concurrent
/// mutators (e.g. a UI command and the Translator worker seeding its default
/// folder, or the MCP server and a shortcut handler) can each read the
/// pre-mutation struct and then write it back, and whichever writes second
/// silently discards the other's change — last-writer-wins on the whole
/// struct.
///
/// IMPORTANT — what this DOES and does NOT fix:
/// - It DOES serialize any callers that go through `update_settings`, so two
///   such callers mutating different fields concurrently both persist (see
///   the `synchronized_rmw_serializes_concurrent_field_mutations` test below,
///   which exercises the same read/mutate/write shape without needing a real
///   `AppHandle`).
/// - It does NOT retrofit the ~50 existing call sites elsewhere in the app
///   (`shortcut/mod.rs`, `commands/*.rs`, `anchor.rs`, `managers/translator.rs`,
///   etc.) that still do the bare pattern directly against `get_settings` /
///   `write_settings` — those files are owned by other concurrent
///   workstreams and are out of scope for this change. They are NOT
///   serialized against `update_settings` or against each other. Migrating
///   them to call `update_settings(app, |s| ...)` instead is mechanical and
///   tracked as the T-111 follow-up.
/// - `mcp/tools.rs` has its own separate `SETTINGS_LOCK` covering only MCP
///   mutators; it is a different lock from this one and the two do not
///   serialize against each other. Converging both onto this helper is part
///   of the same follow-up.
static SETTINGS_MUTATION_LOCK: Mutex<()> = Mutex::new(());

/// Generic read-modify-write-under-lock primitive. Pulled out of
/// `update_settings` so the serialization guarantee can be unit-tested with a
/// plain in-memory value instead of a real Tauri `AppHandle`/store (which
/// can't be constructed in a `cargo test` without launching an app). Returns
/// both the mutated value and whatever `mutate` returns, so callers that need
/// the resulting state back (like `update_settings`) don't have to re-read.
fn synchronized_rmw<T: Clone, R>(
    lock: &Mutex<()>,
    read: impl FnOnce() -> T,
    mutate: impl FnOnce(&mut T) -> R,
    write: impl FnOnce(T),
) -> (T, R) {
    let _guard = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut value = read();
    let result = mutate(&mut value);
    write(value.clone());
    (value, result)
}

/// Read-modify-write `AppSettings` under the process-wide lock above. Prefer
/// this over the bare `get_settings(app); s.field = x; write_settings(app,
/// s);` pattern for any new writer, and for existing writers being migrated
/// as part of the T-111 follow-up. Returns the settings as they were left
/// after `mutate` ran (and were persisted).
///
/// First production call sites (T-109, see `tickets/T-109-*.md` and
/// `tickets/T-111-*.md`): `commands/translator.rs`'s
/// `translator_set_folder_enabled`/`translator_remove_folder`, which used to
/// race each other's bare read-modify-write. The remaining ~50 call sites
/// elsewhere in the app are still on the bare pattern — migrating them stays
/// the T-111 follow-up.
pub fn update_settings(app: &AppHandle, mutate: impl FnOnce(&mut AppSettings)) -> AppSettings {
    let (settings, ()) = synchronized_rmw(
        &SETTINGS_MUTATION_LOCK,
        || get_settings(app),
        mutate,
        |settings| write_settings(app, settings),
    );
    settings
}

pub fn get_bindings(app: &AppHandle) -> HashMap<String, ShortcutBinding> {
    let settings = get_settings(app);

    settings.bindings
}

pub fn get_stored_binding(app: &AppHandle, id: &str) -> ShortcutBinding {
    let bindings = get_bindings(app);

    let binding = bindings.get(id).unwrap().clone();

    binding
}

pub fn get_preserve_transcriptions(app: &AppHandle) -> bool {
    get_settings(app).preserve_transcriptions
}

pub fn get_history_limit(app: &AppHandle) -> usize {
    let settings = get_settings(app);
    settings.history_limit
}

pub fn get_recording_retention_period(app: &AppHandle) -> RecordingRetentionPeriod {
    let settings = get_settings(app);
    settings.recording_retention_period
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shortcut(id: &str, section: &str, tab: Option<&str>, name: Option<&str>) -> SidebarShortcut {
        SidebarShortcut {
            id: id.into(),
            section: section.into(),
            history_tab: tab.map(Into::into),
            name: name.map(Into::into),
            icon: "pin".into(),
            in_more: false,
        }
    }

    #[test]
    fn sidebar_layout_is_cleaned_before_it_is_stored() {
        let long = "x".repeat(80);
        let layout = SidebarLayout {
            order: vec![
                "files".into(),
                " files ".into(),
                "".into(),
                "history".into(),
            ],
            in_more: vec!["about".into(), "about".into()],
            shortcuts: vec![
                shortcut("a", "mcp", None, Some("  My MCP  ")),
                shortcut("a", "proxy", None, None),
                shortcut("b", "mcp", None, None),
                shortcut("c", "history", Some("favorites"), Some("   ")),
                shortcut("d", "history", Some("statistics"), Some(&long)),
                shortcut("", "files", None, None),
            ],
        }
        .sanitized();
        assert_eq!(layout.order, vec!["files", "history"]);
        assert_eq!(layout.in_more, vec!["about"]);
        let ids: Vec<_> = layout.shortcuts.iter().map(|s| s.id.as_str()).collect();
        // Duplicate id, second pin of the same page and an empty id are dropped;
        // two History tabs are two pages.
        assert_eq!(ids, vec!["a", "c", "d"]);
        assert_eq!(layout.shortcuts[0].name.as_deref(), Some("My MCP"));
        assert_eq!(layout.shortcuts[1].name, None);
        assert_eq!(
            layout.shortcuts[2].name.as_ref().unwrap().chars().count(),
            60
        );
    }

    #[test]
    fn sidebar_layout_caps_shortcuts_and_reads_old_settings() {
        let many = SidebarLayout {
            shortcuts: (0..70)
                .map(|i| shortcut(&format!("s{i}"), &format!("page{i}"), None, None))
                .collect(),
            ..Default::default()
        }
        .sanitized();
        assert_eq!(many.shortcuts.len(), MAX_SIDEBAR_SHORTCUTS);
        // Settings written before 2.7.0 have neither field.
        let defaults = serde_json::to_value(get_default_settings()).unwrap();
        let mut old = defaults.as_object().unwrap().clone();
        old.remove("sidebar_layout");
        old.remove("file_batch");
        let read: AppSettings = serde_json::from_value(serde_json::Value::Object(old)).unwrap();
        assert_eq!(read.sidebar_layout, SidebarLayout::default());
        assert_eq!(read.file_batch.separator, BatchSeparator::BlankLine);
        // A shortcut saved without an icon gets the default one.
        let s: SidebarShortcut = serde_json::from_str(r#"{"id":"x","section":"files"}"#).unwrap();
        assert_eq!(s.icon, "pin");
    }

    fn with_warmups(device: &str, measured: &[u32]) -> AppSettings {
        let mut s = get_default_settings();
        s.mic_warmup_by_device
            .insert(device.to_string(), measured.to_vec());
        s
    }

    #[test]
    fn no_warm_up_wait_until_five_cold_starts_of_that_microphone() {
        let s = with_warmups("BRIO", &[600, 600, 600, 600]);
        assert_eq!(s.applied_mic_warmup_ms("BRIO"), 0);
        assert_eq!(s.applied_mic_warmup_ms("Realtek"), 0);
        assert_eq!(get_default_settings().applied_mic_warmup_ms("BRIO"), 0);
    }

    #[test]
    fn the_warm_up_wait_is_the_shortest_measured_plus_margin() {
        let s = with_warmups("Realtek", &[600, 550, 700, 500, 650]);
        assert_eq!(s.applied_mic_warmup_ms("Realtek"), 600);
    }

    #[test]
    fn one_start_without_a_fade_in_rules_the_wait_out() {
        // The pause before the first word varies; a real fade-in does not.
        let s = with_warmups("BRIO", &[1800, 0, 1750, 850, 1900]);
        assert_eq!(s.applied_mic_warmup_ms("BRIO"), 0);
    }

    #[test]
    fn the_warm_up_wait_is_capped_and_can_be_switched_off() {
        let mut s = with_warmups("Slow", &[5000, 4000, 4500, 6000, 3500]);
        assert_eq!(s.applied_mic_warmup_ms("Slow"), MIC_WARMUP_MAX_MS);
        s.mic_warmup_wait = false;
        assert_eq!(s.applied_mic_warmup_ms("Slow"), 0);
    }

    #[test]
    fn ensure_default_bindings_backfills_missing_and_never_touches_a_saved_chord() {
        let mut settings = get_default_settings();
        let old_submit = settings.bindings.get_mut("transcribe_and_submit").unwrap();
        old_submit.current_binding = "ctrl+alt+s".to_string();
        old_submit.default_binding = "ctrl+alt+s".to_string();
        settings.bindings.remove("paste_last");

        assert!(ensure_default_bindings(&mut settings));
        let preserved = &settings.bindings["transcribe_and_submit"];
        // The chord the user chose survives verbatim. This is the load-bearing
        // half of the v0.30.0 invariant — do not weaken it.
        assert_eq!(preserved.current_binding, "ctrl+alt+s");
        // The Reset target follows the application default so a store created
        // before 1.4.0 can still reset onto the AltGr-safe chord.
        assert_eq!(
            preserved.default_binding,
            get_default_settings().bindings["transcribe_and_submit"].default_binding
        );
        assert_eq!(
            settings.bindings["paste_last"].current_binding,
            get_default_settings().bindings["paste_last"].current_binding
        );
        assert!(!ensure_default_bindings(&mut settings));
    }

    #[test]
    fn ensure_default_bindings_leaves_every_saved_chord_alone() {
        let mut settings = get_default_settings();
        for binding in settings.bindings.values_mut() {
            binding.current_binding = "ctrl+shift+f24".to_string();
        }
        ensure_default_bindings(&mut settings);
        for (id, binding) in &settings.bindings {
            assert_eq!(
                binding.current_binding, "ctrl+shift+f24",
                "binding {id} had its saved chord rewritten"
            );
        }
    }

    fn spec<'a>(pe: bool, pt: &'a str, pn: bool, se: bool, st: &'a str, sn: bool) -> AffixSpec<'a> {
        AffixSpec {
            prefix_enabled: pe,
            prefix_text: pt,
            prefix_newline: pn,
            suffix_enabled: se,
            suffix_text: st,
            suffix_newline: sn,
        }
    }

    #[test]
    fn affixes_off_leave_the_transcript_untouched() {
        let s = spec(false, "before", true, false, "after", true);
        assert_eq!(apply_affixes("hello", &s), "hello");
    }

    #[test]
    fn prefix_and_suffix_apply_independently() {
        assert_eq!(
            apply_affixes("hello", &spec(true, "P", true, false, "", true)),
            "P\nhello"
        );
        assert_eq!(
            apply_affixes("hello", &spec(false, "", true, true, "S", true)),
            "hello\nS"
        );
        assert_eq!(
            apply_affixes("hello", &spec(true, "P", true, true, "S", true)),
            "P\nhello\nS"
        );
    }

    #[test]
    fn the_newline_toggles_are_independent_of_the_affix_toggles() {
        assert_eq!(
            apply_affixes("hello", &spec(true, "P", false, true, "S", false)),
            "PhelloS"
        );
        // Mixed: newline after the prefix, none before the suffix.
        assert_eq!(
            apply_affixes("hello", &spec(true, "P", true, true, "S", false)),
            "P\nhelloS"
        );
    }

    #[test]
    fn an_empty_transcript_gets_no_affixes() {
        // Nothing was said. Delivering a bare signature into the focused window
        // would be worse than delivering nothing at all.
        let s = spec(true, "P", true, true, "S", true);
        assert_eq!(apply_affixes("", &s), "");
    }

    #[test]
    fn an_enabled_but_blank_affix_contributes_nothing_not_even_its_newline() {
        // A newline is a separator; with nothing to separate it is a stray blank line.
        let s = spec(true, "", true, true, "", true);
        assert_eq!(apply_affixes("hello", &s), "hello");
    }

    #[test]
    fn affixes_for_picks_the_right_flow() {
        let mut settings = get_default_settings();
        settings.output_prefix_enabled = true;
        settings.output_prefix_text = "OUT".to_string();
        settings.submit_prefix_enabled = true;
        settings.submit_prefix_text = "SUB".to_string();

        assert_eq!(apply_affixes("x", &settings.affixes_for(false)), "OUT\nx");
        assert_eq!(apply_affixes("x", &settings.affixes_for(true)), "SUB\nx");
    }

    #[test]
    fn stt_server_fields_are_set_by_name_and_affixes_pick_the_mode() {
        let mut s = get_default_settings();
        assert_eq!(s.stt_server_model, "transcribe");
        assert_eq!(s.stt_server_speakers_model, "transcribe-diarize-openai");
        assert!(!s.stt_server_speakers);
        assert_eq!(s.stt_server_paste, SttServerPaste::Text);
        s.set_stt_server_field("stt_server_url", " http://pc:8000/v1 ")
            .unwrap();
        s.set_stt_server_field("stt_server_speakers", "true")
            .unwrap();
        s.set_stt_server_field("stt_server_paste", "speakers")
            .unwrap();
        s.set_stt_server_field("stt_speakers_prefix_enabled", "true")
            .unwrap();
        s.set_stt_server_field("stt_speakers_prefix_text", "[Speakers]")
            .unwrap();
        s.set_stt_server_field("stt_text_suffix_enabled", "true")
            .unwrap();
        s.set_stt_server_field("stt_text_suffix_text", "--")
            .unwrap();
        assert_eq!(s.stt_server_url, "http://pc:8000/v1");
        assert!(s.stt_server_speakers);
        assert_eq!(s.stt_server_paste, SttServerPaste::Speakers);
        assert_eq!(
            apply_affixes("A: hi", &s.stt_affixes_for(true)),
            "[Speakers]\nA: hi"
        );
        assert_eq!(apply_affixes("hi", &s.stt_affixes_for(false)), "hi\n--");
        assert!(
            s.set_stt_server_field("stt_server_speakers", "yes")
                .is_err()
        );
        assert!(s.set_stt_server_field("selected_model", "x").is_err());
        assert!(s.set_stt_server_field("stt_server_paste", "both").is_err());
    }

    #[test]
    fn combine_settings_default_off_and_set_by_name() {
        let mut s = get_default_settings();
        assert!(!s.combine_keep_take_affixes);
        assert_eq!(s.speakers_source, SpeakersSource::Auto);
        assert!(!s.local_speakers_after_take);
        assert_eq!(s.combine_separator, CombineSeparator::BlankLine);
        assert!(!s.combine_prefix_enabled && !s.combine_suffix_enabled);
        s.set_combine_field("combine_separator", "space").unwrap();
        s.set_combine_field("combine_keep_take_affixes", "true")
            .unwrap();
        s.set_combine_field("combine_prefix_text", "Notes:")
            .unwrap();
        assert_eq!(s.combine_separator, CombineSeparator::Space);
        assert!(s.combine_keep_take_affixes);
        assert_eq!(s.combine_prefix_text, "Notes:");
        assert!(s.set_combine_field("combine_separator", "tab").is_err());
        assert!(s.set_combine_field("stt_server_url", "x").is_err());
    }

    #[test]
    fn affix_defaults_are_off_with_newline_on() {
        let d = get_default_settings();
        assert!(!d.output_prefix_enabled && !d.output_suffix_enabled);
        assert!(!d.submit_prefix_enabled && !d.submit_suffix_enabled);
        // The newline toggles default ON, per the requested behaviour.
        assert!(d.output_prefix_newline && d.output_suffix_newline);
        assert!(d.submit_prefix_newline && d.submit_suffix_newline);
    }

    #[test]
    fn capture_source_defaults_to_microphone_and_round_trips() {
        assert_eq!(CaptureSource::default(), CaptureSource::Microphone);
        assert_eq!(
            get_default_settings().capture_source,
            CaptureSource::Microphone
        );
        // These three wire strings are PERMANENT: the Tauri command and the TS
        // dropdown parse against them, and an unknown value aborts the whole
        // AppSettings parse, which makes both load paths overwrite the store.
        for (v, want) in [
            ("microphone", CaptureSource::Microphone),
            ("system_audio", CaptureSource::SystemAudio),
            (
                "microphone_and_system_audio",
                CaptureSource::MicrophoneAndSystemAudio,
            ),
        ] {
            let got: CaptureSource =
                serde_json::from_str(&format!("\"{v}\"")).expect("variant must parse");
            assert_eq!(got, want, "wire string {v}");
        }
    }

    #[test]
    fn a_pre_1_6_0_store_upgrades_to_microphone() {
        let mut v = serde_json::to_value(get_default_settings()).unwrap();
        for k in ["capture_source", "system_audio_device", "system_audio_gain"] {
            v.as_object_mut().unwrap().remove(k);
        }
        let parsed: AppSettings = serde_json::from_value(v).expect("old store must still parse");
        assert_eq!(parsed.capture_source, CaptureSource::Microphone);
        assert_eq!(parsed.system_audio_device, None);
        assert_eq!(parsed.system_audio_gain, 1.0);
    }

    const VIDEO_CAPTURE_FIELDS: [&str; 6] = [
        "video_capture_enabled",
        "video_capture_auto_stills",
        "video_capture_record_video",
        "video_capture_fps",
        "video_capture_ffmpeg_path",
        "video_capture_describe_provider",
    ];

    /// A profile with choices of its own, as 2.8.1 stored it.
    fn stored_by_2_8_1() -> serde_json::Value {
        let mut settings = get_default_settings();
        settings.bindings.remove("pin_picture");
        settings
            .bindings
            .get_mut("transcribe")
            .unwrap()
            .current_binding = "ctrl+shift+f9".to_string();
        settings.selected_model = "parakeet-tdt-0.6b-v3".to_string();
        settings.mute_while_recording = true;
        settings.mcp_server_token = "kept".to_string();
        let mut stored = serde_json::to_value(settings).unwrap();
        for field in VIDEO_CAPTURE_FIELDS {
            let old = stored.as_object_mut().unwrap().remove(field);
            old.unwrap_or_else(|| panic!("{field} is not stored"));
        }
        stored
    }

    // VCAP-001
    #[test]
    fn a_2_8_1_profile_keeps_every_value_and_has_video_capture_off() {
        let stored = stored_by_2_8_1();
        let mut read: AppSettings = serde_json::from_value(stored.clone()).unwrap();
        assert!(!read.video_capture_enabled);
        assert!(!read.video_capture_auto_stills && !read.video_capture_record_video);
        assert_eq!(read.video_capture_fps, 5);
        assert_eq!(read.video_capture_ffmpeg_path, None);
        assert_eq!(read.video_capture_describe_provider, None);

        // Added once, without a chord, and nothing else changes.
        assert!(ensure_default_bindings(&mut read));
        assert!(!ensure_default_bindings(&mut read));
        assert_eq!(read.bindings["pin_picture"].current_binding, "");
        assert_eq!(read.bindings["pin_picture"].default_binding, "");
        let mut now = serde_json::to_value(read).unwrap();
        for field in VIDEO_CAPTURE_FIELDS {
            now.as_object_mut().unwrap().remove(field);
        }
        now["bindings"]
            .as_object_mut()
            .unwrap()
            .remove("pin_picture");
        assert_eq!(now, stored);
    }

    // VCAP-001
    #[test]
    fn a_video_capture_value_of_the_wrong_type_never_resets_the_profile() {
        use serde_json::json;
        for field in VIDEO_CAPTURE_FIELDS {
            for wrong in [
                json!("x"),
                json!(-1),
                json!(7.5),
                json!(null),
                json!([1]),
                json!({"a": 1}),
                json!(true),
            ] {
                let mut stored = stored_by_2_8_1();
                stored[field] = wrong.clone();
                let read: AppSettings = serde_json::from_value(stored)
                    .unwrap_or_else(|e| panic!("{field} = {wrong}: {e}"));
                assert_eq!(read.bindings["transcribe"].current_binding, "ctrl+shift+f9");
                assert_eq!(read.mcp_server_token, "kept");
                assert_eq!(read.video_capture_fps, 5, "{field} = {wrong}");
            }
        }
    }

    #[test]
    fn a_video_has_5_10_or_15_pictures_per_second_and_nothing_else() {
        for (stored, read) in [(5, 5), (10, 10), (15, 15), (0, 5), (12, 5), (60, 5)] {
            let mut profile = stored_by_2_8_1();
            profile["video_capture_fps"] = stored.into();
            let settings: AppSettings = serde_json::from_value(profile).unwrap();
            assert_eq!(settings.video_capture_fps, read);
        }
    }

    // MUS-001
    #[test]
    fn an_older_profile_has_the_music_pause_off_and_keeps_mute() {
        let mut settings = get_default_settings();
        settings.mute_while_recording = true;
        settings.pause_music_while_recording = true;
        let mut stored = serde_json::to_value(settings).unwrap();
        stored
            .as_object_mut()
            .unwrap()
            .remove("pause_music_while_recording")
            .expect("stored under this name");
        let parsed: AppSettings = serde_json::from_value(stored).expect("old store must parse");
        assert!(!parsed.pause_music_while_recording);
        assert!(parsed.mute_while_recording);
    }

    // MUS-002
    #[test]
    fn the_music_switch_is_stored_alone_and_survives_a_restart() {
        let before = serde_json::to_value(get_default_settings()).unwrap();
        let mut on = before.clone();
        on["pause_music_while_recording"] = serde_json::Value::Bool(true);
        let read: AppSettings = serde_json::from_value(on.clone()).unwrap();
        assert!(read.pause_music_while_recording);
        assert_eq!(serde_json::to_value(read).unwrap(), on);
        assert_eq!(before["pause_music_while_recording"], false);
    }

    #[test]
    fn should_mute_output_truth_table() {
        let mut s = get_default_settings();
        for (mute, source, want) in [
            (false, CaptureSource::Microphone, false),
            (true, CaptureSource::Microphone, true),
            (false, CaptureSource::SystemAudio, false),
        ] {
            s.mute_while_recording = mute;
            s.capture_source = source;
            assert_eq!(
                s.should_mute_output(),
                want,
                "mute={mute} source={source:?}"
            );
        }

        // Muting the output endpoint is exactly what loopback captures, so with a
        // system-audio source the mute must be suppressed or the take records pure
        // silence. That is Windows-only: everywhere else effective_capture_source()
        // clamps to Microphone, so the mute correctly stays ON and this inverts.
        for source in [
            CaptureSource::SystemAudio,
            CaptureSource::MicrophoneAndSystemAudio,
        ] {
            s.mute_while_recording = true;
            s.capture_source = source;
            assert_eq!(
                s.should_mute_output(),
                !cfg!(target_os = "windows"),
                "source={source:?}"
            );
        }
    }

    #[test]
    fn the_sound_source_shortcut_cycles_through_all_three_in_order() {
        let mut s = CaptureSource::Microphone;
        let mut seen = Vec::new();
        for _ in 0..4 {
            s = s.next();
            seen.push(s);
        }
        assert_eq!(
            seen,
            vec![
                CaptureSource::SystemAudio,
                CaptureSource::MicrophoneAndSystemAudio,
                CaptureSource::Microphone,
                CaptureSource::SystemAudio,
            ]
        );
    }

    #[test]
    fn the_cycle_sound_source_shortcut_ships_unbound_and_is_backfilled() {
        let defaults = get_default_settings();
        let b = &defaults.bindings["cycle_capture_source"];
        assert!(b.default_binding.is_empty() && b.current_binding.is_empty());
        // A store from before this binding existed gets it, unbound.
        let mut old = get_default_settings();
        old.bindings.remove("cycle_capture_source");
        assert!(ensure_default_bindings(&mut old));
        assert_eq!(old.bindings["cycle_capture_source"].current_binding, "");
    }

    #[test]
    fn effective_capture_source_is_microphone_off_windows() {
        let mut s = get_default_settings();
        s.capture_source = CaptureSource::MicrophoneAndSystemAudio;
        if cfg!(target_os = "windows") {
            assert_eq!(
                s.effective_capture_source(),
                CaptureSource::MicrophoneAndSystemAudio
            );
        } else {
            // A settings file copied from Windows must not produce a dead take here.
            assert_eq!(s.effective_capture_source(), CaptureSource::Microphone);
        }
    }

    #[test]
    fn altgr_risky_chords_are_ctrl_alt_plus_a_letter_or_space() {
        // AltGr + letter types a regional character on European layouts.
        assert!(is_altgr_risky_chord("ctrl+alt+o"));
        assert!(is_altgr_risky_chord("ctrl+alt+a"));
        assert!(is_altgr_risky_chord("Ctrl+Alt+Z"));
        assert!(is_altgr_risky_chord("ctrl+alt+shift+e"));
        assert!(is_altgr_risky_chord("control+option+s"));
        // Side-qualified modifiers, which is exactly how a chord captured from a
        // physical AltGr press is stored by the handy-keys backend.
        assert!(is_altgr_risky_chord("ctrl_left+alt_right+o"));
        assert!(is_altgr_risky_chord("ctrl_right+alt_right+space"));
        assert!(is_altgr_risky_chord("option_left+ctrl_left+e"));
        // AltGr is commonly still held for the space after an accented word.
        assert!(is_altgr_risky_chord("ctrl+alt+space"));

        // Digits carry no AltGr character on common European layouts, which is
        // what keeps the Jumper's 18 slot chords usable.
        assert!(!is_altgr_risky_chord("ctrl+alt+1"));
        assert!(!is_altgr_risky_chord("ctrl+alt+shift+9"));
        // Not an AltGr chord at all without BOTH ctrl and alt.
        assert!(!is_altgr_risky_chord("ctrl+shift+f9"));
        assert!(!is_altgr_risky_chord("alt+o"));
        assert!(!is_altgr_risky_chord("ctrl+o"));
        assert!(!is_altgr_risky_chord("ctrl+space"));
        assert!(!is_altgr_risky_chord(""));
        // Function keys are two or more characters, never a bare letter.
        assert!(!is_altgr_risky_chord("ctrl+alt+f9"));
    }

    #[test]
    fn no_two_default_bindings_claim_the_same_chord() {
        // Two defaults on one chord means one of them silently fails to register
        // at startup, which surfaces as "the shortcut does nothing" with no
        // obvious cause. Cheap to guard, painful to diagnose.
        let mut seen: HashMap<String, String> = HashMap::new();
        for (id, binding) in get_default_settings().bindings {
            // "None" (no key, e.g. Pause) is not a chord: any number may share it.
            if binding.current_binding.is_empty() {
                continue;
            }
            if let Some(other) = seen.insert(binding.current_binding.clone(), id.clone()) {
                panic!(
                    "default bindings '{}' and '{}' both claim '{}'",
                    other, id, binding.current_binding
                );
            }
        }
    }

    #[test]
    fn no_default_binding_collides_with_altgr() {
        for (id, binding) in get_default_settings().bindings {
            assert!(
                !is_altgr_risky_chord(&binding.default_binding),
                "default binding {id} = {} is a chord AltGr types a character with",
                binding.default_binding
            );
            assert_eq!(
                binding.default_binding, binding.current_binding,
                "default binding {id} disagrees with its own current_binding"
            );
        }
    }

    #[test]
    fn jumper_v4_relocates_hot2_from_index_5_to_10() {
        use crate::anchor::{HOT2, SLOT_COUNT};
        // Simulate a pre-T-305 store: old SLOT_COUNT was 6, Hot 2 lived at
        // index 5, and the v4 migration has not yet run.
        let mut s = get_default_settings();
        s.jumper_v4_migrated = false;
        let hot2_slot = SavedJumpSlot {
            app: "hot2-app".to_string(),
            window_class: "Hot2Win".to_string(),
            control_class: "Edit".to_string(),
            cursor: None,
        };
        s.jumper_saved_slots = vec![None, None, None, None, None, Some(hot2_slot.clone())];
        s.jumper_save_cursor_slots = vec![false, false, false, false, false, true];
        s.jumper_cursor_mode_slots = vec![
            CursorMode::AppRelative,
            CursorMode::AppRelative,
            CursorMode::AppRelative,
            CursorMode::AppRelative,
            CursorMode::AppRelative,
            CursorMode::ScreenAbsolute,
        ];
        // Flows pointing at old Hot 2 (5) must move; one pointing at a static (2)
        // must NOT.
        s.anchor_action_output_stop_slot = 5;
        s.anchor_action_submit_stop_slot = 5;
        s.jumper_track_output_slot = 5;
        s.anchor_action_output_idle_slot = 2;

        assert!(ensure_jumper_v2(&mut s));
        assert!(s.jumper_v4_migrated);

        // All per-slot vectors grew to the new SLOT_COUNT.
        assert_eq!(s.jumper_saved_slots.len(), SLOT_COUNT);
        assert_eq!(s.jumper_save_cursor_slots.len(), SLOT_COUNT);
        assert_eq!(s.jumper_cursor_mode_slots.len(), SLOT_COUNT);

        // Hot 2's identity + prefs moved 5 -> HOT2 (10).
        assert_eq!(s.jumper_saved_slots[HOT2], Some(hot2_slot));
        assert!(s.jumper_save_cursor_slots[HOT2]);
        assert_eq!(s.jumper_cursor_mode_slots[HOT2], CursorMode::ScreenAbsolute);

        // Old index 5 is now a fresh, empty Static 5.
        assert_eq!(s.jumper_saved_slots[5], None);
        assert!(!s.jumper_save_cursor_slots[5]);
        assert_eq!(s.jumper_cursor_mode_slots[5], CursorMode::AppRelative);

        // Flow slot indices that targeted old Hot 2 were remapped; the static
        // target (2) was left alone.
        assert_eq!(s.anchor_action_output_stop_slot as usize, HOT2);
        assert_eq!(s.anchor_action_submit_stop_slot as usize, HOT2);
        assert_eq!(s.jumper_track_output_slot as usize, HOT2);
        assert_eq!(s.anchor_action_output_idle_slot, 2);

        // Idempotent: a second pass (flag now true) changes nothing.
        let hot2_saved = s.jumper_saved_slots[HOT2].clone();
        let stop_slot = s.anchor_action_output_stop_slot;
        ensure_jumper_v2(&mut s);
        assert_eq!(s.jumper_saved_slots[HOT2], hot2_saved);
        assert_eq!(s.anchor_action_output_stop_slot, stop_slot);
    }

    #[test]
    fn model_unload_custom_maps_to_seconds() {
        assert_eq!(ModelUnloadTimeout::Custom.to_seconds(90), Some(90));
        assert_eq!(ModelUnloadTimeout::Custom.to_seconds(0), Some(1)); // clamped
        assert_eq!(ModelUnloadTimeout::Never.to_seconds(90), None);
        assert_eq!(ModelUnloadTimeout::Immediately.to_seconds(90), Some(0));
        assert_eq!(ModelUnloadTimeout::Min5.to_seconds(90), Some(300));
        assert_eq!(get_default_settings().model_unload_custom_seconds, 300);
    }

    /// Asserts a delay variant's `to_ms()` AND its serde wire name in one shot.
    /// The wire name is what the frontend dropdown emits and what the
    /// `parse_*_delay` arms in `shortcut/mod.rs` match on, so pinning it here
    /// catches a rename that would otherwise silently downgrade a user's pick
    /// to the fallback default (those parsers warn and continue, they never
    /// error). `expect_ms == 0` is the "off" variant and serializes to "none".
    fn assert_delay<T: Serialize + std::fmt::Debug>(
        variant: T,
        wire: &str,
        expect_ms: u64,
        ms: u64,
    ) {
        assert_eq!(
            serde_json::to_string(&variant).unwrap(),
            format!("\"{}\"", wire),
            "wire name for {:?}",
            variant
        );
        assert_eq!(ms, expect_ms, "to_ms() for {:?}", variant);
    }

    #[test]
    fn clipboard_restore_delay_maps_to_ms() {
        use ClipboardRestoreDelay as D;
        // The shared delay scale: off, 100 ms steps to 1 s, then 1.5 s / 2 s.
        // 250 is off-scale but retained (it was selectable before the scale).
        assert_delay(D::None, "none", 0, D::None.to_ms());
        assert_delay(D::Ms100, "ms100", 100, D::Ms100.to_ms());
        assert_delay(D::Ms200, "ms200", 200, D::Ms200.to_ms());
        assert_delay(D::Ms250, "ms250", 250, D::Ms250.to_ms());
        assert_delay(D::Ms300, "ms300", 300, D::Ms300.to_ms());
        assert_delay(D::Ms400, "ms400", 400, D::Ms400.to_ms());
        assert_delay(D::Ms500, "ms500", 500, D::Ms500.to_ms());
        assert_delay(D::Ms600, "ms600", 600, D::Ms600.to_ms());
        assert_delay(D::Ms700, "ms700", 700, D::Ms700.to_ms());
        assert_delay(D::Ms800, "ms800", 800, D::Ms800.to_ms());
        assert_delay(D::Ms900, "ms900", 900, D::Ms900.to_ms());
        assert_delay(D::Ms1000, "ms1000", 1000, D::Ms1000.to_ms());
        assert_delay(D::Ms1500, "ms1500", 1500, D::Ms1500.to_ms());
        assert_delay(D::Ms2000, "ms2000", 2000, D::Ms2000.to_ms());
        // Legacy, above the 2 s ceiling: no longer offered, still honored.
        assert_delay(D::Ms2500, "ms2500", 2500, D::Ms2500.to_ms());
        assert_delay(D::Ms5000, "ms5000", 5000, D::Ms5000.to_ms());
        assert_eq!(get_default_settings().clipboard_restore_delay, D::None);
    }

    /// REGRESSION GUARD — do not delete `ClipboardRestoreDelay::{Ms2500,Ms5000}`.
    ///
    /// A store written before the 2 s ceiling can hold `"ms2500"` / `"ms5000"`.
    /// Serde struct deserialization is all-or-nothing, and `#[serde(default)]`
    /// only covers a *missing* key, never a *malformed* one — so one unknown
    /// enum string aborts the entire `AppSettings` parse. Both load paths
    /// (`load_or_create_app_settings`, `get_settings`) react to that Err by
    /// writing `get_default_settings()` back to `settings_store.json`, wiping
    /// bindings, LLM provider API keys, the MCP token and the Jumper slots.
    /// An `ensure_*` migration cannot rescue a removal either: those run AFTER
    /// the parse that already failed, and `backup.rs` restores an old
    /// `settings_store.json` verbatim, so a pre-migration store can reappear
    /// at any later date. Retention must be permanent.
    #[test]
    fn legacy_clipboard_restore_delays_still_deserialize() {
        let mut store = serde_json::to_value(get_default_settings()).unwrap();
        store["clipboard_restore_delay"] = serde_json::json!("ms5000");
        store["submit_clipboard_restore_delay"] = serde_json::json!("ms2500");

        let parsed: AppSettings = serde_json::from_value(store)
            .expect("a store holding legacy delay values must still load");
        assert_eq!(
            parsed.clipboard_restore_delay,
            ClipboardRestoreDelay::Ms5000
        );
        assert_eq!(
            parsed.submit_clipboard_restore_delay,
            ClipboardRestoreDelay::Ms2500
        );
        // The value is preserved, not clamped: a Citrix user who needed 5 s
        // keeps 5 s.
        assert_eq!(parsed.clipboard_restore_delay.to_ms(), 5000);
        assert_eq!(parsed.submit_clipboard_restore_delay.to_ms(), 2500);
    }

    /// Every value the delay pickers can emit must survive a real round trip
    /// through the whole `AppSettings` struct, for all six delay settings.
    #[test]
    fn every_delay_scale_value_round_trips_through_app_settings() {
        const SCALE: [&str; 14] = [
            "none", "ms100", "ms200", "ms250", "ms300", "ms400", "ms500", "ms600", "ms700",
            "ms800", "ms900", "ms1000", "ms1500", "ms2000",
        ];
        for wire in SCALE {
            let mut store = serde_json::to_value(get_default_settings()).unwrap();
            for key in [
                "clipboard_restore_delay",
                "submit_clipboard_restore_delay",
                "jumper_submit_delay",
                "jumper_paste_delay",
                "jumper_submit_delay_remote",
                "jumper_paste_delay_remote",
            ] {
                store[key] = serde_json::json!(wire);
            }

            let parsed: AppSettings =
                serde_json::from_value(store).unwrap_or_else(|e| panic!("{} failed: {}", wire, e));

            let expect: u64 = if wire == "none" {
                0
            } else {
                wire.trim_start_matches("ms").parse().unwrap()
            };
            assert_eq!(parsed.clipboard_restore_delay.to_ms(), expect, "{}", wire);
            assert_eq!(
                parsed.submit_clipboard_restore_delay.to_ms(),
                expect,
                "{}",
                wire
            );
            assert_eq!(parsed.jumper_submit_delay.to_ms(), expect, "{}", wire);
            assert_eq!(parsed.jumper_paste_delay.to_ms(), expect, "{}", wire);
            assert_eq!(
                parsed.jumper_submit_delay_remote.to_ms(),
                expect,
                "{}",
                wire
            );
            assert_eq!(parsed.jumper_paste_delay_remote.to_ms(), expect, "{}", wire);
        }
    }

    #[test]
    fn jumper_submit_delay_maps_to_ms_and_defaults_to_300() {
        use JumperSubmitDelay as D;
        assert_delay(D::None, "none", 0, D::None.to_ms());
        assert_delay(D::Ms100, "ms100", 100, D::Ms100.to_ms());
        assert_delay(D::Ms200, "ms200", 200, D::Ms200.to_ms());
        assert_delay(D::Ms250, "ms250", 250, D::Ms250.to_ms());
        assert_delay(D::Ms300, "ms300", 300, D::Ms300.to_ms());
        assert_delay(D::Ms400, "ms400", 400, D::Ms400.to_ms());
        assert_delay(D::Ms500, "ms500", 500, D::Ms500.to_ms());
        assert_delay(D::Ms600, "ms600", 600, D::Ms600.to_ms());
        assert_delay(D::Ms700, "ms700", 700, D::Ms700.to_ms());
        assert_delay(D::Ms800, "ms800", 800, D::Ms800.to_ms());
        assert_delay(D::Ms900, "ms900", 900, D::Ms900.to_ms());
        assert_delay(D::Ms1000, "ms1000", 1000, D::Ms1000.to_ms());
        assert_delay(D::Ms1500, "ms1500", 1500, D::Ms1500.to_ms());
        assert_delay(D::Ms2000, "ms2000", 2000, D::Ms2000.to_ms());

        // uniform 100 ms grid; Ms250 remains a valid variant only so that a
        // settings store written before the change still deserializes.
        assert_eq!(JumperSubmitDelay::default(), JumperSubmitDelay::Ms300);
        assert_eq!(
            get_default_settings().jumper_submit_delay,
            JumperSubmitDelay::Ms300
        );
    }

    #[test]
    fn jumper_paste_delay_maps_to_ms_and_defaults_to_300() {
        use JumperPasteDelay as D;
        assert_delay(D::None, "none", 0, D::None.to_ms());
        assert_delay(D::Ms100, "ms100", 100, D::Ms100.to_ms());
        assert_delay(D::Ms200, "ms200", 200, D::Ms200.to_ms());
        assert_delay(D::Ms250, "ms250", 250, D::Ms250.to_ms());
        assert_delay(D::Ms300, "ms300", 300, D::Ms300.to_ms());
        assert_delay(D::Ms400, "ms400", 400, D::Ms400.to_ms());
        assert_delay(D::Ms500, "ms500", 500, D::Ms500.to_ms());
        assert_delay(D::Ms600, "ms600", 600, D::Ms600.to_ms());
        assert_delay(D::Ms700, "ms700", 700, D::Ms700.to_ms());
        assert_delay(D::Ms800, "ms800", 800, D::Ms800.to_ms());
        assert_delay(D::Ms900, "ms900", 900, D::Ms900.to_ms());
        assert_delay(D::Ms1000, "ms1000", 1000, D::Ms1000.to_ms());
        assert_delay(D::Ms1500, "ms1500", 1500, D::Ms1500.to_ms());
        assert_delay(D::Ms2000, "ms2000", 2000, D::Ms2000.to_ms());
        // Ships enabled: a real post-jump paste settle by default, not None.
        assert_eq!(JumperPasteDelay::default(), JumperPasteDelay::Ms300);
        assert_eq!(
            get_default_settings().jumper_paste_delay,
            JumperPasteDelay::Ms300
        );
    }

    /// Cancel keeps the transcript by default (0.63.0). Also pins the serde
    /// wire names the frontend dropdown and the Tauri command parse against,
    /// and the upgrade path: a settings store written before this field existed
    /// deserializes to `FinishSilently`, so existing installs adopt the new
    /// behavior rather than silently keeping the old discard.
    #[test]
    fn cancel_behavior_defaults_to_finish_silently_and_round_trips() {
        assert_eq!(CancelBehavior::default(), CancelBehavior::FinishSilently);
        assert_eq!(
            get_default_settings().cancel_behavior,
            CancelBehavior::FinishSilently
        );

        assert_eq!(
            serde_json::to_string(&CancelBehavior::DiscardRecording).unwrap(),
            "\"discard_recording\""
        );
        assert_eq!(
            serde_json::to_string(&CancelBehavior::FinishSilently).unwrap(),
            "\"finish_silently\""
        );
        assert_eq!(
            serde_json::from_str::<CancelBehavior>("\"discard_recording\"").unwrap(),
            CancelBehavior::DiscardRecording
        );

        // Missing field (pre-0.63.0 store) => the new default.
        #[derive(Deserialize)]
        struct Probe {
            #[serde(default)]
            cancel_behavior: CancelBehavior,
        }
        let probe: Probe = serde_json::from_str("{}").unwrap();
        assert_eq!(probe.cancel_behavior, CancelBehavior::FinishSilently);
    }

    #[test]
    fn remote_target_classifier_matches_rdp_citrix_not_local() {
        let seeds = default_jumper_remote_match_strings();
        // The user's real REMOTE anchors must classify as remote…
        assert!(is_remote_target(
            "msrdc",
            "TscShellContainerClass",
            "IHWindowClass",
            &seeds
        ));
        assert!(is_remote_target(
            "mstsc",
            "TscShellContainerClass",
            "IHWindowClass",
            &seeds
        ));
        assert!(is_remote_target(
            "Citrix.DesktopViewer.App",
            "WindowsForms10.Window.8.app.0.3553390_r3_ad1",
            "CtxICADisp",
            &seeds
        ));
        // …and the LOCAL ones must NOT.
        assert!(!is_remote_target(
            "WindowsTerminal",
            "CASCADIA_HOSTING_WINDOW_CLASS",
            "Windows.UI.Input.InputSite.WindowClass",
            &seeds
        ));
        assert!(!is_remote_target(
            "claude",
            "Chrome_WidgetWin_1",
            "Chrome_WidgetWin_1",
            &seeds
        ));
    }

    #[test]
    fn remote_target_classifier_is_case_insensitive_and_matches_any_field() {
        let seeds = vec!["ctxicadisp".to_string()]; // matches the control class only
        assert!(is_remote_target(
            "whatever",
            "whatever",
            "CtxICADisp",
            &seeds
        ));
        // Case-insensitive on the needle side too.
        assert!(is_remote_target(
            "MSRDC.exe",
            "x",
            "y",
            &["msrdc".to_string()]
        ));
    }

    #[test]
    fn remote_target_classifier_empty_or_blank_never_matches() {
        assert!(!is_remote_target("msrdc", "x", "y", &[]));
        // Blank/whitespace entries are ignored (never match everything).
        assert!(!is_remote_target("msrdc", "x", "y", &["   ".to_string()]));
    }

    #[test]
    fn default_remote_delays_are_longer_than_local() {
        let d = get_default_settings();
        assert_eq!(d.jumper_paste_delay_remote, JumperPasteDelay::Ms600);
        assert_eq!(d.jumper_submit_delay_remote, JumperSubmitDelay::Ms600);
        assert!(d.jumper_paste_delay_remote.to_ms() > d.jumper_paste_delay.to_ms());
        assert!(d.jumper_submit_delay_remote.to_ms() > d.jumper_submit_delay.to_ms());
        assert_eq!(
            d.jumper_remote_match_strings,
            vec![
                "msrdc".to_string(),
                "mstsc".to_string(),
                "Citrix".to_string()
            ]
        );
    }

    #[test]
    fn default_settings_disable_auto_submit() {
        let settings = get_default_settings();
        assert!(!settings.auto_submit);
        assert_eq!(settings.auto_submit_key, AutoSubmitKey::Enter);
    }

    // --- T-111: settings RMW concurrency ---------------------------------

    /// Directly exercises the acceptance criterion "two concurrent mutations
    /// of different fields both persist" using `synchronized_rmw` against a
    /// plain in-memory struct (no `AppHandle` needed). Without the lock this
    /// is exactly the lost-update race T-111 describes: both threads read
    /// the zeroed struct, each bumps its own field, and whichever writes
    /// second clobbers the other's write of the *unrelated* field back to 0.
    #[test]
    fn synchronized_rmw_serializes_concurrent_field_mutations() {
        use std::sync::Arc;
        use std::thread;

        #[derive(Clone, Default)]
        struct FakeSettings {
            a: i32,
            b: i32,
        }

        static LOCK: Mutex<()> = Mutex::new(());
        let store = Arc::new(Mutex::new(FakeSettings::default()));
        const ITERS: i32 = 200;

        let store_a = Arc::clone(&store);
        let t_a = thread::spawn(move || {
            for _ in 0..ITERS {
                synchronized_rmw(
                    &LOCK,
                    || store_a.lock().unwrap().clone(),
                    |s: &mut FakeSettings| s.a += 1,
                    |s| *store_a.lock().unwrap() = s,
                );
            }
        });
        let store_b = Arc::clone(&store);
        let t_b = thread::spawn(move || {
            for _ in 0..ITERS {
                synchronized_rmw(
                    &LOCK,
                    || store_b.lock().unwrap().clone(),
                    |s: &mut FakeSettings| s.b += 1,
                    |s| *store_b.lock().unwrap() = s,
                );
            }
        });
        t_a.join().unwrap();
        t_b.join().unwrap();

        let final_state = store.lock().unwrap().clone();
        assert_eq!(final_state.a, ITERS, "field mutated on thread A was lost");
        assert_eq!(final_state.b, ITERS, "field mutated on thread B was lost");
    }

    #[test]
    fn synchronized_rmw_returns_mutated_value_and_closure_result() {
        static LOCK: Mutex<()> = Mutex::new(());
        let source = 41;
        let mut written = None;
        let (value, doubled) = synchronized_rmw(
            &LOCK,
            || source,
            |v: &mut i32| {
                *v += 1;
                *v * 2
            },
            |v| written = Some(v),
        );
        assert_eq!(value, 42);
        assert_eq!(doubled, 84);
        assert_eq!(written, Some(42));
    }

    // --- T-108: transcription policy snapshot -----------------------------

    #[test]
    fn transcription_policy_snapshot_uses_override_when_present() {
        let mut settings = get_default_settings();
        settings.selected_model = "whisper-base".to_string();
        settings.selected_language = "en".to_string();
        settings.translate_to_english = true;
        settings.custom_words = vec!["Handy".to_string()];
        settings.word_correction_threshold = 0.42;

        let snap = settings.transcription_policy_snapshot(Some("parakeet-tdt-0.6b-v3-int8"));
        assert_eq!(snap.model, "parakeet-tdt-0.6b-v3-int8");
        assert_eq!(snap.language, "en");
        assert!(snap.translate_to_english);
        assert_eq!(snap.custom_words, vec!["Handy".to_string()]);
        assert_eq!(snap.word_correction_threshold, 0.42);
    }

    /// T-108 follow-up: `word_correction_threshold` affects every segment's
    /// custom-word output exactly like `custom_words` does, so it must be
    /// part of the frozen snapshot too — this asserts it actually gets
    /// captured (a regression against the field being silently dropped from
    /// `transcription_policy_snapshot`'s constructor again).
    #[test]
    fn transcription_policy_snapshot_captures_word_correction_threshold() {
        let mut settings = get_default_settings();
        settings.word_correction_threshold = 0.75;
        let snap = settings.transcription_policy_snapshot(None);
        assert_eq!(snap.word_correction_threshold, 0.75);

        settings.word_correction_threshold = 0.1;
        // Frozen: a later mutation must not leak into the already-taken snapshot.
        assert_eq!(snap.word_correction_threshold, 0.75);
    }

    #[test]
    fn watched_folders_follow_their_own_then_the_files_then_the_dictation_model() {
        let mut s = get_default_settings();
        s.selected_model = "turbo".to_string();
        let known = |m: &str| m != "gone";
        assert_eq!(s.watched_folder_model(known), "turbo");
        s.file_model = "flm-whisper-v3-turbo".to_string();
        assert_eq!(s.watched_folder_model(known), "flm-whisper-v3-turbo");
        s.translator_model = "parakeet".to_string();
        assert_eq!(s.watched_folder_model(known), "parakeet");
        s.translator_model = "gone".to_string();
        assert_eq!(s.watched_folder_model(known), "flm-whisper-v3-turbo");
        s.file_model = "gone".to_string();
        assert_eq!(s.watched_folder_model(known), "turbo");
    }

    #[test]
    fn transcription_policy_snapshot_falls_back_to_selected_model() {
        let mut settings = get_default_settings();
        settings.selected_model = "whisper-base".to_string();

        // Empty override string (e.g. an unset `translator_model`) falls back,
        // same as no override at all.
        assert_eq!(
            settings.transcription_policy_snapshot(Some("")).model,
            "whisper-base"
        );
        assert_eq!(
            settings.transcription_policy_snapshot(None).model,
            "whisper-base"
        );
    }

    /// The whole point of T-108: once taken, a snapshot must not observe a
    /// settings change made after it (simulating a mid-job toggle of
    /// Translate-to-English while a multi-segment job is running).
    #[test]
    fn transcription_policy_snapshot_is_frozen_after_later_settings_mutation() {
        let mut settings = get_default_settings();
        settings.translate_to_english = false;
        settings.selected_language = "en".to_string();
        settings.word_correction_threshold = 0.3;

        let snap = settings.transcription_policy_snapshot(None);

        settings.translate_to_english = true;
        settings.selected_language = "fr".to_string();
        settings.word_correction_threshold = 0.9;

        assert!(!snap.translate_to_english);
        assert_eq!(snap.language, "en");
        assert_eq!(snap.word_correction_threshold, 0.3);
    }

    // --- T-212: GPU device selection --------------------------------------

    #[test]
    fn transcribe_gpu_device_defaults_to_auto() {
        assert_eq!(get_default_settings().transcribe_gpu_device, -1);
    }

    #[test]
    fn transcribe_gpu_device_round_trips_through_json() {
        let mut settings = get_default_settings();
        settings.transcribe_gpu_device = 3;
        let json = serde_json::to_string(&settings).unwrap();
        let restored: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.transcribe_gpu_device, 3);
    }

    #[test]
    fn transcribe_gpu_device_defaults_when_missing_from_stored_json() {
        // Migration safety: a settings file saved before T-212 has no
        // `transcribe_gpu_device` key at all. Deserializing it must fall back
        // to Auto (-1) via `#[serde(default = "default_transcribe_gpu_device")]`
        // rather than failing to load or silently zeroing (which would read
        // as "device 0" instead of Auto).
        let mut value = serde_json::to_value(get_default_settings()).unwrap();
        value
            .as_object_mut()
            .unwrap()
            .remove("transcribe_gpu_device");
        let restored: AppSettings = serde_json::from_value(value).unwrap();
        assert_eq!(restored.transcribe_gpu_device, -1);
    }

    #[test]
    fn transcribe_gpu_device_persists_cpu_forcing_sentinel() {
        let mut settings = get_default_settings();
        settings.transcribe_gpu_device = -2;
        let json = serde_json::to_string(&settings).unwrap();
        let restored: AppSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(restored.transcribe_gpu_device, -2);
    }

    fn chunk_params_len(chars: u32, delay: u32, text_chars: usize) -> (usize, u64) {
        chunk_params_keys(chars, delay, text_chars, 0)
    }

    fn chunk_params_keys(
        chars: u32,
        delay: u32,
        text_chars: usize,
        paced_keys: usize,
    ) -> (usize, u64) {
        let mut settings = get_default_settings();
        settings.typing_chunk_chars = chars;
        settings.typing_chunk_delay_ms = delay;
        typing_chunk_params(&settings, text_chars, paced_keys)
    }

    fn chunk_params(chars: u32, delay: u32) -> (usize, u64) {
        chunk_params_len(chars, delay, 1000)
    }

    #[test]
    fn typing_chunk_defaults_pass_through_unchanged() {
        let settings = get_default_settings();
        assert_eq!(typing_chunk_params(&settings, 1000, 0), (40, 15));
        // A short dictation must not be slowed down by the long-transcript bound.
        assert_eq!(typing_chunk_params(&settings, 12, 0), (40, 15));
    }

    #[test]
    fn typing_chunk_bound_scales_with_the_actual_transcript() {
        // Bounding against a fixed 1000-char reference let a 10k-char
        // transcript sleep ~100 s while holding the Enigo mutex.
        let (chars, delay) = chunk_params_len(1, 500, 10_000);
        assert_eq!(chars, 1);
        let pauses = (10_000u64 - 1) * delay;
        assert!(
            pauses <= 10_000,
            "projected total pause {pauses}ms is unbounded"
        );
        assert!(delay >= 1);
    }

    #[test]
    fn typing_chunk_bound_counts_paced_line_breaks() {
        // Since 1.3.0 every line break is a paced injection. A transcript that
        // is nothing but blank lines must still respect the ~10 s total bound
        // rather than sleeping for minutes under the Enigo mutex.
        let (_chars, delay) = chunk_params_keys(40, 15, 10_000, 10_000);
        assert!(
            delay * 10_000 <= 10_000,
            "10k paced line breaks project {}ms of pauses",
            delay * 10_000
        );
        assert!(delay >= 1, "pacing must never be disabled outright");
        // A handful of line breaks must NOT slow an ordinary transcript.
        assert_eq!(chunk_params_keys(40, 15, 200, 6), (40, 15));
    }

    #[test]
    fn typing_chunk_handles_empty_and_single_char_transcripts() {
        assert_eq!(chunk_params_len(40, 15, 0), (40, 15));
        assert_eq!(chunk_params_len(40, 15, 1), (40, 15));
    }

    #[test]
    fn typing_chunk_params_clamps_values_from_disk() {
        // The Tauri setters clamp, but a hand-edited settings_store.json does
        // not go through them. Without this, `u32::MAX` ms would sleep for
        // ~49 days mid-delivery while holding the Enigo mutex.
        let (chars, delay) = chunk_params(u32::MAX, u32::MAX);
        assert_eq!(chars, TYPING_CHUNK_CHARS_MAX as usize);
        assert!(delay <= TYPING_CHUNK_DELAY_MS_MAX as u64);
    }

    #[test]
    fn typing_chunk_params_preserves_the_never_split_sentinel() {
        // 0 chars means "one burst", NOT "one character per batch".
        assert_eq!(chunk_params(0, 15), (0, 15));
        assert_eq!(chunk_params(0, u32::MAX).0, 0);
    }

    #[test]
    fn typing_chunk_params_bounds_the_combined_worst_case() {
        // Individually sane, jointly absurd: 1 char per batch at 500 ms is
        // over four minutes for a 500-character transcript.
        let (chars, delay) = chunk_params(1, TYPING_CHUNK_DELAY_MS_MAX);
        assert_eq!(chars, 1);
        // 1000 reference chars => 999 pauses; total must stay near ~10 s.
        assert!(
            delay * 999 <= 10_000,
            "projected total pause {}ms is not bounded",
            delay * 999
        );
        // Never reduced to zero — zero would silently disable the pacing that
        // stops remote sessions dropping characters.
        assert!(delay >= 1);
    }

    #[test]
    fn typing_chunk_params_never_sleeps_when_the_delay_is_zero() {
        // 0 ms is the documented "restore single-burst speed" choice and must
        // survive the combined-worst-case adjustment untouched.
        assert_eq!(chunk_params(1, 0), (1, 0));
    }
}
