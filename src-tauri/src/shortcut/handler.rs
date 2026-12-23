//! Shared shortcut event handling logic
//!
//! This module contains the common logic for handling shortcut events,
//! used by both the Tauri and handy-keys implementations.

use log::warn;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager};

use crate::TranscriptionCoordinator;
use crate::actions::ACTION_MAP;
use crate::managers::audio::AudioRecordingManager;
use crate::transcription_coordinator::is_transcribe_binding;

/// A dialog that closes on Escape is open in the main window. The page says so
/// (src/hooks/useEscape.ts); a page that loads anew has none.
pub(super) static DIALOG_OPEN: AtomicBool = AtomicBool::new(false);

/// Whether a press of the Cancel shortcut is meant for the dialog in front of the
/// user, not for the take. Any other chord closes no dialog, so it still cancels.
fn closes_dialog(hotkey: &str, dialog_open: bool, main_in_front: bool) -> bool {
    let escape = hotkey.eq_ignore_ascii_case("escape") || hotkey.eq_ignore_ascii_case("esc");
    escape && dialog_open && main_in_front
}

/// Handle a shortcut event from either implementation.
///
/// This function contains the shared logic for:
/// - Looking up the action in ACTION_MAP
/// - Handling the cancel binding (only fires when recording)
/// - Handling push-to-talk mode (start on press, stop on release)
/// - Handling toggle mode (toggle state on press only)
///
/// # Arguments
/// * `app` - The Tauri app handle
/// * `binding_id` - The ID of the binding (e.g., "transcribe", "cancel")
/// * `hotkey_string` - The string representation of the hotkey
/// * `is_pressed` - Whether this is a key press (true) or release (false)
pub fn handle_shortcut_event(
    app: &AppHandle,
    binding_id: &str,
    hotkey_string: &str,
    is_pressed: bool,
) {
    // Transcribe bindings are handled by the coordinator.
    if is_transcribe_binding(binding_id) {
        if let Some(coordinator) = app.try_state::<TranscriptionCoordinator>() {
            coordinator.send_input(binding_id, hotkey_string, is_pressed);
        } else {
            warn!("TranscriptionCoordinator is not initialized");
        }
        return;
    }

    let Some(action) = ACTION_MAP.get(binding_id) else {
        warn!(
            "No action defined in ACTION_MAP for shortcut ID '{}'. Shortcut: '{}', Pressed: {}",
            binding_id, hotkey_string, is_pressed
        );
        return;
    };

    // Cancel binding: only fires while recording or a typing session is active
    if binding_id == "cancel" {
        if !is_pressed {
            return;
        }
        if crate::typing::is_running(app) {
            crate::typing::cancel(app);
            return;
        }
        // The page does not get an Escape that is a global shortcut, so it is told.
        if closes_dialog(
            hotkey_string,
            DIALOG_OPEN.load(Ordering::SeqCst),
            crate::overlay::main_window_in_front(),
        ) {
            let _ = app.emit_to("main", "dialog-escape", ());
            return;
        }
        let audio_manager = app.state::<Arc<AudioRecordingManager>>();
        if audio_manager.is_recording() {
            action.start(app, binding_id, hotkey_string);
        }
        return;
    }

    // Pause / Undo word / Take a picture: act on press, only during a take (they
    // are only registered then anyway). The release ends Undo's hold-to-repeat.
    if matches!(binding_id, "pause" | "undo_word" | "pin_picture") {
        if !is_pressed {
            action.stop(app, binding_id, hotkey_string);
        } else if app.state::<Arc<AudioRecordingManager>>().is_recording() {
            action.start(app, binding_id, hotkey_string);
        }
        return;
    }

    // Remaining bindings (e.g. "test") use simple start/stop on press/release.
    if is_pressed {
        action.start(app, binding_id, hotkey_string);
    } else {
        action.stop(app, binding_id, hotkey_string);
    }
}

/// A press Shortcut Keeper kept on this PC (its release is swallowed; Paste last
/// transcription runs on the release instead, see handle_kept_release in
/// shortcut/mod.rs). A transcribe press carries the guard into
/// the coordinator's queue, which drops it if the session lost the keyboard
/// while it waited.
pub(crate) fn handle_kept_press(
    app: &AppHandle,
    binding_id: &str,
    hotkey_string: &str,
    guard: crate::remote_keys::RemoteGuard,
) {
    if is_transcribe_binding(binding_id) {
        if let Some(coordinator) = app.try_state::<TranscriptionCoordinator>() {
            coordinator.send_kept_input(binding_id, hotkey_string, guard);
        } else {
            warn!("TranscriptionCoordinator is not initialized");
        }
        return;
    }
    handle_shortcut_event(app, binding_id, hotkey_string, true);
}

#[cfg(test)]
mod tests {
    use super::closes_dialog;

    // VCAP-005
    #[test]
    fn escape_belongs_to_the_open_dialog_only_while_the_main_window_is_in_front() {
        // As the two keyboard implementations write it.
        for escape in ["Escape", "escape", "esc"] {
            assert!(closes_dialog(escape, true, true));
            assert!(!closes_dialog(escape, true, false), "another window");
            assert!(!closes_dialog(escape, false, true), "no dialog");
        }
        for other in ["shift+Escape", "ctrl+escape", "F8", ""] {
            assert!(!closes_dialog(other, true, true), "{other}");
        }
    }
}
