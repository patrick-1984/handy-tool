//! The small picture of a window for the window list.
//!
//! Not made with the capture of `capture_win.rs`: that one draws a yellow border
//! around every window it looks at and asks the graphics driver for buffers, and
//! the list would do so for twenty windows in a row. Windows hands out the
//! picture it has of a window anyway (`PrintWindow`), also of a covered one.
//!
//! The picture is only shown in the list. Nothing here keeps it.

use super::capture_win::{dwm, lock};
use super::frame::{Frame, byte_len};
use std::sync::{Mutex, mpsc};
use std::time::Duration;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::DWMWA_EXTENDED_FRAME_BOUNDS;
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, CreateDIBSection,
    DIB_RGB_COLORS, DeleteDC, DeleteObject, GdiFlush, GetCurrentObject, GetObjectW, GetWindowDC,
    HBITMAP, HDC, HGDIOBJ, OBJ_BITMAP, ReleaseDC, SelectObject,
};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PrintWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowDisplayAffinity, GetWindowRect, IsHungAppWindow, PW_RENDERFULLCONTENT, WDA_NONE,
};

/// The program of the window takes part in the drawing, and one that hangs does
/// not answer. The list goes on without its picture.
const WAIT: Duration = Duration::from_millis(1500);

/// Windows enlarges a program to 500% at most. A picture smaller than a fifth of
/// its window is not one of the window.
const SMALLEST: f64 = 0.19;

/// `None`: the program does not answer, does not want its window in pictures, or
/// Windows has nothing but an empty area of it. One window at a time.
pub(super) fn draw(hwnd: isize) -> Option<Frame> {
    within(WAIT, hwnd, move || picture(HWND(hwnd as *mut _)))
}

/// Runs `work` on a thread of its own. One that is still not back when its time
/// is over is left alone, and its window is not asked again before it is.
fn within(
    wait: Duration,
    hwnd: isize,
    work: impl FnOnce() -> Option<Frame> + Send + 'static,
) -> Option<Frame> {
    static ONE: Mutex<()> = Mutex::new(());
    static ASKED: Mutex<Vec<isize>> = Mutex::new(Vec::new());
    let _one = lock(&ONE);
    if lock(&ASKED).contains(&hwnd) {
        return None;
    }
    lock(&ASKED).push(hwnd);
    let answered = move || lock(&ASKED).retain(|asked| *asked != hwnd);
    let (tell, told) = mpsc::channel();
    let thread = std::thread::Builder::new().name("miniature".into());
    let started = thread.spawn(move || {
        let picture = work();
        answered();
        let _ = tell.send(picture);
    });
    if started.is_err() {
        answered();
    }
    told.recv_timeout(wait).ok().flatten()
}

/// What has to be given back to Windows, in the order it is dropped.
struct Canvas {
    hwnd: HWND,
    window: HDC,
    memory: HDC,
    bitmap: HBITMAP,
    before: HGDIOBJ,
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            if !self.before.is_invalid() {
                SelectObject(self.memory, self.before);
            }
            if !self.bitmap.is_invalid() {
                let _ = DeleteObject(self.bitmap.into());
            }
            if !self.memory.is_invalid() {
                let _ = DeleteDC(self.memory);
            }
            if !self.window.is_invalid() {
                ReleaseDC(Some(self.hwnd), self.window);
            }
        }
    }
}

fn picture(hwnd: HWND) -> Option<Frame> {
    let mut wants = 0;
    unsafe {
        if IsHungAppWindow(hwnd).as_bool() {
            return None;
        }
        // A password manager, for example, keeps its window out of pictures.
        GetWindowDisplayAffinity(hwnd, &mut wants).ok()?;
    }
    if wants != WDA_NONE.0 {
        return None;
    }
    let mut outer = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut outer).ok()? };
    let (width, height) = (
        outer.right.checked_sub(outer.left)?,
        outer.bottom.checked_sub(outer.top)?,
    );
    let len = byte_len(u32::try_from(width).ok()?, u32::try_from(height).ok()?)?;

    let mut canvas = Canvas {
        hwnd,
        window: unsafe { GetWindowDC(Some(hwnd)) },
        memory: HDC::default(),
        bitmap: HBITMAP::default(),
        before: HGDIOBJ::default(),
    };
    if canvas.window.is_invalid() {
        return None;
    }
    canvas.memory = unsafe { CreateCompatibleDC(Some(canvas.window)) };
    if canvas.memory.is_invalid() {
        return None;
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // the first row is the top one
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    canvas.bitmap = unsafe {
        CreateDIBSection(
            Some(canvas.window),
            &info,
            DIB_RGB_COLORS,
            &mut bits,
            None,
            0,
        )
        .ok()?
    };
    if bits.is_null() {
        return None;
    }
    let bgra = unsafe {
        canvas.before = SelectObject(canvas.memory, canvas.bitmap.into());
        let how = PRINT_WINDOW_FLAGS(PW_RENDERFULLCONTENT);
        if !PrintWindow(hwnd, canvas.memory, how).as_bool() {
            return None;
        }
        let _ = GdiFlush();
        std::slice::from_raw_parts(bits.cast::<u8>().cast_const(), len)
    };

    let inner = dwm::<RECT>(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS).unwrap_or(outer);
    let drawn = drawn_size(canvas.window);
    let area = visible(outer, inner, drawn)?;
    cut(bgra, width as usize, area).filter(|frame| !empty(frame))
}

/// The size of the picture Windows keeps of the window.
fn drawn_size(window: HDC) -> Option<(i32, i32)> {
    let mut bitmap = BITMAP::default();
    let read = unsafe {
        GetObjectW(
            GetCurrentObject(window, OBJ_BITMAP),
            size_of::<BITMAP>() as i32,
            Some((&raw mut bitmap).cast()),
        )
    };
    (read != 0).then_some((bitmap.bmWidth, bitmap.bmHeight))
}

/// Left, top, width and height of what the user sees of the window: `outer` has
/// an invisible edge for the mouse, `inner` has not. A program that knows nothing
/// of screen scaling draws smaller than its window is (`drawn`), and Windows
/// enlarges that on the screen, but not here.
fn visible(
    outer: RECT,
    inner: RECT,
    drawn: Option<(i32, i32)>,
) -> Option<(usize, usize, usize, usize)> {
    let width = f64::from(outer.right.checked_sub(outer.left).filter(|w| *w > 0)?);
    let height = f64::from(outer.bottom.checked_sub(outer.top).filter(|h| *h > 0)?);
    let scale = drawn
        .map(|(w, h)| (f64::from(w) / width, f64::from(h) / height))
        // Both sides by the same share, or it is a picture of something else.
        .filter(|(w, h)| *w > SMALLEST && *w < 1.0 && (w - h).abs() < 0.02)
        .map_or(1.0, |(w, _)| w);
    // `as` cannot overflow here: it saturates, and the ends are held in the window.
    let side = |from: i32, to: i32, zero: i32, size: f64| {
        let at = |edge: i32| (f64::from(edge) - f64::from(zero)).clamp(0.0, size) * scale;
        let (first, end) = (at(from).round() as usize, at(to).round() as usize);
        end.checked_sub(first)
            .filter(|len| *len > 0)
            .map(|len| (first, len))
    };
    let (x, w) = side(inner.left, inner.right, outer.left, width)?;
    let (y, h) = side(inner.top, inner.bottom, outer.top, height)?;
    Some((x, y, w, h))
}

fn cut(bgra: &[u8], width: usize, (x, y, w, h): (usize, usize, usize, usize)) -> Option<Frame> {
    let mut area = Vec::with_capacity(w.checked_mul(h)?.checked_mul(4)?);
    for row in bgra.chunks_exact((width * 4).max(1)).skip(y).take(h) {
        area.extend_from_slice(row.get(x * 4..(x + w) * 4)?);
    }
    Frame::new(w as u32, h as u32, area)
}

/// One colour everywhere: Windows had no picture to give.
fn empty(frame: &Frame) -> bool {
    let mut pixels = frame
        .bgra
        .as_chunks::<4>()
        .0
        .iter()
        .map(|[b, g, r, _]| [b, g, r]);
    let first = pixels.next();
    pixels.all(|pixel| Some(pixel) == first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    // VCAP-038
    #[test]
    fn the_invisible_edge_of_a_window_is_left_out() {
        // On a monitor to the left of the first one.
        let outer = rect(-1007, 100, 7, 907);
        let inner = rect(-1000, 100, 0, 900);
        assert_eq!(visible(outer, inner, None), Some((7, 0, 1000, 800)));
        assert_eq!(visible(outer, outer, None), Some((0, 0, 1014, 807)));
        // The size of a whole screen says nothing about the window.
        let screen = Some((1920, 1080));
        assert_eq!(visible(outer, inner, screen), Some((7, 0, 1000, 800)));
        assert_eq!(
            visible(outer, inner, Some((500, 800))),
            Some((7, 0, 1000, 800))
        );
        // Larger than the window, or none of it.
        assert_eq!(visible(inner, outer, None), Some((0, 0, 1000, 800)));
        assert_eq!(visible(outer, rect(50, 100, 60, 900), None), None);
        assert_eq!(visible(rect(0, 0, 0, 0), inner, None), None);
    }

    // VCAP-038
    #[test]
    fn a_program_that_draws_smaller_than_its_window_fills_the_miniature() {
        let window = rect(0, 0, 1500, 900);
        let drawn = Some((1000, 600));
        assert_eq!(visible(window, window, drawn), Some((0, 0, 1000, 600)));
        let nothing = Some((1, 1));
        assert_eq!(visible(window, window, nothing), Some((0, 0, 1500, 900)));
    }

    // VCAP-038
    #[test]
    fn a_part_is_cut_out_and_one_colour_counts_as_no_picture() {
        let bgra: Vec<u8> = (0..4 * 3 * 4).collect();
        let part = cut(&bgra, 4, (1, 1, 2, 2)).unwrap();
        assert_eq!((part.width, part.height), (2, 2));
        assert_eq!(part.bgra, [&bgra[20..28], &bgra[36..44]].concat());
        assert!(cut(&bgra, 4, (3, 0, 2, 1)).is_none());
        assert!(cut(&bgra, 4, (0, 2, 4, 2)).is_none());

        assert!(!empty(&part));
        // The fourth byte is not a colour.
        let black = Frame::new(2, 1, vec![0, 0, 0, 0, 0, 0, 0, 255]).unwrap();
        assert!(empty(&black));
    }

    // VCAP-039
    #[test]
    fn a_window_that_does_not_answer_is_not_waited_for_and_not_asked_twice() {
        let picture = || Frame::new(1, 1, vec![1, 2, 3, 4]);
        let long = Duration::from_secs(20);
        let (go_on, held) = mpsc::channel::<()>();
        let began = Instant::now();
        let hangs = move || {
            let _ = held.recv();
            None
        };
        assert_eq!(within(Duration::from_millis(50), -1, hangs), None);
        assert!(began.elapsed() < Duration::from_secs(10));
        assert_eq!(within(long, -1, picture), None, "asked while it hangs");
        assert_eq!(within(long, -2, picture), picture(), "another window");

        // Back again.
        drop(go_on);
        let mut again = None;
        while again.is_none() && began.elapsed() < long {
            std::thread::sleep(Duration::from_millis(5));
            again = within(long, -1, picture);
        }
        assert_eq!(again, picture());
    }
}
