//! One captured picture and the arithmetic on it: cutting, scaling into the
//! video, comparing. No screen access here, so all of it runs on every system.

use serde::{Deserialize, Serialize};

/// Longest side and most pixels a picture may have: enough for a window maximised
/// on 7680 x 2160, and far away from any overflow.
const MAX_SIDE: u32 = 8192;
const MAX_PIXELS: u64 = 17_000_000;
/// A marked area smaller than this is a slip of the mouse, not a choice.
const MIN_SHARE: f64 = 0.02;
const MIN_PIXELS: u32 = 16;
/// Shares come from the chooser as decimals: 0.07 of 100 pixels is
/// 7.000000000000001, which still means pixel 7.
const ROUNDING: f64 = 1e-6;
/// Weights of the scaler add up to this for every pixel it writes.
const ONE: u32 = 1 << 14;

const GRID_W: u32 = 32;
const GRID_H: u32 = 18;

/// A picture, row after row from the top, four bytes per pixel: blue, green,
/// red and one that is not used.
#[derive(Clone, PartialEq, Eq)]
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}

/// The size only: what a window shows never belongs in a log.
impl std::fmt::Debug for Frame {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Frame({} x {})", self.width, self.height)
    }
}

/// The marked area as shares of the window, so it stays right when the window
/// changes its size.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct CropRect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl CropRect {
    pub const FULL: CropRect = CropRect {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    };

    /// The area if it lies inside the window and is large enough to be meant.
    pub fn checked(self) -> Option<CropRect> {
        let side = |start: f64, len: f64| {
            start.is_finite()
                && len.is_finite()
                && start >= 0.0
                && len >= MIN_SHARE
                && start + len <= 1.0 + ROUNDING
        };
        (side(self.x, self.w) && side(self.y, self.h)).then_some(self)
    }

    /// Left, top, width and height in pixels. The edges are rounded inward: a
    /// pixel that lies only partly inside the marked area stays out.
    pub fn pixels(self, width: u32, height: u32) -> Option<(u32, u32, u32, u32)> {
        let crop = self.checked()?;
        let side = |start: f64, len: f64, size: u32| {
            // `as` cannot overflow here: it saturates, and both ends lie in 0..=size.
            let first = (start * f64::from(size) - ROUNDING).ceil().max(0.0) as u32;
            let end = ((start + len) * f64::from(size) + ROUNDING).floor() as u32;
            let len = end.min(size).checked_sub(first)?;
            (len >= MIN_PIXELS).then_some((first, len))
        };
        let (x, w) = side(crop.x, crop.w, width)?;
        let (y, h) = side(crop.y, crop.h, height)?;
        Some((x, y, w, h))
    }
}

/// Bytes of a picture of this size; `None` for a size no picture may have.
pub(super) fn byte_len(width: u32, height: u32) -> Option<usize> {
    let pixels = u64::from(width) * u64::from(height);
    (width > 0 && height > 0 && width <= MAX_SIDE && height <= MAX_SIDE && pixels <= MAX_PIXELS)
        .then(|| usize::try_from(pixels * 4).ok())
        .flatten()
}

impl Frame {
    /// `None` when the size is not allowed or the bytes do not fit the size.
    pub fn new(width: u32, height: u32, bgra: Vec<u8>) -> Option<Frame> {
        (byte_len(width, height)? == bgra.len()).then_some(Frame {
            width,
            height,
            bgra,
        })
    }

    /// Whether the bytes belong to the size: the fields are open to everybody.
    fn sound(&self) -> bool {
        byte_len(self.width, self.height) == Some(self.bgra.len())
    }

    fn rows(&self) -> impl Iterator<Item = &[u8]> {
        self.bgra
            .chunks_exact((self.width as usize * 4).max(1))
            .take(self.height as usize)
    }

    /// The marked area as a picture of its own.
    pub fn crop(&self, crop: CropRect) -> Option<Frame> {
        let (x, y, w, h) = crop.pixels(self.width, self.height)?;
        let (from, len) = (x as usize * 4, w as usize * 4);
        let mut bgra = Vec::with_capacity(byte_len(w, h)?);
        for row in self.rows().skip(y as usize).take(h as usize) {
            bgra.extend_from_slice(row.get(from..from + len)?);
        }
        Frame::new(w, h, bgra)
    }

    /// Red, green, blue: what a PNG without transparency holds.
    pub fn to_rgb(&self) -> Vec<u8> {
        let mut rgb = Vec::with_capacity(self.bgra.len() / 4 * 3);
        for [b, g, r, _] in self.bgra.as_chunks::<4>().0 {
            rgb.extend_from_slice(&[*r, *g, *b]);
        }
        rgb
    }

    /// Draws the whole picture into a canvas of a fixed size: proportions kept,
    /// centred, black around it. `out` holds exactly the canvas afterwards, or
    /// nothing when the canvas has a size no picture may have.
    pub fn fit_into(&self, canvas_w: u32, canvas_h: u32, out: &mut Vec<u8>) {
        out.clear();
        let Some(len) = byte_len(canvas_w, canvas_h) else {
            return;
        };
        out.resize(len, 0);
        if !self.sound() {
            return;
        }
        let (w, h) = fitted(self.width, self.height, canvas_w, canvas_h);
        let left = (canvas_w.saturating_sub(w) / 2) as usize * 4;
        let top = (canvas_h.saturating_sub(h) / 2) as usize;
        let row_len = w as usize * 4;
        let target = out
            .chunks_exact_mut(canvas_w as usize * 4)
            .skip(top)
            .take(h as usize)
            .filter_map(|row| row.get_mut(left..left + row_len));

        if (w, h) == (self.width, self.height) {
            for (to, from) in target.zip(self.rows()) {
                to.copy_from_slice(from);
            }
            return;
        }

        // Every pixel written is the average of the area it covers, across first,
        // then down. Fine text stays readable that way when a window is made smaller.
        let columns = coverage(self.width, w);
        let mut line = vec![0u32; w as usize * 3];
        let mut line_of = None;
        let mut sum = vec![0u32; line.len()];
        for (to, (first, weights)) in target.zip(coverage(self.height, h)) {
            sum.fill(0);
            for (y, weight) in (first..).zip(weights) {
                // Two rows of the canvas often share a row of the window.
                if line_of != Some(y) {
                    let start = y * self.width as usize * 4;
                    let row = self.bgra.get(start..).unwrap_or_default();
                    scale_row(row.as_chunks::<4>().0, &columns, &mut line);
                    line_of = Some(y);
                }
                for (sum, value) in sum.iter_mut().zip(&line) {
                    *sum += value * weight;
                }
            }
            for (px, sum) in to.as_chunks_mut::<4>().0.iter_mut().zip(sum.as_chunks().0) {
                let [b, g, r] = sum.map(|v| ((v + (1 << 21)) >> 22) as u8);
                *px = [b, g, r, 255];
            }
        }
    }

    /// Mean brightness of 32 x 18 fields, to tell whether the picture changed.
    pub fn luma_grid(&self) -> [u8; 576] {
        let field = |i: u32, of: u32, size: u32| {
            let first = i * size / of;
            // A picture narrower than the grid uses some of its pixels twice.
            let end = ((i + 1) * size / of).max(first + 1);
            (first as usize, (end - first) as usize)
        };
        let mut grid = [0u8; 576];
        if !self.sound() {
            return grid;
        }
        for (gy, cells) in (0..GRID_H).zip(grid.chunks_exact_mut(GRID_W as usize)) {
            let (top, rows) = field(gy, GRID_H, self.height);
            for (gx, cell) in (0..GRID_W).zip(cells) {
                let (left, columns) = field(gx, GRID_W, self.width);
                let (mut sum, mut count) = (0u64, 0u64);
                for row in self.rows().skip(top).take(rows) {
                    for [b, g, r, _] in row.as_chunks::<4>().0.iter().skip(left).take(columns) {
                        sum += u64::from(*b) * 29 + u64::from(*g) * 150 + u64::from(*r) * 77;
                        count += 256;
                    }
                }
                *cell = (sum / count.max(1)) as u8;
            }
        }
        grid
    }
}

/// The size a picture gets inside a canvas.
fn fitted(width: u32, height: u32, canvas_w: u32, canvas_h: u32) -> (u32, u32) {
    // Exactly the canvas, or one pixel short of its even size: scaling by a
    // hair would only blur the text.
    let close = |size: u32, canvas: u32| size <= canvas && canvas - size <= 1;
    if close(width, canvas_w) && close(height, canvas_h) {
        return (width, height);
    }
    let [w, h, cw, ch] = [width, height, canvas_w, canvas_h].map(u64::from);
    let scaled = |side: u64, num: u64, den: u64| ((side * num + den / 2) / den).max(1);
    let (w, h) = if w * ch >= h * cw {
        (cw, scaled(h, cw, w).min(ch))
    } else {
        (scaled(w, ch, h).min(cw), ch)
    };
    (w as u32, h as u32)
}

/// For every pixel along a side of `to` pixels: the first of the `from` pixels
/// it covers and the share of each of them, together exactly `ONE`.
fn coverage(from: u32, to: u32) -> Vec<(usize, Vec<u32>)> {
    // Counted in 1/to of a source pixel, so that everything is a whole number.
    let (from, to) = (u64::from(from), u64::from(to));
    (0..to)
        .map(|i| {
            let (start, end) = (i * from, (i + 1) * from);
            let share = |at: u64| (at.clamp(start, end) - start) * u64::from(ONE) / from;
            let first = start / to;
            let weights = (first..end.div_ceil(to))
                .map(|k| (share((k + 1) * to) - share(k * to)) as u32)
                .collect();
            (first as usize, weights)
        })
        .collect()
}

/// One row scaled across: blue, green, red with 8 bits after the point.
fn scale_row(row: &[[u8; 4]], columns: &[(usize, Vec<u32>)], line: &mut [u32]) {
    for (out, (first, weights)) in line.as_chunks_mut::<3>().0.iter_mut().zip(columns) {
        let mut sum = [0u32; 3];
        for ([b, g, r, _], weight) in row.iter().skip(*first).zip(weights) {
            let [sb, sg, sr] = &mut sum;
            *sb += u32::from(*b) * weight;
            *sg += u32::from(*g) * weight;
            *sr += u32::from(*r) * weight;
        }
        *out = sum.map(|v| v >> 6);
    }
}

/// The picture size of a video of an area this large: the area itself, or
/// scaled to fit into 1920 x 1080, with even sides as H.264 wants them.
pub fn video_canvas(width: u32, height: u32) -> (u32, u32) {
    const W: u32 = 1920;
    const H: u32 = 1080;
    let (w, h) = if width <= W && height <= H {
        (width, height)
    } else {
        fitted(width, height, W, H)
    };
    // Up, not down: a line of black at the edge instead of a line cut off.
    let even = |side: u32, most: u32| side.clamp(128, most).next_multiple_of(2);
    (even(w, W), even(h, H))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every pixel tells where it came from: blue = x, green = y, red = 7.
    fn numbered(width: u32, height: u32) -> Frame {
        let bgra = (0..height)
            .flat_map(|y| (0..width).flat_map(move |x| [x as u8, y as u8, 7, 255]))
            .collect();
        Frame::new(width, height, bgra).unwrap()
    }

    fn plain(width: u32, height: u32, px: [u8; 4]) -> Frame {
        Frame::new(width, height, px.repeat((width * height) as usize)).unwrap()
    }

    fn rect(x: f64, y: f64, w: f64, h: f64) -> CropRect {
        CropRect { x, y, w, h }
    }

    #[test]
    fn a_picture_needs_an_allowed_size_and_the_bytes_of_it() {
        assert!(Frame::new(2, 3, vec![0; 24]).is_some());
        assert!(Frame::new(2, 3, vec![0; 23]).is_none());
        assert!(Frame::new(0, 3, vec![]).is_none());
        assert!(Frame::new(8193, 1, vec![0; 8193 * 4]).is_none());
        assert!(Frame::new(u32::MAX, u32::MAX, vec![0; 4]).is_none());
        assert_eq!(byte_len(7680, 2160), Some(7680 * 2160 * 4));
        assert_eq!(byte_len(8192, 8192), None);
    }

    // VCAP-007
    #[test]
    fn a_crop_holds_only_pixels_of_the_marked_area() {
        let frame = numbered(90, 60);
        let third = frame.crop(rect(1.0 / 3.0, 0.0, 2.0 / 3.0, 1.0)).unwrap();
        assert_eq!((third.width, third.height), (60, 60));
        assert!(third.bgra.as_chunks::<4>().0.iter().all(|[x, ..]| *x >= 30));

        let inner = frame.crop(rect(0.5, 0.25, 0.25, 0.5)).unwrap();
        assert_eq!((inner.width, inner.height), (22, 30));
        assert_eq!(inner.bgra[..4], [45, 15, 7, 255]);
        assert_eq!(inner.bgra[inner.bgra.len() - 4..], [66, 44, 7, 255]);
        assert_eq!(frame.crop(CropRect::FULL), Some(frame));
    }

    // VCAP-007
    #[test]
    fn the_edges_of_a_crop_are_rounded_inward() {
        // 10.1 to 60.3 of 101 pixels: 10 and 60 lie only partly inside.
        let crop = rect(10.1 / 101.0, 0.0, 50.2 / 101.0, 1.0);
        assert_eq!(crop.pixels(101, 40), Some((11, 0, 49, 40)));
        // Decimals that miss a whole pixel by a hair still mean that pixel.
        assert_eq!(
            rect(0.07, 0.0, 0.5, 1.0).pixels(100, 40),
            Some((7, 0, 50, 40))
        );
        assert_eq!(
            rect(0.1, 0.7, 0.9, 0.3).pixels(1000, 1000),
            Some((100, 700, 900, 300))
        );
    }

    #[test]
    fn a_crop_outside_the_window_or_too_small_is_refused() {
        for bad in [
            rect(-0.1, 0.0, 0.5, 0.5),
            rect(0.6, 0.0, 0.5, 0.5),
            rect(0.0, 0.0, 0.5, 1.1),
            rect(0.0, 0.0, 0.01, 0.5),
            rect(0.0, 0.0, 0.0, 0.0),
            rect(f64::NAN, 0.0, 0.5, 0.5),
            rect(0.0, 0.0, f64::INFINITY, 0.5),
            rect(f64::MAX, 0.0, f64::MAX, 0.5),
        ] {
            assert_eq!(bad.checked(), None, "{bad:?}");
            assert_eq!(bad.pixels(1000, 1000), None, "{bad:?}");
            assert_eq!(numbered(40, 40).crop(bad), None, "{bad:?}");
        }
        assert_eq!(rect(0.0, 0.0, 0.1, 1.0).pixels(159, 100), None);
        assert_eq!(
            rect(0.0, 0.0, 0.1, 1.0).pixels(160, 100),
            Some((0, 0, 16, 100))
        );
        assert_eq!(CropRect::FULL.pixels(0, 0), None);
        assert!(CropRect::FULL.pixels(u32::MAX, u32::MAX).is_some());
    }

    #[test]
    fn rgb_drops_the_fourth_byte_and_turns_the_order() {
        let frame = Frame::new(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8]).unwrap();
        assert_eq!(frame.to_rgb(), [3, 2, 1, 7, 6, 5]);
    }

    // VCAP-029
    #[test]
    fn the_video_size_is_even_and_fits_into_full_hd() {
        assert_eq!(video_canvas(2560, 1440), (1920, 1080));
        assert_eq!(video_canvas(902, 532), (902, 532));
        assert_eq!(video_canvas(901, 531), (902, 532));
        assert_eq!(video_canvas(1919, 1079), (1920, 1080));
        assert_eq!(video_canvas(1000, 3000), (360, 1080));
        assert_eq!(video_canvas(5120, 1440), (1920, 540));
        assert_eq!(video_canvas(20, 20), (128, 128));
        assert_eq!(video_canvas(8192, 16), (1920, 128));
        for w in (1..9000).step_by(37) {
            for h in (1..9000).step_by(41) {
                let (cw, ch) = video_canvas(w, h);
                assert!(cw % 2 == 0 && ch % 2 == 0, "{w} x {h}");
                assert!((128..=1920).contains(&cw) && (128..=1080).contains(&ch));
            }
        }
    }

    // VCAP-020
    #[test]
    fn a_window_of_another_size_is_shown_whole_with_its_proportions() {
        let red = [0, 0, 200, 255];
        let mut out = Vec::new();
        // Twice as wide as the canvas: half the size, bars above and below.
        plain(400, 200, red).fit_into(200, 200, &mut out);
        let canvas = Frame::new(200, 200, out.clone()).unwrap();
        for (y, row) in canvas.rows().enumerate() {
            let inside = (50..150).contains(&y);
            assert!(
                row.as_chunks::<4>()
                    .0
                    .iter()
                    .all(|px| px[2] == if inside { 200 } else { 0 }),
                "row {y}"
            );
        }
        // Smaller and upright: made larger, bars left and right.
        plain(50, 100, red).fit_into(200, 200, &mut out);
        let canvas = Frame::new(200, 200, out).unwrap();
        for row in canvas.rows() {
            let reds: Vec<usize> = (0..200).filter(|x| row[x * 4 + 2] == 200).collect();
            assert_eq!((reds[0], reds.len(), reds[99]), (50, 100, 149));
        }
    }

    // VCAP-020
    #[test]
    fn nothing_is_cut_off_at_the_edges_when_scaling() {
        // A border one pixel wide must still be there after scaling down.
        let (w, h) = (301u32, 211u32);
        let mut frame = plain(w, h, [0, 0, 0, 255]);
        for (i, px) in frame.bgra.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i as u32 % w, i as u32 / w);
            if x == 0 || y == 0 || x == w - 1 || y == h - 1 {
                *px = [255; 4];
            }
        }
        let mut out = Vec::new();
        frame.fit_into(150, 106, &mut out);
        let canvas = Frame::new(150, 106, out).unwrap();
        let (w, h) = fitted(w, h, 150, 106);
        assert_eq!((w, h), (150, 105));
        let rows: Vec<&[u8]> = canvas.rows().take(105).collect();
        assert!(rows[0].as_chunks::<4>().0.iter().all(|px| px[0] > 100));
        assert!(rows[104].as_chunks::<4>().0.iter().all(|px| px[0] > 100));
        assert!(rows.iter().all(|row| row[0] > 100 && row[149 * 4] > 100));
    }

    #[test]
    fn a_picture_one_pixel_short_of_the_even_canvas_is_not_scaled() {
        let frame = numbered(201, 151);
        let mut out = Vec::new();
        frame.fit_into(202, 152, &mut out);
        let canvas = Frame::new(202, 152, out).unwrap();
        for (to, from) in canvas.rows().zip(frame.rows()) {
            assert_eq!(to[..from.len()], *from);
        }
    }

    #[test]
    fn scaling_keeps_a_plain_colour_exactly() {
        let mut out = Vec::new();
        for (w, h) in [(17, 16), (333, 127), (1000, 31), (640, 480)] {
            plain(w, h, [255, 128, 1, 0]).fit_into(300, 200, &mut out);
            assert_eq!(out.len(), 300 * 200 * 4);
            for px in out.as_chunks::<4>().0 {
                assert!(
                    *px == [255, 128, 1, 255] || *px == [0; 4],
                    "{w} x {h}: {px:?}"
                );
            }
        }
        for (from, to) in [(1, 1), (7, 3), (3, 7), (2561, 1920), (100, 1920), (8192, 1)] {
            for (first, weights) in coverage(from, to) {
                assert_eq!(weights.iter().sum::<u32>(), ONE);
                assert!(first + weights.len() <= from as usize);
            }
        }
    }

    #[test]
    fn odd_and_impossible_sizes_never_panic() {
        let sizes = [0, 1, 2, 15, 16, 17, 127, 1080, 8191, 8192, 8193, u32::MAX];
        let mut out = Vec::new();
        for w in sizes {
            for h in sizes {
                // Also a picture whose bytes do not belong to its size.
                let broken = Frame {
                    width: w,
                    height: h,
                    bgra: vec![9; 64],
                };
                broken.crop(CropRect::FULL);
                broken.luma_grid();
                broken.to_rgb();
                broken.fit_into(64, 32, &mut out);
                assert_eq!(out.len(), 64 * 32 * 4);
                numbered(3, 5).fit_into(w, h, &mut out);
                assert_eq!(out.len(), byte_len(w, h).unwrap_or(0));
                video_canvas(w, h);
                CropRect::FULL.pixels(w, h);
            }
        }
    }

    // VCAP-012
    #[test]
    fn the_brightness_grid_shows_where_the_picture_changed() {
        let mut frame = plain(320, 180, [0, 0, 0, 255]);
        assert_eq!(frame.luma_grid(), [0; 576]);
        assert_eq!(plain(320, 180, [255; 4]).luma_grid(), [255; 576]);
        // One field of 10 x 10 pixels, third from the left in the second row.
        for y in 10..20 {
            for x in 20..30 {
                frame.bgra[(y * 320 + x) * 4..][..4].fill(255);
            }
        }
        let grid = frame.luma_grid();
        assert_eq!(grid[32 + 2], 255);
        assert_eq!(grid.iter().filter(|v| **v != 0).count(), 1);
        // The smallest area that can be marked is narrower than the grid.
        assert_eq!(plain(16, 16, [255; 4]).luma_grid(), [255; 576]);
    }
}
