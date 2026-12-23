//! Captures one window with Windows.Graphics.Capture.
//!
//! - Windows sends a picture only when the window changes. The pictures are
//!   taken where they arrive and only the newest is kept; asking for them at the
//!   video's rate lost the last change before the window stood still.
//! - The "closed" event of the capture did not come in a test, so `alive` asks
//!   Windows for the window and its program every time.
//! - Windows draws into buffers of a fixed size and cuts a window that outgrows
//!   them. Giving the running capture larger buffers is not enough: a window that
//!   stands still after it has grown was not sent again (measured). A new capture
//!   always begins with a picture, so a grown window gets a new one.
//! - The graphics driver is asked for as little as possible, because a fault in
//!   it can take the whole PC down: one device for all captures, one set of
//!   buffers for each, a limit on the pictures per second, every picture given
//!   back before its buffers go, and a capture that failed is not tried again.
//! - The yellow border Windows draws around a captured window is left alone: it
//!   is how everybody at the PC sees that the window is captured.
//! - The calls work on any thread. The first one puts the process into the
//!   apartment they need (the `windows` crate does that) and it stays there.

use super::frame::{CropRect, Frame, byte_len};
use super::miniature_win;
use super::source::{CaptureWindow, SourceError, WindowSource};
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Graphics::Capture::{
    Direct3D11CaptureFrame, Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession,
};
use windows::Graphics::DirectX::{Direct3D11::IDirect3DDevice, DirectXPixelFormat};
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::{CloseHandle, HMODULE, HWND, LPARAM, RECT};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::{
    D3D11_BOX, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAP_READ,
    D3D11_MAPPED_SUBRESOURCE, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_STAGING,
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11Multithread, ID3D11Texture2D,
};
use windows::Win32::Graphics::Dwm::{
    DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::Threading::{
    GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::Win32::System::WinRT::Direct3D11::{
    CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess,
};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetShellWindow, GetWindowLongW, GetWindowPlacement, GetWindowTextW,
    GetWindowThreadProcessId, IsIconic, IsWindowVisible, WINDOW_EX_STYLE, WINDOWPLACEMENT,
    WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, Interface, Ref};

const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;
/// One picture held here, one on its way, one for Windows to draw into.
const BUFFERS: i32 = 3;
/// Buffers are larger than the window by up to this much, so that dragging its
/// edge does not start a new capture for every pixel.
const ROOM: i32 = 512;
/// New buffers for a growing window at most this often.
const RESTARTS_APART: Duration = Duration::from_secs(1);
/// At most 20 pictures a second (counted in 100 nanoseconds). A video takes 15
/// at most; a film in a large window would be copied at the rate of the screen.
const PICTURES_APART: TimeSpan = TimeSpan { Duration: 500_000 };
/// Some programs hide their window for a moment, and that must not end the video of
/// a take. Less than a second, so that the second look at the window ends it.
const HIDDEN_FOR: Duration = Duration::from_millis(900);
const LIST_IDS_LAST: Duration = Duration::from_secs(15 * 60);
const PREVIEW_WAIT: Duration = Duration::from_secs(2);
/// The same during a take, where the video waits: a later picture is no loss.
const REGROWN_WAIT: Duration = Duration::from_millis(500);

impl From<windows::core::Error> for SourceError {
    fn from(error: windows::core::Error) -> Self {
        SourceError::Refused(error.to_string())
    }
}

pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

// ---------------------------------------------------------------------------
// Which window
// ---------------------------------------------------------------------------

/// A window and the program it belonged to when it was listed: Windows gives a
/// window's number to another window once it is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Target {
    hwnd: isize,
    pid: u32,
}

impl Target {
    fn hwnd(self) -> HWND {
        HWND(self.hwnd as *mut _)
    }

    /// One that its program only hides, as on closing to the tray, is gone for
    /// the user: Windows sends no more pictures of it. A minimised one is visible.
    fn alive(self) -> bool {
        unsafe { IsWindowVisible(self.hwnd()).as_bool() && self.exists() }
    }

    fn exists(self) -> bool {
        owner(self.hwnd()) == self.pid
    }

    fn minimized(self) -> bool {
        unsafe { IsIconic(self.hwnd()).as_bool() }
    }
}

/// Not a tool window, and not one that never takes the focus, such as an overlay:
/// Windows Server 2022 and 2025 refuse to capture those, Windows 11 does not.
fn for_the_user(style: WINDOW_EX_STYLE) -> bool {
    !style.contains(WS_EX_TOOLWINDOW)
        && (!style.contains(WS_EX_NOACTIVATE) || style.contains(WS_EX_APPWINDOW))
}

fn owner(hwnd: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    pid
}

/// What the ids handed to the chooser stand for.
struct Ids {
    last: u32,
    listed: Vec<(u32, Target, Instant)>,
    previewed: Vec<(u32, Target)>,
}

static IDS: Mutex<Ids> = Mutex::new(Ids {
    last: 0,
    listed: Vec::new(),
    previewed: Vec::new(),
});

impl Ids {
    fn next(&mut self) -> u32 {
        self.last = self.last.wrapping_add(1);
        self.last
    }

    fn list(&mut self, target: Target, now: Instant) -> u32 {
        let id = self.next();
        self.listed.push((id, target, now));
        id
    }

    fn listed(&mut self, id: u32, now: Instant) -> Option<Target> {
        self.listed
            .retain(|(_, _, at)| now.saturating_duration_since(*at) < LIST_IDS_LAST);
        self.listed
            .iter()
            .find_map(|(known, target, _)| (*known == id).then_some(*target))
    }

    fn preview(&mut self, target: Target) -> u32 {
        let id = self.next();
        self.previewed.push((id, target));
        id
    }

    fn previewed(&self, id: u32) -> Option<Target> {
        self.previewed
            .iter()
            .find_map(|(known, target)| (*known == id).then_some(*target))
    }
}

struct Listed {
    target: Target,
    title: String,
    width: u32,
    height: u32,
}

/// The windows somebody at the PC would call a window: visible, with a title,
/// not one of the small tool windows, not on another desktop or put to sleep by
/// Windows, not the desktop itself, and none of the program `without`.
fn windows_without(without: u32) -> Vec<Listed> {
    unsafe extern "system" fn collect(hwnd: HWND, all: LPARAM) -> BOOL {
        let all = unsafe { &mut *(all.0 as *mut Vec<HWND>) };
        all.push(hwnd);
        true.into()
    }
    let mut all: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&raw mut all as isize));
    }
    let desktop = unsafe { GetShellWindow() };
    all.into_iter()
        .filter(|hwnd| *hwnd != desktop)
        .filter_map(|hwnd| {
            let pid = owner(hwnd);
            let offered = unsafe {
                pid != without
                    && IsWindowVisible(hwnd).as_bool()
                    && for_the_user(WINDOW_EX_STYLE(GetWindowLongW(hwnd, GWL_EXSTYLE) as u32))
                    && dwm::<u32>(hwnd, DWMWA_CLOAKED).unwrap_or(0) == 0
            };
            let target = Target {
                hwnd: hwnd.0 as isize,
                pid,
            };
            let title = if offered { title(hwnd) } else { String::new() };
            let (width, height) = size(target)?;
            (!title.trim().is_empty()).then_some(Listed {
                target,
                title,
                width,
                height,
            })
        })
        .collect()
}

fn title(hwnd: HWND) -> String {
    let mut buf = [0u16; 512];
    let len = unsafe { GetWindowTextW(hwnd, &mut buf) };
    String::from_utf16_lossy(buf.get(..len.max(0) as usize).unwrap_or_default())
}

/// Size as it is captured, in pixels of the screen whatever the scaling is.
fn size(target: Target) -> Option<(u32, u32)> {
    let rect = if target.minimized() {
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        unsafe { GetWindowPlacement(target.hwnd(), &mut placement).ok()? };
        placement.rcNormalPosition
    } else {
        dwm::<RECT>(target.hwnd(), DWMWA_EXTENDED_FRAME_BOUNDS)?
    };
    let side = |from: i32, to: i32| to.checked_sub(from).filter(|len| *len > 0);
    Some((
        side(rect.left, rect.right)? as u32,
        side(rect.top, rect.bottom)? as u32,
    ))
}

pub(super) fn dwm<T: Copy + Default>(hwnd: HWND, attribute: DWMWINDOWATTRIBUTE) -> Option<T> {
    let mut value = T::default();
    unsafe {
        DwmGetWindowAttribute(
            hwnd,
            attribute,
            (&raw mut value).cast(),
            size_of::<T>() as u32,
        )
        .ok()?;
    }
    Some(value)
}

fn program(pid: u32) -> Option<String> {
    let mut buf = [0u16; 512];
    let mut len = buf.len() as u32;
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let name = windows::core::PWSTR(buf.as_mut_ptr());
        let done = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, name, &mut len);
        let _ = CloseHandle(process);
        done.ok()?;
    }
    let path = String::from_utf16_lossy(buf.get(..len as usize)?);
    let stem = std::path::Path::new(&path).file_stem()?;
    Some(stem.to_string_lossy().into_owned())
}

// ---------------------------------------------------------------------------
// What source.rs offers
// ---------------------------------------------------------------------------

/// Asking takes Windows 80 ms and leaves a handle open every time, so a yes is
/// remembered.
pub fn supported() -> bool {
    static YES: AtomicBool = AtomicBool::new(false);
    if !YES.load(Ordering::Relaxed) {
        let yes = GraphicsCaptureSession::IsSupported().unwrap_or(false);
        YES.store(yes, Ordering::Relaxed);
    }
    YES.load(Ordering::Relaxed)
}

pub fn list_windows() -> Vec<CaptureWindow> {
    let found = windows_without(unsafe { GetCurrentProcessId() });
    let now = Instant::now();
    let mut ids = lock(&IDS);
    found
        .into_iter()
        .map(|window| CaptureWindow {
            id: ids.list(window.target, now),
            app: program(window.target.pid).unwrap_or_default(),
            minimized: window.target.minimized(),
            title: window.title,
            width: window.width,
            height: window.height,
        })
        .collect()
}

pub fn miniature(id: u32) -> Option<Frame> {
    let target = lock(&IDS).listed(id, Instant::now())?;
    // Of a minimised window there is only its title bar.
    let there = || target.alive() && !target.minimized();
    let picture = there().then(|| miniature_win::draw(target.hwnd))?;
    picture.filter(|_| there())
}

pub fn preview(id: u32) -> Result<(u32, Frame), SourceError> {
    let target = lock(&IDS)
        .listed(id, Instant::now())
        .ok_or(SourceError::WindowGone)?;
    let picture = one_picture(target)?;
    Ok((lock(&IDS).preview(target), picture))
}

pub fn open(preview_id: u32) -> Result<Box<dyn WindowSource>, SourceError> {
    let target = lock(&IDS)
        .previewed(preview_id)
        .ok_or(SourceError::WindowGone)?;
    Ok(Box::new(Capture::start(target)?))
}

fn one_picture(target: Target) -> Result<Frame, SourceError> {
    if target.alive() && target.minimized() {
        return Err(SourceError::Minimized);
    }
    let mut capture = Capture::start(target)?;
    let picture = match capture.newest(PREVIEW_WAIT) {
        Some(arrived) => capture.read(&arrived, CropRect::FULL)?,
        None => None,
    };
    picture.ok_or_else(|| SourceError::Refused("no picture came".into()))
}

// ---------------------------------------------------------------------------
// The capture
// ---------------------------------------------------------------------------

/// A picture still in the graphics memory. Dropping it gives its buffer back;
/// after that its texture must not be kept, so it is only fetched for reading.
struct Arrived {
    frame: Direct3D11CaptureFrame,
    size: SizeInt32,
    /// Not cut off by buffers smaller than the window.
    whole: bool,
}

impl Arrived {
    fn new(frame: Direct3D11CaptureFrame, buffers: SizeInt32) -> windows::core::Result<Arrived> {
        // Made first, so that the picture is given back after an error too.
        let mut arrived = Arrived {
            frame,
            size: SizeInt32::default(),
            whole: false,
        };
        let size = arrived.frame.ContentSize()?;
        arrived.size = size;
        arrived.whole = size.Width <= buffers.Width && size.Height <= buffers.Height;
        Ok(arrived)
    }
}

impl Drop for Arrived {
    fn drop(&mut self) {
        let _ = self.frame.Close();
    }
}

/// Where the thread of Windows leaves the newest picture.
#[derive(Default)]
struct Newest {
    arrived: Option<Arrived>,
    /// The pool is about to be closed: nothing is taken out of it any more.
    over: bool,
}

/// The pictures of one window, in buffers of one size. Dropping it ends them.
struct Pictures {
    pool: Direct3D11CaptureFramePool,
    session: GraphicsCaptureSession,
    newest: Arc<Mutex<Newest>>,
    /// Where the marked area is copied to for reading; as large as a buffer.
    readable: ID3D11Texture2D,
}

impl Drop for Pictures {
    fn drop(&mut self) {
        let last = {
            let mut newest = lock(&self.newest);
            newest.over = true;
            newest.arrived.take()
        };
        // The picture goes back while its pool is still there.
        drop(last);
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

impl Pictures {
    fn start(
        graphics: &Graphics,
        item: &GraphicsCaptureItem,
        window: SizeInt32,
    ) -> Result<Pictures, SourceError> {
        // A minimised window can have no size at all, and buffers need one.
        let (width, height) = (window.Width.max(1), window.Height.max(1));
        if byte_len(width as u32, height as u32).is_none() {
            return Err(too_large(width as u32, height as u32));
        }
        let side = |len: i32| (len + ROOM - 1) / ROOM * ROOM;
        let size = SizeInt32 {
            Width: side(width),
            Height: side(height),
        };
        let readable = graphics.readable(size)?;
        let device: IDXGIDevice = graphics.device.cast()?;
        let device = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&device)? };
        let device: IDirect3DDevice = device.cast()?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&device, FORMAT, BUFFERS, size)?;
        let session = pool.CreateCaptureSession(item).inspect_err(|_| {
            let _ = pool.Close();
        })?;
        // From here on every way out closes the session and the pool.
        let pictures = Pictures {
            pool,
            session,
            newest: Arc::default(),
            readable,
        };
        let newest = Arc::clone(&pictures.newest);
        pictures.pool.FrameArrived(&TypedEventHandler::new(
            move |pool: Ref<Direct3D11CaptureFramePool>, _| {
                if let Some(pool) = pool.as_ref() {
                    keep_newest(pool, &newest, size);
                }
                Ok(())
            },
        ))?;
        // Windows before 11 24H2 does not know this and sends every change.
        let _ = pictures.session.SetMinUpdateInterval(PICTURES_APART);
        pictures.session.StartCapture()?;
        Ok(pictures)
    }

    fn first(&self, wait: Duration) -> Option<Arrived> {
        let started = Instant::now();
        loop {
            let arrived = lock(&self.newest).arrived.take();
            if arrived.is_some() || started.elapsed() >= wait {
                return arrived;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

struct Capture {
    target: Target,
    graphics: Arc<Graphics>,
    item: GraphicsCaptureItem,
    pictures: Option<Pictures>,
    /// When `pictures` began.
    began: Instant,
    /// The size of the window since it no longer fits into the buffers.
    outgrown: Option<SizeInt32>,
    /// Since when the window was seen hidden.
    hidden: Cell<Option<Instant>>,
}

impl Drop for Capture {
    fn drop(&mut self) {
        self.end();
    }
}

impl Capture {
    fn start(target: Target) -> Result<Capture, SourceError> {
        if !target.alive() {
            return Err(SourceError::WindowGone);
        }
        if !supported() {
            return Err(SourceError::Unsupported);
        }
        let graphics = graphics()?;
        let item: windows::core::Result<GraphicsCaptureItem> = unsafe {
            windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>()?
                .CreateForWindow(target.hwnd())
        };
        // A window that is being closed is refused as well.
        let item = item.map_err(|error| {
            if target.alive() {
                SourceError::from(error)
            } else {
                SourceError::WindowGone
            }
        })?;
        let size = item.Size()?;
        let mut capture = Capture {
            target,
            graphics,
            item,
            pictures: None,
            began: Instant::now(),
            outgrown: None,
            hidden: Cell::new(None),
        };
        capture.begin(size)?;
        Ok(capture)
    }

    /// The old buffers go before the new ones come: never two sets of them.
    fn begin(&mut self, window: SizeInt32) -> Result<(), SourceError> {
        self.end();
        self.outgrown = None;
        self.began = Instant::now();
        self.pictures = Some(Pictures::start(&self.graphics, &self.item, window)?);
        Ok(())
    }

    fn end(&mut self) {
        if let Some(pictures) = self.pictures.take() {
            drop(pictures);
            // The device lives on and would free the buffers only with its next work.
            unsafe { lock(&self.graphics.context).Flush() };
        }
    }

    /// The newest picture. One that was cut off is given back at once; what is
    /// kept is the size the window has now.
    fn newest(&mut self, wait: Duration) -> Option<Arrived> {
        let arrived = self.pictures.as_ref()?.first(wait)?;
        self.outgrown = (!arrived.whole).then_some(arrived.size);
        arrived.whole.then_some(arrived)
    }

    /// Copies the marked area, and only it, out of the graphics memory.
    fn read(&self, arrived: &Arrived, crop: CropRect) -> Result<Option<Frame>, SourceError> {
        let Some(pictures) = &self.pictures else {
            return Ok(None);
        };
        // The buffer can be larger than the window; the rest of it is leftovers.
        let width = arrived.size.Width.max(0) as u32;
        let height = arrived.size.Height.max(0) as u32;
        let Some((x, y, w, h)) = crop.pixels(width, height) else {
            return Ok(None);
        };
        let len = byte_len(w, h).ok_or_else(|| too_large(w, h))?;
        let picture: ID3D11Texture2D = unsafe {
            arrived
                .frame
                .Surface()?
                .cast::<IDirect3DDxgiInterfaceAccess>()?
                .GetInterface()?
        };
        let area = D3D11_BOX {
            left: x,
            top: y,
            front: 0,
            right: x + w,
            bottom: y + h,
            back: 1,
        };
        let row_len = w as usize * 4;
        let mut bgra = Vec::with_capacity(len);
        let readable = &pictures.readable;
        // One reader at a time: copy, map and unmap belong together.
        let context = lock(&self.graphics.context);
        unsafe {
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            context.CopySubresourceRegion(readable, 0, 0, 0, 0, &picture, 0, Some(&area));
            context.Map(readable, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            for row in 0..h as usize {
                let start = map.pData.cast::<u8>().add(row * map.RowPitch as usize);
                bgra.extend_from_slice(std::slice::from_raw_parts(start, row_len));
            }
            context.Unmap(readable, 0);
        }
        Ok(Frame::new(w, h, bgra))
    }
}

fn too_large(width: u32, height: u32) -> SourceError {
    SourceError::Refused(format!("too large: {width} x {height}"))
}

impl WindowSource for Capture {
    fn latest(&mut self, crop: CropRect) -> Result<Option<Frame>, SourceError> {
        if !self.alive() {
            return Err(SourceError::WindowGone);
        }
        let mut arrived = self.newest(Duration::ZERO);
        if let Some(window) = self.outgrown
            && self.began.elapsed() >= RESTARTS_APART
        {
            self.begin(window)?;
            arrived = self.newest(REGROWN_WAIT);
        }
        match arrived {
            Some(arrived) => self.read(&arrived, crop),
            None => {
                // Nothing new comes from a driver that was reset, and that must not
                // pass for a window that stands still.
                unsafe { self.graphics.device.GetDeviceRemovedReason()? };
                Ok(None)
            }
        }
    }

    fn alive(&self) -> bool {
        if self.target.alive() {
            self.hidden.set(None);
            return true;
        }
        let since = self.hidden.get().unwrap_or_else(Instant::now);
        self.hidden.set(Some(since));
        self.target.exists() && since.elapsed() < HIDDEN_FOR
    }

    fn minimized(&self) -> bool {
        self.target.minimized()
    }
}

/// Runs on a thread of Windows for every picture.
fn keep_newest(pool: &Direct3D11CaptureFramePool, newest: &Mutex<Newest>, buffers: SizeInt32) {
    loop {
        let older = {
            let mut newest = lock(newest);
            if newest.over {
                return;
            }
            let Ok(frame) = pool.TryGetNextFrame() else {
                return;
            };
            match Arrived::new(frame, buffers) {
                Ok(arrived) => newest.arrived.replace(arrived),
                Err(_) => None,
            }
        };
        // Given back after the lock is free again.
        drop(older);
    }
}

/// The graphics device. Making one is the most a capture asks of the driver, so
/// all captures share the first one and it stays until Handy ends.
struct Graphics {
    device: ID3D11Device,
    context: Mutex<ID3D11DeviceContext>,
}

impl Graphics {
    /// A texture this program can read.
    fn readable(&self, size: SizeInt32) -> Result<ID3D11Texture2D, SourceError> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size.Width as u32,
            Height: size.Height as u32,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_STAGING,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            ..Default::default()
        };
        let mut texture = None;
        unsafe {
            self.device
                .CreateTexture2D(&desc, None, Some(&mut texture))?;
        }
        texture.ok_or_else(|| SourceError::Refused("no texture".into()))
    }
}

/// The graphics card, or Windows' own software drawing where there is none.
fn graphics() -> Result<Arc<Graphics>, SourceError> {
    static SHARED: Mutex<Option<Arc<Graphics>>> = Mutex::new(None);
    let mut shared = lock(&SHARED);
    if let Some(graphics) = shared.as_ref() {
        // Not when the driver was reset or replaced since: then it is lost.
        if unsafe { graphics.device.GetDeviceRemovedReason() }.is_ok() {
            return Ok(Arc::clone(graphics));
        }
    }
    *shared = None;
    let create = |kind| {
        let (mut device, mut context) = (None, None);
        unsafe {
            D3D11CreateDevice(
                None,
                kind,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
        }
        Ok::<_, windows::core::Error>(device.zip(context))
    };
    let (device, context) = create(D3D_DRIVER_TYPE_HARDWARE)
        .or_else(|_| create(D3D_DRIVER_TYPE_WARP))?
        .ok_or_else(|| SourceError::Refused("no graphics device".into()))?;
    // Windows uses the device on its own thread while we copy on ours.
    unsafe {
        let _ = context
            .cast::<ID3D11Multithread>()?
            .SetMultithreadProtected(true);
    }
    let graphics = Arc::new(Graphics {
        device,
        context: Mutex::new(context),
    });
    *shared = Some(Arc::clone(&graphics));
    Ok(graphics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::{COLORREF, LRESULT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        BeginPaint, CreateSolidBrush, DeleteObject, EndPaint, FillRect, InvalidateRect, PAINTSTRUCT,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{HSTRING, w};

    const RED: [u8; 4] = [0, 0, 255, 255];
    const GREEN: [u8; 4] = [0, 255, 0, 255];
    const BLUE: [u8; 4] = [255, 0, 0, 255];

    /// A window of the test: its left third is red, the rest has a colour that
    /// can be changed. It never takes the focus and lies behind all others.
    struct TestWindow {
        target: Target,
        thread: Option<std::thread::JoinHandle<()>>,
    }

    impl TestWindow {
        fn open(title: &str, width: i32, height: i32, style: WINDOW_EX_STYLE) -> TestWindow {
            unsafe extern "system" fn proc(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
                unsafe {
                    match msg {
                        WM_PAINT => {
                            let mut ps = PAINTSTRUCT::default();
                            let dc = BeginPaint(h, &mut ps);
                            let mut all = RECT::default();
                            GetClientRect(h, &mut all).unwrap();
                            let third = all.right / 3;
                            let left = RECT {
                                right: third,
                                ..all
                            };
                            let rest = RECT { left: third, ..all };
                            let colour = GetWindowLongPtrW(h, GWLP_USERDATA) as u32;
                            for (part, colour) in [(left, 0x0000ff), (rest, colour)] {
                                let brush = CreateSolidBrush(COLORREF(colour));
                                FillRect(dc, &part, brush);
                                let _ = DeleteObject(brush.into());
                            }
                            let _ = EndPaint(h, &ps);
                            LRESULT(0)
                        }
                        WM_DESTROY => {
                            PostQuitMessage(0);
                            LRESULT(0)
                        }
                        _ => DefWindowProcW(h, msg, w, l),
                    }
                }
            }
            let title = HSTRING::from(title);
            let (tell, told) = std::sync::mpsc::channel();
            let thread = std::thread::spawn(move || unsafe {
                let module = GetModuleHandleW(None).unwrap().into();
                let class = WNDCLASSW {
                    lpfnWndProc: Some(proc),
                    hInstance: module,
                    lpszClassName: w!("HandyCaptureTest"),
                    style: CS_HREDRAW | CS_VREDRAW,
                    ..Default::default()
                };
                RegisterClassW(&class); // only the first one counts
                let hwnd = CreateWindowExW(
                    style,
                    class.lpszClassName,
                    &title,
                    WS_POPUP,
                    120,
                    120,
                    width,
                    height,
                    None,
                    None,
                    Some(module),
                    None,
                )
                .unwrap();
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0x00ff00);
                let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW;
                SetWindowPos(hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, flags).unwrap();
                tell.send(hwnd.0 as isize).unwrap();
                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    DispatchMessageW(&msg);
                }
            });
            let target = Target {
                hwnd: told.recv().unwrap(),
                pid: std::process::id(),
            };
            TestWindow {
                target,
                thread: Some(thread),
            }
        }

        /// Paints once; after that the window is still again.
        fn paint(&self, [b, g, r, _]: [u8; 4]) {
            let colour = isize::from(r) | isize::from(g) << 8 | isize::from(b) << 16;
            unsafe {
                SetWindowLongPtrW(self.target.hwnd(), GWLP_USERDATA, colour);
                let _ = InvalidateRect(Some(self.target.hwnd()), None, false);
            }
        }

        fn resize(&self, width: i32, height: i32) {
            let flags = SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE;
            unsafe { SetWindowPos(self.target.hwnd(), None, 0, 0, width, height, flags).unwrap() };
        }

        fn to_the_back(&self) {
            let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
            let hwnd = self.target.hwnd();
            unsafe { SetWindowPos(hwnd, Some(HWND_BOTTOM), 0, 0, 0, 0, flags).unwrap() };
        }

        fn show(&self, how: SHOW_WINDOW_CMD) {
            unsafe {
                let _ = ShowWindow(self.target.hwnd(), how);
            }
        }

        fn close(&mut self) {
            unsafe {
                let _ = PostMessageW(Some(self.target.hwnd()), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            if let Some(thread) = self.thread.take() {
                thread.join().unwrap();
            }
        }
    }

    impl Drop for TestWindow {
        fn drop(&mut self) {
            self.close();
        }
    }

    fn px(frame: &Frame, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * frame.width + x) * 4) as usize;
        frame.bgra[at..at + 4].try_into().unwrap()
    }

    /// The newest picture after everything has settled.
    fn settled(capture: &mut Capture, crop: CropRect) -> Option<Frame> {
        let mut last = None;
        for _ in 0..40 {
            std::thread::sleep(Duration::from_millis(20));
            last = capture.latest(crop).unwrap().or(last);
        }
        last
    }

    // VCAP-002, VCAP-006
    #[test]
    fn an_id_stands_for_one_window_and_a_listed_one_ends_after_a_while() {
        let mut ids = Ids {
            last: 0,
            listed: Vec::new(),
            previewed: Vec::new(),
        };
        let (a, b) = (Target { hwnd: 1, pid: 7 }, Target { hwnd: 2, pid: 7 });
        let start = Instant::now();
        let first = ids.list(a, start);
        let second = ids.list(b, start + LIST_IDS_LAST / 2);
        let preview = ids.preview(a);
        let almost = LIST_IDS_LAST - Duration::from_secs(1);
        assert_eq!(ids.listed(first, start + almost), Some(a));
        assert_eq!(ids.listed(first, start + LIST_IDS_LAST), None);
        assert_eq!(ids.listed(second, start + LIST_IDS_LAST), Some(b));
        assert_eq!(ids.previewed(preview), Some(a));
        // One kind of id is no good as the other.
        assert_eq!(ids.previewed(second), None);
        assert_eq!(ids.listed(preview, start), None);
    }

    // VCAP-006
    #[test]
    fn a_window_that_is_gone_or_belongs_to_another_program_is_refused() {
        let gone = Target { hwnd: 0, pid: 0 };
        assert!(!gone.alive());
        assert_eq!(one_picture(gone).unwrap_err(), SourceError::WindowGone);
        assert_eq!(preview(u32::MAX).unwrap_err(), SourceError::WindowGone);
        assert_eq!(open(u32::MAX).err(), Some(SourceError::WindowGone));
        // The desktop's window exists, but not in this process.
        let other = Target {
            hwnd: unsafe { GetDesktopWindow() }.0 as isize,
            pid: std::process::id(),
        };
        assert!(!other.alive());
    }

    // VCAP-019
    #[test]
    #[ignore = "opens and captures windows: never on a PC somebody works on"]
    fn the_list_holds_ordinary_windows_only_and_none_of_handy() {
        let none = WINDOW_EX_STYLE(0);
        let window = TestWindow::open("Handy capture test: listed", 240, 120, none);
        let tool = TestWindow::open("Handy capture test: tool", 200, 100, WS_EX_TOOLWINDOW);
        let overlay = TestWindow::open("Handy capture test: overlay", 200, 100, WS_EX_NOACTIVATE);
        let untitled = TestWindow::open("", 200, 100, none);
        let hidden = TestWindow::open("Handy capture test: hidden", 200, 100, none);
        hidden.show(SW_HIDE);

        let all = windows_without(0);
        let listed = |window: &TestWindow| all.iter().find(|w| w.target == window.target);
        let found = listed(&window).expect("the ordinary window");
        assert_eq!((found.width, found.height), (240, 120));
        assert!(listed(&tool).is_none() && listed(&untitled).is_none());
        assert!(listed(&hidden).is_none() && listed(&overlay).is_none());
        let desktop = unsafe { GetShellWindow() }.0 as isize;
        assert!(all.iter().all(|w| w.target.hwnd != desktop));

        window.show(SW_SHOWMINNOACTIVE);
        assert!(window.target.minimized());
        assert_eq!(size(window.target), Some((240, 120)));
        assert_eq!(
            one_picture(window.target).unwrap_err(),
            SourceError::Minimized
        );

        let own = std::process::id();
        assert!(windows_without(own).iter().all(|w| w.target.pid != own));
    }

    // VCAP-038, VCAP-040
    #[test]
    #[ignore = "opens and captures windows: never on a PC somebody works on"]
    fn a_miniature_shows_the_window_and_nothing_that_covers_it() {
        let none = WINDOW_EX_STYLE(0);
        let window = TestWindow::open("Handy capture test: miniature", 300, 150, none);
        let id = lock(&IDS).list(window.target, Instant::now());
        // The window paints on a thread of its own.
        let drawn = |wanted: [u8; 4]| {
            let began = Instant::now();
            loop {
                let picture = miniature(id);
                let right = picture.as_ref().is_some_and(|frame| {
                    let rgb = |x, y| px(frame, x, y)[..3].to_vec();
                    (frame.width, frame.height) == (300, 150)
                        && (rgb(5, 5), rgb(295, 145)) == (RED[..3].to_vec(), wanted[..3].to_vec())
                });
                if right || began.elapsed() > Duration::from_secs(5) {
                    return right;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        };
        assert!(drawn(GREEN));

        let cover = TestWindow::open("Handy capture test: cover", 320, 170, none);
        window.to_the_back();
        window.paint(BLUE);
        assert!(drawn(BLUE), "covered");
        drop(cover);

        let keep_out = |how| unsafe {
            // Only the program of a window may ask for this, from any thread.
            SetWindowDisplayAffinity(window.target.hwnd(), how).unwrap();
        };
        keep_out(WDA_EXCLUDEFROMCAPTURE);
        assert_eq!(miniature(id), None, "kept out of pictures by its program");
        keep_out(WDA_NONE);
        assert!(drawn(BLUE));

        window.show(SW_SHOWMINNOACTIVE);
        assert_eq!(miniature(id), None, "minimised");
        assert_eq!(miniature(u32::MAX), None, "never listed");
    }

    // VCAP-006, VCAP-007, VCAP-010, VCAP-020
    #[test]
    #[ignore = "opens and captures windows: never on a PC somebody works on"]
    fn a_window_is_captured_as_it_is_until_it_is_closed() {
        let none = WINDOW_EX_STYLE(0);
        let mut window = TestWindow::open("Handy capture test", 300, 150, none);
        let id = lock(&IDS).list(window.target, Instant::now());
        let (preview_id, whole) = preview(id).unwrap();
        assert_eq!((whole.width, whole.height), (300, 150));
        assert_eq!((px(&whole, 5, 5), px(&whole, 295, 145)), (RED, GREEN));
        assert!(open(preview_id).unwrap().alive());

        // Only the marked area: nothing of the red third.
        let crop = CropRect {
            x: 1.0 / 3.0,
            y: 0.0,
            w: 2.0 / 3.0,
            h: 1.0,
        };
        let only =
            |frame: &Frame, colour| frame.bgra.as_chunks::<4>().0.iter().all(|p| *p == colour);
        let mut capture = Capture::start(window.target).unwrap();
        let frame = settled(&mut capture, crop).expect("first picture");
        assert_eq!((frame.width, frame.height), (200, 150));
        assert!(only(&frame, GREEN));

        // Still: nothing new. One last change: it arrives.
        assert_eq!(settled(&mut capture, crop), None);
        window.paint(BLUE);
        let frame = settled(&mut capture, crop).expect("the last change");
        assert!(only(&frame, BLUE));

        // Covered by another window: that one is not in the picture.
        let cover = TestWindow::open("Handy capture test: cover", 320, 170, none);
        window.to_the_back();
        window.paint(GREEN);
        let frame = settled(&mut capture, crop).expect("covered");
        assert!(only(&frame, GREEN));
        drop(cover);

        // Larger than the buffers, then smaller, each once and then still: the
        // whole window.
        for (width, height) in [(ROOM + 88, 180), (240, 120)] {
            window.resize(width, height);
            let frame = settled(&mut capture, crop).expect("resized");
            let (w, h) = (width as u32 / 3 * 2, height as u32);
            assert_eq!((frame.width, frame.height), (w, h));
            assert!(only(&frame, GREEN));
        }

        // Minimised: no picture. A capture that begins now gets one afterwards.
        window.show(SW_SHOWMINNOACTIVE);
        assert_eq!(settled(&mut capture, crop), None);
        assert!(capture.minimized() && capture.alive());
        let mut second = Capture::start(window.target).unwrap();
        assert_eq!(settled(&mut second, crop), None);
        window.show(SW_SHOWNOACTIVATE);
        window.to_the_back();
        let frame = settled(&mut second, crop).expect("restored");
        assert_eq!((frame.width, frame.height), (160, 120));
        drop(second);
        window.paint(BLUE);
        let frame = settled(&mut capture, crop).expect("restored");
        assert_eq!((frame.width, frame.height), (160, 120));
        assert!(only(&frame, BLUE) && !capture.minimized());

        window.show(SW_HIDE);
        assert!(capture.alive(), "hidden for a moment");
        std::thread::sleep(HIDDEN_FOR);
        assert!(!capture.alive());
        window.show(SW_SHOWNOACTIVATE);
        assert!(capture.alive());

        window.close();
        assert!(!capture.alive());
        assert_eq!(capture.latest(crop), Err(SourceError::WindowGone));
        assert_eq!(open(preview_id).err(), Some(SourceError::WindowGone));
    }
}
