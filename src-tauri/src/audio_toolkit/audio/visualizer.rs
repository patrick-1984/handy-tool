//! The pill's sound bars.
//!
//! Their HEIGHT is the loudness of what is recorded, measured the way the "Too quiet"
//! hint measures it: the level of each 30 ms frame (dBFS) above the room's noise
//! floor. So the bars and the hint agree: sound the hint would call too quiet sits
//! at about a quarter of the bars' travel, normal speech well above it, and room
//! noise leaves them flat. Their SHAPE, which bar is taller, is the voice's spectrum.
//!
//! The height used to come from each band's own level on a fixed dBFS scale, and
//! that is why the bars were "sometimes fine, sometimes flat": a band holds a small
//! share of the voice (the 400 Hz - 4 kHz bands miss most of a low voice), the scale
//! started at a level ordinary speech a little further from the microphone never
//! reaches, and a 16 kHz stream read about 5 dB lower than a 48 kHz one. Speech the
//! detector kept without any trouble drew flat bars.

use rustfft::{Fft, FftPlanner, num_complex::Complex32};
use std::sync::Arc;

/// How far above the room's noise floor (dB) a frame must be for the "Too quiet"
/// hint to count it as voice-like sound. The bars' threshold anchor is the same.
pub const TOO_QUIET_ABOVE_FLOOR_DB: f32 = 8.0;
/// How fast the noise floor follows a room that got louder: dB per 30 ms frame
/// (~0.7 dB per second). It follows a quieter one at once.
const FLOOR_RISE_DB_PER_FRAME: f32 = 0.02;
/// Up to this far above the floor a frame is the room itself: the bars stay flat.
pub const BAR_NOISE_ABOVE_FLOOR_DB: f32 = 3.0;
/// Bar height (share of the bars' travel) for sound right at the too-quiet threshold:
/// low, but clearly visible.
pub const BAR_AT_TOO_QUIET: f32 = 0.27;
/// Above the threshold the height closes the rest of the way to the top by a factor
/// of e every this many dB: a soft clip, so loud speech nears the top without
/// sitting pinned on it.
const BAR_SOFT_CLIP_DB: f32 = 20.0;
/// The floor the bars measure from is held within this range (dBFS). Below it there
/// is no room noise to speak of (a microphone sending digital zeros between words
/// would otherwise make the faintest sound look loud); above it the "floor" is music
/// or a meeting played without a pause, which must still move the bars.
const BAR_FLOOR_MIN_DBFS: f32 = -75.0;
const BAR_FLOOR_MAX_DBFS: f32 = -40.0;
/// The height follows a rise within a frame or two (a syllable shows at once)...
const BAR_ATTACK: f32 = 0.8;
/// ...and falls back more slowly (~100 ms), so the gaps between syllables read as
/// movement rather than flicker.
const BAR_RELEASE: f32 = 0.25;
/// A band this far (dB) below the loudest band is drawn at the lowest shape.
const SHAPE_RANGE_DB: f32 = 24.0;
/// The quietest band's share of the height: the spectrum shapes the bars, the
/// level decides how high they go.
const SHAPE_MIN: f32 = 0.6;

/// The bars' height (0..1 of their travel) for a frame `above_floor_db` above the
/// room's noise floor.
///
/// Flat up to the noise margin, rising to `BAR_AT_TOO_QUIET` at the too-quiet
/// threshold, then soft-clipping toward the top: ~0.6 at 20 dB above the floor,
/// ~0.8 at 35 dB, ~0.9 at 50 dB, never exactly 1.
pub fn bar_height(above_floor_db: f32) -> f32 {
    let x = above_floor_db;
    if x <= BAR_NOISE_ABOVE_FLOOR_DB {
        return 0.0;
    }
    if x < TOO_QUIET_ABOVE_FLOOR_DB {
        let t =
            (x - BAR_NOISE_ABOVE_FLOOR_DB) / (TOO_QUIET_ABOVE_FLOOR_DB - BAR_NOISE_ABOVE_FLOOR_DB);
        return BAR_AT_TOO_QUIET * t * t;
    }
    let rest = (-(x - TOO_QUIET_ABOVE_FLOOR_DB) / BAR_SOFT_CLIP_DB).exp();
    BAR_AT_TOO_QUIET + (1.0 - BAR_AT_TOO_QUIET) * (1.0 - rest)
}

/// One step (one frame) of the bars' envelope toward `target`: fast up, slower down.
pub fn bar_envelope(current: f32, target: f32) -> f32 {
    let k = if target > current {
        BAR_ATTACK
    } else {
        BAR_RELEASE
    };
    current + k * (target - current)
}

/// The room's noise floor, from the level of each frame: follows the level down at
/// once and rises slowly. The "Too quiet" hint and the bars use this same rule.
#[derive(Debug, Default, Clone, Copy)]
pub struct RoomFloor {
    db: f32,
    started: bool,
}

impl RoomFloor {
    /// Takes one frame's level (dBFS); returns the floor after it.
    pub fn observe(&mut self, level_db: f32) -> f32 {
        if !self.started || level_db < self.db {
            self.db = level_db;
            self.started = true;
        } else {
            self.db += FLOOR_RISE_DB_PER_FRAME;
        }
        self.db
    }

    pub fn db(&self) -> f32 {
        self.db
    }
}

/// The sound bars of what is recorded: one update per recorded frame.
pub struct BarMeter {
    spectrum: AudioVisualiser,
    floor: RoomFloor,
    height: f32,
}

impl BarMeter {
    pub fn new(spectrum: AudioVisualiser) -> Self {
        Self {
            spectrum,
            floor: RoomFloor::default(),
            height: 0.0,
        }
    }

    /// Takes one recorded frame and its level in dBFS (the level the "Too quiet"
    /// hint measures); returns the bars, each 0..1, once the spectrum has a window.
    /// The tallest bar is the height.
    pub fn push(&mut self, frame: &[f32], level_db: f32) -> Option<Vec<f32>> {
        let floor = self
            .floor
            .observe(level_db)
            .clamp(BAR_FLOOR_MIN_DBFS, BAR_FLOOR_MAX_DBFS);
        self.height = bar_envelope(self.height, bar_height(level_db - floor));
        let shape = self.spectrum.feed(frame)?;
        Some(
            shape
                .iter()
                .map(|s| self.height * (SHAPE_MIN + (1.0 - SHAPE_MIN) * s))
                .collect(),
        )
    }

    /// The current height (the tallest bar), 0..1.
    pub fn height(&self) -> f32 {
        self.height
    }

    /// Flat bars at once (no sound is coming in at all).
    pub fn drop_to_flat(&mut self) {
        self.height = 0.0;
    }

    /// A new or resumed take on the same source: flat bars, but the room's floor
    /// learnt so far is kept. Relearning it here would take the first frame as the
    /// room, so speech under way at the press (push-to-talk) would read as the
    /// floor and leave the bars flat until the first pause.
    pub fn start_take(&mut self) {
        self.spectrum.reset();
        self.height = 0.0;
    }

    /// Another source (microphone switched, a leg left out): flat bars, the room
    /// learnt anew.
    pub fn reset(&mut self) {
        self.spectrum.reset();
        self.floor = RoomFloor::default();
        self.height = 0.0;
    }
}

/// The shape of the voice's spectrum over the bars, low to high pitch.
pub struct AudioVisualiser {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    bucket_ranges: Vec<(usize, usize)>,
    fft_input: Vec<Complex32>,
    /// The newest `window_size` samples: every frame is measured over a full window.
    buffer: Vec<f32>,
    window_size: usize,
    buckets: usize,
    /// Per-band lift in dB for the higher bands (see `with_tilt`).
    tilt_db: Vec<f32>,
    bucket_centers_hz: Vec<f32>,
}

impl AudioVisualiser {
    pub fn new(
        sample_rate: u32,
        window_size: usize,
        buckets: usize,
        freq_min: f32,
        freq_max: f32,
    ) -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(window_size);

        // Pre-compute Hann window
        let window: Vec<f32> = (0..window_size)
            .map(|i| {
                0.5 * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / window_size as f32).cos())
            })
            .collect();

        // Pre-compute bucket frequency ranges
        let nyquist = sample_rate as f32 / 2.0;
        let freq_min = freq_min.min(nyquist);
        let freq_max = freq_max.min(nyquist);

        let mut bucket_ranges = Vec::with_capacity(buckets);
        let mut bucket_centers_hz = Vec::with_capacity(buckets);

        for b in 0..buckets {
            // Narrower bands at the low end, where a voice has most detail - but
            // not so narrow that neighbouring bars read the same FFT bin and
            // move as twins (the square law did that to the first four of 23).
            let log_start = (b as f32 / buckets as f32).powf(1.5);
            let log_end = ((b + 1) as f32 / buckets as f32).powf(1.5);

            let start_hz = freq_min + (freq_max - freq_min) * log_start;
            let end_hz = freq_min + (freq_max - freq_min) * log_end;
            bucket_centers_hz.push((start_hz + end_hz) / 2.0);

            let start_bin = ((start_hz * window_size as f32) / sample_rate as f32) as usize;
            let mut end_bin = ((end_hz * window_size as f32) / sample_rate as f32) as usize;

            // Ensure each bucket has at least one bin
            if end_bin <= start_bin {
                end_bin = start_bin + 1;
            }

            // Clamp to valid range
            let start_bin = start_bin.min(window_size / 2);
            let end_bin = end_bin.min(window_size / 2);

            bucket_ranges.push((start_bin, end_bin));
        }

        Self {
            fft,
            window,
            bucket_ranges,
            fft_input: vec![Complex32::new(0.0, 0.0); window_size],
            buffer: Vec::with_capacity(window_size * 2),
            window_size,
            buckets,
            tilt_db: vec![0.0; buckets],
            bucket_centers_hz,
        }
    }

    /// Lifts the bands above `pivot_hz` by `db_per_octave`: a voice has most of
    /// its energy low, so without it the right-hand bars barely move.
    pub fn with_tilt(mut self, db_per_octave: f32, pivot_hz: f32) -> Self {
        self.tilt_db = self
            .bucket_centers_hz
            .iter()
            .map(|&hz| db_per_octave * (hz.max(pivot_hz) / pivot_hz).log2())
            .collect();
        self
    }

    /// Takes new samples; returns each band relative to the loudest, 0..1 (the
    /// loudest is 1), measured over the newest window. `None` until a full window
    /// has come in.
    pub fn feed(&mut self, samples: &[f32]) -> Option<Vec<f32>> {
        self.buffer.extend_from_slice(samples);
        if self.buffer.len() > self.window_size {
            let excess = self.buffer.len() - self.window_size;
            self.buffer.drain(..excess);
        }
        if self.buffer.len() < self.window_size {
            return None;
        }

        // Remove DC component
        let mean = self.buffer.iter().sum::<f32>() / self.window_size as f32;

        // Apply window function and prepare FFT input
        for (i, &sample) in self.buffer.iter().enumerate() {
            let windowed_sample = (sample - mean) * self.window[i];
            self.fft_input[i] = Complex32::new(windowed_sample, 0.0);
        }

        self.fft.process(&mut self.fft_input);

        // Each band's level in dB (with the tilt)
        let mut band_db = vec![-80.0f32; self.buckets];
        for (bucket_idx, &(start_bin, end_bin)) in self.bucket_ranges.iter().enumerate() {
            if start_bin >= end_bin || end_bin > self.fft_input.len() / 2 {
                continue;
            }
            let mut power_sum = 0.0;
            for bin_idx in start_bin..end_bin {
                let magnitude = self.fft_input[bin_idx].norm();
                power_sum += magnitude * magnitude;
            }
            let avg_power = power_sum / (end_bin - start_bin) as f32;
            if avg_power > 1e-12 {
                band_db[bucket_idx] = 20.0 * (avg_power.sqrt() / self.window_size as f32).log10()
                    + self.tilt_db[bucket_idx];
            }
        }

        // Relative to the loudest band
        let loudest = band_db.iter().copied().fold(f32::MIN, f32::max);
        let mut shape: Vec<f32> = band_db
            .iter()
            .map(|db| ((db - loudest + SHAPE_RANGE_DB) / SHAPE_RANGE_DB).clamp(0.0, 1.0))
            .collect();

        // Apply light smoothing to reduce jitter, then the tallest is 1 again.
        for i in 1..shape.len().saturating_sub(1) {
            shape[i] = shape[i] * 0.7 + shape[i - 1] * 0.15 + shape[i + 1] * 0.15;
        }
        let top = shape.iter().copied().fold(0.0, f32::max);
        if top > 0.0 {
            shape.iter_mut().for_each(|s| *s /= top);
        }

        Some(shape)
    }

    pub fn reset(&mut self) {
        self.buffer.clear();
    }
}

#[cfg(test)]
mod tilt_tests {
    use super::AudioVisualiser;

    #[test]
    fn higher_bands_are_lifted_by_octaves_above_the_pivot() {
        let vis = AudioVisualiser::new(48_000, 512, 23, 400.0, 4000.0).with_tilt(8.0, 500.0);
        // Bands at or below 500 Hz are left alone...
        assert_eq!(vis.tilt_db[0], 0.0);
        // ...and the top band (about 3.8 kHz, ~2.9 octaves up) gets about +23 dB.
        let top = vis.tilt_db[22];
        assert!((22.0..25.0).contains(&top), "top band lift {top}");
        // Never less for a higher band.
        assert!(vis.tilt_db.windows(2).all(|w| w[1] >= w[0]));
    }
}

#[cfg(test)]
mod bar_tests {
    use super::*;

    const RATE: u32 = 16_000;
    /// One recorded frame: 30 ms at 16 kHz.
    const FRAME: usize = 480;

    fn meter() -> BarMeter {
        BarMeter::new(AudioVisualiser::new(RATE, 512, 16, 400.0, 4000.0).with_tilt(8.0, 500.0))
    }

    fn level_dbfs(samples: &[f32]) -> f32 {
        let mean_sq = samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32;
        10.0 * mean_sq.max(1e-12).log10()
    }

    fn scaled(mut v: Vec<f32>, dbfs: f32) -> Vec<f32> {
        let rms = 10f32.powf(dbfs / 20.0);
        let now = (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
        v.iter_mut().for_each(|x| *x *= rms / now);
        v
    }

    /// A voiced sound: harmonics of `f0` falling 6 dB per octave, at `dbfs` RMS.
    fn voice(frames: usize, f0: f32, dbfs: f32) -> Vec<f32> {
        let v = (0..frames * FRAME)
            .map(|i| {
                let t = i as f32 / RATE as f32;
                (1..)
                    .map(|k| k as f32)
                    .take_while(|k| f0 * k < 4000.0)
                    .map(|k| (2.0 * std::f32::consts::PI * f0 * k * t).sin() / k)
                    .sum()
            })
            .collect();
        scaled(v, dbfs)
    }

    /// Room noise at `dbfs` RMS.
    fn noise(frames: usize, dbfs: f32, seed: u32) -> Vec<f32> {
        let mut s = seed;
        let v = (0..frames * FRAME)
            .map(|_| {
                s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (s >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
            })
            .collect();
        scaled(v, dbfs)
    }

    /// Feeds `audio` frame by frame; returns the tallest bar of the last update.
    fn play(m: &mut BarMeter, audio: &[f32]) -> f32 {
        let mut tallest = 0.0;
        for f in audio.chunks(FRAME) {
            if let Some(bars) = m.push(f, level_dbfs(f)) {
                tallest = bars.iter().copied().fold(0.0, f32::max);
            }
        }
        tallest
    }

    #[test]
    fn the_room_noise_floor_leaves_the_bars_flat() {
        assert_eq!(bar_height(0.0), 0.0);
        assert_eq!(bar_height(BAR_NOISE_ABOVE_FLOOR_DB), 0.0);
        assert_eq!(bar_height(-30.0), 0.0);
        // Just above the room: still near flat.
        assert!(bar_height(5.0) < 0.06, "{}", bar_height(5.0));
    }

    #[test]
    fn sound_at_the_too_quiet_threshold_is_clearly_visible() {
        let h = bar_height(TOO_QUIET_ABOVE_FLOOR_DB);
        assert!((0.25..=0.30).contains(&h), "threshold height {h}");
    }

    #[test]
    fn normal_speech_sits_at_60_to_80_percent() {
        for x in [20.0, 25.0, 30.0, 35.0] {
            let h = bar_height(x);
            assert!((0.58..=0.82).contains(&h), "{x} dB above the floor: {h}");
        }
    }

    #[test]
    fn loud_speech_nears_the_top_without_pinning() {
        let h50 = bar_height(50.0);
        assert!((0.88..0.95).contains(&h50), "50 dB above the floor: {h50}");
        let h90 = bar_height(90.0);
        assert!(h90 > 0.97 && h90 < 1.0, "90 dB above the floor: {h90}");
    }

    #[test]
    fn the_height_never_falls_as_the_level_rises() {
        let mut last = 0.0;
        for i in -40..=200 {
            let h = bar_height(i as f32 * 0.5);
            assert!(h >= last, "{} dB: {h} < {last}", i as f32 * 0.5);
            assert!((0.0..1.0).contains(&h));
            last = h;
        }
    }

    #[test]
    fn a_syllable_shows_at_once_and_falls_back_more_slowly() {
        // Up: most of the way in one frame (30 ms).
        let up = bar_envelope(0.0, 0.7);
        assert!(up >= 0.55, "{up}");
        // Down: a quarter of the way per frame, gone within ~0.3 s.
        let mut h = bar_envelope(0.7, 0.0);
        assert!(h > 0.5, "{h}");
        for _ in 0..9 {
            h = bar_envelope(h, 0.0);
        }
        assert!(h < 0.05, "{h}");
    }

    #[test]
    fn room_noise_does_not_animate_the_bars() {
        let mut m = meter();
        let tallest = play(&mut m, &noise(100, -60.0, 7));
        assert!(tallest < 0.06, "noise alone: {tallest}");
    }

    #[test]
    fn speech_at_the_too_quiet_threshold_draws_about_a_quarter() {
        let mut m = meter();
        play(&mut m, &noise(60, -60.0, 7));
        let floor = m.floor.db();
        let tallest = play(&mut m, &voice(15, 140.0, floor + TOO_QUIET_ABOVE_FLOOR_DB));
        assert!(
            (0.22..=0.30).contains(&tallest),
            "threshold voice: {tallest}"
        );
    }

    #[test]
    fn the_same_speech_draws_the_same_bars_whatever_the_voice_or_gain() {
        // What used to make the bars "sometimes fine, sometimes flat": a low voice
        // drew less than a high one, and lower gain (further from the microphone)
        // drew nothing although the detector kept it. Now only the distance above
        // the room counts.
        let mut heights = Vec::new();
        for (room, f0) in [
            (-60.0, 110.0),
            (-60.0, 220.0),
            (-45.0, 110.0),
            (-70.0, 220.0),
        ] {
            let mut m = meter();
            play(&mut m, &noise(60, room, 3));
            let floor = m.floor.db();
            heights.push(play(&mut m, &voice(15, f0, floor + 25.0)));
        }
        for h in &heights {
            assert!((0.6..=0.8).contains(h), "normal speech: {heights:?}");
        }
        let spread = heights.iter().copied().fold(0.0, f32::max)
            - heights.iter().copied().fold(1.0, f32::min);
        assert!(spread < 0.05, "{heights:?}");
    }

    #[test]
    fn continuous_sound_without_a_pause_still_moves_the_bars() {
        // Music or a meeting played for minutes: the floor creeps up toward it, but
        // never above BAR_FLOOR_MAX_DBFS, so the bars do not sink to nothing.
        let mut m = meter();
        play(&mut m, &noise(30, -60.0, 5));
        let tallest = play(&mut m, &voice(4_000, 200.0, -20.0));
        assert!(tallest > 0.55, "after 2 minutes: {tallest}");
    }

    #[test]
    fn speech_at_the_press_moves_the_bars_when_the_room_was_heard_before() {
        let mut m = meter();
        play(&mut m, &noise(60, -60.0, 2));
        m.start_take();
        assert_eq!(m.height(), 0.0);
        // Quiet speech from the very first frame of the take.
        let tallest = play(&mut m, &voice(15, 150.0, -45.0));
        assert!(tallest > 0.4, "{tallest}");
        // Relearning the room at the press is what left them flat.
        let mut relearnt = meter();
        play(&mut relearnt, &noise(60, -60.0, 2));
        relearnt.reset();
        let flat = play(&mut relearnt, &voice(15, 150.0, -45.0));
        assert!(flat < 0.1, "{flat}");
    }

    #[test]
    fn reset_starts_flat() {
        let mut m = meter();
        play(&mut m, &noise(30, -60.0, 1));
        play(&mut m, &voice(10, 150.0, -25.0));
        assert!(m.height() > 0.5);
        m.reset();
        assert_eq!(m.height(), 0.0);
    }
}
