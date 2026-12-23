//! Pictures and video on the disk: one folder per take, with a `manifest.json`
//! that names every file Handy wrote into it.
//!
//! Handy may be ended between any two steps, so their order is the rule here:
//! - The manifest names a picture before its file appears. Every file can be
//!   found by name later, and an entry without its file counts as not there.
//! - One picture or the video goes file first, entry second.
//! - A whole take goes with the marker `discarded` first. A folder with the
//!   marker is never shown again, and the next start finishes the job.
//!
//! Files that Handy did not write are never touched, and a manifest that cannot
//! be read stays as it is, with everything beside it.

use super::frame::Frame;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

const MANIFEST: &str = "manifest.json";
const VIDEO: &str = "video.mp4";
const MARKER: &str = "discarded";
/// Why a video is not complete when Handy itself was ended.
const INTERRUPTED: &str = "interrupted";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct VisualItem {
    pub id: u32,
    /// "pin" or "auto".
    pub kind: String,
    pub file: String,
    /// Where the file is now; empty in the manifest, so a profile can move.
    pub path: String,
    pub taken_ms: u64,
    pub taken_unix: i64,
    pub width: u32,
    pub height: u32,
    pub description: Option<String>,
    pub described_by: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, specta::Type)]
pub struct VisualVideo {
    pub file: String,
    pub path: String,
    pub start_ms: u64,
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub complete: bool,
    pub stopped_reason: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, specta::Type)]
pub struct VisualNote {
    pub id: String,
    pub recording: Option<String>,
    pub started_unix: i64,
    pub items: Vec<VisualItem>,
    pub video: Option<VisualVideo>,
    pub bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, specta::Type)]
pub struct VisualNoteSummary {
    pub id: String,
    pub recording: Option<String>,
    pub started_unix: i64,
    pub pictures: u32,
    pub has_video: bool,
    pub bytes: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
struct Manifest {
    /// The take's file name in History.
    recording: Option<String>,
    /// The take is over.
    closed: bool,
    /// Never used twice, so a description cannot land on a later picture.
    next_id: u32,
    items: Vec<VisualItem>,
    video: Option<VisualVideo>,
}

impl Manifest {
    fn is_empty(&self) -> bool {
        self.items.is_empty() && self.video.is_none()
    }
}

/// The folders of the takes that run now. Every change of a manifest happens
/// under this lock, for all `Store`s of the process: two changes at once would
/// lose one of them.
static RUNNING: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

fn lock() -> MutexGuard<'static, BTreeSet<PathBuf>> {
    RUNNING.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Clone, Debug)]
pub struct Store {
    root: PathBuf,
}

impl Store {
    /// `root` is `{app data}/visuals`; it is made with the first take that needs it.
    pub fn new(root: PathBuf) -> Store {
        Store { root }
    }

    /// The folder for a take that began at `ts`. Returns the id of the note.
    pub fn begin(&self, ts: u64) -> io::Result<String> {
        let mut running = lock();
        step()?;
        fs::create_dir_all(&self.root)?;
        // Two takes can begin within one second.
        for n in 1..100 {
            let id = match n {
                1 => ts.to_string(),
                n => format!("{ts}-{n}"),
            };
            let dir = self.root.join(&id);
            step()?;
            match fs::create_dir(&dir) {
                Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
                made => made?,
            }
            let manifest = Manifest {
                next_id: 1,
                ..Default::default()
            };
            write_manifest(&dir, &manifest).inspect_err(|_| remove_folder(&dir))?;
            running.insert(dir);
            return Ok(id);
        }
        Err(ErrorKind::AlreadyExists.into())
    }

    pub fn save_picture(
        &self,
        note: &str,
        kind: &str,
        frame: &Frame,
        taken_ms: u64,
    ) -> io::Result<VisualItem> {
        let taken_unix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        let png = encode(frame)?;

        let _lock = lock();
        let (dir, mut manifest) = self.open(note)?;
        let id = manifest.next_id;
        let mut item = VisualItem {
            id,
            kind: kind.to_string(),
            file: picture_name(id),
            path: String::new(),
            taken_ms,
            taken_unix,
            width: frame.width,
            height: frame.height,
            description: None,
            described_by: None,
        };
        manifest.next_id = id.saturating_add(1);
        manifest.items.push(item.clone());
        write_manifest(&dir, &manifest)?;

        let path = dir.join(&item.file);
        if let Err(e) = write_whole(&path, &png) {
            manifest.items.pop();
            let _ = write_manifest(&dir, &manifest);
            return Err(e);
        }
        item.path = shown(&path);
        Ok(item)
    }

    /// Where FFmpeg writes the video of this take.
    pub fn video_path(&self, note: &str) -> io::Result<PathBuf> {
        let _lock = lock();
        Ok(self.open(note)?.0.join(VIDEO))
    }

    /// What is known about the video. Called when it starts, as not complete, and
    /// again when it is closed, as complete or with a reason: until then it is not
    /// shown, and after a crash the first call still tells the rest.
    pub fn set_video(&self, note: &str, video: VisualVideo) -> io::Result<()> {
        let _lock = lock();
        let (dir, mut manifest) = self.open(note)?;
        manifest.video = Some(VisualVideo {
            file: VIDEO.to_string(),
            path: String::new(),
            ..video
        });
        write_manifest(&dir, &manifest)
    }

    /// History has the take that began at `ts` under the name `recording`, which
    /// may hold another time. False when that take has no pictures.
    pub fn attach(&self, ts: u64, recording: &str) -> io::Result<bool> {
        let _lock = lock();
        for id in self.ids().iter().rev().filter(|id| started(id) == ts) {
            let Ok((dir, mut manifest)) = self.open(id) else {
                continue;
            };
            if manifest.recording.as_deref().is_none_or(|r| r == recording) {
                manifest.recording = Some(recording.to_string());
                write_manifest(&dir, &manifest)?;
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The take is over, but its video is still being closed: its pictures are
    /// shown already. `close` follows.
    pub fn show(&self, note: &str) -> io::Result<()> {
        let _lock = lock();
        let (dir, mut manifest) = self.open(note)?;
        manifest.closed = true;
        write_manifest(&dir, &manifest)
    }

    /// The take is over and its video, if any, is closed. A note with nothing in
    /// it goes away.
    pub fn close(&self, note: &str) -> io::Result<()> {
        let mut running = lock();
        let (dir, manifest) = self.open(note)?;
        running.remove(&dir);
        let recording = manifest.recording.clone();
        finish(&dir, manifest, recording)
    }

    /// History entries were deleted: `gone` knows their recordings. Returns whether
    /// a take went with them.
    pub fn remove_for_recordings(&self, gone: &dyn Fn(&str) -> bool) -> bool {
        let mut removed = false;
        for id in self.ids() {
            let mut running = lock();
            if let Ok((dir, manifest)) = self.open(&id)
                && manifest.recording.as_deref().is_some_and(gone)
            {
                running.remove(&dir);
                removed = true;
                if let Err(e) = remove_take(&dir) {
                    log::warn!("Pictures of a deleted entry are still there: {}", e.kind());
                }
            }
        }
        removed
    }

    pub fn delete_item(&self, note: &str, item: u32) -> io::Result<()> {
        let _lock = lock();
        let (dir, mut manifest) = self.open(note)?;
        if let Some(gone) = manifest.items.iter().find(|i| i.id == item) {
            remove_file(&dir.join(&gone.file))?;
        }
        manifest.items.retain(|i| i.id != item);
        write_or_remove(&dir, &manifest)
    }

    pub fn delete_video(&self, note: &str) -> io::Result<()> {
        let _lock = lock();
        let (dir, mut manifest) = self.open(note)?;
        remove_file(&dir.join(VIDEO))?;
        manifest.video = None;
        write_or_remove(&dir, &manifest)
    }

    pub fn delete_note(&self, note: &str) -> io::Result<()> {
        let mut running = lock();
        let dir = self.dir(note)?;
        running.remove(&dir);
        // Nothing there: nothing to delete.
        if !dir.try_exists()? {
            return Ok(());
        }
        remove_take(&dir)
    }

    /// False when the picture is gone.
    pub fn set_description(&self, note: &str, item: u32, text: &str, by: &str) -> io::Result<bool> {
        let _lock = lock();
        let (dir, mut manifest) = match self.open(note) {
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            opened => opened?,
        };
        let Some(item) = manifest
            .items
            .iter_mut()
            .find(|i| i.id == item && size(&dir.join(&i.file)).is_some())
        else {
            return Ok(false);
        };
        item.description = Some(text.to_string());
        item.described_by = Some(by.to_string());
        write_manifest(&dir, &manifest)?;
        Ok(true)
    }

    /// `item` is the number of a picture or "video".
    pub fn copy_to(&self, note: &str, item: &str, dest: &Path) -> io::Result<()> {
        let source = {
            let _lock = lock();
            let (dir, manifest) = self.open(note)?;
            let file = if item == "video" {
                manifest.video.map(|v| v.file)
            } else {
                let picture = |i: &VisualItem| i.id.to_string() == item;
                manifest.items.into_iter().find(picture).map(|i| i.file)
            };
            dir.join(file.ok_or(ErrorKind::NotFound)?)
        };
        // Never over the source, nor over another picture Handy keeps.
        let root = real(&self.root);
        if [Some(dest), dest.parent()]
            .into_iter()
            .flatten()
            .any(|p| real(p).starts_with(&root))
        {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "the copy would lie in Handy's own folder",
            ));
        }
        fs::copy(&source, dest).map(|_| ())
    }

    /// The takes that are over and have something to show, newest first.
    pub fn index(&self) -> Vec<VisualNoteSummary> {
        self.ids()
            .iter()
            .rev()
            .filter_map(|id| {
                let (manifest, bytes) = self.view(id)?;
                (manifest.closed && !manifest.is_empty()).then(|| VisualNoteSummary {
                    id: id.clone(),
                    recording: manifest.recording,
                    started_unix: started(id) as i64,
                    pictures: manifest.items.len() as u32,
                    has_video: manifest.video.is_some(),
                    bytes,
                })
            })
            .collect()
    }

    /// Whether a take is in no list because its manifest cannot be read.
    pub fn has_unreadable(&self) -> bool {
        self.ids().iter().any(|id| {
            let _lock = lock();
            matches!(self.open(id), Err(e) if e.kind() != ErrorKind::NotFound)
        })
    }

    pub fn note(&self, id: &str) -> Option<VisualNote> {
        let (manifest, bytes) = self.view(id)?;
        Some(VisualNote {
            id: id.to_string(),
            recording: manifest.recording,
            started_unix: started(id) as i64,
            items: manifest.items,
            video: manifest.video,
            bytes,
        })
    }

    /// After the start of Handy: finishes what the last run could not. Takes are
    /// closed, discarded ones removed, and each note belongs to its recording if
    /// History has one. A `has_recording` that cannot tell should answer true: the
    /// next start puts a wrong link right, but a name that was dropped is lost.
    pub fn reconcile_at_startup(&self, has_recording: &dyn Fn(&str) -> bool) {
        for id in self.ids() {
            if let Err(e) = self.reconcile(&id, has_recording) {
                log::warn!("Pictures of a take could not be tidied up: {}", e.kind());
            }
        }
    }

    fn reconcile(&self, id: &str, has_recording: &dyn Fn(&str) -> bool) -> io::Result<()> {
        let running = lock();
        let dir = self.dir(id)?;
        // A take that began while this runs.
        if running.contains(&dir) {
            return Ok(());
        }
        if dir.join(MARKER).try_exists()? {
            return remove_take(&dir);
        }
        let manifest = match read_manifest(&dir) {
            // Ended while the folder was made, before anything was in it.
            Err(e) if e.kind() == ErrorKind::NotFound => {
                remove_file(&beside(&dir.join(MANIFEST)))?;
                remove_folder(&dir);
                return Ok(());
            }
            read => read?,
        };
        // Else the name the recorder gives a take, also when it recovers one.
        let usual = format!("handy-{}.opus", started(id));
        let recording = [manifest.recording.clone(), Some(usual)]
            .into_iter()
            .flatten()
            .find(|name| has_recording(name));
        finish(&dir, manifest, recording)
    }

    /// What is there to see of a note, with its size on the disk.
    fn view(&self, id: &str) -> Option<(Manifest, u64)> {
        let _lock = lock();
        let (dir, manifest) = self.open(id).ok()?;
        let mut manifest = present(&dir, manifest);
        // Without an end it is still being written or closed. If Handy was ended
        // meanwhile, the next start gives it one (`finish`).
        manifest.video = manifest
            .video
            .filter(|v| v.complete || v.stopped_reason.is_some());
        let mut bytes = 0u64;
        let files = manifest.items.iter_mut().map(|i| (&i.file, &mut i.path));
        let video = manifest.video.iter_mut().map(|v| (&v.file, &mut v.path));
        for (file, path) in files.chain(video) {
            let full = dir.join(file);
            bytes = bytes.saturating_add(size(&full).unwrap_or(0));
            *path = shown(&full);
        }
        Some((manifest, bytes))
    }

    /// The folder and manifest of a note that was not discarded.
    fn open(&self, note: &str) -> io::Result<(PathBuf, Manifest)> {
        let dir = self.dir(note)?;
        if dir.join(MARKER).try_exists()? {
            return Err(ErrorKind::NotFound.into());
        }
        let manifest = read_manifest(&dir)?;
        Ok((dir, manifest))
    }

    /// Ids come from the windows too: only a name that `begin` can have made is
    /// taken, so none leads out of the folder.
    fn dir(&self, note: &str) -> io::Result<PathBuf> {
        if !is_id(note) {
            return Err(ErrorKind::InvalidInput.into());
        }
        Ok(self.root.join(note))
    }

    /// All notes, oldest first.
    fn ids(&self) -> Vec<String> {
        let mut ids: Vec<String> = fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
            .filter(|name| is_id(name))
            .collect();
        ids.sort_by_cached_key(|id| (started(id), id.len(), id.clone()));
        ids
    }
}

/// "1766480000", or "1766480000-2" for the second take of that second.
fn is_id(name: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let (ts, n) = name.split_once('-').unwrap_or((name, "2"));
    name.len() <= 24 && number(ts) && number(n)
}

/// When the take of this note began, in seconds since 1970.
fn started(id: &str) -> u64 {
    id.split('-')
        .next()
        .and_then(|ts| ts.parse().ok())
        .unwrap_or(0)
}

fn picture_name(id: u32) -> String {
    format!("picture-{id:04}.png")
}

/// PNG without transparency, packed for speed: a pin waits for it.
pub(crate) fn encode(frame: &Frame) -> io::Result<Vec<u8>> {
    // The encoder counts with the size as it is given.
    if u64::from(frame.width) * u64::from(frame.height) != (frame.bgra.len() / 4) as u64 {
        return Err(ErrorKind::InvalidInput.into());
    }
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, frame.width, frame.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&frame.to_rgb())?;
    writer.finish()?;
    Ok(png)
}

fn read_manifest(dir: &Path) -> io::Result<Manifest> {
    let unreadable = || io::Error::new(ErrorKind::InvalidData, "the manifest cannot be read");
    let bytes = fs::read(dir.join(MANIFEST))?;
    let manifest: Manifest = serde_json::from_slice(&bytes).map_err(|_| unreadable())?;
    // Files are deleted by these names, so they must be the ones Handy gives.
    let ours = manifest.items.iter().all(|i| i.file == picture_name(i.id))
        && manifest.video.iter().all(|v| v.file == VIDEO);
    ours.then_some(manifest).ok_or_else(unreadable)
}

fn write_manifest(dir: &Path, manifest: &Manifest) -> io::Result<()> {
    write_whole(&dir.join(MANIFEST), &serde_json::to_vec_pretty(manifest)?)
}

/// Deleting the last thing of a take that is over deletes its folder too.
fn write_or_remove(dir: &Path, manifest: &Manifest) -> io::Result<()> {
    if manifest.closed && manifest.is_empty() {
        return remove_take(dir);
    }
    write_manifest(dir, manifest)
}

/// Leaves out what the manifest names but the folder does not have: ended while
/// it was being written or deleted.
fn present(dir: &Path, mut manifest: Manifest) -> Manifest {
    manifest
        .items
        .retain(|i| size(&dir.join(&i.file)).is_some());
    let has_video = size(&dir.join(VIDEO)).is_some_and(|bytes| bytes > 0);
    manifest.video = manifest.video.filter(|_| has_video);
    manifest
}

/// The take is over: its manifest says from now on what the folder has.
fn finish(dir: &Path, manifest: Manifest, recording: Option<String>) -> io::Result<()> {
    remove_file(&beside(&dir.join(MANIFEST)))?;
    for item in &manifest.items {
        // Half a picture; after this nobody would know its name any more.
        let path = dir.join(&item.file);
        if size(&path).is_none() {
            remove_file(&beside(&path))?;
        }
    }
    let before = manifest.clone();
    let mut manifest = present(dir, manifest);
    manifest.closed = true;
    manifest.recording = recording;
    if manifest.video.is_none() && size(&dir.join(VIDEO)).is_some_and(|bytes| bytes > 0) {
        manifest.video = Some(VisualVideo {
            file: VIDEO.to_string(),
            path: String::new(),
            start_ms: 0,
            duration_ms: 0,
            width: 0,
            height: 0,
            fps: 0,
            complete: false,
            stopped_reason: None,
        });
    }
    if let Some(video) = manifest.video.as_mut().filter(|v| !v.complete) {
        video
            .stopped_reason
            .get_or_insert_with(|| INTERRUPTED.to_string());
    }
    if manifest == before {
        return Ok(());
    }
    write_or_remove(dir, &manifest)
}

/// Deletes a take's pictures and video: only files the manifest names, and those
/// with a fixed name. What cannot be deleted now is deleted at the next start.
fn remove_take(dir: &Path) -> io::Result<()> {
    // Without the marker (a full disk) deleting is still better than keeping.
    let _ = step().and_then(|_| fs::write(dir.join(MARKER), b""));
    let mut result = Ok(());
    match read_manifest(dir) {
        // Already deleted, and it goes after everything it names.
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        manifest => {
            for item in manifest?.items {
                let path = dir.join(&item.file);
                result = result.and(remove_file(&beside(&path)));
                result = result.and(remove_file(&path));
            }
            result = result.and(remove_file(&dir.join(VIDEO)));
        }
    }
    result?;
    remove_file(&beside(&dir.join(MANIFEST)))?;
    remove_file(&dir.join(MANIFEST))?;
    remove_file(&dir.join(MARKER))?;
    remove_folder(dir);
    Ok(())
}

/// Stays when somebody put a file of their own into it.
fn remove_folder(dir: &Path) {
    let _ = step().and_then(|_| fs::remove_dir(dir));
}

fn remove_file(path: &Path) -> io::Result<()> {
    step()?;
    match fs::remove_file(path) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

/// The whole file or none: written beside its place, then renamed into it.
fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = beside(path);
    let write = || {
        step()?;
        let mut file = fs::File::create(&tmp)?;
        step()?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        step()?;
        fs::rename(&tmp, path)
    };
    write().inspect_err(|_| {
        let _ = remove_file(&tmp);
    })
}

/// "manifest.json" -> "manifest.json.tmp".
fn beside(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".tmp");
    name.into()
}

fn size(path: &Path) -> Option<u64> {
    let meta = fs::metadata(path).ok()?;
    meta.is_file().then_some(meta.len())
}

/// The path with links followed; as given where the drive cannot say.
fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path)
        .or_else(|_| std::path::absolute(path))
        .unwrap_or_else(|_| path.to_path_buf())
}

fn shown(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

/// Every change on the disk comes past here first, so that a test can end Handy
/// between any two of them.
#[cfg(not(test))]
fn step() -> io::Result<()> {
    Ok(())
}
#[cfg(test)]
use tests::step;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use tempfile::TempDir;

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Fault {
        None,
        /// Handy is ended before this step: it and all later ones do not happen.
        EndedBefore(u32),
        /// Only this step fails (a file in use, a full disk).
        FailsAt(u32),
    }

    thread_local! {
        static FAULT: Cell<Fault> = const { Cell::new(Fault::None) };
        static STEPS: Cell<u32> = const { Cell::new(0) };
    }

    pub(super) fn step() -> io::Result<()> {
        let n = STEPS.get();
        STEPS.set(n + 1);
        match FAULT.get() {
            Fault::EndedBefore(at) if n >= at => Err(io::Error::other("ended")),
            Fault::FailsAt(at) if n == at => Err(io::Error::other("failed")),
            _ => Ok(()),
        }
    }

    const TS: u64 = 1_766_480_000;
    const OPUS: &str = "handy-1766480000.opus";

    struct Disk {
        store: Store,
        dir: TempDir,
    }

    impl Disk {
        fn new() -> Disk {
            let dir = tempfile::tempdir().unwrap();
            let store = Store::new(dir.path().join("visuals"));
            Disk { store, dir }
        }

        /// Handy starts again and finds these recordings in History.
        fn restart(&self, recordings: &[&str]) {
            lock().retain(|dir| !dir.starts_with(self.dir.path()));
            self.store
                .reconcile_at_startup(&|name| recordings.contains(&name));
        }

        fn folder(&self, note: &str) -> PathBuf {
            self.store.root.join(note)
        }

        fn files(&self, note: &str) -> Vec<String> {
            let mut names: Vec<String> = fs::read_dir(self.folder(note))
                .into_iter()
                .flatten()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            names.sort();
            names
        }

        /// What FFmpeg does.
        fn film(&self, note: &str) {
            fs::write(self.store.video_path(note).unwrap(), b"a film").unwrap();
        }

        /// Two pictures, a video, over and in History.
        fn finished_take(&self) -> String {
            let note = self.store.begin(TS).unwrap();
            self.store
                .save_picture(&note, "pin", &frame(1), 1_000)
                .unwrap();
            self.store
                .save_picture(&note, "auto", &frame(2), 2_000)
                .unwrap();
            self.film(&note);
            self.store.set_video(&note, video(true)).unwrap();
            self.store.attach(TS, OPUS).unwrap();
            self.store.close(&note).unwrap();
            note
        }
    }

    fn frame(colour: u8) -> Frame {
        let bgra = (0..20 * 10).flat_map(|i| [i as u8, colour, 7, 0]).collect();
        Frame::new(20, 10, bgra).unwrap()
    }

    fn video(complete: bool) -> VisualVideo {
        VisualVideo {
            file: String::new(),
            path: String::new(),
            start_ms: 500,
            duration_ms: 4_000,
            width: 640,
            height: 360,
            fps: 5,
            complete,
            stopped_reason: None,
        }
    }

    /// A take with one picture whose video is still open.
    fn filmed(disk: &Disk) -> String {
        let note = disk.store.begin(TS).unwrap();
        disk.store.save_picture(&note, "pin", &frame(1), 0).unwrap();
        disk.store.set_video(&note, video(false)).unwrap();
        disk.film(&note);
        note
    }

    fn pixels(path: &str) -> (u32, u32, Vec<u8>) {
        let file = io::BufReader::new(fs::File::open(path).unwrap());
        let mut reader = png::Decoder::new(file).read_info().unwrap();
        let mut rgb = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgb).unwrap();
        assert_eq!(info.color_type, png::ColorType::Rgb);
        (info.width, info.height, rgb)
    }

    /// Runs `act` once as it is, then ended before and failing at every one of
    /// its steps in turn. After each run Handy starts again and `check` looks at
    /// what is left; `done` is whether `act` reported success. Returns how many
    /// steps there are.
    fn at_every_step(
        prepare: impl Fn(&Disk) -> String,
        act: impl Fn(&Store, &str) -> io::Result<()>,
        check: impl Fn(&Disk, &str, Fault, bool),
    ) -> u32 {
        let run = |fault: Fault| {
            let disk = Disk::new();
            let note = prepare(&disk);
            STEPS.set(0);
            FAULT.set(fault);
            let done = act(&disk.store, &note).is_ok();
            FAULT.set(Fault::None);
            let steps = STEPS.get();
            disk.restart(&[OPUS]);
            check(&disk, &note, fault, done);
            // Nothing on the disk that nobody knows about.
            let mut known = Vec::new();
            if let Some(shown) = disk.store.note(&note) {
                known.push(MANIFEST.to_string());
                known.extend(shown.items.into_iter().map(|i| i.file));
                known.extend(shown.video.map(|v| v.file));
            }
            assert_eq!(disk.files(&note), known, "{fault:?}");
            assert_eq!(disk.folder(&note).exists(), !known.is_empty(), "{fault:?}");
            // One more start changes nothing.
            let index = disk.store.index();
            disk.restart(&[OPUS]);
            assert_eq!(disk.store.index(), index, "{fault:?}");
            steps
        };
        let steps = run(Fault::None);
        for at in 0..steps {
            run(Fault::EndedBefore(at));
            run(Fault::FailsAt(at));
        }
        steps
    }

    // VN-002, VN-014, VN-003
    #[test]
    fn a_take_keeps_its_pictures_in_order_with_their_times_and_its_video() {
        let disk = Disk::new();
        assert!(!disk.store.root.exists(), "no folder before the first take");
        let id = disk.finished_take();

        let note = disk.store.note(&id).unwrap();
        assert_eq!(note.recording.as_deref(), Some(OPUS));
        assert_eq!(note.started_unix, TS as i64);
        let seen: Vec<_> = note
            .items
            .iter()
            .map(|i| (i.id, i.kind.as_str(), i.taken_ms, i.width, i.height))
            .collect();
        assert_eq!(
            seen,
            [(1, "pin", 1_000, 20, 10), (2, "auto", 2_000, 20, 10)]
        );
        assert!(note.items[0].taken_unix > 1_700_000_000);
        let film = note.video.unwrap();
        assert_eq!((film.start_ms, film.complete), (500, true));
        assert_eq!(fs::read(&film.path).unwrap(), b"a film");

        let bytes: u64 = [&note.items[0].path, &note.items[1].path, &film.path]
            .iter()
            .map(|p| fs::metadata(p).unwrap().len())
            .sum();
        let index = disk.store.index();
        assert_eq!(index.len(), 1);
        assert_eq!((index[0].pictures, index[0].has_video), (2, true));
        assert_eq!((index[0].bytes, note.bytes), (bytes, bytes));
        // The user's name in a path stays out of the file.
        let manifest = fs::read_to_string(disk.folder(&id).join(MANIFEST)).unwrap();
        assert!(!manifest.contains("visuals"));
    }

    // VCAP-007
    #[test]
    fn a_saved_picture_has_exactly_the_pixels_it_was_given() {
        let disk = Disk::new();
        let note = disk.store.begin(TS).unwrap();
        let half = super::super::frame::CropRect {
            x: 0.5,
            y: 0.0,
            w: 0.5,
            h: 1.0,
        };
        let wide = Frame::new(
            40,
            20,
            (0..800u32)
                .flat_map(|i| [(i % 40) as u8, (i / 40) as u8, 9, 0])
                .collect(),
        )
        .unwrap();
        let item = disk
            .store
            .save_picture(&note, "pin", &wide.crop(half).unwrap(), 0)
            .unwrap();
        let (w, h, rgb) = pixels(&item.path);
        assert_eq!((w, h, item.width, item.height), (20, 20, 20, 20));
        for (i, px) in rgb.chunks(3).enumerate() {
            assert_eq!(px, [9, (i / 20) as u8, (i % 20 + 20) as u8]);
        }
    }

    #[test]
    fn a_picture_with_a_wrong_size_is_refused_without_a_trace() {
        let disk = Disk::new();
        let note = disk.store.begin(TS).unwrap();
        for (width, height) in [(0, 0), (3, 3), (u32::MAX, u32::MAX)] {
            let broken = Frame {
                width,
                height,
                bgra: vec![0; 8],
            };
            assert!(disk.store.save_picture(&note, "pin", &broken, 0).is_err());
        }
        assert_eq!(disk.files(&note), [MANIFEST]);
    }

    // VN-018
    #[test]
    fn ended_at_any_moment_of_a_take_no_saved_picture_is_lost() {
        let saved = Cell::new(0);
        let steps = at_every_step(
            |_| {
                saved.set(0);
                TS.to_string()
            },
            |store, _| {
                let note = store.begin(TS)?;
                for n in 1..=3 {
                    store.save_picture(&note, "pin", &frame(n), 1_000)?;
                    saved.set(usize::from(n));
                }
                store.attach(TS, OPUS)?;
                store.close(&note)
            },
            |disk, note, _, done| {
                assert!(!done || saved.get() == 3);
                assert_eq!(disk.store.index().len(), saved.get().min(1));
                let Some(note) = disk.store.note(note) else {
                    return;
                };
                assert_eq!(note.items.len(), saved.get());
                assert_eq!(note.recording.as_deref(), Some(OPUS));
                for (n, item) in (1..).zip(&note.items) {
                    assert_eq!(pixels(&item.path).2, frame(n).to_rgb());
                }
            },
        );
        assert!(steps > 20, "{steps}");
    }

    // VN-018, VCAP-033
    #[test]
    fn a_take_interrupted_with_a_video_keeps_it_marked_as_interrupted() {
        for known in [true, false] {
            let disk = Disk::new();
            let note = disk.store.begin(TS).unwrap();
            if known {
                disk.store.set_video(&note, video(false)).unwrap();
            }
            disk.film(&note);
            assert!(disk.store.index().is_empty(), "the take still runs");
            disk.restart(&[]);
            // No recording could be recovered: listed without one.
            let shown = disk.store.note(&note).unwrap();
            assert_eq!(shown.recording, None);
            let film = shown.video.unwrap();
            assert_eq!(
                (film.fps, film.complete),
                (if known { 5 } else { 0 }, false)
            );
            assert_eq!(film.stopped_reason.as_deref(), Some(INTERRUPTED));
            assert!(disk.store.index()[0].has_video);
        }
    }

    // VN-002
    #[test]
    fn a_video_that_is_still_being_closed_is_not_shown_but_the_pictures_are() {
        let disk = Disk::new();
        let store = &disk.store;
        let note = filmed(&disk);
        store.show(&note).unwrap();
        let index = store.index();
        assert_eq!((index.len(), index[0].pictures), (1, 1));
        assert!(!index[0].has_video);
        let shown = store.note(&note).unwrap();
        let picture = fs::metadata(&shown.items[0].path).unwrap().len();
        assert_eq!((shown.video, shown.bytes), (None, picture));

        // The only picture is deleted meanwhile: the video still comes.
        store.delete_item(&note, 1).unwrap();
        assert_eq!(store.index(), []);
        store.set_video(&note, video(true)).unwrap();
        store.close(&note).unwrap();
        let index = store.index();
        assert_eq!((index[0].pictures, index[0].has_video), (0, true));
        assert!(store.note(&note).unwrap().video.unwrap().complete);
    }

    // VN-018, VCAP-033
    #[test]
    fn ended_while_the_video_is_being_closed_it_is_shown_as_interrupted() {
        let interrupted = Cell::new(0);
        at_every_step(
            filmed,
            |store, note| {
                store.show(note)?;
                store.set_video(note, video(true))?;
                store.close(note)
            },
            |disk, note, _, done| {
                let note = disk.store.note(note).unwrap();
                assert_eq!(note.items.len(), 1);
                let film = note.video.unwrap();
                assert!(film.complete || !done);
                let reason = (!film.complete).then_some(INTERRUPTED);
                assert_eq!(film.stopped_reason.as_deref(), reason);
                interrupted.set(interrupted.get() + u32::from(!film.complete));
            },
        );
        assert!(interrupted.get() > 0);
    }

    // VN-007
    #[test]
    fn a_discarded_take_never_comes_back_wherever_it_was_ended() {
        let steps = at_every_step(
            |disk| {
                let note = disk.store.begin(TS).unwrap();
                disk.store.save_picture(&note, "pin", &frame(1), 0).unwrap();
                disk.store.save_picture(&note, "pin", &frame(2), 0).unwrap();
                disk.store.set_video(&note, video(false)).unwrap();
                disk.film(&note);
                note
            },
            |store, note| store.delete_note(note),
            |disk, note, fault, _| {
                // Ended before the marker: Discard had not begun.
                let began = fault != Fault::EndedBefore(0);
                assert_eq!(disk.store.note(note).is_none(), began, "{fault:?}");
            },
        );
        assert!(steps > 8, "{steps}");
    }

    // VN-007
    #[test]
    fn a_discarded_take_is_hidden_at_once_even_if_a_file_is_in_use() {
        let disk = Disk::new();
        let note = disk.finished_take();
        // Marker, then two steps for each picture; the video is in use.
        STEPS.set(0);
        FAULT.set(Fault::FailsAt(5));
        assert!(disk.store.delete_note(&note).is_err());
        FAULT.set(Fault::None);
        assert_eq!(disk.files(&note), [MARKER, MANIFEST, VIDEO]);
        assert!(disk.store.index().is_empty() && disk.store.note(&note).is_none());
        assert!(disk.store.save_picture(&note, "pin", &frame(3), 0).is_err());
        assert!(disk.store.set_video(&note, video(true)).is_err());
        assert!(
            !disk
                .store
                .set_description(&note, 1, "text", "model")
                .unwrap()
        );
        assert!(!disk.store.attach(TS, OPUS).unwrap());
        disk.restart(&[OPUS]);
        assert!(!disk.folder(&note).exists());
    }

    // VN-016, VN-017
    #[test]
    fn deleting_leaves_exactly_the_rest_wherever_it_was_ended() {
        // The whole entry, from History or from the list without a recording.
        for by_recording in [true, false] {
            at_every_step(
                Disk::finished_take,
                |store, note| match by_recording {
                    true => {
                        store.remove_for_recordings(&|name| name == OPUS);
                        Ok(())
                    }
                    false => store.delete_note(note),
                },
                |disk, note, fault, _| {
                    let began = fault != Fault::EndedBefore(0);
                    assert_eq!(disk.store.note(note).is_none(), began, "{fault:?}");
                },
            );
        }
        // One picture.
        at_every_step(
            Disk::finished_take,
            |store, note| store.delete_item(note, 1),
            |disk, note, _, done| {
                let note = disk.store.note(note).unwrap();
                let ids: Vec<u32> = note.items.iter().map(|i| i.id).collect();
                assert!(ids == [2] || (!done && ids == [1, 2]), "{ids:?}");
                assert!(note.video.is_some());
            },
        );
        // The video.
        at_every_step(
            Disk::finished_take,
            |store, note| store.delete_video(note),
            |disk, note, _, done| {
                let note = disk.store.note(note).unwrap();
                assert_eq!(note.items.len(), 2);
                assert!(!done || note.video.is_none());
            },
        );
        // The last thing of a take takes the folder with it.
        at_every_step(
            |disk| {
                let note = disk.finished_take();
                disk.store.delete_item(&note, 1).unwrap();
                disk.store.delete_video(&note).unwrap();
                note
            },
            |store, note| store.delete_item(note, 2),
            |disk, note, _, done| {
                assert!(!done || disk.store.note(note).is_none());
            },
        );
    }

    // VN-007, VN-018
    #[test]
    fn the_tidying_at_the_start_may_be_interrupted_as_well() {
        let begin = |disk: &Disk| {
            let note = disk.store.begin(TS).unwrap();
            disk.store.save_picture(&note, "pin", &frame(1), 0).unwrap();
            disk.store.save_picture(&note, "pin", &frame(2), 0).unwrap();
            // Ended while the second one was written.
            let file = disk.folder(&note).join(picture_name(2));
            fs::rename(&file, beside(&file)).unwrap();
            note
        };
        let tidy = |store: &Store| {
            lock().retain(|dir| !dir.starts_with(&store.root));
            store.reconcile_at_startup(&|name| name == OPUS);
            Ok(())
        };
        at_every_step(
            begin,
            |store, _| tidy(store),
            |disk, note, _, _| {
                let note = disk.store.note(note).unwrap();
                assert_eq!((note.items.len(), note.items[0].id), (1, 1));
            },
        );
        at_every_step(
            |disk| {
                let note = begin(disk);
                fs::write(disk.folder(&note).join(MARKER), b"").unwrap();
                note
            },
            |store, _| tidy(store),
            |disk, note, _, _| assert!(!disk.folder(note).exists()),
        );
    }

    // VN-016
    #[test]
    fn a_file_handy_did_not_write_survives_and_keeps_its_folder() {
        let disk = Disk::new();
        let note = disk.finished_take();
        let theirs = ["notes.txt", "picture-0099.png", "video.mp4.bak"];
        for name in theirs {
            fs::write(disk.folder(&note).join(name), b"mine").unwrap();
        }
        disk.store.delete_note(&note).unwrap();
        assert_eq!(disk.files(&note), theirs);
        disk.restart(&[OPUS]);
        assert_eq!(disk.files(&note), theirs);
        assert!(disk.store.index().is_empty());
        // The next take of that second gets a folder of its own.
        assert_eq!(disk.store.begin(TS).unwrap(), format!("{TS}-2"));
    }

    #[test]
    fn a_manifest_that_cannot_be_read_stays_with_everything_beside_it() {
        let elsewhere = |file: &str| {
            format!(
                r#"{{"app":"notepad.exe","closed":true,"next_id":2,"items":[{{"id":1,"kind":"pin",
                "file":"{file}","path":"","taken_ms":0,"taken_unix":0,"width":1,"height":1}}]}}"#
            )
        };
        for broken in [
            String::new(),
            "{".to_string(),
            r#"{"items": 7}"#.to_string(),
            elsewhere("../../settings_store.json"),
            elsewhere("picture-0002.png"),
        ] {
            let disk = Disk::new();
            let note = disk.finished_take();
            let good = disk.store.begin(TS + 9).unwrap();
            disk.store.save_picture(&good, "pin", &frame(1), 0).unwrap();
            assert!(!disk.store.has_unreadable());
            let settings = disk.dir.path().join("settings_store.json");
            fs::write(&settings, b"settings").unwrap();
            fs::write(disk.folder(&note).join(MANIFEST), &broken).unwrap();
            let files = disk.files(&note);

            disk.restart(&[OPUS]);
            assert!(!disk.store.remove_for_recordings(&|name| name == OPUS));
            assert!(disk.store.has_unreadable());
            assert!(disk.store.delete_item(&note, 1).is_err());
            assert!(disk.store.note(&note).is_none());
            assert_eq!(disk.files(&note), files);
            let manifest = fs::read(disk.folder(&note).join(MANIFEST)).unwrap();
            assert_eq!(manifest, broken.as_bytes());
            assert!(settings.exists());
            // The other takes are there as ever.
            assert_eq!(disk.store.index()[0].id, good);
        }
        // The one used above is right but for the name, also with the program that
        // the first manifests held.
        assert!(serde_json::from_str::<Manifest>(&elsewhere("picture-0001.png")).is_ok());
    }

    #[test]
    fn no_id_leads_out_of_the_folder() {
        let disk = Disk::new();
        let note = disk.finished_take();
        let outside = disk.dir.path().join("7");
        fs::create_dir(&outside).unwrap();
        fs::copy(disk.folder(&note).join(MANIFEST), outside.join(MANIFEST)).unwrap();
        let absolute = outside.to_string_lossy().into_owned();
        for id in [
            "",
            ".",
            "..",
            "../7",
            r"..\7",
            "/7",
            "7/",
            "7/..",
            "-",
            "-1",
            "1-",
            "1-2-3",
            "7 ",
            "7.",
            "7:x",
            "C:7",
            "NUL",
            "٧",
            absolute.as_str(),
        ] {
            let store = &disk.store;
            assert!(!is_id(id), "{id}");
            assert!(store.note(id).is_none());
            assert!(store.video_path(id).is_err());
            assert!(store.save_picture(id, "pin", &frame(1), 0).is_err());
            assert!(store.set_video(id, video(true)).is_err());
            assert!(store.close(id).is_err());
            assert!(store.delete_note(id).is_err() && store.delete_video(id).is_err());
            assert!(store.delete_item(id, 1).is_err());
            assert!(store.set_description(id, 1, "", "").is_err());
            assert!(store.copy_to(id, "1", &disk.dir.path().join("x")).is_err());
        }
        assert!(outside.join(MANIFEST).exists());
        for item in [
            "",
            "0",
            "01",
            "+1",
            " 1",
            "9",
            "../7",
            "Video",
            "manifest.json",
        ] {
            let dest = disk.dir.path().join("copy.png");
            assert!(disk.store.copy_to(&note, item, &dest).is_err(), "{item}");
            assert!(!dest.exists());
        }
    }

    // VN-020
    #[test]
    fn a_copy_goes_where_the_user_says_and_never_over_a_file_handy_keeps() {
        let disk = Disk::new();
        let note = disk.finished_take();
        let folder = disk.folder(&note);
        let (first, second) = (picture_name(1), picture_name(2));
        let before = [&first, &second].map(|f| fs::read(folder.join(f)).unwrap());

        let dest = disk.dir.path().join("my picture.png");
        fs::write(&dest, b"the user said yes to replacing this").unwrap();
        disk.store.copy_to(&note, "1", &dest).unwrap();
        assert_eq!(fs::read(&dest).unwrap(), before[0]);
        let film = disk.dir.path().join("film.mp4");
        disk.store.copy_to(&note, "video", &film).unwrap();
        assert_eq!(fs::read(&film).unwrap(), b"a film");

        let mut inside = vec![
            folder.join(&first),
            folder.join(&second),
            folder.join("new.png"),
            folder.join("..").join(&note).join(&first),
            disk.store.root.join("new.png"),
        ];
        if cfg!(windows) {
            inside.push(folder.join("PICTURE-0001.PNG"));
        }
        for dest in inside {
            assert!(disk.store.copy_to(&note, "1", &dest).is_err(), "{dest:?}");
        }
        assert_eq!(
            disk.files(&note),
            [MANIFEST, first.as_str(), second.as_str(), VIDEO]
        );
        let after = [&first, &second].map(|f| fs::read(folder.join(f)).unwrap());
        assert_eq!(after, before);
    }

    // VN-006
    #[test]
    fn a_take_without_speech_keeps_its_pictures_and_one_without_pictures_leaves_nothing() {
        let disk = Disk::new();
        let silent = disk.store.begin(TS).unwrap();
        disk.store
            .save_picture(&silent, "pin", &frame(1), 0)
            .unwrap();
        disk.store.close(&silent).unwrap();
        let index = disk.store.index();
        assert_eq!((index.len(), &index[0].recording), (1, &None));

        let empty = disk.store.begin(TS + 1).unwrap();
        disk.store.close(&empty).unwrap();
        assert!(!disk.folder(&empty).exists());
        // FFmpeg made the file but never got a picture.
        let unused = disk.store.begin(TS + 2).unwrap();
        disk.store.set_video(&unused, video(false)).unwrap();
        fs::write(disk.store.video_path(&unused).unwrap(), b"").unwrap();
        disk.store.close(&unused).unwrap();
        assert!(!disk.folder(&unused).exists());
    }

    // VN-014
    #[test]
    fn a_recording_finds_its_take_by_the_time_also_under_another_name() {
        let disk = Disk::new();
        let takes: Vec<String> = [TS, TS, TS + 1]
            .iter()
            .map(|ts| {
                let note = disk.store.begin(*ts).unwrap();
                disk.store.save_picture(&note, "pin", &frame(1), 0).unwrap();
                note
            })
            .collect();
        let of = |note: &str| disk.store.note(note).unwrap().recording;
        // The name was taken, so History moved the file on by a second.
        assert!(disk.store.attach(TS + 1, "handy-1766480002.wav").unwrap());
        assert_eq!(of(&takes[2]).as_deref(), Some("handy-1766480002.wav"));
        assert_eq!((of(&takes[0]), of(&takes[1])), (None, None));
        // Two takes of one second: the later one is the one just saved.
        assert!(disk.store.attach(TS, OPUS).unwrap());
        assert_eq!(
            (of(&takes[0]), of(&takes[1]).as_deref()),
            (None, Some(OPUS))
        );
        assert!(!disk.store.attach(TS + 2, "handy-1766480002.wav").unwrap());
        // Attached before or after the end of the take, both count.
        for note in &takes {
            disk.store.close(note).unwrap();
        }
        assert_eq!(disk.store.index().len(), 3);
        assert_eq!(of(&takes[2]).as_deref(), Some("handy-1766480002.wav"));
    }

    // VN-018, VN-009
    #[test]
    fn at_the_start_pictures_go_to_the_recording_history_has_and_are_never_deleted() {
        let disk = Disk::new();
        let note = disk.finished_take();
        // Another History database: listed without a recording.
        disk.restart(&[]);
        assert_eq!(disk.store.note(&note).unwrap().recording, None);
        assert_eq!(disk.store.index()[0].pictures, 2);
        // The old one is back.
        disk.restart(&[OPUS]);
        assert_eq!(
            disk.store.note(&note).unwrap().recording.as_deref(),
            Some(OPUS)
        );
    }

    #[test]
    fn a_take_that_begins_while_the_start_is_tidied_up_is_left_alone() {
        let disk = Disk::new();
        let note = disk.store.begin(TS).unwrap();
        disk.store.reconcile_at_startup(&|_| false);
        disk.store.save_picture(&note, "pin", &frame(1), 0).unwrap();
        assert!(disk.store.index().is_empty());
        disk.store.close(&note).unwrap();
        assert_eq!(disk.store.index().len(), 1);
    }

    // VN-011
    #[test]
    fn a_description_stays_with_its_picture_and_none_is_kept_for_one_that_is_gone() {
        let disk = Disk::new();
        let id = disk.finished_take();
        let store = &disk.store;
        assert!(
            store
                .set_description(&id, 2, "<b>A page</b>", "gemma")
                .unwrap()
        );
        let items = store.note(&id).unwrap().items;
        assert_eq!(items[0].description, None);
        assert_eq!(items[1].description.as_deref(), Some("<b>A page</b>"));
        assert_eq!(items[1].described_by.as_deref(), Some("gemma"));

        store.delete_item(&id, 2).unwrap();
        assert!(!store.set_description(&id, 2, "late", "gemma").unwrap());
        // A picture that somebody removed by hand counts as gone too.
        fs::remove_file(&items[0].path).unwrap();
        assert!(!store.set_description(&id, 1, "late", "gemma").unwrap());
        // The number of a deleted picture is not given to a new one.
        assert_eq!(store.save_picture(&id, "pin", &frame(5), 0).unwrap().id, 3);
        store.delete_note(&id).unwrap();
        assert!(!store.set_description(&id, 3, "late", "gemma").unwrap());

        at_every_step(
            Disk::finished_take,
            |store, note| store.set_description(note, 1, "text", "gemma").map(|_| ()),
            |disk, note, _, done| {
                let items = disk.store.note(note).unwrap().items;
                assert_eq!(items.len(), 2);
                assert!(!done || items[0].description.is_some());
            },
        );
    }

    #[test]
    fn changes_from_several_threads_all_arrive() {
        let disk = Disk::new();
        let note = disk.store.begin(TS).unwrap();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    // Each part of Handy has a `Store` of its own.
                    let store = Store::new(disk.store.root.clone());
                    for n in 0..5 {
                        let item = store.save_picture(&note, "pin", &frame(n), 0).unwrap();
                        assert!(store.set_description(&note, item.id, "text", "m").unwrap());
                    }
                });
            }
        });
        let items = disk.store.note(&note).unwrap().items;
        let ids: Vec<u32> = items.iter().map(|i| i.id).collect();
        assert_eq!(ids, (1..=20).collect::<Vec<_>>());
        assert!(items.iter().all(|i| i.description.is_some()));
    }
}
