//! The video file of a take. Pictures go through a pipe to FFmpeg, which runs
//! as a separate program and writes the MP4 file.
//!
//! The pictures follow the clock of the take: a still window is repeated, a
//! pause is left out. The caller never waits: a thread of its own writes to the
//! pipe, which holds up as long as FFmpeg works on a picture.
//!
//! When the pipe closes, also because Handy died, FFmpeg finishes the file and
//! ends. So it is not tied to a job that would end it together with Handy; only
//! one that does not finish in time is ended, by its own handle.

use super::ffmpeg;
use log::warn;
use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

/// An FFmpeg that takes no picture at all for this long ends the video. One that
/// is only slow does not: Whisper can keep the processor busy for a whole take.
const BEHIND_LIMIT: Duration = Duration::from_secs(5);
/// The same for the first picture: on a busy PC the start alone can take longer
/// than 5 seconds.
const START_LIMIT: Duration = Duration::from_secs(30);
/// The same once the video is closed, when there is no hurry, and what FFmpeg
/// gets to finish the file after the last picture.
const CLOSE_LIMIT: Duration = Duration::from_secs(30);
/// Pictures waiting beside the one being written (8 MB each at 1920 x 1080).
const WAITING: usize = 2;
/// How much of FFmpeg's messages is kept, for the log.
const MESSAGES_KEPT: usize = 2048;

/// Why a video stopped early: FFmpeg ended by itself or was ended from outside.
pub const STOPPED_ENDED: &str = "ffmpeg_ended";
/// FFmpeg took no picture for 5 seconds, or not even one within 30.
pub const STOPPED_BEHIND: &str = "ffmpeg_behind";
/// FFmpeg did not finish the file in time.
pub const STOPPED_UNFINISHED: &str = "ffmpeg_unfinished";
/// A picture did not have the size the video started with.
pub const STOPPED_SIZE: &str = "picture_size";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VideoEnd {
    Complete,
    /// The file holds the video up to here; the text is one of `STOPPED_*`.
    StoppedEarly(String),
}

/// Pictures in the video after `active_ms` of un-paused time.
pub(crate) fn due_frames(active_ms: u64, fps: u32) -> u64 {
    active_ms.saturating_mul(u64::from(fps)) / 1000
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Default)]
struct Queue {
    /// Each picture is repeated until the video holds this many pictures.
    waiting: VecDeque<(Arc<Vec<u8>>, u64)>,
    closed: bool,
}

/// What the caller and the writing thread share.
#[derive(Default)]
struct Shared {
    queue: Mutex<Queue>,
    changed: Condvar,
    written: AtomicU64,
    /// FFmpeg closed its end of the pipe.
    broken: AtomicBool,
    /// Write nothing more, also not what still waits.
    stop: AtomicBool,
}

/// Writes the waiting pictures until the queue is closed and empty. Returning
/// closes the pipe, and FFmpeg finishes the file.
fn write_pictures(shared: &Shared, mut pipe: impl Write) {
    let mut written = 0u64;
    loop {
        let (picture, up_to) = {
            let mut queue = lock(&shared.queue);
            loop {
                if let Some(next) = queue.waiting.pop_front() {
                    break next;
                }
                if queue.closed {
                    return;
                }
                queue = shared
                    .changed
                    .wait(queue)
                    .unwrap_or_else(PoisonError::into_inner);
            }
        };
        while written < up_to {
            if shared.stop.load(Ordering::SeqCst) {
                return;
            }
            if pipe.write_all(&picture).is_err() {
                shared.broken.store(true, Ordering::SeqCst);
                return;
            }
            written = written.saturating_add(1);
            shared.written.store(written, Ordering::SeqCst);
        }
    }
}

/// Reads FFmpeg's messages to the end, or it would wait for room in the pipe,
/// and keeps the last ones.
fn keep_messages(mut from: impl Read, kept: &Mutex<Vec<u8>>) {
    let mut part = [0u8; 1024];
    while let Ok(n) = from.read(&mut part) {
        if n == 0 {
            return;
        }
        let mut kept = lock(kept);
        kept.extend(part.iter().take(n));
        let over = kept.len().saturating_sub(MESSAGES_KEPT);
        kept.drain(..over);
    }
}

/// Waits for the end of `child`, at most `limit`; then ends it. None: it did
/// not end by itself.
pub(super) fn end_child(child: &mut Child, limit: Duration) -> Option<ExitStatus> {
    let started = Instant::now();
    end_child_unless(child, || started.elapsed() < limit)
}

/// Waits for the end of `child` as long as `may_wait` says so; then ends it.
fn end_child_unless(child: &mut Child, mut may_wait: impl FnMut() -> bool) -> Option<ExitStatus> {
    const STEP: Duration = Duration::from_millis(10);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status),
            Ok(None) if may_wait() => thread::sleep(STEP),
            _ => break,
        }
    }
    let _ = child.kill();
    // It is gone within moments; this wait has a limit as well.
    for _ in 0..50 {
        if !matches!(child.try_wait(), Ok(None)) {
            break;
        }
        thread::sleep(STEP);
    }
    None
}

pub struct VideoWriter {
    /// None once somebody looks after its end.
    child: Option<Child>,
    shared: Arc<Shared>,
    messages: Arc<Mutex<Vec<u8>>>,
    /// The file's path as FFmpeg prints it, which must not get into the log.
    out: String,
    picture_bytes: usize,
    fps: u32,
    /// Pictures the video should hold by now.
    due: u64,
    /// While pictures are due: since when FFmpeg took none, and how many the
    /// video held then.
    idle: Option<(Instant, u64)>,
    /// When the last picture came.
    ticked: Option<Instant>,
    ended: Option<VideoEnd>,
}

impl VideoWriter {
    /// Starts FFmpeg for pictures of `width` x `height` (both even), 4 bytes
    /// (BGRA) per pixel.
    pub fn start(
        ffmpeg: &Path,
        encoder: &str,
        width: u32,
        height: u32,
        fps: u32,
        out: &Path,
    ) -> io::Result<VideoWriter> {
        let picture_bytes = u64::from(width)
            .checked_mul(u64::from(height))
            .and_then(|pixels| pixels.checked_mul(4))
            .and_then(|bytes| usize::try_from(bytes).ok())
            .filter(|bytes| *bytes > 0 && fps > 0)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no such picture size"))?;
        let mut command = ffmpeg::command(ffmpeg, true);
        command.args(ffmpeg::encode_args(encoder, width, height, fps, out));
        Self::run(command, picture_bytes, fps, out)
    }

    fn run(
        mut command: Command,
        picture_bytes: usize,
        fps: u32,
        out: &Path,
    ) -> io::Result<VideoWriter> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let shared = Arc::new(Shared::default());
        let messages = Arc::new(Mutex::new(Vec::new()));
        let started = Self::start_threads(&mut child, &shared, &messages);
        if let Err(error) = started {
            let _ = child.kill();
            return Err(error);
        }
        Ok(VideoWriter {
            child: Some(child),
            shared,
            messages,
            out: out.to_string_lossy().into_owned(),
            picture_bytes,
            fps,
            due: 0,
            idle: None,
            ticked: None,
            ended: None,
        })
    }

    fn start_threads(
        child: &mut Child,
        shared: &Arc<Shared>,
        messages: &Arc<Mutex<Vec<u8>>>,
    ) -> io::Result<()> {
        let (Some(pipe), Some(stderr)) = (child.stdin.take(), child.stderr.take()) else {
            return Err(io::Error::other("no pipe to FFmpeg"));
        };
        let shared = Arc::clone(shared);
        thread::Builder::new()
            .name("video-pipe".into())
            .spawn(move || write_pictures(&shared, pipe))?;
        let messages = Arc::clone(messages);
        thread::Builder::new()
            .name("video-messages".into())
            .spawn(move || keep_messages(stderr, &messages))?;
        Ok(())
    }

    /// Hands over the picture for `active_ms` of un-paused time. Never waits:
    /// when FFmpeg is behind, the newest picture replaces the last waiting one
    /// and is repeated, so the video keeps the length of the clock. How far it
    /// may fall behind has no limit; `finish` lets it catch up.
    ///
    /// An error is the end of the video, and comes again on every later call;
    /// `finish` then closes the file.
    pub fn tick(&mut self, canvas: &Arc<Vec<u8>>, active_ms: u64) -> Result<(), VideoEnd> {
        self.tick_at(canvas, active_ms, Instant::now())
    }

    fn tick_at(
        &mut self,
        canvas: &Arc<Vec<u8>>,
        active_ms: u64,
        now: Instant,
    ) -> Result<(), VideoEnd> {
        if let Some(end) = &self.ended {
            return Err(end.clone());
        }
        if self.shared.broken.load(Ordering::SeqCst) {
            return Err(self.stop_early(STOPPED_ENDED));
        }
        // One wrong length would shift every later picture in the stream.
        if canvas.len() != self.picture_bytes {
            return Err(self.stop_early(STOPPED_SIZE));
        }
        let due = due_frames(active_ms, self.fps);
        if due > self.due {
            self.due = due;
            let next = (Arc::clone(canvas), due);
            let mut queue = lock(&self.shared.queue);
            if queue.waiting.len() >= WAITING {
                queue.waiting.pop_back();
            }
            queue.waiting.push_back(next);
            drop(queue);
            self.shared.changed.notify_one();
        }
        // The PC slept, and FFmpeg with it: it gets its time again.
        let last = self.ticked.replace(now).unwrap_or(now);
        if now.saturating_duration_since(last) > BEHIND_LIMIT {
            self.idle = None;
        }
        let written = self.frames();
        match self.idle {
            Some((since, held)) if written == held => {
                let limit = if held == 0 { START_LIMIT } else { BEHIND_LIMIT };
                if now.saturating_duration_since(since) > limit {
                    return Err(self.stop_early(STOPPED_BEHIND));
                }
            }
            _ => self.idle = (written < self.due).then_some((now, written)),
        }
        Ok(())
    }

    /// Pictures written so far.
    pub fn frames(&self) -> u64 {
        self.shared.written.load(Ordering::SeqCst)
    }

    /// Closes the video and waits for FFmpeg to take the pictures that are still
    /// due and to finish the file, at most `wait`; then FFmpeg is ended. One that
    /// does nothing any more is ended after `CLOSE_LIMIT`. Returns how it ended
    /// and the number of pictures written. Blocks: call it on a thread that may
    /// wait.
    pub fn finish(mut self, wait: Duration) -> (VideoEnd, u64) {
        let Some(mut child) = self.child.take() else {
            return (VideoEnd::Complete, self.frames());
        };
        self.close_queue();
        // One that already kept the pictures waiting gets no long wait again.
        let limit = match self.ended {
            Some(_) => wait.min(BEHIND_LIMIT),
            None => wait,
        };
        let closing = Instant::now();
        let (mut since, mut held) = (closing, self.frames());
        let status = end_child_unless(&mut child, || {
            let written = self.frames();
            if written != held {
                (since, held) = (Instant::now(), written);
            }
            closing.elapsed() < limit && since.elapsed() < CLOSE_LIMIT
        });
        let finished = status.is_some_and(|status| status.success())
            && !self.shared.broken.load(Ordering::SeqCst);
        let end = match (self.ended.take(), status) {
            (Some(end), _) => end,
            (None, _) if finished => VideoEnd::Complete,
            (None, Some(_)) => VideoEnd::StoppedEarly(STOPPED_ENDED.into()),
            (None, None) => VideoEnd::StoppedEarly(STOPPED_UNFINISHED.into()),
        };
        if let VideoEnd::StoppedEarly(why) = &end {
            let messages = String::from_utf8_lossy(&lock(&self.messages))
                .replace(&self.out, "(video)")
                .replace(['\r', '\n'], " ");
            warn!("Video: stopped early ({why}), FFmpeg: {status:?} {messages}");
        }
        (end, self.frames())
    }

    fn close_queue(&self) {
        lock(&self.shared.queue).closed = true;
        self.shared.changed.notify_one();
    }

    /// Ends the video without waiting. The pipe closes after the picture being
    /// written, so an FFmpeg that is only slow still finishes the file.
    fn stop_early(&mut self, why: &str) -> VideoEnd {
        self.shared.stop.store(true, Ordering::SeqCst);
        self.close_queue();
        let end = VideoEnd::StoppedEarly(why.into());
        self.ended = Some(end.clone());
        end
    }
}

/// Dropped without `finish`: the file is still closed properly, and an FFmpeg
/// that hangs is still ended, on a thread of its own.
impl Drop for VideoWriter {
    fn drop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        self.close_queue();
        let _ = thread::Builder::new()
            .name("video-close".into())
            .spawn(move || end_child(&mut child, CLOSE_LIMIT));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pipe that notes the first byte of every picture and holds up while shut.
    #[derive(Clone, Default)]
    struct Pipe {
        pictures: Arc<Mutex<Vec<u8>>>,
        shut: Arc<AtomicBool>,
        broken: Arc<AtomicBool>,
    }

    impl Write for Pipe {
        fn write(&mut self, picture: &[u8]) -> io::Result<usize> {
            while self.shut.load(Ordering::SeqCst) {
                thread::sleep(Duration::from_millis(1));
            }
            if self.broken.load(Ordering::SeqCst) {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            lock(&self.pictures).push(picture[0]);
            Ok(picture.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    const BYTES: usize = 16;

    fn picture(value: u8) -> Arc<Vec<u8>> {
        Arc::new(vec![value; BYTES])
    }

    fn writer_into(pipe: &Pipe, fps: u32) -> (VideoWriter, thread::JoinHandle<()>) {
        let shared = Arc::new(Shared::default());
        let (for_thread, pipe) = (Arc::clone(&shared), pipe.clone());
        let thread = thread::spawn(move || write_pictures(&for_thread, pipe));
        let writer = VideoWriter {
            child: None,
            shared,
            messages: Arc::default(),
            out: "video.mp4".into(),
            picture_bytes: BYTES,
            fps,
            due: 0,
            idle: None,
            ticked: None,
            ended: None,
        };
        (writer, thread)
    }

    fn wait_for(what: impl Fn() -> bool) {
        let started = Instant::now();
        while !what() {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "waited too long"
            );
            thread::sleep(Duration::from_millis(1));
        }
    }

    // VCAP-028
    #[test]
    fn the_number_of_pictures_follows_the_clock() {
        assert_eq!(due_frames(0, 5), 0);
        assert_eq!(due_frames(199, 5), 0);
        assert_eq!(due_frames(200, 5), 1);
        assert_eq!(due_frames(30_000, 5), 150);
        assert_eq!(due_frames(1_000, 15), 15);
        // No overflow, whatever the clock says.
        due_frames(u64::MAX, u32::MAX);
    }

    // VCAP-028
    #[test]
    fn a_still_picture_is_repeated_for_the_whole_time() {
        let pipe = Pipe::default();
        let (mut writer, thread) = writer_into(&pipe, 5);
        let still = picture(7);
        // Ticks that come unevenly, one of them two seconds late.
        for ms in [0, 130, 390, 1000, 3010, 3200, 30_000] {
            writer.tick(&still, ms).unwrap();
        }
        writer.close_queue();
        thread.join().unwrap();
        assert_eq!(*lock(&pipe.pictures), vec![7; 150]);
        assert_eq!(writer.frames(), 150);
    }

    // VCAP-030
    #[test]
    fn a_clock_that_stands_still_writes_nothing() {
        let pipe = Pipe::default();
        let (mut writer, thread) = writer_into(&pipe, 5);
        writer.tick(&picture(1), 1000).unwrap();
        for _ in 0..20 {
            writer.tick(&picture(2), 1000).unwrap();
        }
        writer.tick(&picture(3), 2000).unwrap();
        writer.close_queue();
        thread.join().unwrap();
        assert_eq!(*lock(&pipe.pictures), [1, 1, 1, 1, 1, 3, 3, 3, 3, 3]);
    }

    // VCAP-028, VCAP-032
    #[test]
    fn a_slow_ffmpeg_costs_neither_the_caller_time_nor_the_video_its_length() {
        let pipe = Pipe::default();
        pipe.shut.store(true, Ordering::SeqCst);
        let (mut writer, thread) = writer_into(&pipe, 5);
        let started = Instant::now();
        for tick in 1..=20u8 {
            writer.tick(&picture(tick), u64::from(tick) * 200).unwrap();
        }
        assert!(started.elapsed() < Duration::from_millis(500));
        assert!(lock(&writer.shared.queue).waiting.len() <= WAITING);
        pipe.shut.store(false, Ordering::SeqCst);
        writer.close_queue();
        thread.join().unwrap();
        let pictures = lock(&pipe.pictures);
        assert_eq!(pictures.len(), 20);
        // Caught up with the newest picture, not with an old one.
        assert_eq!(pictures.last(), Some(&20));
    }

    /// Ticks 5 times per second until the video ends: after how many ms, and how.
    fn tick_until_end(writer: &mut VideoWriter) -> (u64, VideoEnd) {
        let start = Instant::now();
        for ms in (200..=60_000u64).step_by(200) {
            let now = start + Duration::from_millis(ms);
            if let Err(end) = writer.tick_at(&picture(1), ms, now) {
                return (ms, end);
            }
        }
        panic!("the video did not end");
    }

    // VCAP-032
    #[test]
    fn the_first_picture_may_take_30_seconds() {
        let pipe = Pipe::default();
        pipe.shut.store(true, Ordering::SeqCst);
        let (mut writer, thread) = writer_into(&pipe, 5);
        let (at, end) = tick_until_end(&mut writer);
        assert_eq!(end, VideoEnd::StoppedEarly(STOPPED_BEHIND.into()));
        assert!((30_000..=30_600).contains(&at), "ended after {at} ms");
        pipe.shut.store(false, Ordering::SeqCst);
        thread.join().unwrap();
    }

    // VCAP-032
    #[test]
    fn five_seconds_without_a_picture_taken_end_the_video() {
        let pipe = Pipe::default();
        pipe.shut.store(true, Ordering::SeqCst);
        let (mut writer, thread) = writer_into(&pipe, 5);
        // As if the first picture was taken.
        writer.shared.written.store(1, Ordering::SeqCst);
        let (at, end) = tick_until_end(&mut writer);
        let early = VideoEnd::StoppedEarly(STOPPED_BEHIND.into());
        assert_eq!(end, early);
        assert!((5_000..=5_600).contains(&at), "ended after {at} ms");
        // It stays ended, and what still waited is not written.
        assert_eq!(writer.tick(&picture(1), 60_000), Err(early));
        pipe.shut.store(false, Ordering::SeqCst);
        thread.join().unwrap();
        assert!(lock(&pipe.pictures).len() <= 1);
    }

    // VCAP-028, VCAP-032
    #[test]
    fn a_busy_pc_does_not_end_the_video_while_pictures_are_taken() {
        let pipe = Pipe::default();
        pipe.shut.store(true, Ordering::SeqCst);
        let (mut writer, thread) = writer_into(&pipe, 5);
        let start = Instant::now();
        // Two minutes in which FFmpeg takes one picture every 4 seconds, not 20.
        for tick in 1..=600u64 {
            writer.shared.written.store(tick / 20, Ordering::SeqCst);
            let now = start + Duration::from_millis(tick * 200);
            writer.tick_at(&picture(1), tick * 200, now).unwrap();
            assert!(lock(&writer.shared.queue).waiting.len() <= WAITING);
        }
        // Closed far behind, the video still gets its whole length.
        writer.close_queue();
        pipe.shut.store(false, Ordering::SeqCst);
        thread.join().unwrap();
        assert_eq!(lock(&pipe.pictures).len(), 600);
        assert_eq!(writer.frames(), 600);
    }

    // VCAP-032
    #[test]
    fn a_caller_that_comes_late_does_not_end_the_video() {
        let pipe = Pipe::default();
        let (mut writer, thread) = writer_into(&pipe, 5);
        let start = Instant::now();
        writer.tick_at(&picture(1), 200, start).unwrap();
        wait_for(|| writer.frames() == 1);
        let late = start + Duration::from_secs(60);
        writer.tick_at(&picture(2), 60_000, late).unwrap();
        wait_for(|| writer.frames() == 300);
        let later = late + Duration::from_secs(600);
        writer.tick_at(&picture(3), 60_200, later).unwrap();
        writer.close_queue();
        thread.join().unwrap();
        assert_eq!(writer.frames(), 301);
    }

    // VCAP-032
    #[test]
    fn a_pc_that_sleeps_while_ffmpeg_works_does_not_end_the_video() {
        let pipe = Pipe::default();
        pipe.shut.store(true, Ordering::SeqCst);
        let (mut writer, thread) = writer_into(&pipe, 5);
        writer.shared.written.store(1, Ordering::SeqCst);
        let start = Instant::now();
        writer.tick_at(&picture(1), 400, start).unwrap();
        let awake = start + Duration::from_secs(2 * 60 * 60);
        writer.tick_at(&picture(1), 600, awake).unwrap();
        pipe.shut.store(false, Ordering::SeqCst);
        writer.close_queue();
        thread.join().unwrap();
        assert_eq!(writer.frames(), 3);
    }

    // VCAP-032
    #[test]
    fn a_closed_pipe_ends_the_video() {
        let pipe = Pipe::default();
        let (mut writer, thread) = writer_into(&pipe, 5);
        writer.tick(&picture(1), 1000).unwrap();
        wait_for(|| writer.frames() == 5);
        pipe.broken.store(true, Ordering::SeqCst);
        writer.tick(&picture(1), 1200).unwrap();
        thread.join().unwrap();
        let end = writer.tick(&picture(1), 1400);
        assert_eq!(end, Err(VideoEnd::StoppedEarly(STOPPED_ENDED.into())));
        assert_eq!(writer.frames(), 5);
    }

    // VCAP-029
    #[test]
    fn a_picture_of_another_size_never_reaches_the_video() {
        let pipe = Pipe::default();
        let (mut writer, thread) = writer_into(&pipe, 5);
        let end = writer.tick(&Arc::new(vec![1; BYTES + 4]), 1000);
        assert_eq!(end, Err(VideoEnd::StoppedEarly(STOPPED_SIZE.into())));
        thread.join().unwrap();
        assert!(lock(&pipe.pictures).is_empty());
        let none = Path::new("none");
        for (width, height, fps) in [(0, 2, 5), (2, 0, 5), (2, 2, 0), (u32::MAX, u32::MAX, 5)] {
            assert!(VideoWriter::start(none, "libopenh264", width, height, fps, none).is_err());
        }
    }

    #[test]
    fn only_the_last_messages_are_kept() {
        let kept = Mutex::new(Vec::new());
        let mut said = vec![b'a'; 100_000];
        said.extend(b"the end");
        keep_messages(said.as_slice(), &kept);
        let kept = lock(&kept);
        assert_eq!(kept.len(), MESSAGES_KEPT);
        assert!(kept.ends_with(b"the end"));
    }

    /// A program that never reads its input, in place of a hung FFmpeg.
    fn hung() -> Command {
        #[cfg(windows)]
        let mut command = ffmpeg::command(Path::new(r"C:\Windows\System32\PING.EXE"), true);
        #[cfg(windows)]
        command.args(["-n", "60", "127.0.0.1"]);
        #[cfg(not(windows))]
        let mut command = ffmpeg::command(Path::new("/bin/sleep"), true);
        #[cfg(not(windows))]
        command.arg("60");
        command
    }

    // VCAP-032
    #[test]
    fn a_hung_ffmpeg_is_ended_within_the_limits() {
        // More than fits into the pipe, so the writing thread is stuck.
        let bytes = 4 << 20;
        let mut writer = VideoWriter::run(hung(), bytes, 5, Path::new("video.mp4")).unwrap();
        // As if the first picture was taken, which may last longer.
        writer.shared.written.store(1, Ordering::SeqCst);
        let canvas = Arc::new(vec![0; bytes]);
        let started = Instant::now();
        let end = loop {
            let ms = started.elapsed().as_millis() as u64;
            let asked = Instant::now();
            let ticked = writer.tick(&canvas, ms);
            assert!(asked.elapsed() < Duration::from_millis(100));
            if let Err(end) = ticked {
                break end;
            }
            assert!(ms < 7_000, "the video did not end");
            thread::sleep(Duration::from_millis(100));
        };
        assert_eq!(end, VideoEnd::StoppedEarly(STOPPED_BEHIND.into()));
        let closing = Instant::now();
        assert_eq!(writer.finish(Duration::from_millis(300)), (end, 1));
        assert!(closing.elapsed() < Duration::from_secs(1));
    }

    // VCAP-032
    #[test]
    fn finish_waits_no_longer_than_it_may() {
        let writer = VideoWriter::run(hung(), 4, 5, Path::new("video.mp4")).unwrap();
        let started = Instant::now();
        let (end, frames) = writer.finish(Duration::from_millis(300));
        assert!(started.elapsed() < Duration::from_secs(1));
        assert_eq!(end, VideoEnd::StoppedEarly(STOPPED_UNFINISHED.into()));
        assert_eq!(frames, 0);
    }

    /// With a real FFmpeg: `HANDY_TEST_FFMPEG` is the path of an ffmpeg.exe with
    /// ffprobe.exe beside it. Without it these tests do nothing. They keep the
    /// processor busy, so they are for the build server and not for a PC somebody
    /// works on; only one of them runs at a time.
    #[cfg(windows)]
    mod real {
        use super::*;
        use std::path::PathBuf;

        const ENCODER: &str = "libopenh264";

        /// FFmpeg, and the right to start it until the first part is dropped.
        fn program() -> Option<(MutexGuard<'static, ()>, PathBuf)> {
            static ONE: Mutex<()> = Mutex::new(());
            let program = PathBuf::from(std::env::var_os("HANDY_TEST_FFMPEG")?);
            Some((lock(&ONE), program))
        }

        /// A white picture with a dark bar that moves with `step`.
        fn moving(width: u32, height: u32, step: u32) -> Arc<Vec<u8>> {
            let row = width as usize * 4;
            let mut canvas = vec![0xFF; row * height as usize];
            let top = (step * 15 % (height - 40)) as usize * row;
            canvas[top..top + 40 * row].fill(0x20);
            Arc::new(canvas)
        }

        /// (pictures that can be read, length in seconds, what the file holds)
        fn read(program: &Path, video: &Path) -> (u64, f64, String) {
            let output = ffmpeg::command(&program.with_file_name("ffprobe.exe"), false)
                .args(["-v", "error", "-count_frames", "-show_entries"])
                .arg("stream=codec_type,codec_name,width,height,nb_read_frames:format=duration")
                .args(["-of", "default=noprint_wrappers=1"])
                .arg(video)
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&output.stdout).replace('\r', "");
            let value = |name: &str| {
                text.lines()
                    .find_map(|line| line.strip_prefix(name)?.strip_prefix('='))
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(0.0)
            };
            let (frames, length) = (value("nb_read_frames") as u64, value("duration"));
            (frames, length, text)
        }

        fn running(pid: u32) -> bool {
            let list = ffmpeg::command(Path::new(r"C:\Windows\System32\tasklist.exe"), false)
                .args(["/NH", "/FI", &format!("PID eq {pid}")])
                .output()
                .unwrap();
            String::from_utf8_lossy(&list.stdout).contains(&format!(" {pid} "))
        }

        fn wait_until_gone(pid: u32) {
            let started = Instant::now();
            while running(pid) {
                assert!(started.elapsed() < Duration::from_secs(10), "still running");
                thread::sleep(Duration::from_millis(100));
            }
        }

        // VCAP-028, VCAP-031
        #[test]
        fn a_still_window_gives_a_video_of_full_length_without_sound() {
            let Some((_one, program)) = program() else {
                return;
            };
            let dir = tempfile::tempdir().unwrap();
            let out = dir.path().join("zażółć gęślą.mp4");
            let mut writer = VideoWriter::start(&program, ENCODER, 902, 532, 5, &out).unwrap();
            let still = moving(902, 532, 3);
            for tick in 1..=100 {
                writer.tick(&still, tick * 200).unwrap();
            }
            let end = writer.finish(Duration::from_secs(30));
            assert_eq!(end, (VideoEnd::Complete, 100));
            let (frames, length, text) = read(&program, &out);
            eprintln!("still: {frames} pictures, {length} s");
            assert_eq!(frames, 100, "{text}");
            assert!((length - 20.0).abs() < 0.5, "{text}");
            assert_eq!(text.matches("codec_type").count(), 1, "{text}");
            assert!(text.contains("codec_name=h264"), "{text}");
            assert!(text.contains("width=902") && text.contains("height=532"));
        }

        // VCAP-030
        #[test]
        fn a_paused_clock_leaves_the_time_out() {
            let Some((_one, program)) = program() else {
                return;
            };
            let dir = tempfile::tempdir().unwrap();
            let out = dir.path().join("video.mp4");
            let mut writer = VideoWriter::start(&program, ENCODER, 640, 360, 5, &out).unwrap();
            // 60 seconds of a take, paused from second 15 to second 35.
            for tick in 1..=300u32 {
                let ms = u64::from(tick) * 200;
                let active = if ms <= 15_000 {
                    ms
                } else {
                    ms.max(35_000) - 20_000
                };
                writer.tick(&moving(640, 360, tick), active).unwrap();
            }
            assert_eq!(
                writer.finish(Duration::from_secs(30)),
                (VideoEnd::Complete, 200)
            );
            let (frames, length, text) = read(&program, &out);
            eprintln!("paused: {frames} pictures, {length} s");
            assert_eq!(frames, 200, "{text}");
            assert!((length - 40.0).abs() < 0.5, "{text}");
        }

        // VCAP-028
        #[test]
        fn the_colours_of_the_video_are_those_of_the_window() {
            let Some((_one, program)) = program() else {
                return;
            };
            let dir = tempfile::tempdir().unwrap();
            let out = dir.path().join("video.mp4");
            let mut writer = VideoWriter::start(&program, ENCODER, 320, 180, 5, &out).unwrap();
            let blue = [200u8, 100, 50, 255].repeat(320 * 180);
            writer.tick(&Arc::new(blue), 1000).unwrap();
            assert_eq!(writer.finish(Duration::from_secs(30)).0, VideoEnd::Complete);
            let decoded = ffmpeg::command(&program, true)
                .args(["-v", "error", "-threads", "2", "-i"])
                .arg(&out)
                .args(["-frames:v", "1", "-f", "rawvideo", "-pix_fmt", "rgb24", "-"])
                .output()
                .unwrap()
                .stdout;
            eprintln!("decoded {:?}", &decoded[..3]);
            for (is, was) in decoded.iter().zip([50u8, 100, 200]) {
                assert!(is.abs_diff(was) <= 6, "{:?}", &decoded[..3]);
            }
        }

        fn record(writer: &mut VideoWriter, seconds: u64, fps: u64) -> Duration {
            let started = Instant::now();
            let mut slowest = Duration::ZERO;
            for tick in 1..=seconds * fps {
                let due = Duration::from_millis((tick * 1000).div_ceil(fps));
                thread::sleep(due.saturating_sub(started.elapsed()));
                let canvas = moving(1280, 720, tick as u32);
                let asked = Instant::now();
                writer.tick(&canvas, due.as_millis() as u64).unwrap();
                slowest = slowest.max(asked.elapsed());
            }
            slowest
        }

        // VCAP-032
        #[test]
        fn an_ffmpeg_killed_after_20_seconds_leaves_at_least_16() {
            let Some((_one, program)) = program() else {
                return;
            };
            let dir = tempfile::tempdir().unwrap();
            let out = dir.path().join("video.mp4");
            let mut writer = VideoWriter::start(&program, ENCODER, 1280, 720, 5, &out).unwrap();
            record(&mut writer, 20, 5);
            wait_for(|| writer.frames() == 100);
            writer.child.as_mut().unwrap().kill().unwrap();
            let started = Instant::now();
            let canvas = moving(1280, 720, 1);
            let mut ms = 20_000;
            let end = loop {
                ms += 200;
                if let Err(end) = writer.tick(&canvas, ms) {
                    break end;
                }
                assert!(started.elapsed() < Duration::from_secs(2));
                thread::sleep(Duration::from_millis(200));
            };
            assert_eq!(end, VideoEnd::StoppedEarly(STOPPED_ENDED.into()));
            assert_eq!(writer.finish(Duration::from_secs(5)).0, end);
            let (frames, _, text) = read(&program, &out);
            eprintln!("killed: {frames} of 100 pictures readable");
            assert!(frames >= 80, "{text}");
        }

        // VCAP-033
        #[test]
        fn a_writer_dropped_without_finish_leaves_a_whole_file_and_no_ffmpeg() {
            let Some((_one, program)) = program() else {
                return;
            };
            let dir = tempfile::tempdir().unwrap();
            let out = dir.path().join("video.mp4");
            let mut writer = VideoWriter::start(&program, ENCODER, 1280, 720, 5, &out).unwrap();
            for tick in 1..=50 {
                writer
                    .tick(&moving(1280, 720, tick), u64::from(tick) * 200)
                    .unwrap();
            }
            let pid = writer.child.as_ref().unwrap().id();
            assert!(running(pid));
            drop(writer);
            wait_until_gone(pid);
            assert_eq!(read(&program, &out).0, 50);
        }

        // VCAP-032
        #[test]
        fn a_hung_ffmpeg_is_ended_even_if_nobody_finishes_the_video() {
            // Not started without a real FFmpeg either: it takes 30 seconds.
            let Some(_one) = program() else {
                return;
            };
            let writer = VideoWriter::run(hung(), 4, 5, Path::new("video.mp4")).unwrap();
            let pid = writer.child.as_ref().unwrap().id();
            drop(writer);
            thread::sleep(CLOSE_LIMIT - Duration::from_secs(5));
            assert!(running(pid));
            wait_until_gone(pid);
        }

        // VCAP-032
        #[test]
        fn a_long_limit_is_not_for_an_ffmpeg_that_does_nothing() {
            let Some(_one) = program() else {
                return;
            };
            let writer = VideoWriter::run(hung(), 4, 5, Path::new("video.mp4")).unwrap();
            let started = Instant::now();
            let (end, _) = writer.finish(Duration::from_secs(600));
            assert_eq!(end, VideoEnd::StoppedEarly(STOPPED_UNFINISHED.into()));
            let waited = started.elapsed();
            assert!(waited >= CLOSE_LIMIT, "{waited:?}");
            assert!(waited < CLOSE_LIMIT + Duration::from_secs(5), "{waited:?}");
        }

        /// Not a test of its own: the part of Handy in the next one.
        #[test]
        fn handy_that_is_killed() {
            let Some(out) = std::env::var_os("HANDY_TEST_OUT").map(PathBuf::from) else {
                return;
            };
            let Some((_one, program)) = program() else {
                return;
            };
            let mut writer = VideoWriter::start(&program, ENCODER, 1280, 720, 5, &out).unwrap();
            record(&mut writer, 20, 5);
            wait_for(|| writer.frames() == 100);
            let pid = writer.child.as_ref().unwrap().id();
            std::fs::write(out.with_extension("pid"), pid.to_string()).unwrap();
            thread::sleep(Duration::from_secs(60));
        }

        // VCAP-033
        #[test]
        fn handy_killed_after_20_seconds_leaves_a_whole_file_and_no_ffmpeg() {
            let Some((_one, program)) = program() else {
                return;
            };
            let dir = tempfile::tempdir().unwrap();
            let out = dir.path().join("video.mp4");
            // Without a console window, like FFmpeg.
            let mut handy = ffmpeg::command(&std::env::current_exe().unwrap(), false)
                .args(["handy_that_is_killed", "--test-threads=1"])
                .env("HANDY_TEST_OUT", &out)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .unwrap();
            let note = out.with_extension("pid");
            let started = Instant::now();
            let pid = loop {
                if let Some(pid) = std::fs::read_to_string(&note)
                    .ok()
                    .and_then(|pid| pid.parse().ok())
                {
                    break pid;
                }
                assert!(started.elapsed() < Duration::from_secs(40), "no video");
                thread::sleep(Duration::from_millis(100));
            };
            assert!(running(pid));
            handy.kill().unwrap();
            handy.wait().unwrap();
            wait_until_gone(pid);
            let (frames, length, _) = read(&program, &out);
            eprintln!("Handy killed: {frames} of 100 pictures, {length} s");
            assert_eq!(frames, 100);
        }

        // VCAP-029
        #[test]
        fn full_hd_with_15_pictures_per_second_keeps_up() {
            let Some((_one, program)) = program() else {
                return;
            };
            let dir = tempfile::tempdir().unwrap();
            let canvases: Vec<_> = (0..30).map(|step| moving(1920, 1080, step)).collect();
            let out = dir.path().join("video.mp4");
            let mut writer = VideoWriter::start(&program, ENCODER, 1920, 1080, 15, &out).unwrap();
            let started = Instant::now();
            let (mut slowest, mut slow, mut behind) = (Duration::ZERO, 0, 0);
            for tick in 1..=300u64 {
                let due = Duration::from_millis((tick * 1000).div_ceil(15));
                thread::sleep(due.saturating_sub(started.elapsed()));
                let canvas = &canvases[tick as usize % canvases.len()];
                let asked = Instant::now();
                writer.tick(canvas, due.as_millis() as u64).unwrap();
                let took = asked.elapsed();
                slowest = slowest.max(took);
                slow += u32::from(took >= Duration::from_millis(20));
                // The start of FFmpeg is not counted.
                if tick > 30 {
                    behind = behind.max(tick - writer.frames());
                }
            }
            let closing = Instant::now();
            assert_eq!(
                writer.finish(Duration::from_secs(30)),
                (VideoEnd::Complete, 300)
            );
            eprintln!(
                "1920x1080: slowest tick {slowest:?}, {slow} slow, at most {behind} pictures \
                 behind, closed in {:?}",
                closing.elapsed()
            );
            assert_eq!(read(&program, &out).0, 300);
            assert!(behind <= 15, "{behind} pictures behind");
            // A busy test machine may hold up single ticks. A writer that waited for
            // FFmpeg would hold up many.
            assert!(slow <= 3, "{slow} slow ticks, the slowest {slowest:?}");
        }
    }
}
