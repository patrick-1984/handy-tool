//! When an automatic picture is due: the marked area changed since the last
//! picture and has come to rest. Works on the 32 x 18 brightness values of
//! [`super::frame::Frame::luma_grid`], so it costs next to nothing.

type Grid = [u8; 576];

/// Two samples closer together than this say nothing about standing still.
const STILL_FOR_MS: u64 = 450;
const SAVE_EVERY_MS: u64 = 2_000;
const MINUTE_MS: u64 = 60_000;
const PER_MINUTE: usize = 6;
const PER_TAKE: u32 = 200;

/// A field of a text page changes little when other text stands there, because
/// text covers about a tenth of it. Measured with rendered pages: with 16 instead
/// of 6 most scrolls from one screen of text to another would go unnoticed.
const CHANGED_BY: u8 = 6;
/// 5 % of the fields; a blinking cursor or a clock is less.
const CHANGED_FIELDS: usize = 29;
const MOVED_BY: u8 = 3;
/// 1 % of the fields.
const MOVED_FIELDS: usize = 6;

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Wait,
    Save,
    /// A picture is due, but six were saved within the last minute.
    MinuteFull,
    /// 200 automatic pictures: none is taken any more.
    TakeFull,
}

#[derive(Default)]
pub struct Detector {
    /// The area as the last picture, automatic or not, shows it.
    shown: Option<Grid>,
    sampled: Option<(Grid, u64)>,
    /// When the automatic pictures of the last minute were saved.
    recent: Vec<u64>,
    count: u32,
}

impl Detector {
    pub fn new() -> Detector {
        Detector::default()
    }

    /// Looks at the area at `now_ms`. The first look at rest is a picture too:
    /// a take that shows one page all the time would otherwise have none.
    pub fn sample(&mut self, grid: &Grid, now_ms: u64) -> Decision {
        let since = |then: u64| now_ms.saturating_sub(then);
        let still = match &self.sampled {
            Some((_, at)) if since(*at) < STILL_FOR_MS => return Decision::Wait,
            Some((last, _)) => differing(last, grid, MOVED_BY) < MOVED_FIELDS,
            None => false,
        };
        self.sampled = Some((*grid, now_ms));
        let changed = self
            .shown
            .as_ref()
            .is_none_or(|shown| differing(shown, grid, CHANGED_BY) >= CHANGED_FIELDS);
        self.recent.retain(|at| since(*at) < MINUTE_MS);
        if !still || !changed {
            Decision::Wait
        } else if self.count >= PER_TAKE {
            Decision::TakeFull
        } else if self.recent.len() >= PER_MINUTE {
            Decision::MinuteFull
        } else if self
            .recent
            .last()
            .is_some_and(|at| since(*at) < SAVE_EVERY_MS)
        {
            Decision::Wait
        } else {
            Decision::Save
        }
    }

    /// An automatic picture of `grid` was saved.
    pub fn saved(&mut self, grid: &Grid, now_ms: u64) {
        self.shown(grid);
        self.recent.push(now_ms);
        self.count = self.count.saturating_add(1);
    }

    /// The user took a picture of `grid`: no automatic one of the same, and it
    /// does not count towards the limits.
    pub fn shown(&mut self, grid: &Grid) {
        self.shown = Some(*grid);
    }
}

fn differing(a: &Grid, b: &Grid, by: u8) -> usize {
    a.iter()
        .zip(b)
        .filter(|(a, b)| a.abs_diff(**b) >= by)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page of its own for each of 50 numbers in a row.
    fn page(n: u64) -> Grid {
        std::array::from_fn(|i| 200 + ((i as u64 * 7 + n * 13) % 50) as u8)
    }

    /// Looks every 500 ms from `from` to `to` and saves when told; when it did.
    fn watch(d: &mut Detector, from: u64, to: u64, at: impl Fn(u64) -> Grid) -> Vec<u64> {
        (from..to)
            .step_by(500)
            .filter(|now| {
                let save = d.sample(&at(*now), *now) == Decision::Save;
                if save {
                    d.saved(&at(*now), *now);
                }
                save
            })
            .collect()
    }

    // VCAP-012
    #[test]
    fn a_page_that_scrolls_and_stops_gives_one_picture_of_how_it_came_to_rest() {
        let mut d = Detector::new();
        let at = |now: u64| page(now.min(4_000) / 500);
        assert_eq!(watch(&mut d, 0, 6_000, at), vec![4_500]);
        assert!(watch(&mut d, 6_000, 60_000, |_| page(8)).is_empty());
    }

    // VCAP-012
    #[test]
    fn other_text_on_the_same_page_counts_as_a_change() {
        // Two rendered text pages differ by about this much per field.
        let mut d = Detector::new();
        let text = |n: usize| -> Grid { std::array::from_fn(|i| 225 + ((i + n) % 3) as u8 * 6) };
        d.shown(&text(0));
        assert_eq!(watch(&mut d, 0, 5_000, |_| text(1)), vec![500]);
    }

    #[test]
    fn a_blinking_cursor_neither_hides_the_rest_nor_makes_a_picture() {
        let mut d = Detector::new();
        let blink = |now: u64| {
            let mut grid = page(1);
            grid[100] = if now % 1_000 == 0 { 0 } else { 255 };
            grid
        };
        assert_eq!(watch(&mut d, 0, 30_000, blink), vec![500]);
    }

    #[test]
    fn something_that_never_rests_gives_no_picture() {
        let mut d = Detector::new();
        assert!(watch(&mut d, 0, 60_000, |now| page(now / 500)).is_empty());
    }

    #[test]
    fn samples_close_together_do_not_count_as_standing_still() {
        let mut d = Detector::new();
        for now in [0, 66, 133, 200, 266, 333, 400] {
            assert_eq!(d.sample(&page(1), now), Decision::Wait);
        }
        assert_eq!(d.sample(&page(1), 466), Decision::Save);
    }

    // VCAP-013
    #[test]
    fn the_seventh_picture_in_a_minute_waits_until_the_minute_is_over() {
        let mut d = Detector::new();
        let at = |now: u64| page(now / 3_000);
        assert_eq!(watch(&mut d, 0, 18_000, at).len(), 6);
        assert_eq!(d.sample(&page(99), 18_500), Decision::Wait);
        assert_eq!(d.sample(&page(99), 19_000), Decision::MinuteFull);
        // The first one was saved at 0.5 s; the page still waits to be saved.
        assert_eq!(watch(&mut d, 19_500, 62_000, |_| page(99)), vec![60_500]);
    }

    // VCAP-013
    #[test]
    fn after_200_automatic_pictures_the_take_gets_no_more() {
        let mut d = Detector::new();
        let end = 200 * 15_000;
        assert_eq!(watch(&mut d, 0, end, |now| page(now / 15_000)).len(), 200);
        d.sample(&page(200), end + 60_000);
        assert_eq!(d.sample(&page(200), end + 60_500), Decision::TakeFull);
    }

    #[test]
    fn two_pictures_are_at_least_2_seconds_apart() {
        let mut d = Detector::new();
        let saved = watch(&mut d, 0, 10_000, |now| page(now / 1_000));
        assert!(saved.windows(2).all(|w| w[1] - w[0] >= 2_000), "{saved:?}");
    }

    #[test]
    fn a_picture_the_user_took_is_not_taken_again_and_does_not_count() {
        let mut d = Detector::new();
        for n in 0..20 {
            d.shown(&page(n));
        }
        assert!(watch(&mut d, 0, 10_000, |_| page(19)).is_empty());
        assert_eq!(watch(&mut d, 10_000, 13_000, |_| page(3)), vec![10_500]);
    }
}
