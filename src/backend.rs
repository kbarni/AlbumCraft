//! The `Library` interface: where the pictures and their notes live, as the window sees them.
//!
//! `App` never reads picture files, scans folders or writes `library.json` itself: it asks its
//! `Library`. Today there is one implementation, `LocalLibrary` (folders on this computer and
//! `library.json`, as always); a library on a server can implement the same interface later.
//!
//! Slow answers (scans, thumbnails, previews, exports…) come back as `Done` messages on the
//! channel given to the library, and the library wakes the window when one is ready. Quick ones
//! (a picture's size, its camera information) are answered directly.

use crate::i18n::tr;
use crate::exifinfo::CameraInfo;
use crate::geo::{self, FileStamp, LatLon};
use crate::imaging::{self, EditOp};
use crate::library::{self, Done, IniFolder, Job, Loaded, Pool, Report, Store, Wake};
use crate::slides::SlideSettings;
use crate::xmp_sync;
use image::RgbaImage;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;

/// Reads a picture, scaled so its longest side is at most the given size (0 = full size),
/// from any thread. None when it can't be read.
pub type Pictures = Arc<dyn Fn(&str, u32) -> Option<RgbaImage> + Send + Sync>;

/// GPS positions found by the background index, a batch at a time (see `geo::index_files`).
pub type GpsBatches = Receiver<Vec<(String, Option<LatLon>)>>;

/// A long piece of work the user watches in the status bar: its number (for `Done::Progress`
/// and `Report::task`) and the switch that asks it to stop.
pub struct Task {
    pub id: u64,
    pub stop: Arc<AtomicBool>,
}

pub trait Library {
    /// Read the saved notes (stars, captions, edits, albums, settings).
    fn load(&mut self) -> Loaded;
    /// Save the notes: in the background, or before returning when `now` (the window closes).
    /// The result is collected with `take_saved`.
    fn save(&mut self, store: &mut Store, now: bool);
    /// Save the library in `folder` from now on (None: the app's data folder) and remove the
    /// file it was in; a library there already is left alone (`Relocated::Exists`).
    fn relocate(&mut self, store: &mut Store, folder: Option<PathBuf>) -> Result<library::Relocated, String>;
    /// Use the library already saved in `folder` (None: the app's data folder) from now on.
    fn open_library_in(&mut self, folder: Option<PathBuf>) -> Result<Store, String>;
    /// There is a library file in `folder` (None: the app's data folder).
    fn library_in(&self, folder: Option<&Path>) -> bool;
    /// The folder to propose at the first start: the system's Pictures folder, if it is there.
    fn suggested_folder(&self) -> Option<String>;
    /// A save is still being written.
    fn saving(&self) -> bool;
    /// The result of the last save once it is finished (`wait`: wait for it).
    fn take_saved(&mut self, wait: bool) -> Option<Result<(), String>>;
    /// Tidy the caches (thumbnails), off the window's thread.
    fn tidy(&self);
    /// How much disk the caches use; the answer arrives as `Done::CacheSizes`.
    fn cache_sizes(&self);
    /// Empty a cache, then send `Done::CacheSizes` (a failure arrives as `Done::Toast` first).
    fn clear_cache(&self, which: library::Cache);

    /// Look for pictures in these folders; the result arrives as `Done::Scan`.
    /// `ini_done`: folders whose `.picasa.ini` was brought in already; for the others the scan
    /// reads that file (read only, never written) and sends what it holds along.
    fn scan(&self, roots: Vec<String>, excluded: Vec<String>, ini_done: Vec<String>);
    /// What the last scan found in these folders, from the catalogue cache, to show until the
    /// scan's result arrives; it arrives as `Done::Cached` (nothing when there is no cache).
    fn cached(&self, roots: Vec<String>, excluded: Vec<String>);
    /// Every folder under these library folders, left-out ones included (`Done::FolderList`).
    fn list_folders(&self, roots: Vec<String>);
    /// Watch this folder (None: stop) for new pictures (`Done::HotFolder`), passing over the
    /// left-out folders.
    fn watch_folder(&self, folder: Option<String>, excluded: Vec<String>);
    /// Keep what the window knows about the pictures for the next start: in the background, or
    /// before returning when `now` (the window closes).
    fn save_catalogue(&self, cat: crate::catalogue::Catalogue, now: bool);
    /// A thumbnail, preview or sharp render; the result arrives as `Done::Thumb`/`Big`/`Zoom`.
    fn request(&self, job: Job, urgent: bool);
    /// The picture's real size in pixels, as shown (from the file header).
    fn source_dims(&self, key: &str) -> Option<(u32, u32)>;
    /// Camera information (EXIF) of a picture, None when it has none.
    fn camera_info(&self, key: &str) -> Option<CameraInfo>;
    /// The GPS position recorded in the picture file.
    fn file_gps(&self, key: &str) -> Option<LatLon>;
    /// Start reading the GPS positions of these pictures in the background, until `stop`.
    fn index_gps(&self, files: Vec<FileStamp>, stop: Arc<AtomicBool>) -> GpsBatches;
    /// Read the XMP of these pictures where it may have changed since `seen` (stamps by key),
    /// in the background until `stop`; batches arrive as `Done::Xmp`.
    fn index_xmp(&self, files: Vec<FileStamp>, seen: xmp_sync::Known, stop: Arc<AtomicBool>);
    /// Write these notes into the pictures' XMP (`xmp_sync::write`), as a task; each picture
    /// written arrives as `Done::XmpWritten`, the end as `Done::Report`.
    fn write_xmp(&self, task: Task, jobs: Vec<(String, crate::xmp::XmpNotes)>, embedded_ok: bool);
    /// Reads pictures for output made by the window (print pages, collages).
    fn pictures(&self) -> Pictures;

    /// Export edited copies into `dir`. Like the three below: progress arrives as
    /// `Done::Progress`, the end as `Done::Report`, both with the task's number.
    /// `with_location`: the GPS position in the copies; the rest as `opts` says.
    fn export(&self, task: Task, jobs: Vec<crate::commands::ExportJob>, dir: PathBuf, opts: crate::export::Options, with_location: bool);
    /// Move these picture files to the system's trash (`library::move_to_trash`).
    fn trash(&self, task: Task, files: Vec<String>);
    /// Move or rename a picture file or a folder on disk (`files::move_path`, never over
    /// something already there). Quick on the same disk; to another disk use `move_across`.
    fn move_path(&self, from: &str, to: &str) -> Result<(), String>;
    /// The listings of these folders, for planning a batch rename (`rename::snapshot`).
    fn rename_snapshot(&self, dirs: &[String]) -> crate::rename::Snapshot {
        crate::rename::snapshot(dirs)
    }
    /// The camera facts of these pictures (`camera_numbers::facts`), for camera numbering.
    fn camera_facts(&self, keys: &[String]) -> std::collections::HashMap<String, crate::camera_numbers::Facts> {
        keys.iter().map(|k| (k.clone(), crate::camera_numbers::facts(k))).collect()
    }
    /// Do a batch rename on disk as the transaction `tx` (`rename::execute`: never over a
    /// file, all or nothing, a journal first).
    fn rename_files(&self, moves: &[crate::rename::Move], tx: &crate::rename_tx::Tx) -> crate::rename::Executed {
        crate::rename::execute(moves, tx)
    }
    /// `to` is on the same disk as `from` (`files::same_disk`).
    fn same_disk(&self, from: &str, to: &str) -> bool;
    /// Move files or folders to another disk (copied, checked, then the originals removed), as a
    /// task: `Done::Moved` says what moved, then `Done::Report` ends the task.
    fn move_across(&self, task: Task, pairs: Vec<(String, String)>);
    /// Delete files or folders for good (what the trash refused), as a task.
    fn delete_permanently(&self, task: Task, paths: Vec<String>);
    /// Forget the cached thumbnails of these pictures, off the window's thread; then
    /// `Done::ThumbsForgotten` says to ask for them again.
    fn forget_thumbs(&self, keys: Vec<String>);
    /// Play a video from `at` seconds (`video::Playback`: frames at most `max_dim` pixels and
    /// its sound, sent ahead from its own thread, which wakes the window).
    fn open_video(&self, key: &str, at: f64, max_dim: u32) -> crate::video::Playback;
    /// `count` frames spread over a video of `duration` seconds, at most `max_dim` pixels, each
    /// sent as `Done::Filmstrip` when read. Setting the returned switch stops it.
    fn filmstrip(&self, key: &str, duration: f64, count: usize, max_dim: u32) -> Arc<AtomicBool>;
    /// Small copies of these pictures, attached to a new message in the mail program
    /// (`mail::email`).
    fn email(&self, task: Task, jobs: Vec<crate::commands::ExportJob>, subject: String, with_location: bool, opts: crate::export::Options);
    /// Make a web gallery in a new folder inside `parent`.
    fn make_gallery(&self, task: Task, items: Vec<crate::gallery::Item>, parent: PathBuf, opts: crate::gallery::Options);
    /// Make a movie file.
    fn make_movie(&self, task: Task, pictures: Vec<(String, Vec<EditOp>)>, destination: crate::movie::Destination, size: (u32, u32), settings: SlideSettings);
    /// Save a collage or contact sheet (a PDF, or pictures `px_long` pixels on their longest
    /// side).
    fn make_collage(&self, task: Task, job: crate::collage::Job, out: PathBuf, px_long: u32);

    /// List the pictures in an import source, marking the ones `library` (path, size) already
    /// has; the list arrives as `Done::ImportList`.
    fn list_import(&self, source: PathBuf, library: Vec<(String, u64)>);
    /// Copy pictures into `dest` (see `import::copy_into`) until `stop`; progress arrives as
    /// `Done::ImportProgress`, the end as `Done::ImportDone`.
    fn import(&self, files: Vec<String>, dest: PathBuf, stop: Arc<AtomicBool>);
    /// Memory cards, cameras and USB drives plugged in now, as (label, folder).
    fn import_sources(&self) -> Vec<(String, PathBuf)>;
    /// Work out a named import (`import_plan::plan`, read-only); the plan arrives as
    /// `Done::ImportPlan` with `round`.
    fn plan_import(&self, round: u64, req: crate::import_plan::Request, lib: crate::import_plan::Library);
    /// Copy a named import the user approved (`import_tx::run`: planned again, checked against
    /// the approval, one capture at a time); progress as `Done::ImportProgress`, the end as
    /// `Done::ImportNamed`.
    fn import_named(&self, req: crate::import_plan::Request, approval: crate::import_tx::Approval, lib: crate::import_plan::Library, applied: crate::import_tx::Applied, stop: Arc<AtomicBool>);

    /// These are the library's pictures now: the AI features analyse the new and changed ones
    /// in the background, whenever nothing else is waiting. Progress arrives as
    /// `Done::Analysis`.
    fn analyse(&self, files: Vec<FileStamp>);
    /// Hold the background analysis, or let it carry on.
    fn pause_analysis(&self, paused: bool);
    /// The packs of networks this version knows and which are downloaded (a quick look at a
    /// few files).
    fn model_packs(&self) -> Vec<crate::analysis::PackState>;
    /// Download a pack of networks, as a task (`Done::Progress`, then `Done::Report`). The one
    /// connection the AI features make, and only when the user asks.
    fn download_pack(&self, task: Task, id: String);
    /// Remove a downloaded pack; what was computed with it is kept.
    fn remove_pack(&self, id: &str) -> Result<(), String>;
    /// Smart search uses this pack from now on (None: none is downloaded): the background
    /// analysis makes the library's vectors with it. Called when the active pack changes.
    fn use_search_pack(&self, pack: Option<String>);
    /// Look for faces in the library's pictures (`on`), with vectors when the Faces pack is
    /// downloaded, or stop looking (`faces::use_faces`).
    fn use_faces(&self, on: bool);
    /// Leave these pictures and folders out of face detection (`faces::exclude`).
    fn exclude_from_faces(&self, excluded: Vec<String>);
    /// Remove the faces found, the groups, the reference faces and the face crops (names and
    /// corrections stay in the library).
    fn delete_face_data(&self) -> Result<(), String>;
    /// Group the faces found so far, off the window's thread (`faces::group`); the answer is
    /// `Done::Faces`. Asked again while a grouping runs, it runs once more after it.
    fn group_faces(&self, decided: crate::faces::Decided, named: std::collections::HashSet<u32>);
    /// Rank the library's pictures for a smart search with `pack`, off the window's thread;
    /// the answer is `Done::LooksLike` (the query with it, to tell stale answers apart).
    fn looks_like(&self, pack: String, query: crate::smart_search::Query);
    /// Propose tags for `targets` with `pack`, learning from `examples`; the answer is
    /// `Done::TagProposals(asked, …)`.
    fn propose_tags(&self, pack: String, asked: u64, examples: Arc<crate::tag_proposals::Examples>, targets: Vec<crate::tag_proposals::Picture>);

    /// Copy these server pictures' originals into `dest`, a folder of this computer, as a task
    /// (`immich::Engine::copy_originals`); `Done::CopiedFromServer`, then the report.
    fn copy_from_server(&self, task: Task, _jobs: Vec<crate::immich::copy::Job>, _dest: PathBuf) {
        let mut r = Report::failed(tr!("immich-not-signed-in"));
        r.task = Some(task.id);
        self.report(r);
    }

    /// Read the server's changes now; its pictures arrive as `Done::ServerFolders` (nothing
    /// without a server). This computer's folders are not scanned.
    fn sync_server(&self) {}

    /// Ask the server's smart search (Immich's, on the server) while its pictures are shown;
    /// the answer is `Done::ServerLooksLike`. False when there is no server to ask.
    fn server_search(&self, _query: crate::smart_search::Query) -> bool {
        false
    }

    /// The server's people (Immich's faces grouped), hidden ones or the others; empty without
    /// a server.
    fn server_people(&self, _hidden: bool) -> Vec<crate::immich::people::ServerPerson> {
        vec![]
    }

    /// Name a person of the server (a name that is another person's merges them); `pictures`
    /// are theirs, which the window gives the name itself.
    fn name_server_person(&self, _person: &str, _name: &str, _pictures: &[String]) -> Result<crate::immich::people::Named, String> {
        Err(tr!("immich-not-here"))
    }

    /// The pictures and albums others share with the account on the server.
    fn server_shared(&self) -> crate::immich::Shared {
        Default::default()
    }

    /// The text the server read in its pictures, by key.
    fn server_texts(&self) -> std::collections::HashMap<String, String> {
        Default::default()
    }

    /// The faces Immich found on a server picture, with their people.
    fn server_faces(&self, _key: &str) -> Vec<crate::immich::people::PictureFace> {
        vec![]
    }

    /// Name one face of a server picture (given to the person of that name, or a new one).
    fn name_server_face(&self, _key: &str, _face: &str, _name: &str) -> Result<crate::immich::people::FaceNamed, String> {
        Err(tr!("immich-not-here"))
    }

    /// Hide a person of the server, or show them again.
    fn hide_server_person(&self, _person: &str, _hidden: bool) -> Result<(), String> {
        Err(tr!("immich-not-here"))
    }

    /// How the connection to the server is doing; None for the folders on this computer.
    fn remote_status(&self) -> Option<crate::immich::Status> {
        None
    }

    /// Render these server pictures with their edits at full size and publish each to its
    /// server, stacked on the original (`immich::Engine::publish`), as a task.
    fn publish_edited(&self, task: Task, _jobs: Vec<crate::commands::ExportJob>, _opts: crate::export::Options, _with_location: bool) {
        let mut r = Report::failed(tr!("immich-not-here"));
        r.task = Some(task.id);
        self.report(r);
    }

    /// Send these pictures of this computer to the Immich server `account` signed in to
    /// (`immich::send`: only what the server doesn't have, then their notes), as a task.
    fn send_to_server(&self, task: Task, _account: crate::immich::Account, _jobs: Vec<crate::immich::send::Job>) {
        let mut r = Report::failed(tr!("immich-not-here"));
        r.task = Some(task.id);
        self.report(r);
    }

    /// Send a report (the end of a task) to the window.
    fn report(&self, _r: Report) {}

    /// What changed in the server's notes since last taken (after `Done::ServerChanged`). Taken
    /// on the window's thread, which applies them to the `Store` before its next save: the
    /// save compares the notes with this record to find what to send.
    fn server_changes(&mut self) -> Option<crate::immich::Changes> {
        None
    }

    /// Show this Immich server's pictures (None: this computer's folders again). The library
    /// part of `store` (notes, albums, folders) is swapped for the one shown.
    fn show_server(&mut self, _store: &mut Store, _account: Option<crate::immich::Account>) -> Result<(), String> {
        Err("this library can't show a server".into())
    }
    /// Read GPX track logs and when these pictures were taken (`geotag::read`), off the
    /// window's thread; the answer is `Done::Geotag(asked, …)`.
    fn read_geotag(&self, asked: u64, gpx: Vec<PathBuf>, photos: Vec<(String, Option<crate::taken::DateTime>, Option<crate::geo::Place>)>);
    /// Read a LUT file and copy it into the library's LUT folder (`luts::import_into`), off the
    /// window's thread; the answer is `Done::LutImported` with `apply_to` given back.
    fn import_lut(&self, file: PathBuf, apply_to: Option<String>);
    /// Read these LUTs into memory (`luts::get`), off the window's thread: `Done::LutsLoaded`.
    fn load_luts(&self, ids: Vec<String>);
}

/// `LocalLibrary::grouping`: no grouping, one running, one running and asked for again.
const IDLE: u8 = 1;
const RUNNING: u8 = 0;
const AGAIN: u8 = 2;

/// The pictures in folders on this computer, notes in `library.json` (`library::store_path`).
pub struct LocalLibrary {
    pool: Pool,
    tx: Sender<Done>,
    wake: Wake,
    analysis: crate::analysis::Analysis,
    /// A grouping of the faces is running (0), or running and asked again (2), or not (1).
    grouping: Arc<std::sync::atomic::AtomicU8>,
    /// The newest request for a grouping, taken by the round that runs it (a round asked for
    /// while another runs must not use the decisions of the first).
    next_grouping: Arc<std::sync::Mutex<Option<(crate::faces::Decided, std::collections::HashSet<u32>)>>>,
    saving: Option<JoinHandle<Result<(), String>>>,
    /// A save that finished (or failed) before it could go to another thread.
    saved: Option<Result<(), String>>,
    /// Stops the thread watching the hot folder.
    watching: std::sync::Mutex<Option<Arc<std::sync::atomic::AtomicBool>>>,
}

impl LocalLibrary {
    /// `tx` receives the slow answers; `wake` is called after each one.
    pub fn new(tx: Sender<Done>, wake: Wake) -> LocalLibrary {
        let threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).clamp(2, 6);
        let pool = Pool::new(threads, tx.clone(), wake.clone());
        let send: crate::analysis::Send_ = {
            let (tx, wake) = (tx.clone(), wake.clone());
            Arc::new(move |d: Done| {
                let _ = tx.send(d);
                wake();
            })
        };
        // No analyser yet: each feature adds its own when its pack of networks is there (the
        // window tells which search pack to use, `use_search_pack`).
        let analysis = crate::analysis::Analysis::new(pool.clone(), send, crate::ai::store::analysis_dir());
        LocalLibrary { pool, tx, wake, analysis, grouping: Arc::new(std::sync::atomic::AtomicU8::new(IDLE)), next_grouping: Default::default(), saving: None, saved: None, watching: Default::default() }
    }

    fn start_watching(&self, folder: Option<String>, excluded: Vec<String>, ready: impl FnOnce() + Send + 'static) {
        use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
        let Ok(mut watching) = self.watching.lock() else { return };
        if let Some(stop) = watching.take() {
            stop.store(true, Relaxed);
        }
        let Some(folder) = folder else { return };
        let stop = Arc::new(AtomicBool::new(false));
        *watching = Some(stop.clone());
        let send = self.sender();
        std::thread::spawn(move || {
            let mut watch = library::Watch::default();
            let mut ready = Some(ready);
            let dir = Path::new(&folder);
            while !stop.load(Relaxed) {
                // a disk taken out: wait for it, without taking its pictures for new ones after
                if let Ok(files) = library::picture_files(dir, &excluded) {
                    let new = watch.look(files);
                    if let Some(ready) = ready.take() { ready(); }
                    if let Some(new) = new {
                        let (mut found, _) = library::scan_roots_except(std::slice::from_ref(&folder), &excluded, library::SCAN_LIMIT);
                        for (_, pictures) in &mut found {
                            pictures.retain(|(key, _, _)| !watch.is_growing_new(key));
                        }
                        if !stop.load(Relaxed) {
                            send(Done::HotFolder { folder: folder.clone(), found, new });
                        }
                    }
                }
                std::thread::sleep(std::time::Duration::from_millis(1500));
            }
        });
    }

    /// Sends an answer to the window and wakes it; for use on any thread.
    fn sender(&self) -> impl Fn(Done) + Send + 'static {
        let (tx, wake) = (self.tx.clone(), self.wake.clone());
        move |d: Done| {
            let _ = tx.send(d);
            wake();
        }
    }

    /// Run `work` on its own thread as a task the user sees: `work` gets `step(done, total)` to
    /// say how far it is, which answers false once the user asked to stop. Its report (a panic
    /// becomes `failed`) ends the task.
    fn run_task(&self, task: Task, failed: String, work: impl FnOnce(&dyn Fn(usize, usize) -> bool) -> Report + Send + 'static) {
        let send = self.sender();
        std::thread::spawn(move || {
            let step = |done: usize, total: usize| {
                send(Done::Progress { task: task.id, done, total });
                !task.stop.load(std::sync::atomic::Ordering::Relaxed)
            };
            let mut report = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&step))).unwrap_or_else(|_| Report::failed(failed));
            report.task = Some(task.id);
            send(Done::Report(report));
        });
    }
}

impl LocalLibrary {
    /// Wait for a save being written (it would write to the old place), keeping its result for
    /// `take_saved`.
    fn finish_saving(&mut self) {
        if let Some(h) = self.saving.take() {
            let r = h.join().unwrap_or_else(|_| Err("the save stopped unexpectedly".into()));
            if self.saved.is_none() || r.is_err() {
                self.saved = Some(r);
            }
        }
    }
}

impl Library for LocalLibrary {
    fn load(&mut self) -> Loaded {
        Store::load()
    }

    fn save(&mut self, store: &mut Store, now: bool) {
        let job = library::store_path()
            .ok_or_else(|| tr!("backend-no-data-dir"))
            .and_then(|path| {
                let bytes = store.snapshot_for(&path)?;
                Ok((path, bytes))
            });
        // under the library's writer lock, with any import committed since and what another
        // AlbumCraft saved meanwhile (`saving`)
        let seen = albumcraft_core::import_tx::Saved::of(store);
        let (base, send) = (store.base.share(), self.sender());
        let write = move |path: PathBuf, bytes: Vec<u8>| {
            let saved = albumcraft_core::import_tx::save_library_file(&path, bytes, seen, &base)?;
            if let Some(copy) = saved.copy {
                send(Done::Toast(tr!("backend-save-both", path = copy.display().to_string())));
            }
            Ok(())
        };
        match job {
            Ok((path, bytes)) if now => self.saved = Some(write(path, bytes)),
            Ok((path, bytes)) => self.saving = Some(std::thread::spawn(move || write(path, bytes))),
            Err(e) => self.saved = Some(Err(e)),
        }
    }

    fn relocate(&mut self, store: &mut Store, folder: Option<PathBuf>) -> Result<library::Relocated, String> {
        self.finish_saving();
        let path = library::library_file_in(folder.as_deref()).ok_or_else(|| tr!("backend-no-data-dir"))?;
        let bytes = store.snapshot_for(&path)?;
        library::relocate_library(&bytes, &store.base, folder.as_deref())
    }

    fn open_library_in(&mut self, folder: Option<PathBuf>) -> Result<Store, String> {
        self.finish_saving();
        library::open_library_in(folder.as_deref())
    }

    fn library_in(&self, folder: Option<&Path>) -> bool {
        match folder {
            Some(f) => f.join(library::LIBRARY_FILE).exists(),
            None => library::default_store_path().is_some_and(|p| p.exists()),
        }
    }

    fn suggested_folder(&self) -> Option<String> {
        // some systems name the home folder when there is no Pictures folder: far too much to scan
        let dir = dirs::picture_dir().filter(|d| d.is_dir() && Some(d) != dirs::home_dir().as_ref())?;
        Some(dir.to_string_lossy().into_owned())
    }

    fn saving(&self) -> bool {
        self.saving.is_some()
    }

    fn take_saved(&mut self, wait: bool) -> Option<Result<(), String>> {
        if let Some(r) = self.saved.take() {
            return Some(r);
        }
        if self.saving.as_ref().is_some_and(|h| wait || h.is_finished()) {
            let h = self.saving.take()?;
            return Some(h.join().unwrap_or_else(|_| Err("the save stopped unexpectedly".into())));
        }
        None
    }

    fn tidy(&self) {
        std::thread::spawn(crate::thumbcache::prune);
    }

    fn cache_sizes(&self) {
        let send = self.sender();
        std::thread::spawn(move || {
            let (thumbs, tiles) = library::cache_sizes();
            send(Done::CacheSizes { thumbs, tiles });
        });
    }

    fn clear_cache(&self, which: library::Cache) {
        let send = self.sender();
        std::thread::spawn(move || {
            if let Err(e) = library::clear_cache(which) {
                send(Done::Toast(tr!("backend-cache-fail", error = e.to_string())));
            }
            let (thumbs, tiles) = library::cache_sizes();
            send(Done::CacheSizes { thumbs, tiles });
        });
    }

    fn scan(&self, roots: Vec<String>, excluded: Vec<String>, ini_done: Vec<String>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let (found, truncated, inis) = std::panic::catch_unwind(|| {
                let (found, truncated) = library::scan_roots_except(&roots, &excluded, library::SCAN_LIMIT);
                let done: std::collections::HashSet<&str> = ini_done.iter().map(String::as_str).collect();
                let inis: Vec<(String, IniFolder)> = found
                    .iter()
                    .filter(|(path, _)| !done.contains(path.as_str()))
                    .filter_map(|(path, _)| Some((path.clone(), library::read_picasa_ini(Path::new(path))?)))
                    .collect();
                (found, truncated, inis)
            })
            .unwrap_or_default();
            send(Done::Scan(found, truncated, inis));
        });
    }

    fn list_folders(&self, roots: Vec<String>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let (list, truncated) = std::panic::catch_unwind(|| library::list_folders(&roots, 20_000)).unwrap_or_default();
            send(Done::FolderList(list, truncated));
        });
    }

    fn watch_folder(&self, folder: Option<String>, excluded: Vec<String>) {
        self.start_watching(folder, excluded, || {});
    }

    fn cached(&self, roots: Vec<String>, excluded: Vec<String>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let t0 = std::time::Instant::now();
            let found = std::panic::catch_unwind(|| {
                let cat = crate::catalogue::load_from(&crate::catalogue::path()?)?;
                Some(cat.within_except(&roots, &excluded, library::SCAN_LIMIT))
            });
            if let Ok(Some((folders, known))) = found
                && !folders.is_empty()
            {
                library::trace_since(&format!("catalogue cache: {} folders", folders.len()), t0, 0);
                send(Done::Cached(folders, known));
            }
        });
    }

    fn save_catalogue(&self, cat: crate::catalogue::Catalogue, now: bool) {
        // only a cache: a failure means a slower next start, nothing to tell the user
        let write = move || {
            if let Some(path) = crate::catalogue::path() {
                let _ = std::panic::catch_unwind(|| crate::catalogue::save_to(&path, &cat));
            }
        };
        if now {
            write();
        } else {
            std::thread::spawn(write);
        }
    }

    fn request(&self, job: Job, urgent: bool) {
        self.pool.push(job, urgent);
    }

    fn source_dims(&self, key: &str) -> Option<(u32, u32)> {
        library::source_dims(key)
    }

    fn camera_info(&self, key: &str) -> Option<CameraInfo> {
        if key.starts_with(imaging::SAMPLE_PREFIX) { None } else { crate::exifinfo::read(key) }
    }

    fn file_gps(&self, key: &str) -> Option<LatLon> {
        geo::file_gps(key)
    }

    fn index_gps(&self, files: Vec<FileStamp>, stop: Arc<AtomicBool>) -> GpsBatches {
        let (tx, rx) = std::sync::mpsc::channel();
        let cache = geo::gps_cache_path();
        std::thread::spawn(move || geo::index_files(files, cache, tx, stop));
        rx
    }

    fn index_xmp(&self, files: Vec<FileStamp>, seen: xmp_sync::Known, stop: Arc<AtomicBool>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let failed = xmp_sync::index(files, seen, xmp_sync::none_cache_path(), &|batch| {
                send(Done::Xmp(batch));
                !stop.load(std::sync::atomic::Ordering::Relaxed)
            }, stop.clone());
            if failed > 0 && !stop.load(std::sync::atomic::Ordering::Relaxed) {
                send(Done::Toast(tr!("xmp-read-failures", n = failed)));
            }
        });
    }

    fn write_xmp(&self, task: Task, jobs: Vec<(String, crate::xmp::XmpNotes)>, embedded_ok: bool) {
        let send = self.sender();
        self.run_task(task, tr!("fail-xmp"), move |step| {
            let (mut sidecars, mut inside) = (0, 0);
            let mut unverified = 0;
            let mut failed: Vec<String> = vec![];
            let mut stopped = false;
            for (i, (key, notes)) in jobs.iter().enumerate() {
                if !step(i, jobs.len()) {
                    stopped = true;
                    break;
                }
                let name = crate::files::name_of(key);
                match std::panic::catch_unwind(|| xmp_sync::write(key, notes, embedded_ok)).unwrap_or_else(|_| Err("unexpected error".into())) {
                    Ok((written, seen)) => {
                        if written == crate::xmp::Written::Embedded {
                            inside += 1;
                        } else {
                            sidecars += 1;
                        }
                        unverified += usize::from(seen.is_none());
                        send(Done::XmpWritten(key.clone(), seen));
                    }
                    Err(e) => failed.push(format!("{name}: {e}")),
                }
            }
            let ok = sidecars + inside;
            let mut msg = tr!("xmp-result", ok = ok, total = jobs.len(), sidecars = sidecars, inside = inside);
            if stopped {
                msg.push_str(&format!("\n{}", tr!("xmp-stopped")));
            }
            if unverified > 0 {
                msg.push_str(&format!("\n{}", tr!("xmp-write-unverified", n = unverified)));
            }
            if !failed.is_empty() {
                msg.push_str(&format!("\n\n{}", tr!("xmp-failed-list")));
                for f in failed.iter().take(10) {
                    msg.push_str("\n• ");
                    msg.push_str(f);
                }
                if failed.len() > 10 {
                    let more = failed.len() - 10;
                    msg.push_str(&format!("\n{}", tr!("export-more", n = more)));
                }
            }
            if failed.is_empty() { Report::done(msg) } else { Report::failed(msg) }
        });
    }

    fn pictures(&self) -> Pictures {
        Arc::new(imaging::load_source)
    }

    fn export(&self, task: Task, jobs: Vec<crate::commands::ExportJob>, dir: PathBuf, opts: crate::export::Options, with_location: bool) {
        self.run_task(task, tr!("fail-export"), move |step| {
            // the logo is read once for all the pictures
            let logo = match opts.signature.as_ref().filter(|s| s.use_logo).and_then(|s| s.logo.as_deref()) {
                Some(path) => match crate::export::load_logo(path) {
                    Ok(l) => Some(l),
                    Err(e) => return Report::failed(tr!("export-nothing", error = e.to_string())),
                },
                None => None,
            };
            let mut ok = 0;
            let mut failed: Vec<String> = vec![];
            let mut stopped = false;
            for (i, job) in jobs.iter().enumerate() {
                if !step(i, jobs.len()) {
                    stopped = true;
                    break;
                }
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    crate::export::export_one(&job.key, &job.edits, &dir, job.stem(), &opts, &job.carried(with_location), logo.as_ref())
                }))
                .unwrap_or_else(|_| Err("unexpected error".into()));
                match result {
                    Ok(_) => ok += 1,
                    Err(e) => failed.push(format!("{}: {e}", job.name)),
                }
            }
            let mut msg = tr!("export-result", ok = ok, total = jobs.len(), path = dir.display().to_string());
            if stopped {
                msg.push_str(&format!("\n{}", tr!("export-stopped")));
            }
            if !failed.is_empty() {
                msg.push_str(&format!("\n\n{}", tr!("export-failed-list")));
                for f in failed.iter().take(10) {
                    msg.push_str("\n• ");
                    msg.push_str(f);
                }
                if failed.len() > 10 {
                    let more = failed.len() - 10;
                    msg.push_str(&format!("\n{}", tr!("export-more", n = more)));
                }
            }
            let report = if failed.is_empty() { Report::done(msg) } else { Report::failed(msg) };
            if ok > 0 { report.showing(dir) } else { report }
        });
    }

    fn report(&self, r: Report) {
        self.sender()(Done::Report(r));
    }

    fn trash(&self, task: Task, files: Vec<String>) {
        let send = self.sender();
        self.run_task(task, tr!("fail-trash"), move |step| {
            let t = library::trash_files(&files, step);
            if !t.refused.is_empty() {
                send(Done::NotTrashed(t.refused.clone()));
            }
            t.report()
        });
    }

    fn move_path(&self, from: &str, to: &str) -> Result<(), String> {
        crate::files::move_path(from, to)
    }

    fn same_disk(&self, from: &str, to: &str) -> bool {
        crate::files::same_disk(from, to)
    }

    fn move_across(&self, task: Task, pairs: Vec<(String, String)>) {
        let send = self.sender();
        self.run_task(task, tr!("fail-move"), move |step| {
            let (mut done, mut failed) = (vec![], vec![]);
            let n = pairs.len();
            for (i, (from, to)) in pairs.into_iter().enumerate() {
                // progress in thousandths of each item, so one big folder moves the bar too
                let r = crate::files::move_with(&from, &to, &|d, total| step(i * 1000 + (d.saturating_mul(1000) / total.max(1)) as usize, n * 1000));
                match r {
                    Ok(()) => done.push((from, to)),
                    Err(e) => failed.push(e),
                }
            }
            let report = if failed.is_empty() {
                library::Report::done(tr!("moved-across", n = done.len()))
            } else {
                library::Report::failed(format!("{}\n{}", tr!("moved-across", n = done.len()), failed.join("\n")))
            };
            send(Done::Moved(done));
            report
        });
    }

    fn delete_permanently(&self, task: Task, paths: Vec<String>) {
        self.run_task(task, tr!("fail-delete"), move |step| library::delete_permanently(&paths, step));
    }

    fn forget_thumbs(&self, keys: Vec<String>) {
        let send = self.sender();
        std::thread::spawn(move || {
            for k in &keys {
                crate::thumbcache::forget(k);
            }
            send(Done::ThumbsForgotten(keys));
        });
    }

    fn open_video(&self, key: &str, at: f64, max_dim: u32) -> crate::video::Playback {
        crate::video::Playback::open(key, at, max_dim, self.wake.clone())
    }

    fn filmstrip(&self, key: &str, duration: f64, count: usize, max_dim: u32) -> Arc<AtomicBool> {
        let stop = Arc::new(AtomicBool::new(false));
        let (send, key, halt) = (self.sender(), key.to_string(), stop.clone());
        std::thread::spawn(move || {
            crate::video::filmstrip(&key, duration, count, max_dim, &|d| {
                if halt.load(std::sync::atomic::Ordering::Relaxed) {
                    return false;
                }
                send(d);
                true
            });
        });
        stop
    }

    fn email(&self, task: Task, jobs: Vec<crate::commands::ExportJob>, subject: String, with_location: bool, opts: crate::export::Options) {
        self.run_task(task, tr!("fail-email"), move |step| crate::mail::email(&jobs, &subject, with_location, &opts, step));
    }

    fn make_gallery(&self, task: Task, items: Vec<crate::gallery::Item>, parent: PathBuf, opts: crate::gallery::Options) {
        self.run_task(task, tr!("fail-gallery"), move |step| match crate::gallery::write(&parent, &items, &opts, step) {
            Ok((dir, failed)) => {
                let index = dir.join("index.html");
                let _ = crate::library_view::open_with_system(&index);
                let mut m = tr!("gallery-ready", path = index.display().to_string());
                if failed > 0 {
                    m.push_str(&format!("\n\n{}", tr!("gallery-left-out", n = failed)));
                }
                Report::done(m).showing(index)
            }
            Err(e) if e == library::STOPPED => Report::done(tr!("gallery-stopped")),
            Err(e) => Report::failed(tr!("gallery-failed", error = e.to_string())),
        });
    }

    fn make_movie(&self, task: Task, pictures: Vec<(String, Vec<EditOp>)>, destination: crate::movie::Destination, size: (u32, u32), settings: SlideSettings) {
        self.run_task(task, tr!("fail-movie"), move |step| {
            let progress = |f: f32| step((f * 1000.0) as usize, 1000);
            let out = destination.path().to_path_buf();
            match destination.export(&pictures, size, &settings, &progress) {
                Ok(()) => Report::done(tr!("movie-ready", path = out.display().to_string())).showing(out),
                Err(e) if e == library::STOPPED => Report::done(tr!("movie-stopped")),
                Err(e) => Report::failed(tr!("movie-failed", error = e.to_string())),
            }
        });
    }

    fn make_collage(&self, task: Task, job: crate::collage::Job, out: PathBuf, px_long: u32) {
        self.run_task(task, tr!("fail-collage"), move |_| {
            match crate::collage::save(&job, &out, px_long, &imaging::load_source) {
                Ok(files) if files.len() > 1 => Report::done(tr!("collage-saved-many", n = files.len(), path = out.display().to_string())).showing(out),
                Ok(_) => Report::done(tr!("collage-saved", path = out.display().to_string())).showing(out),
                Err(e) => Report::failed(tr!("collage-save-failed", error = e.to_string())),
            }
        });
    }

    fn import_sources(&self) -> Vec<(String, PathBuf)> {
        crate::import::removable_sources()
    }

    fn list_import(&self, source: PathBuf, library: Vec<(String, u64)>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let (items, truncated) = std::panic::catch_unwind(|| crate::import::list(&source, &library)).unwrap_or_default();
            send(Done::ImportList { source, items, truncated });
        });
    }

    fn import(&self, files: Vec<String>, dest: PathBuf, stop: Arc<AtomicBool>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let progress = |done, total| send(Done::ImportProgress { done, total });
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::import::copy_into(&files, &dest, &progress, &stop)));
            let done = match result {
                Ok(Ok(r)) => Done::ImportDone {
                    summary: crate::labels::import_summary(&r, &dest),
                    copied: r.copied.len(),
                    problems: !r.failed.is_empty() || r.stopped,
                    dest,
                },
                Ok(Err(e)) => Done::ImportDone { dest, summary: e, copied: 0, problems: true },
                Err(_) => Done::ImportDone { dest, summary: tr!("import-unexpected"), copied: 0, problems: true },
            };
            send(done);
        });
    }

    fn plan_import(&self, round: u64, req: crate::import_plan::Request, lib: crate::import_plan::Library) {
        let send = self.sender();
        std::thread::spawn(move || {
            let stop = AtomicBool::new(false);
            let reader = crate::import_plan::Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
            let plan = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::import_plan::plan(&req, &lib, &reader))).unwrap_or_else(|_| Err(tr!("import-unexpected")));
            send(Done::ImportPlan { round, plan: plan.map(Box::new) });
        });
    }

    fn import_named(&self, req: crate::import_plan::Request, approval: crate::import_tx::Approval, lib: crate::import_plan::Library, applied: crate::import_tx::Applied, stop: Arc<AtomicBool>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let dest = PathBuf::from(&req.destination);
            let reader = crate::import_plan::Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
            let progress = |phase, done, total| {
                if phase == crate::import_plan::Phase::Copying {
                    send(Done::ImportProgress { done, total });
                }
            };
            let run = crate::import_tx::Run { progress: &progress, stop: &stop, publish: &|a, b| crate::rename::rename_no_replace(a, b) };
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::import_tx::run(&req, &approval, &lib, &applied, &reader, &run)));
            let done = match result {
                Ok(Ok(r)) => Done::ImportNamed { dest, result: Ok(Box::new(r)), plan: None },
                Ok(Err(crate::import_tx::Refused::Stale(p))) => Done::ImportNamed { dest, result: Err(crate::import_tx::Refused::Stale(p.clone()).text()), plan: Some(p) },
                Ok(Err(e)) => Done::ImportNamed { dest, result: Err(e.text()), plan: None },
                Err(_) => Done::ImportNamed { dest, result: Err(tr!("import-unexpected")), plan: None },
            };
            send(done);
        });
    }

    fn analyse(&self, files: Vec<FileStamp>) {
        self.analysis.set_pictures(files);
    }

    fn pause_analysis(&self, paused: bool) {
        self.analysis.set_paused(paused);
    }

    fn model_packs(&self) -> Vec<crate::analysis::PackState> {
        crate::analysis::packs()
    }

    fn download_pack(&self, task: Task, id: String) {
        self.run_task(task, tr!("fail-download"), move |step| crate::analysis::download_pack(&id, step));
    }

    fn remove_pack(&self, id: &str) -> Result<(), String> {
        crate::analysis::remove_pack(id)
    }

    fn use_search_pack(&self, pack: Option<String>) {
        let pack = pack.and_then(|id| crate::ai::models::manifest().pack(&id));
        if let Err(e) = crate::smart_search::use_pack(&self.analysis, pack) {
            self.sender()(Done::Report(Report::failed(tr!("search-pack-failed", error = e))));
        }
    }

    fn delete_face_data(&self) -> Result<(), String> {
        crate::faces::delete_face_data(&self.analysis)
    }

    fn use_faces(&self, on: bool) {
        if let Err(e) = crate::faces::use_faces(&self.analysis, on) {
            self.sender()(Done::Report(Report::failed(tr!("faces-failed", error = e))));
        }
    }

    fn exclude_from_faces(&self, excluded: Vec<String>) {
        crate::faces::exclude(&self.analysis, excluded);
    }

    fn group_faces(&self, decided: crate::faces::Decided, named: std::collections::HashSet<u32>) {
        use std::sync::atomic::Ordering;
        {
            // faces to look at again are not forgotten when a newer request replaces theirs
            let mut next = self.next_grouping.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            let mut decided = decided;
            if let Some((old, _)) = next.take() {
                decided.recheck.extend(old.recheck);
            }
            *next = Some((decided, named));
        }
        // running: ask for one more round after it
        if self.grouping.compare_exchange(IDLE, RUNNING, Ordering::AcqRel, Ordering::Acquire).is_err() {
            let _ = self.grouping.compare_exchange(RUNNING, AGAIN, Ordering::AcqRel, Ordering::Acquire);
            return;
        }
        let (analysis, state, send, next) = (self.analysis.clone(), self.grouping.clone(), self.sender(), self.next_grouping.clone());
        std::thread::spawn(move || {
            loop {
                let Some((decided, named)) = next.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take() else { break };
                let files = analysis.files();
                let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::faces::group(&analysis, &files, &decided, &named)));
                match found {
                    Ok(Ok(Some(index))) => send(Done::Faces(Arc::new(index))),
                    Ok(Ok(None)) => {}
                    Ok(Err(e)) => send(Done::Report(Report::failed(tr!("faces-failed", error = e)))),
                    Err(_) => send(Done::Report(Report::failed(tr!("faces-failed", error = "unexpected error")))),
                }
                if state.compare_exchange(AGAIN, RUNNING, Ordering::AcqRel, Ordering::Acquire).is_err() {
                    state.store(IDLE, Ordering::Release);
                    break;
                }
            }
        });
    }

    fn looks_like(&self, pack: String, query: crate::smart_search::Query) {
        let (send, files, dir) = (self.sender(), self.analysis.files(), self.analysis.dir().map(PathBuf::from));
        std::thread::spawn(move || {
            let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let pack = crate::ai::models::manifest().pack(&pack).ok_or_else(|| format!("no pack is named {pack}"))?;
                let dir = dir.ok_or_else(|| tr!("search-no-folder"))?;
                crate::smart_search::search(pack, &files, &dir, &query)
            }));
            send(Done::LooksLike(query, found.unwrap_or_else(|_| Err(tr!("search-failed")))));
        });
    }

    fn propose_tags(&self, pack: String, asked: u64, examples: Arc<crate::tag_proposals::Examples>, targets: Vec<crate::tag_proposals::Picture>) {
        let (send, files, dir) = (self.sender(), self.analysis.files(), self.analysis.dir().map(PathBuf::from));
        std::thread::spawn(move || {
            let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let pack = crate::ai::models::manifest().pack(&pack).ok_or_else(|| format!("no pack is named {pack}"))?;
                let dir = dir.ok_or_else(|| tr!("search-no-folder"))?;
                crate::tag_proposals::propose(pack, &files, &dir, &examples, &targets)
            }));
            send(Done::TagProposals(asked, found.unwrap_or_else(|_| Err(tr!("search-failed")))));
        });
    }

    fn read_geotag(&self, asked: u64, gpx: Vec<PathBuf>, photos: Vec<(String, Option<crate::taken::DateTime>, Option<crate::geo::Place>)>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let read = std::panic::catch_unwind(|| crate::geotag::read(&gpx, &photos).map(Arc::new));
            send(Done::Geotag(asked, read.unwrap_or_else(|_| Err(tr!("geotag-read-failed")))));
        });
    }

    fn import_lut(&self, file: PathBuf, apply_to: Option<String>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let result = std::panic::catch_unwind(|| {
                let dir = crate::luts::library_dir().ok_or_else(|| tr!("lut-no-folder"))?;
                crate::luts::import_into(&file, &dir)
            });
            send(Done::LutImported { apply_to, result: result.unwrap_or_else(|_| Err(tr!("lut-no-folder"))) });
        });
    }

    fn load_luts(&self, ids: Vec<String>) {
        let send = self.sender();
        std::thread::spawn(move || {
            let _ = std::panic::catch_unwind(|| {
                for id in &ids {
                    crate::luts::get(id);
                }
            });
            send(Done::LutsLoaded);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn local() -> (LocalLibrary, Receiver<Done>) {
        let (tx, rx) = std::sync::mpsc::channel();
        (LocalLibrary::new(tx, Arc::new(|| {})), rx)
    }

    fn next(rx: &Receiver<Done>) -> Done {
        rx.recv_timeout(Duration::from_secs(20)).expect("an answer")
    }

    /// About 6 s of real waiting: run with `cargo test hot_folder -- --ignored`.
    #[test]
    #[ignore]
    fn hot_folder_reports_a_new_picture_once_written() {
        let path = std::env::temp_dir().join(format!("albumcraft-hot-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        let root = path.to_string_lossy().into_owned();
        std::fs::write(path.join("old.jpg"), b"x").unwrap();
        let (lib, rx) = local();
        let (ready, seeded) = std::sync::mpsc::channel();
        lib.start_watching(Some(root.clone()), vec![], move || { let _ = ready.send(()); });
        seeded.recv_timeout(Duration::from_secs(10)).unwrap();
        // written in two steps, like a camera program
        let new = path.join("shot.jpg");
        std::fs::write(&new, b"half").unwrap();
        std::thread::sleep(Duration::from_millis(1600));
        std::fs::write(&new, b"half and the rest").unwrap();
        match rx.recv_timeout(Duration::from_secs(6)).expect("an answer") {
            Done::HotFolder { folder, found, new: keys } => {
                assert_eq!(folder, root);
                assert_eq!(keys, vec![new.to_string_lossy().into_owned()]);
                assert_eq!(found.iter().map(|(_, f)| f.len()).sum::<usize>(), 2);
                assert_eq!(found[0].1.iter().find(|f| f.0 == keys[0]).map(|f| f.2), Some(17));
            }
            _ => panic!("not the hot folder"),
        }
        lib.watch_folder(None, vec![]);
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_err(), "nothing more");
        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    #[ignore = "real directory polling"]
    fn hot_folder_reports_a_deletion_without_a_new_picture() {
        let dir = std::env::temp_dir().join(format!("albumcraft-hot-removal-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let original = dir.join("old.jpg");
        let retained = dir.join("retained.jpg");
        std::fs::write(&original, b"old").unwrap();
        std::fs::write(&retained, b"retained").unwrap();
        let (lib, rx) = local();
        let (ready, seeded) = std::sync::mpsc::channel();
        lib.start_watching(Some(dir.to_string_lossy().into_owned()), vec![], move || { let _ = ready.send(()); });
        seeded.recv_timeout(Duration::from_secs(10)).unwrap();
        std::fs::remove_file(original).unwrap();
        match rx.recv_timeout(Duration::from_secs(5)) {
            Ok(Done::HotFolder { found, new, .. }) => {
                assert!(new.is_empty());
                assert_eq!(found.iter().map(|(_, files)| files.len()).sum::<usize>(), 1);
            }
            other => panic!("expected a deletion refresh, got {}", if other.is_err() { "none" } else { "another event" }),
        }
        lib.watch_folder(None, vec![]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn local_answers_jobs_and_scans_on_the_channel() {
        let (lib, rx) = local();
        let key = format!("{}3", imaging::SAMPLE_PREFIX);
        lib.request(Job::Thumb { id: 7, key: key.clone(), dim: library::THUMB_DIM }, false);
        match next(&rx) {
            Done::Thumb { id, key: k, img, .. } => assert!(id == 7 && k == key && img.is_some()),
            _ => panic!("expected a thumbnail"),
        }
        // a missing picture still gets an answer, so the window never waits forever
        lib.request(Job::Big { id: 1, key: "/no/such/picture.jpg".into() }, true);
        assert!(matches!(next(&rx), Done::Big { id: 1, img: None, .. }));
        lib.scan(vec!["/no/such/folder".into()], vec![], vec![]);
        assert!(matches!(next(&rx), Done::Scan(found, false, inis) if found.is_empty() && inis.is_empty()));
        assert!(lib.pictures()(&key, 50).is_some_and(|i| i.width().max(i.height()) == 50));
        assert!(lib.camera_info(&key).is_none() && lib.source_dims("/no/such/picture.jpg").is_none());
    }

    /// The AI features' part answers too, with nothing to do while no network is installed.
    #[test]
    fn analysis_and_packs_answer() {
        let (lib, rx) = local();
        lib.analyse(vec![("/no/such/picture.jpg".into(), 1, 2)]);
        assert!(matches!(next(&rx), Done::Analysis(p) if !p.active() && !p.paused));
        lib.pause_analysis(true);
        assert!(matches!(next(&rx), Done::Analysis(p) if p.paused));
        assert!(lib.remove_pack("no-such-pack").is_err());
        lib.download_pack(Task { id: 3, stop: Arc::new(AtomicBool::new(false)) }, "no-such-pack".into());
        assert!(matches!(next(&rx), Done::Report(r) if r.task == Some(3) && !r.ok));
        assert_eq!(lib.model_packs().len(), crate::ai::models::manifest().packs.len());
    }

    #[test]
    fn a_failed_collage_is_reported() {
        let (lib, rx) = local();
        // a folder that does not exist: the PNG can't be written
        let job = crate::collage::Job {
            pages: vec![crate::collage::Page { size: [100.0, 80.0], shapes: vec![] }],
            background: Default::default(),
            bg_picture: None,
            pictures: vec![(format!("{}1", imaging::SAMPLE_PREFIX), vec![])],
        };
        lib.make_collage(Task { id: 7, stop: Arc::new(AtomicBool::new(false)) }, job, PathBuf::from("/no/such/folder/c.png"), 400);
        assert!(matches!(next(&rx), Done::Report(r) if r.task == Some(7) && !r.ok && r.text.starts_with("Could not save the collage")));
    }

    /// The window's import path: list a card, copy what is new, report progress and the end.
    #[test]
    fn import_lists_and_copies_in_the_background() {
        let dir = std::env::temp_dir().join(format!("albumcraft-backend-import-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let card = dir.join("card/DCIM/100CAM");
        std::fs::create_dir_all(&card).unwrap();
        for i in 0..3 {
            image::DynamicImage::ImageRgba8(imaging::sample_image(i + 1, 60, 40)).to_rgb8().save(card.join(format!("IMG_{i}.JPG"))).unwrap();
        }
        let (lib, rx) = local();
        lib.list_import(dir.join("card"), vec![]);
        let Done::ImportList { items, truncated, .. } = next(&rx) else { panic!("expected the list") };
        assert_eq!(items.len(), 3);
        assert!(!truncated);
        let dest = dir.join("Trip");
        lib.import(items.iter().map(|c| c.path.clone()).collect(), dest.clone(), Arc::new(AtomicBool::new(false)));
        let mut progress = 0;
        loop {
            match next(&rx) {
                Done::ImportProgress { done, total } => {
                    assert_eq!(total, 3);
                    progress = done;
                }
                Done::ImportDone { dest: d, copied, problems, .. } => {
                    assert_eq!((d, copied, problems), (dest.clone(), 3, false));
                    break;
                }
                _ => panic!("unexpected message"),
            }
        }
        assert_eq!(progress, 3);
        assert_eq!(std::fs::read_dir(&dest).unwrap().count(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
