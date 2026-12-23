pub mod audio;
pub mod files;
pub mod history;
pub mod models;
pub mod proxy;
pub mod speakers;
pub mod stt_hf;
pub mod transcription;
pub mod translator;
pub mod visual;

use crate::settings::{AppSettings, LogLevel, get_settings, write_settings};
use crate::utils::cancel_current_operation;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
#[specta::specta]
pub fn cancel_operation(app: AppHandle) {
    cancel_current_operation(&app, "the app (pill or window)");
}

/// Where the pill's right-click menus send you: a page and the setting on it.
#[derive(Clone, serde::Serialize)]
struct OpenSetting {
    section: String,
    title_key: String,
}

/// Bring up the main window on `section` (a sidebar page id) with the setting
/// whose title is the translation `title_key` scrolled to and outlined.
#[tauri::command]
#[specta::specta]
pub fn open_settings_at(app: AppHandle, section: String, title_key: String) {
    crate::show_main_window(&app);
    let _ = tauri::Emitter::emit_to(
        &app,
        "main",
        "open-setting",
        OpenSetting { section, title_key },
    );
}

#[tauri::command]
#[specta::specta]
pub fn get_app_dir_path(app: AppHandle) -> Result<String, String> {
    // Portable-aware (T-114): report the folder the app actually uses so a
    // portable launch shows its own `data\` dir, not %APPDATA%\pr.handy.
    let app_data_dir = crate::portable::resolve_app_data_dir(&app)?;

    Ok(app_data_dir.to_string_lossy().to_string())
}

#[tauri::command]
#[specta::specta]
pub fn get_app_settings(app: AppHandle) -> Result<AppSettings, String> {
    Ok(get_settings(&app))
}

#[tauri::command]
#[specta::specta]
pub fn get_default_settings() -> Result<AppSettings, String> {
    Ok(crate::settings::get_default_settings())
}

#[tauri::command]
#[specta::specta]
pub fn is_portable_mode() -> bool {
    crate::portable::portable_marker_present()
}

#[tauri::command]
#[specta::specta]
pub fn get_log_dir_path(app: AppHandle) -> Result<String, String> {
    // Portable-aware (T-114 gap #2): report wherever the log plugin is
    // actually writing — the portable `data\logs` folder when portable mode
    // is active, not %LOCALAPPDATA%\pr.handy\logs.
    let log_dir = crate::portable::resolve_log_dir(&app)?;

    Ok(log_dir.to_string_lossy().to_string())
}

#[specta::specta]
#[tauri::command]
pub fn set_log_level(app: AppHandle, level: LogLevel) -> Result<(), String> {
    let tauri_log_level: tauri_plugin_log::LogLevel = level.into();
    let log_level: log::Level = tauri_log_level.into();
    // Update the file log level atomic so the filter picks up the new level
    crate::FILE_LOG_LEVEL.store(
        log_level.to_level_filter() as u8,
        std::sync::atomic::Ordering::Relaxed,
    );

    let mut settings = get_settings(&app);
    settings.log_level = level;
    write_settings(&app, settings);

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_recordings_folder(app: AppHandle) -> Result<(), String> {
    let app_data_dir = crate::portable::resolve_app_data_dir(&app)?;

    let recordings_dir = app_data_dir.join("recordings");

    let path = recordings_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open recordings folder: {}", e))?;

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_log_dir(app: AppHandle) -> Result<(), String> {
    // Portable-aware (T-114 gap #2): open the same folder logs are actually
    // written to — see get_log_dir_path.
    let log_dir = crate::portable::resolve_log_dir(&app)?;

    let path = log_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open log directory: {}", e))?;

    Ok(())
}

#[specta::specta]
#[tauri::command]
pub fn open_app_data_dir(app: AppHandle) -> Result<(), String> {
    let app_data_dir = crate::portable::resolve_app_data_dir(&app)?;

    let path = app_data_dir.to_string_lossy().as_ref().to_string();
    app.opener()
        .open_path(path, None::<String>)
        .map_err(|e| format!("Failed to open app data directory: {}", e))?;

    Ok(())
}

/// Check if FLM (FastFlowLM) is available on this system.
#[tauri::command]
#[specta::specta]
pub fn check_flm_available() -> bool {
    #[cfg(not(target_os = "macos"))]
    {
        crate::managers::flm::FlmManager::detect_flm().is_some()
    }
    #[cfg(target_os = "macos")]
    {
        false
    }
}

#[tauri::command]
#[specta::specta]
pub async fn open_floating_transcription(app: AppHandle) {
    crate::overlay::show_floating_transcription_window(&app);
}

#[tauri::command]
#[specta::specta]
pub async fn close_floating_transcription(app: AppHandle) {
    crate::overlay::close_floating_transcription_window(&app);
}

/// Check if Apple Intelligence is available on this device.
/// Called by the frontend when the user selects Apple Intelligence provider.
#[specta::specta]
#[tauri::command]
pub fn check_apple_intelligence_available() -> bool {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        crate::apple_intelligence::check_apple_intelligence_availability()
    }
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    {
        false
    }
}

/// Count tokens in text using the specified tokenizer.
#[tauri::command]
#[specta::specta]
pub fn count_tokens(text: String, tokenizer: String) -> Result<usize, String> {
    match tokenizer.as_str() {
        "cl100k_base" => {
            let bpe = tiktoken_rs::cl100k_base()
                .map_err(|e| format!("Failed to load cl100k_base tokenizer: {}", e))?;
            Ok(bpe.encode_with_special_tokens(&text).len())
        }
        "o200k_base" => {
            let bpe = tiktoken_rs::o200k_base()
                .map_err(|e| format!("Failed to load o200k_base tokenizer: {}", e))?;
            Ok(bpe.encode_with_special_tokens(&text).len())
        }
        "estimate" => {
            let words = text.split_whitespace().count();
            Ok((words as f64 * 1.3).ceil() as usize)
        }
        other => Err(format!("Unknown tokenizer: {}", other)),
    }
}

/// Try to initialize Enigo (keyboard/mouse simulation).
/// On macOS, this will return an error if accessibility permissions are not granted.
#[specta::specta]
#[tauri::command]
pub fn initialize_enigo(app: AppHandle) -> Result<(), String> {
    use crate::input::EnigoState;

    // Check if already initialized
    if app.try_state::<EnigoState>().is_some() {
        log::debug!("Enigo already initialized");
        return Ok(());
    }

    // Try to initialize
    match EnigoState::new() {
        Ok(enigo_state) => {
            app.manage(enigo_state);
            log::info!("Enigo initialized successfully after permission grant");
            Ok(())
        }
        Err(e) => {
            if cfg!(target_os = "macos") {
                log::warn!(
                    "Failed to initialize Enigo: {} (accessibility permissions may not be granted)",
                    e
                );
            } else {
                log::warn!("Failed to initialize Enigo: {}", e);
            }
            Err(format!("Failed to initialize input system: {}", e))
        }
    }
}

/// Marker state to track if shortcuts have been initialized.
pub struct ShortcutsInitialized;

/// Initialize keyboard shortcuts.
/// On macOS, this should be called after accessibility permissions are granted.
/// This is idempotent - calling it multiple times is safe.
#[specta::specta]
#[tauri::command]
pub fn initialize_shortcuts(app: AppHandle) -> Result<(), String> {
    // Check if already initialized
    if app.try_state::<ShortcutsInitialized>().is_some() {
        log::debug!("Shortcuts already initialized");
        return Ok(());
    }

    // Initialize shortcuts
    crate::shortcut::init_shortcuts(&app);

    // Mark as initialized
    app.manage(ShortcutsInitialized);

    log::info!("Shortcuts initialized successfully");
    Ok(())
}

/// Advanced › Appearance and the pin buttons: the whole sidebar arrangement,
/// written at once (one writer shape for every caller).
#[tauri::command]
#[specta::specta]
pub fn change_sidebar_layout_setting(
    app: AppHandle,
    layout: crate::settings::SidebarLayout,
) -> Result<(), String> {
    let layout = layout.sanitized();
    crate::settings::update_settings(&app, |s| s.sidebar_layout = layout);
    Ok(())
}
