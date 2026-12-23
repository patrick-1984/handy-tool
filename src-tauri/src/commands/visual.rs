//! General > Video capture, the pill's camera button, and pictures and video in
//! History. Errors are codes; the window has the texts.

use crate::settings::{get_settings, update_settings, video_capture_fps_or_default};
use crate::visual::ffmpeg::{self, FfmpegStatus};
use crate::visual::frame::{CropRect, Frame};
use crate::visual::session::{PinResult, VisualStatus, refusal};
use crate::visual::source::{self, CaptureWindow};
use crate::visual::store::{Store, VisualNote, VisualNoteSummary, encode};
use crate::visual::{self, describe};
use log::warn;
use serde::Serialize;
use specta::Type;
use std::io;
use std::path::Path;
use std::sync::{Mutex, PoisonError};
use std::time::Instant;
use tauri::AppHandle;

/// Longest side of the preview picture in the chooser.
const PREVIEW_SIDE: u32 = 1600;
/// The same in the list, where it is shown at most 128 wide, on a screen scaled
/// to 200% too.
const MINIATURE_SIDE: u32 = 256;

#[derive(Serialize, Type)]
pub struct VideoCaptureStatus {
    supported: bool,
    reason: Option<String>,
    ffmpeg: FfmpegStatus,
    visual: VisualStatus,
}

#[derive(Serialize, Type)]
pub struct CapturePreview {
    preview_id: u32,
    /// Size of the window; the picture itself can be smaller.
    width: u32,
    height: u32,
    data_url: String,
}

/// Screen, disk and FFmpeg take their time: never on the main thread, nor on one
/// that serves other commands.
async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| e.to_string())?
}

/// The code of an error: `failed`, unless it is that there is nothing.
fn code(failed: &'static str) -> impl Fn(io::Error) -> String {
    move |error| {
        if error.kind() == io::ErrorKind::NotFound {
            return "not_found".into();
        }
        warn!("Video capture: {failed}: {error}");
        failed.into()
    }
}

fn store() -> Result<&'static Store, String> {
    visual::store().ok_or_else(|| "not_found".into())
}

/// Changes pictures or video in History, and lets the windows know.
async fn change<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&Store) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    off_thread(move || {
        let result = work(store()?);
        let _ = tauri::Emitter::emit(&app, "visual-updated", ());
        result
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn get_video_capture_status() -> Result<VideoCaptureStatus, String> {
    off_thread(|| {
        // While it is off, Windows is not even asked.
        let supported = cfg!(windows) && (!visual::enabled() || source::supported());
        Ok(VideoCaptureStatus {
            supported,
            reason: (!supported).then(|| "unsupported".into()),
            ffmpeg: ffmpeg::status(),
            visual: visual::status(),
        })
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn change_video_capture_enabled_setting(
    app: AppHandle,
    enabled: bool,
) -> Result<(), String> {
    off_thread(move || visual::set_enabled(&app, enabled)).await
}

#[tauri::command]
#[specta::specta]
pub async fn change_video_capture_auto_stills_setting(
    app: AppHandle,
    enabled: bool,
) -> Result<(), String> {
    off_thread(move || {
        update_settings(&app, |s| s.video_capture_auto_stills = enabled);
        visual::options_changed();
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn change_video_capture_record_video_setting(
    app: AppHandle,
    enabled: bool,
) -> Result<(), String> {
    off_thread(move || {
        update_settings(&app, |s| s.video_capture_record_video = enabled);
        visual::options_changed();
        visual::look_for_ffmpeg(&app);
        Ok(())
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn change_video_capture_fps_setting(app: AppHandle, fps: u32) -> Result<(), String> {
    if video_capture_fps_or_default(fps.into()) != fps {
        return Err(format!("{fps} pictures per second are not offered"));
    }
    off_thread(move || {
        update_settings(&app, |s| s.video_capture_fps = fps);
        visual::options_changed();
        Ok(())
    })
    .await
}

/// The provider that describes pictures, by its id in the LLM providers; "" for
/// none. Whether it is able to is told when it is asked for one (`describe`).
#[tauri::command]
#[specta::specta]
pub async fn change_video_capture_describe_provider_setting(
    app: AppHandle,
    provider_id: String,
) -> Result<(), String> {
    off_thread(move || {
        let chosen = Some(provider_id).filter(|id| !id.is_empty());
        if let Some(id) = &chosen {
            let providers = get_settings(&app).llm_providers;
            if !providers.iter().any(|p| p.id == *id) {
                return Err("not_found".into());
            }
        }
        update_settings(&app, |s| s.video_capture_describe_provider = chosen);
        Ok(())
    })
    .await
}

/// The ffmpeg.exe the user picked; "" goes back to searching. Tested at once.
#[tauri::command]
#[specta::specta]
pub async fn set_video_capture_ffmpeg_path(
    app: AppHandle,
    path: String,
) -> Result<FfmpegStatus, String> {
    off_thread(move || {
        let chosen = Some(path.trim().to_string()).filter(|path| !path.is_empty());
        update_settings(&app, |s| s.video_capture_ffmpeg_path = chosen);
        looked_for(&app)
    })
    .await
}

/// Looks for FFmpeg, but not while nothing needs it.
fn looked_for(app: &AppHandle) -> Result<FfmpegStatus, String> {
    if !visual::enabled() || !get_settings(app).video_capture_record_video {
        return Ok(ffmpeg::status());
    }
    Ok(ffmpeg::check(app))
}

/// Program names of the windows listed last, for the pill. Titles are not kept.
static LISTED: Mutex<Vec<(u32, String)>> = Mutex::new(Vec::new());

#[tauri::command]
#[specta::specta]
pub async fn list_capture_windows() -> Result<Vec<CaptureWindow>, String> {
    off_thread(|| {
        if !visual::enabled() {
            return Err("off".into());
        }
        let windows = source::list_windows();
        *LISTED.lock().unwrap_or_else(PoisonError::into_inner) = windows
            .iter()
            .map(|window| (window.id, window.app.clone()))
            .collect();
        Ok(windows)
    })
    .await
}

/// The small picture for a line of the window list; none when Windows has none. It
/// goes to the page and nowhere else.
#[tauri::command]
#[specta::specta]
pub async fn get_capture_window_miniature(id: u32) -> Result<Option<String>, String> {
    off_thread(move || {
        if !visual::enabled() {
            return Err("off".into());
        }
        source::miniature(id)
            .map(|frame| data_url(&frame, MINIATURE_SIDE).map_err(code("cannot_capture")))
            .transpose()
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn preview_capture_window(id: u32) -> Result<CapturePreview, String> {
    off_thread(move || {
        if !visual::enabled() {
            return Err("off".into());
        }
        let app = LISTED
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .find(|(listed, app)| *listed == id && !app.is_empty())
            .map(|(_, app)| app.clone());
        let began = Instant::now();
        let (preview_id, frame) = source::preview(id).map_err(refusal)?;
        let preview = CapturePreview {
            preview_id,
            width: frame.width,
            height: frame.height,
            data_url: data_url(&frame, PREVIEW_SIDE).map_err(code("cannot_capture"))?,
        };
        visual::previewed(preview_id, frame, app, began);
        Ok(preview)
    })
    .await
}

/// The picture as a PNG for the webview, at most `most` pixels long.
fn data_url(frame: &Frame, most: u32) -> io::Result<String> {
    let long = frame.width.max(frame.height).max(1);
    let side = |len: u32| {
        let scaled = u64::from(len) * u64::from(most) / u64::from(long);
        u32::try_from(scaled).unwrap_or(most).max(1)
    };
    let small = (long > most).then(|| {
        let (width, height) = (side(frame.width), side(frame.height));
        let mut bgra = Vec::new();
        frame.fit_into(width, height, &mut bgra);
        Frame::new(width, height, bgra)
    });
    let small = small.flatten();
    let png = encode(small.as_ref().unwrap_or(frame))?;
    let base64 = crate::managers::openrouter_transcription::base64_encode(&png);
    Ok(format!("data:image/png;base64,{base64}"))
}

#[tauri::command]
#[specta::specta]
pub async fn approve_capture_window(
    preview_id: u32,
    crop: CropRect,
) -> Result<VisualStatus, String> {
    off_thread(move || visual::approve(preview_id, crop)).await
}

/// Drops a choice made before a take, or stops capturing for this take.
#[tauri::command]
#[specta::specta]
pub async fn clear_capture_approval() -> Result<(), String> {
    visual::clear_approval();
    Ok(())
}

#[tauri::command]
#[specta::specta]
pub async fn pin_picture(app: AppHandle) -> Result<PinResult, String> {
    let asked = Instant::now();
    off_thread(move || Ok(visual::pin(&app, asked))).await
}

/// The takes with pictures or video, newest first.
#[tauri::command]
#[specta::specta]
pub async fn get_visual_index() -> Result<Vec<VisualNoteSummary>, String> {
    off_thread(|| Ok(visual::store().map(Store::index).unwrap_or_default())).await
}

#[tauri::command]
#[specta::specta]
pub async fn get_visual_note(id: String) -> Result<VisualNote, String> {
    off_thread(move || store()?.note(&id).ok_or_else(|| "not_found".into())).await
}

#[tauri::command]
#[specta::specta]
pub async fn delete_visual_item(app: AppHandle, note: String, item: u32) -> Result<(), String> {
    describe::cancel(&note, item);
    change(app, move |store| {
        store
            .delete_item(&note, item)
            .map_err(code("delete_failed"))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn delete_visual_video(app: AppHandle, note: String) -> Result<(), String> {
    change(app, move |store| {
        store.delete_video(&note).map_err(code("delete_failed"))
    })
    .await
}

/// All pictures and the video of one take.
#[tauri::command]
#[specta::specta]
pub async fn delete_visual_note(app: AppHandle, note: String) -> Result<(), String> {
    change(app, move |store| delete_note(store, &note)).await
}

fn delete_note(store: &Store, id: &str) -> Result<(), String> {
    for item in store.note(id).into_iter().flat_map(|note| note.items) {
        describe::cancel(id, item.id);
    }
    store.delete_note(id).map_err(code("delete_failed"))
}

/// Everything there is, of all takes that are over. Returns how many.
#[tauri::command]
#[specta::specta]
pub async fn delete_all_visual_notes(app: AppHandle) -> Result<u32, String> {
    change(app, |store| {
        let mut deleted = 0u32;
        let mut result = Ok(());
        for note in store.index() {
            match delete_note(store, &note.id) {
                Ok(()) => deleted = deleted.saturating_add(1),
                failed => result = failed,
            }
        }
        if store.has_unreadable() {
            warn!("Video capture: a take is left whose manifest cannot be read");
            result = Err("delete_failed".into());
        }
        result.map(|()| deleted)
    })
    .await
}

/// `item`: the number of a picture or "video". `dest_path` comes from the
/// system's Save dialog.
#[tauri::command]
#[specta::specta]
pub async fn save_visual_copy(note: String, item: String, dest_path: String) -> Result<(), String> {
    off_thread(move || {
        store()?
            .copy_to(&note, &item, Path::new(&dest_path))
            .map_err(code("save_failed"))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn describe_visual_item(app: AppHandle, note: String, item: u32) -> Result<(), String> {
    off_thread(move || describe::start(&app, note, item)).await
}

#[tauri::command]
#[specta::specta]
pub async fn cancel_visual_description(note: String, item: u32) -> Result<(), String> {
    describe::cancel(&note, item);
    Ok(())
}

/// Looks for FFmpeg and tests it.
#[tauri::command]
#[specta::specta]
pub async fn check_ffmpeg(app: AppHandle) -> Result<FfmpegStatus, String> {
    off_thread(move || looked_for(&app)).await
}

/// The window chooser that a camera press had opened is closed: back to the window
/// the user works in. `stood` came with the event that opened it.
#[tauri::command]
#[specta::specta]
pub fn leave_window_chooser(app: AppHandle, stood: String) {
    crate::overlay::leave_main_window(&app, &stood);
}

/// Only ever called by a click on Download.
#[tauri::command]
#[specta::specta]
pub async fn download_ffmpeg(app: AppHandle) -> Result<FfmpegStatus, String> {
    if !visual::enabled() {
        return Err("off".into());
    }
    ffmpeg::download(&app).await
}

#[tauri::command]
#[specta::specta]
pub async fn cancel_ffmpeg_download() -> Result<(), String> {
    ffmpeg::cancel_download();
    Ok(())
}
