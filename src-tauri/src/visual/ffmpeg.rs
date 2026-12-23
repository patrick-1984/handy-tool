//! FFmpeg, the separate program that writes the video file. It is looked for on
//! this PC first. Only a click downloads it, and only the one archive whose
//! address, size and SHA-256 are fixed here. Nothing is run that was not found
//! under an absolute path.

use super::encoder::{self, VideoEnd, VideoWriter};
use crate::managers::hf_parakeet::{HfFile, file_matches};
use futures_util::StreamExt;
use log::{info, warn};
use serde::Serialize;
use specta::Type;
use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

/// FFmpeg 9.1 (LGPL, shared libraries) of 30 November 2026.
const DOWNLOAD_URL: &str = "https://github.com/FFmpeg-Builds/FFmpeg-Builds/releases/download/autobuild-2026-11-30-12-45/ffmpeg-n9.1-7-gb19b76de55-win64-lgpl-shared-9.1.zip";
pub const DOWNLOAD_SIZE: u64 = 82_792_900;
pub const DOWNLOAD_SHA256: &str =
    "6a8af335105d39a89a4314b03d913e5e2d37a54301ba3c88e9d4a02b04fdced7";

const EXE: &str = "ffmpeg.exe";
/// The folder in Handy's data folder for the downloaded program.
const FOLDER: &str = "ffmpeg";
/// A partly downloaded archive; the next download goes on from its end.
const PART: &str = "ffmpeg.zip.part";
/// The encoders Handy can use, best first. Both work on the processor only and
/// keep to `THREADS`. Never one of the graphics card or its driver, and not
/// Windows' own (h264_mf): FFmpeg cannot limit the threads of that one.
const ENCODERS: [&str; 2] = ["libopenh264", "libx264"];
/// Threads for scaling a picture, and as many for encoding it. FFmpeg would
/// otherwise take one per processor.
const THREADS: u32 = 2;
/// What a program gets to answer a question.
const ANSWER_LIMIT: Duration = Duration::from_secs(5);
/// More than any answer Handy asks for.
const ANSWER_BYTES: u64 = 1 << 20;
/// What the test video gets to be closed, as long as the video of a take.
const TEST_LIMIT: Duration = Duration::from_secs(30);

/// What went wrong, as codes that src/lib/visualCodes.ts knows. The details are
/// in the log.
const CANCELLED: &str = "cancelled";
const NOT_STARTED: &str = "not_started";
const NO_ANSWER: &str = "no_answer";
const UNSUITABLE: &str = "unsuitable";
const TEST_FAILED: &str = "test_failed";
const NETWORK: &str = "network";
const WRONG_FILE: &str = "wrong_file";
const NOT_SAVED: &str = "not_saved";

/// The last result of `check`, or of a download that failed.
static LAST: Mutex<Option<FfmpegStatus>> = Mutex::new(None);
/// One look, or one unpacking, at a time.
static BUSY: Mutex<()> = Mutex::new(());
static DOWNLOADING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);
static DOWNLOADED_BYTES: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Debug, Serialize, Type)]
pub struct FfmpegStatus {
    /// "ready", "missing", "unusable", "blocked" (by Windows) or "downloading".
    pub state: String,
    pub path: Option<String>,
    pub version: Option<String>,
    pub encoder: Option<String>,
    /// "downloaded", "found" or "chosen".
    pub source: Option<String>,
    /// Bytes so far of a download in progress.
    pub downloaded_bytes: u64,
    pub size_bytes: u64,
    /// Why it is unusable, or why the last download failed, as a code.
    pub error: Option<String>,
}

impl FfmpegStatus {
    fn new(state: &str) -> Self {
        Self {
            state: state.into(),
            path: None,
            version: None,
            encoder: None,
            source: None,
            downloaded_bytes: 0,
            size_bytes: DOWNLOAD_SIZE,
            error: None,
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The last result; looks for nothing. "missing" until `check` ran once.
pub fn status() -> FfmpegStatus {
    let mut status = lock(&LAST)
        .clone()
        .unwrap_or_else(|| FfmpegStatus::new("missing"));
    if DOWNLOADING.load(Ordering::SeqCst) {
        status.state = "downloading".into();
        status.downloaded_bytes = DOWNLOADED_BYTES.load(Ordering::SeqCst);
        status.error = None;
    }
    status
}

fn emit_status(app: &AppHandle) {
    let _ = app.emit("ffmpeg-status", status());
}

fn folder(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(crate::portable::resolve_app_data_dir(app)?.join(FOLDER))
}

/// Looks for FFmpeg and tests what it finds. Blocks for some seconds, so call
/// it on a thread that may wait.
pub fn check(app: &AppHandle) -> FfmpegStatus {
    let _one = lock(&BUSY);
    // Without a data folder the path is relative, and so left out below.
    let own = folder(app).unwrap_or_default().join(EXE);
    let chosen = crate::settings::get_settings(app)
        .video_capture_ffmpeg_path
        .map(PathBuf::from);
    let candidates = candidates(
        &std::env::var_os("PATH").unwrap_or_default(),
        dirs::data_local_dir().as_deref(),
        dirs::home_dir().as_deref(),
        chosen.as_deref(),
        &own,
    );
    let found = first_usable(&candidates, &own, chosen.as_deref(), examine);
    info!(
        "FFmpeg: {} (version {:?}, encoder {:?}, {:?})",
        found.state, found.version, found.encoder, found.source
    );
    *lock(&LAST) = Some(found.clone());
    emit_status(app);
    found
}

/// Where ffmpeg.exe may be, in the order it is tried: the user's choice, Handy's
/// own download, then the rest. Absolute paths only: a relative entry would mean
/// the folder Handy happens to run in.
pub(crate) fn candidates(
    path_var: &OsStr,
    local_app_data: Option<&Path>,
    user_profile: Option<&Path>,
    chosen: Option<&Path>,
    own: &Path,
) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = chosen.map(Path::to_path_buf).into_iter().collect();
    all.push(own.to_path_buf());
    all.extend(std::env::split_paths(path_var).map(|dir| dir.join(EXE)));
    // PATH may not name these yet when Handy started before the installation.
    // Not Chocolatey's folder: where Chocolatey is not installed, every account
    // of the PC could create it and put a program there.
    all.extend(local_app_data.map(|dir| dir.join("Microsoft/WinGet/Links").join(EXE)));
    all.extend(user_profile.map(|dir| dir.join("scoop/shims").join(EXE)));
    let mut absolute: Vec<PathBuf> = Vec::new();
    for exe in all {
        if exe.is_absolute() && !absolute.contains(&exe) {
            absolute.push(exe);
        }
    }
    absolute
}

/// Why a program that is there cannot be used.
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    /// Windows does not let it start.
    Blocked,
    Unusable(String),
}

/// Version and encoder of a program that works.
type Tested = Result<(String, String), Refusal>;

impl From<io::Error> for Refusal {
    fn from(error: io::Error) -> Self {
        match error.raw_os_error() {
            // Smart App Control, a policy of the administrator, or the virus scanner.
            Some(4551 | 1260 | 225) if cfg!(windows) => Self::Blocked,
            _ => {
                warn!("FFmpeg did not start: {error}");
                Self::Unusable(NOT_STARTED.into())
            }
        }
    }
}

/// The first program that passes `test`, else why the first one did not.
/// Blocked by Windows comes before any other reason.
fn first_usable(
    candidates: &[PathBuf],
    own: &Path,
    chosen: Option<&Path>,
    test: impl Fn(&Path) -> Tested,
) -> FfmpegStatus {
    let mut result = FfmpegStatus::new("missing");
    for exe in candidates.iter().filter(|exe| exe.is_file()) {
        let tested = test(exe);
        let mut status = FfmpegStatus::new(match &tested {
            Ok(_) => "ready",
            Err(Refusal::Blocked) => "blocked",
            Err(Refusal::Unusable(_)) => "unusable",
        });
        status.path = Some(exe.to_string_lossy().into_owned());
        let source = if Some(exe.as_path()) == chosen {
            "chosen"
        } else if exe == own {
            "downloaded"
        } else {
            "found"
        };
        status.source = Some(source.into());
        match tested {
            Ok((version, encoder)) => {
                status.version = Some(version);
                status.encoder = Some(encoder);
                return status;
            }
            Err(Refusal::Blocked) if result.state != "blocked" => result = status,
            Err(Refusal::Unusable(why)) if result.state == "missing" => {
                status.error = Some(why);
                result = status;
            }
            Err(_) => {}
        }
    }
    result
}

/// Asks a program what it is and lets it encode five pictures.
fn examine(exe: &Path) -> Tested {
    let version = ask(exe, &["-version"])?;
    let encoders = ask(exe, &["-hide_banner", "-encoders"])?;
    let mp4_help = ask(exe, &["-hide_banner", "-h", "muxer=mp4"])?;
    let Some((version, best)) = parse_probe(&version, &encoders, &mp4_help) else {
        return Err(Refusal::Unusable(UNSUITABLE.into()));
    };
    // An encoder in the list need not work.
    let mut refusal = Refusal::Unusable(UNSUITABLE.into());
    for encoder in ENCODERS
        .into_iter()
        .skip_while(|name| *name != best)
        .filter(|name| lists_encoder(&encoders, name))
    {
        match encode_test_video(exe, encoder) {
            Ok(()) => return Ok((version, encoder.into())),
            Err(error) => refusal = error,
        }
    }
    Err(refusal)
}

/// The version and the best encoder Handy can use. None: not FFmpeg, no H.264
/// encoder, or too old to write a file that can be read after a crash.
pub(crate) fn parse_probe(
    version: &str,
    encoders: &str,
    mp4_help: &str,
) -> Option<(String, String)> {
    let version = version
        .strip_prefix("ffmpeg version ")?
        .split_whitespace()
        .next()?;
    if !mp4_help.contains("hybrid_fragmented") {
        return None;
    }
    let encoder = ENCODERS
        .into_iter()
        .find(|name| lists_encoder(encoders, name))?;
    Some((version.into(), encoder.into()))
}

/// Lines look like " V....D libopenh264   OpenH264 H.264 (codec h264)".
fn lists_encoder(encoders: &str, name: &str) -> bool {
    encoders
        .lines()
        .any(|line| line.split_whitespace().nth(1) == Some(name))
}

/// `exe` without a console window. `background`: with less right to the processor
/// than Handy itself, because speech goes first.
pub(super) fn command(exe: &Path, background: bool) -> Command {
    let mut command = Command::new(exe);
    // Windows also looks for missing DLLs in the current folder.
    if let Some(dir) = exe.parent() {
        command.current_dir(dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
        let priority = if background {
            BELOW_NORMAL_PRIORITY_CLASS
        } else {
            0
        };
        command.creation_flags(CREATE_NO_WINDOW | priority);
    }
    #[cfg(not(windows))]
    let _ = background;
    command
}

/// What `exe` prints for `args`. One that does not end in time is ended. Not
/// `background`: on a busy PC, as after signing in, it would not answer in time.
fn ask(exe: &Path, args: &[&str]) -> Result<String, Refusal> {
    let asked = Instant::now();
    let mut child = command(exe, false)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let (tell, answer) = mpsc::channel();
    let stdout = child.stdout.take();
    // Not joined: a program behind a shim can keep the pipe open for ever.
    let reader = std::thread::Builder::new()
        .name("ffmpeg-answer".into())
        .spawn(move || {
            let mut text = Vec::new();
            if let Some(stdout) = stdout {
                let _ = stdout.take(ANSWER_BYTES).read_to_end(&mut text);
            }
            let _ = tell.send(text);
        });
    let text = match reader {
        Ok(_) => answer.recv_timeout(ANSWER_LIMIT).unwrap_or_default(),
        Err(_) => Vec::new(),
    };
    let left = ANSWER_LIMIT.saturating_sub(asked.elapsed());
    match encoder::end_child(&mut child, left) {
        Some(status) if status.success() => Ok(String::from_utf8_lossy(&text).into_owned()),
        // The program may start and one of its DLLs may not.
        Some(status) if cfg!(windows) && status.code() == Some(0xC0E9_0002_u32 as i32) => {
            Err(Refusal::Blocked)
        }
        Some(status) => {
            warn!("FFmpeg ended with {status} when asked what it is");
            Err(Refusal::Unusable(NOT_STARTED.into()))
        }
        None => Err(Refusal::Unusable(NO_ANSWER.into())),
    }
}

/// Five grey pictures, encoded the way a take is.
fn encode_test_video(exe: &Path, encoder: &str) -> Result<(), Refusal> {
    const WIDTH: u32 = 320;
    const HEIGHT: u32 = 180;
    const FPS: u32 = 5;
    let out = std::env::temp_dir().join(format!("handy-ffmpeg-test-{}.mp4", uuid::Uuid::new_v4()));
    let mut writer = VideoWriter::start(exe, encoder, WIDTH, HEIGHT, FPS, &out)?;
    let grey = Arc::new(vec![128u8; 320 * 180 * 4]);
    // An error here comes back from `finish`.
    let _ = writer.tick(&grey, 1000);
    let end = writer.finish(TEST_LIMIT);
    let written = std::fs::metadata(&out).map_or(0, |file| file.len());
    let _ = std::fs::remove_file(&out);
    match end {
        (VideoEnd::Complete, _) if written > 0 => Ok(()),
        _ => {
            warn!("FFmpeg: the test video with {encoder} failed");
            Err(Refusal::Unusable(TEST_FAILED.into()))
        }
    }
}

/// `-frag_duration` and `-flush_packets` put a readable part of the video on the
/// disk every 2 seconds. Without them nothing could be read after a crash.
pub(crate) fn encode_args(
    encoder: &str,
    width: u32,
    height: u32,
    fps: u32,
    out: &Path,
) -> Vec<OsString> {
    // Anything else becomes the first one, so no other encoder is ever started.
    let codec = match encoder {
        "libx264" => "-c:v libx264 -preset veryfast -crf 23",
        _ => "-c:v libopenh264 -b:v 2000k",
    };
    let key_every = fps.saturating_mul(10);
    let args = format!(
        "-hide_banner -nostdin -loglevel warning -y -filter_threads {THREADS} \
         -f rawvideo -pixel_format bgra -video_size {width}x{height} -framerate {fps} -i pipe:0 \
         -an -vf scale=out_color_matrix=bt709:out_range=tv,format=yuv420p \
         {codec} -threads {THREADS} -g {key_every} \
         -colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv \
         -movflags +hybrid_fragmented -frag_duration 2000000 -flush_packets 1 -f mp4"
    );
    let mut args: Vec<OsString> = args.split_whitespace().map(OsString::from).collect();
    args.push(out.into());
    args
}

/// Downloads the archive, checks it, unpacks it into Handy's data folder and
/// tests the program. One download at a time.
pub async fn download(app: &AppHandle) -> Result<FfmpegStatus, String> {
    if DOWNLOADING.swap(true, Ordering::SeqCst) {
        return Err("already_downloading".into());
    }
    struct Done<'a>(&'a AppHandle);
    impl Drop for Done<'_> {
        fn drop(&mut self) {
            DOWNLOADING.store(false, Ordering::SeqCst);
            DOWNLOADED_BYTES.store(0, Ordering::SeqCst);
            emit_status(self.0);
        }
    }
    let _done = Done(app);
    CANCEL.store(false, Ordering::SeqCst);
    let archive = Archive {
        url: DOWNLOAD_URL.into(),
        size: DOWNLOAD_SIZE,
        sha256: DOWNLOAD_SHA256.into(),
    };
    let progress = |bytes| {
        DOWNLOADED_BYTES.store(bytes, Ordering::SeqCst);
        emit_status(app);
    };
    let installed = match folder(app) {
        Ok(dir) => install(archive, dir, &CANCEL, &progress).await,
        Err(error) => Err(not_saved(error)),
    };
    if let Err(why) = installed {
        if why != CANCELLED {
            warn!("FFmpeg: the download failed ({why})");
            lock(&LAST)
                .get_or_insert_with(|| FfmpegStatus::new("missing"))
                .error = Some(why.clone());
        }
        return Err(why);
    }
    info!("FFmpeg: downloaded, checked and unpacked");
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        // The virus scanner reads new files when they are first started, which
        // can take longer than a program gets to answer. So it is asked twice.
        if let Ok(dir) = folder(&app) {
            let _ = ask(&dir.join(EXE), &["-version"]);
        }
        check(&app)
    })
    .await
    .map_err(|error| error.to_string())
}

pub fn cancel_download() {
    CANCEL.store(true, Ordering::SeqCst);
}

/// The one file that may be downloaded.
#[derive(Clone)]
struct Archive {
    url: String,
    size: u64,
    sha256: String,
}

fn not_saved(error: impl std::fmt::Display) -> String {
    warn!("FFmpeg: could not be saved: {error}");
    NOT_SAVED.into()
}

fn network(error: reqwest::Error) -> String {
    let error = error.without_url();
    warn!("FFmpeg: {}", crate::utils::error_chain(&error));
    NETWORK.into()
}

/// Puts the programs of `archive` into `dir`.
async fn install(
    archive: Archive,
    dir: PathBuf,
    cancel: &'static AtomicBool,
    progress: &(dyn Fn(u64) + Sync),
) -> Result<(), String> {
    std::fs::create_dir_all(&dir).map_err(not_saved)?;
    let part = dir.join(PART);
    fetch(&archive, &part, cancel, progress).await?;
    tauri::async_runtime::spawn_blocking(move || {
        let file = HfFile {
            path: PART.into(),
            size: archive.size,
            sha256: Some(archive.sha256),
            source: None,
        };
        let checked = file_matches(&part, &file).map_err(not_saved)?;
        if !checked {
            let _ = std::fs::remove_file(&part);
            warn!("FFmpeg: the download does not match its checksum and was deleted");
            return Err(WRONG_FILE.into());
        }
        if cancel.load(Ordering::SeqCst) {
            return Err(CANCELLED.into());
        }
        let _one = lock(&BUSY);
        unpack(&part, &dir).map_err(not_saved)?;
        let _ = std::fs::remove_file(&part);
        Ok(())
    })
    .await
    .map_err(not_saved)?
}

/// Fetches the archive into `part`, going on from the end of what is there. A
/// cut connection or a cancel leaves the part for the next time; a file of
/// another size is deleted.
async fn fetch(
    archive: &Archive,
    part: &Path,
    cancel: &AtomicBool,
    progress: &(dyn Fn(u64) + Sync),
) -> Result<(), String> {
    let wrong_size = || {
        let _ = std::fs::remove_file(part);
        warn!("FFmpeg: the download does not have the expected size and was deleted");
        Err(WRONG_FILE.to_string())
    };
    let silent = |_| {
        warn!("FFmpeg: the server sent nothing for too long");
        NETWORK.to_string()
    };
    let mut have = std::fs::metadata(part).map_or(0, |file| file.len());
    if have == archive.size {
        return Ok(());
    }
    if have > archive.size {
        let _ = std::fs::remove_file(part);
        have = 0;
    }
    let client = crate::net::client_builder()
        .connect_timeout(Duration::from_secs(15))
        .build()
        .map_err(network)?;
    let mut request = client.get(&archive.url);
    if have > 0 {
        request = request.header(reqwest::header::RANGE, format!("bytes={have}-"));
    }
    let response = tokio::select! {
        answer = tokio::time::timeout(Duration::from_secs(30), request.send()) => answer
            .map_err(silent)?
            .map_err(network)?,
        _ = cancelled(cancel) => return Err(CANCELLED.into()),
    };
    if response.status() == reqwest::StatusCode::RANGE_NOT_SATISFIABLE {
        return wrong_size();
    }
    let response = response.error_for_status().map_err(network)?;
    let resumed = have > 0 && response.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .append(resumed)
        .truncate(!resumed)
        .open(part)
        .map_err(not_saved)?;
    let mut done = if resumed { have } else { 0 };
    info!("FFmpeg: downloading from {done} bytes");
    progress(done);
    let mut told = Instant::now();
    let mut stream = response.bytes_stream();
    loop {
        let next = tokio::select! {
            next = tokio::time::timeout(Duration::from_secs(60), stream.next()) => next
                .map_err(silent)?,
            _ = cancelled(cancel) => return Err(CANCELLED.into()),
        };
        let Some(chunk) = next else { break };
        let chunk = chunk.map_err(network)?;
        done = done.saturating_add(chunk.len() as u64);
        if done > archive.size {
            drop(file);
            return wrong_size();
        }
        file.write_all(&chunk).map_err(not_saved)?;
        if told.elapsed() >= Duration::from_millis(200) {
            told = Instant::now();
            progress(done);
        }
    }
    drop(file);
    if done != archive.size {
        return wrong_size();
    }
    progress(done);
    Ok(())
}

/// Resolves once a cancel has been asked for.
async fn cancelled(cancel: &AtomicBool) {
    while !cancel.load(Ordering::SeqCst) {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Unpacks ffmpeg.exe and its DLLs next to each other into `dir`. All of them
/// are written under a temporary name first, and ffmpeg.exe gets its name last,
/// so one that is there has everything it needs.
fn unpack(archive: &Path, dir: &Path) -> io::Result<()> {
    let mut names = Vec::new();
    let result = write_programs(archive, dir, &mut names).and_then(|()| {
        if !names.iter().any(|name| name == EXE) {
            return Err(io::Error::other("no ffmpeg.exe in the archive"));
        }
        names.sort_by_key(|name| name == EXE);
        names
            .iter()
            .try_for_each(|name| std::fs::rename(dir.join(temporary(name)), dir.join(name)))
    });
    if result.is_err() {
        for name in &names {
            let _ = std::fs::remove_file(dir.join(temporary(name)));
        }
    }
    result
}

fn temporary(name: &str) -> String {
    format!("{name}.new")
}

fn write_programs(archive: &Path, dir: &Path, names: &mut Vec<String>) -> io::Result<()> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(archive)?)?;
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index)?;
        // None for a name that leads out of the folder.
        let name = entry.enclosed_name().as_deref().and_then(program_name);
        let Some(name) = name.filter(|_| entry.is_file()) else {
            continue;
        };
        names.push(name.clone());
        let mut file = std::fs::File::create(dir.join(temporary(&name)))?;
        io::copy(&mut entry, &mut file)?;
    }
    Ok(())
}

/// The file name of `{archive}/bin/ffmpeg.exe` and `{archive}/bin/*.dll`; None
/// for everything else, also for a name Windows could read as something other
/// than a plain file name.
fn program_name(path: &Path) -> Option<String> {
    let parts: Vec<&str> = path
        .components()
        .map(|part| match part {
            Component::Normal(part) => part.to_str(),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let [_, "bin", name] = parts.as_slice() else {
        return None;
    };
    let plain = name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    (plain && (*name == EXE || name.ends_with(".dll"))).then(|| (*name).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use tempfile::tempdir;

    /// An absolute folder on Windows as well as on Linux.
    fn absolute(path: &str) -> PathBuf {
        PathBuf::from(if cfg!(windows) { r"C:\" } else { "/" }).join(path)
    }

    // VCAP-025
    #[test]
    fn only_absolute_places_are_looked_at_in_a_fixed_order() {
        let path = std::env::join_paths([
            absolute("tools"),
            PathBuf::new(),
            PathBuf::from("."),
            PathBuf::from("bin"),
            absolute("more"),
            absolute("tools"),
        ])
        .unwrap();
        let (local, user) = (absolute("local"), absolute("user"));
        let (chosen, own) = (absolute("chosen/ffmpeg.exe"), absolute("own/ffmpeg.exe"));
        let expected = [
            chosen.clone(),
            own.clone(),
            absolute("tools/ffmpeg.exe"),
            absolute("more/ffmpeg.exe"),
            absolute("local/Microsoft/WinGet/Links/ffmpeg.exe"),
            absolute("user/scoop/shims/ffmpeg.exe"),
        ];
        let all = candidates(&path, Some(&local), Some(&user), Some(&chosen), &own);
        assert_eq!(all, expected);
        // A relative choice, or no data folder, is left out as well.
        let relative = Path::new("ffmpeg.exe");
        let none = candidates(OsStr::new(""), None, None, Some(relative), relative);
        assert!(none.is_empty());
    }

    const VERSION: &str = "ffmpeg version n9.1-7-gb19b76de55-20261130 Copyright (c) 2000-2026 the FFmpeg developers\r\nbuilt with gcc 16.2.0\r\n";
    const ENCODER_LIST: &str = "Encoders:\r\n V..... = Video\r\n ------\r\n V....D libopenh264          OpenH264 H.264 (codec h264)\r\n V....D h264_mf              H264 via MediaFoundation (codec h264)\r\n";
    const MP4_HELP: &str = "  -movflags  <flags>\r\n     hybrid_fragmented  E.... For recoverability, write a fragmented file\r\n";

    // VCAP-025, VCAP-027
    #[test]
    fn a_usable_ffmpeg_has_a_version_an_h264_encoder_and_a_crash_safe_mp4() {
        let probe = |version, encoders, help| parse_probe(version, encoders, help);
        let ready = |encoder: &str| Some(("n9.1-7-gb19b76de55-20261130".into(), encoder.into()));
        assert_eq!(probe(VERSION, ENCODER_LIST, MP4_HELP), ready("libopenh264"));
        let other = " V....D libx264  x264\n V....D libopenh264_other  no\n";
        assert_eq!(probe(VERSION, other, MP4_HELP), ready("libx264"));
        // The name in a description is not an encoder.
        assert_eq!(probe(VERSION, " V....D x  like libx264\n", MP4_HELP), None);
        // Neither the graphics card's encoders nor Windows' own are used.
        let others = " V....D h264_amf  a\n V....D h264_nvenc  n\n V....D h264_mf  m\n";
        assert_eq!(probe(VERSION, others, MP4_HELP), None);
        assert_eq!(probe(VERSION, ENCODER_LIST, "-movflags"), None);
        assert_eq!(probe("ffplay version 9", ENCODER_LIST, MP4_HELP), None);
        assert_eq!(probe("", "", ""), None);
    }

    // VCAP-025, VCAP-027
    #[test]
    fn the_first_program_that_works_is_used_else_the_reason_is_told() {
        let dir = tempdir().unwrap();
        let programs: Vec<PathBuf> = ["chosen", "own", "found"]
            .map(|n| dir.path().join(n))
            .into();
        let look = |test: &dyn Fn(&Path) -> Tested| {
            first_usable(&programs, &programs[1], Some(&programs[0]), test)
        };
        let works = || Ok(("9.1".to_string(), "libopenh264".to_string()));
        // Nothing is there, so nothing is started.
        assert_eq!(look(&|_| unreachable!()).state, "missing");
        for program in &programs {
            std::fs::write(program, "").unwrap();
        }
        let first = look(&|_| works());
        assert_eq!(first.state, "ready");
        assert_eq!(first.source.as_deref(), Some("chosen"));
        assert_eq!(first.version.as_deref(), Some("9.1"));
        let old = || Err(Refusal::Unusable("old".into()));
        // A choice that does not work leaves Handy's own in use.
        let own = look(&|exe| match exe.ends_with("chosen") {
            true => old(),
            false => works(),
        });
        assert_eq!(own.state, "ready");
        assert_eq!(own.source.as_deref(), Some("downloaded"));
        let last = look(&|exe| {
            if exe.ends_with("found") {
                works()
            } else {
                old()
            }
        });
        assert_eq!((last.state.as_str(), last.error), ("ready", None));
        assert_eq!(last.source.as_deref(), Some("found"));
        let none = look(&|_| old());
        assert_eq!(none.state, "unusable");
        assert_eq!(none.source.as_deref(), Some("chosen"));
        assert_eq!(none.error.as_deref(), Some("old"));
        let blocked = look(&|exe| match exe.ends_with("own") {
            true => Err(Refusal::Blocked),
            false => old(),
        });
        assert_eq!(blocked.state, "blocked");
        assert_eq!(blocked.source.as_deref(), Some("downloaded"));
    }

    // VCAP-027
    #[cfg(windows)]
    #[test]
    fn a_program_windows_refuses_is_blocked() {
        let refused = |code| Refusal::from(io::Error::from_raw_os_error(code));
        assert_eq!(refused(4551), Refusal::Blocked);
        assert!(matches!(refused(2), Refusal::Unusable(_)));
    }

    // VCAP-025
    #[test]
    fn a_program_that_does_not_answer_is_ended_after_5_seconds() {
        let started = Instant::now();
        let asked = if cfg!(windows) {
            let ping = Path::new(r"C:\Windows\System32\PING.EXE");
            ask(ping, &["-n", "60", "127.0.0.1"])
        } else {
            ask(Path::new("/bin/sleep"), &["60"])
        };
        assert_eq!(asked, Err(Refusal::Unusable(NO_ANSWER.into())));
        assert!(started.elapsed() < Duration::from_secs(7));
        assert!(ask(&absolute("nowhere/ffmpeg.exe"), &[]).is_err());
    }

    // VCAP-031, VCAP-033
    #[test]
    fn the_file_is_written_without_sound_and_in_readable_parts() {
        let out = absolute("a folder/video.mp4");
        for encoder in ENCODERS {
            let args = encode_args(encoder, 1920, 1080, 15, &out);
            let line = args.join(OsStr::new(" ")).into_string().unwrap();
            for part in [
                "-video_size 1920x1080 -framerate 15 -i pipe:0 -an ",
                "format=yuv420p ",
                &format!("-c:v {encoder} "),
                "-g 150 ",
                "-movflags +hybrid_fragmented -frag_duration 2000000 -flush_packets 1 -f mp4",
            ] {
                assert!(line.contains(part), "{part} is missing in {line}");
            }
            assert_eq!(args.last().unwrap(), out.as_os_str());
        }
    }

    #[test]
    fn the_encoder_runs_on_the_processor_with_few_threads() {
        let out = absolute("video.mp4");
        // Also for a name that is not one of Handy's.
        for encoder in ENCODERS.into_iter().chain(["h264_amf", "h264_mf"]) {
            let args = encode_args(encoder, 1920, 1080, 15, &out);
            let after = |name: &str| {
                let at = args.iter().position(|arg| arg == name).unwrap();
                args[at + 1].to_str().unwrap()
            };
            assert!(ENCODERS.contains(&after("-c:v")), "{encoder}");
            assert_eq!(after("-filter_threads"), "2");
            assert_eq!(after("-threads"), "2");
            assert!(!args.iter().any(|arg| arg == "-hwaccel"));
        }
    }

    fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (name, content) in entries {
            zip.start_file(*name, options).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    // VCAP-026
    #[test]
    fn only_ffmpeg_and_its_dlls_are_unpacked() {
        let dir = tempdir().unwrap();
        let (archive, target) = (dir.path().join("a.zip"), dir.path().join("ffmpeg"));
        std::fs::create_dir(&target).unwrap();
        std::fs::write(target.join("own notes.txt"), "mine").unwrap();
        std::fs::write(target.join("avcodec-63.dll"), "old").unwrap();
        let content = zip_of(&[
            ("ff/bin/ffmpeg.exe", b"program"),
            ("ff/bin/avcodec-63.dll", b"library"),
            ("ff/bin/ffplay.exe", b"x"),
            ("ff/LICENSE.txt", b"x"),
            ("ff/lib/other.dll", b"x"),
            ("ff/bin/deep/other.dll", b"x"),
            ("bin/ffmpeg.exe", b"x"),
            ("../bin/evil.dll", b"x"),
            ("ff/bin/../../../evil.dll", b"x"),
            ("/ff/bin/evil.dll.exe", b"x"),
            ("ff/bin/evil:stream.dll", b"x"),
            ("ff/bin/..\\evil.dll", b"x"),
        ]);
        std::fs::write(&archive, content).unwrap();
        unpack(&archive, &target).unwrap();
        assert_eq!(
            names_in(&target),
            ["avcodec-63.dll", "ffmpeg.exe", "own notes.txt"]
        );
        assert_eq!(std::fs::read(target.join(EXE)).unwrap(), b"program");
        let dll = std::fs::read(target.join("avcodec-63.dll")).unwrap();
        assert_eq!(dll, b"library");
        assert_eq!(names_in(dir.path()), ["a.zip", "ffmpeg"]);
    }

    // VCAP-026
    #[test]
    fn an_archive_without_ffmpeg_or_a_broken_one_leaves_nothing_behind() {
        let dir = tempdir().unwrap();
        let archive = dir.path().join("a.zip");
        let mut broken = zip_of(&[
            ("ff/bin/a.dll", &[7; 5000]),
            ("ff/bin/ffmpeg.exe", b"program"),
        ]);
        broken[45] ^= 0xFF;
        for content in [zip_of(&[("ff/bin/a.dll", b"x")]), broken, vec![1; 100]] {
            std::fs::write(&archive, content).unwrap();
            assert!(unpack(&archive, dir.path()).is_err());
            assert_eq!(names_in(dir.path()), ["a.zip"]);
        }
    }

    /// Answers one request after the other with what `answer` makes of the
    /// asked range, then closes the connection. Returns the address and what
    /// was asked.
    fn serve(
        answer: impl Fn(Option<usize>) -> (String, Vec<u8>) + Send + 'static,
    ) -> (String, Arc<Mutex<Vec<Option<usize>>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/ffmpeg.zip", listener.local_addr().unwrap());
        let asked = Arc::new(Mutex::new(Vec::new()));
        let note = Arc::clone(&asked);
        std::thread::spawn(move || {
            for connection in listener.incoming() {
                let mut connection = connection.unwrap();
                let mut request = Vec::new();
                let mut byte = [0u8; 1];
                while !request.ends_with(b"\r\n\r\n") && connection.read(&mut byte).unwrap() == 1 {
                    request.push(byte[0]);
                }
                let request = String::from_utf8(request).unwrap().to_lowercase();
                let range = request
                    .lines()
                    .find_map(|line| line.strip_prefix("range: bytes="))
                    .and_then(|range| range.trim_end_matches('-').parse().ok());
                note.lock().unwrap().push(range);
                let (head, body) = answer(range);
                let _ = connection.write_all(format!("HTTP/1.1 {head}\r\n\r\n").as_bytes());
                let _ = connection.write_all(&body);
            }
        });
        (url, asked)
    }

    /// A server that holds `content` and knows ranges.
    fn whole(content: Vec<u8>) -> impl Fn(Option<usize>) -> (String, Vec<u8>) {
        move |range| {
            let body = content[range.unwrap_or(0)..].to_vec();
            let status = if range.is_some() {
                "206 Partial"
            } else {
                "200 OK"
            };
            (format!("{status}\r\nContent-Length: {}", body.len()), body)
        }
    }

    fn sha256(content: &[u8]) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(content);
        digest.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    /// Random-looking bytes, so the archive is not tiny.
    fn sample() -> Vec<u8> {
        let mut state = 1u32;
        let noise: Vec<u8> = (0..600_000)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (state >> 24) as u8
            })
            .collect();
        zip_of(&[("ff/bin/ffmpeg.exe", b"program"), ("ff/bin/a.dll", &noise)])
    }

    async fn install_from(url: &str, content: &[u8], dir: &Path) -> Result<(), String> {
        static NEVER: AtomicBool = AtomicBool::new(false);
        let archive = Archive {
            url: url.into(),
            size: content.len() as u64,
            sha256: sha256(content),
        };
        install(archive, dir.into(), &NEVER, &|_| {}).await
    }

    // VCAP-026
    #[tokio::test]
    async fn the_checked_archive_is_unpacked_and_removed() {
        let (content, dir) = (sample(), tempdir().unwrap());
        let (url, _) = serve(whole(content.clone()));
        install_from(&url, &content, dir.path()).await.unwrap();
        assert_eq!(names_in(dir.path()), ["a.dll", "ffmpeg.exe"]);
    }

    // VCAP-026
    #[tokio::test]
    async fn an_archive_with_another_checksum_is_deleted_and_not_unpacked() {
        let (content, dir) = (sample(), tempdir().unwrap());
        let mut other = content.clone();
        other[300_000] ^= 1;
        let (url, _) = serve(whole(other));
        let error = install_from(&url, &content, dir.path()).await.unwrap_err();
        assert_eq!(error, WRONG_FILE);
        assert!(names_in(dir.path()).is_empty());
    }

    // VCAP-026
    #[tokio::test]
    async fn an_archive_of_another_size_is_deleted_and_not_unpacked() {
        let (content, dir) = (sample(), tempdir().unwrap());
        let longer = [content.clone(), vec![0; 10]].concat();
        let shorter = content[..content.len() - 10].to_vec();
        for other in [longer, shorter, b"<html>Sign in</html>".to_vec()] {
            let (url, _) = serve(whole(other));
            let error = install_from(&url, &content, dir.path()).await.unwrap_err();
            assert_eq!(error, WRONG_FILE);
            assert!(names_in(dir.path()).is_empty());
        }
    }

    // VCAP-026
    #[tokio::test]
    async fn a_cut_download_goes_on_where_it_stopped() {
        let (content, dir) = (sample(), tempdir().unwrap());
        let half = content.len() / 2;
        let first = {
            let content = content.clone();
            move |_| {
                let head = format!("200 OK\r\nContent-Length: {}", content.len());
                (head, content[..half].to_vec())
            }
        };
        let (url, _) = serve(first);
        assert!(install_from(&url, &content, dir.path()).await.is_err());
        assert_eq!(names_in(dir.path()), [PART]);
        let (url, asked) = serve(whole(content.clone()));
        install_from(&url, &content, dir.path()).await.unwrap();
        assert_eq!(*asked.lock().unwrap(), [Some(half)]);
        assert_eq!(names_in(dir.path()), ["a.dll", "ffmpeg.exe"]);
    }

    // VCAP-026
    #[tokio::test]
    async fn a_wrong_part_from_before_does_not_spoil_the_download() {
        let (content, dir) = (sample(), tempdir().unwrap());
        let part = dir.path().join(PART);
        // Too long: fetched again from the start.
        std::fs::write(&part, vec![0; content.len() + 1]).unwrap();
        let (url, asked) = serve(whole(content.clone()));
        install_from(&url, &content, dir.path()).await.unwrap();
        assert_eq!(*asked.lock().unwrap(), [None]);
        // A server that does not know ranges sends everything again.
        std::fs::write(&part, vec![0; 1000]).unwrap();
        let all = whole(content.clone());
        let (url, _) = serve(move |_| all(None));
        install_from(&url, &content, dir.path()).await.unwrap();
        // Other bytes: the checksum notices, and the next click starts anew.
        std::fs::write(&part, vec![0; 1000]).unwrap();
        let (url, _) = serve(whole(content.clone()));
        assert!(install_from(&url, &content, dir.path()).await.is_err());
        assert!(!part.exists());
        // A server that has less than the part: also anew.
        std::fs::write(&part, vec![0; 1000]).unwrap();
        let (url, _) = serve(|_| ("416 No\r\nContent-Length: 0".into(), Vec::new()));
        assert!(install_from(&url, &content, dir.path()).await.is_err());
        assert!(!part.exists());
    }

    // VCAP-026
    #[tokio::test]
    async fn a_cancelled_download_ends_at_once_and_keeps_its_part() {
        static CANCEL: AtomicBool = AtomicBool::new(false);
        let (content, dir) = (sample(), tempdir().unwrap());
        let (size, start) = (content.len(), content[..1000].to_vec());
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        // Sends the start and then nothing more.
        std::thread::spawn(move || {
            let (mut connection, _) = listener.accept().unwrap();
            assert!(connection.read(&mut [0u8; 4096]).unwrap() > 0);
            let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\n\r\n");
            connection.write_all(head.as_bytes()).unwrap();
            connection.write_all(&start).unwrap();
            std::thread::sleep(Duration::from_millis(500));
            CANCEL.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_secs(5));
        });
        let archive = Archive {
            url,
            size: size as u64,
            sha256: sha256(&content),
        };
        let started = Instant::now();
        let installed = install(archive, dir.path().into(), &CANCEL, &|_| {}).await;
        assert_eq!(installed, Err(CANCELLED.into()));
        assert!(started.elapsed() < Duration::from_secs(2));
        assert_eq!(names_in(dir.path()), [PART]);
    }

    /// With the real FFmpeg, see `encoder::tests::real`.
    // VCAP-025
    #[cfg(windows)]
    #[test]
    fn the_real_ffmpeg_is_ready_and_leaves_no_test_video() {
        let Some(exe) = std::env::var_os("HANDY_TEST_FFMPEG").map(PathBuf::from) else {
            return;
        };
        let started = Instant::now();
        let (version, encoder) = examine(&exe).unwrap();
        eprintln!("{version}, {encoder}, tested in {:?}", started.elapsed());
        assert!(ENCODERS.contains(&encoder.as_str()));
        let left = names_in(&std::env::temp_dir());
        assert!(
            !left
                .iter()
                .any(|name| name.starts_with("handy-ffmpeg-test-"))
        );
        // Another program is not FFmpeg, whatever it answers.
        assert!(examine(&exe.with_file_name("ffprobe.exe")).is_err());
    }

    /// `HANDY_TEST_FFMPEG_ZIP` is a copy of the pinned archive.
    // VCAP-026
    #[cfg(windows)]
    #[tokio::test]
    async fn the_pinned_archive_gives_a_working_ffmpeg() {
        let Some(copy) = std::env::var_os("HANDY_TEST_FFMPEG_ZIP") else {
            return;
        };
        let (content, dir) = (std::fs::read(copy).unwrap(), tempdir().unwrap());
        assert_eq!(content.len() as u64, DOWNLOAD_SIZE);
        assert_eq!(sha256(&content), DOWNLOAD_SHA256);
        let (url, _) = serve(whole(content.clone()));
        let started = Instant::now();
        install_from(&url, &content, dir.path()).await.unwrap();
        eprintln!(
            "installed in {:?}: {:?}",
            started.elapsed(),
            names_in(dir.path())
        );
        let started = Instant::now();
        let answer = ask(&dir.path().join(EXE), &["-version"]);
        eprintln!("first answer after {:?}", started.elapsed());
        assert!(answer.unwrap().contains("n9.1-7-gb19b76de55"));
        assert!(examine(&dir.path().join(EXE)).is_ok());
        assert_eq!(names_in(dir.path()).len(), 8);
    }
}
