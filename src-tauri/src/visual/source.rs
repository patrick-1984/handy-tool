//! Where the pictures come from: one window the user picked, and nothing else.
//! The Windows side is `capture_win.rs`; other systems have no source.

#[cfg(windows)]
use super::capture_win as system;
use super::frame::{CropRect, Frame};
use serde::Serialize;

/// One line of the window list.
#[derive(Clone, Debug, Serialize, specta::Type)]
pub struct CaptureWindow {
    pub id: u32,
    pub title: String,
    /// Name of the program without ".exe"; empty when Windows does not tell.
    pub app: String,
    /// Size in pixels of the screen; of a minimised window the size it had.
    pub width: u32,
    pub height: u32,
    pub minimized: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceError {
    /// This system cannot capture a window.
    Unsupported,
    /// The window was closed, or the id is unknown or too old.
    WindowGone,
    Minimized,
    /// Windows said no. The text is Windows' own, without anything of the window.
    Refused(String),
}

/// One running capture. The yellow border goes when it is dropped.
pub trait WindowSource: Send {
    /// The newest picture, cut to `crop`. `Ok(None)`: nothing new since the last
    /// call. Windows sends a picture only when the window changes, so the one
    /// the caller got last still shows the window as it is now; keep it.
    fn latest(&mut self, crop: CropRect) -> Result<Option<Frame>, SourceError>;
    /// Whether the window is still there and still belongs to the same program.
    fn alive(&self) -> bool;
    fn minimized(&self) -> bool;
}

pub fn supported() -> bool {
    #[cfg(windows)]
    return system::supported();
    #[cfg(not(windows))]
    false
}

/// The windows that can be offered, the one in front first. The ids are good for
/// two minutes.
pub fn list_windows() -> Vec<CaptureWindow> {
    #[cfg(windows)]
    return system::list_windows();
    #[cfg(not(windows))]
    Vec::new()
}

/// A picture of a listed window for its line in the list. It starts no capture and
/// changes nothing; `None` when there is none, which is no error. Takes up to 1.5
/// seconds.
pub fn miniature(id: u32) -> Option<Frame> {
    #[cfg(windows)]
    return system::miniature(id);
    #[cfg(not(windows))]
    {
        let _ = id;
        None
    }
}

/// One picture of the whole window for the chooser, and the id to `open` it
/// with. Takes up to two seconds; the capture has ended when it returns. The
/// picture is the caller's, nothing of it stays here.
pub fn preview(id: u32) -> Result<(u32, Frame), SourceError> {
    #[cfg(windows)]
    return system::preview(id);
    #[cfg(not(windows))]
    {
        let _ = id;
        Err(SourceError::Unsupported)
    }
}

/// Starts the capture of a window that was previewed. The id has no age limit:
/// how long a choice is good for is the session's matter. The first picture
/// comes a moment later, for a minimised window once it is restored.
pub fn open(preview_id: u32) -> Result<Box<dyn WindowSource>, SourceError> {
    #[cfg(windows)]
    return system::open(preview_id);
    #[cfg(not(windows))]
    {
        let _ = preview_id;
        Err(SourceError::Unsupported)
    }
}
