//! `ImmichLibrary`: this computer's folders and the pictures of an Immich server side by side
//! in the window's library (see `immich-integration.md` in the project notes; core's
//! `immich.rs` does the server side).
//!
//! It wraps the window's `LocalLibrary` and hands it most of the work: since the core's
//! picture readers understand server keys (`remote.rs`), thumbnails, previews, export, print
//! and collages work unchanged for both. What differs:
//! - the notes: the window keeps one `Store` holding both libraries' notes (server pictures'
//!   keys and folders start with `remote::PREFIX`, server albums are marked `server`); saving
//!   writes the server's part to the connection's own `library.json` and the rest, with the
//!   settings, to this computer's as always (`Store::server_part` / `without_server`);
//! - the server's pictures come from the sync stream, sent to the window as
//!   `Done::ServerFolders`, apart from the scan of this computer's folders (`Done::Scan`);
//! - saving also compares the notes with what was last agreed with the server and queues the
//!   differences, which the engine sends (core `immich/write.rs`);
//! - server pictures go to Immich's trash; they can't be moved, renamed or deleted for good,
//!   and nothing is analysed on this computer for them (Immich has its own faces and search).

use crate::backend::{GpsBatches, Library, Pictures, Task};
use crate::exifinfo::CameraInfo;
use crate::geo::{FileStamp, LatLon};
use crate::i18n::tr;
use crate::imaging::EditOp;
use crate::immich::{Account, Engine, Status};
use crate::library::{self, Done, Job, Loaded, Report, ServerPart, Store};
use crate::remote::is_remote;
use crate::slides::SlideSettings;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::thread::JoinHandle;

/// The library of this computer's folders, with an Immich server's pictures beside them once
/// signed in.
pub struct ImmichLibrary {
    /// This computer's library, which does the work that isn't the server's.
    local: Box<dyn Library>,
    /// The server, while its pictures are shown.
    server: Option<Server>,
    send: Arc<dyn Fn(Done) + Send + Sync>,
    saved: Option<Result<(), String>>,
    saving: Option<JoinHandle<Result<(), String>>>,
    deferred_server_changes: bool,
}

struct Server {
    engine: Arc<Engine>,
    stop: Arc<AtomicBool>,
}

impl ImmichLibrary {
    pub fn new(local: Box<dyn Library>, tx: Sender<Done>, wake: library::Wake) -> ImmichLibrary {
        let send: Arc<dyn Fn(Done) + Send + Sync> = Arc::new(move |d| {
            let _ = tx.send(d);
            wake();
        });
        ImmichLibrary { local, server: None, send, saved: None, saving: None, deferred_server_changes: false }
    }

    /// Show the server's pictures beside this computer's: its notes go into `store` and the
    /// sync starts.
    fn enter(&mut self, store: &mut Store, account: Account) -> Result<(), String> {
        let engine = Engine::open(account)?;
        let mut part = engine.load_notes().map_err(|e| tr!("immich-notes-unreadable", error = e))?;
        // the server is its library's one folder; nothing of another server stays
        part.roots = vec![engine.root()];
        part.excluded.clear();
        part.imported_ini.clear();
        part.meta.retain(|k, _| is_remote(k));
        // notes saved before the last changes the window was given: given again
        engine.check_given(&mut part)?;
        drop(store.take_server());
        store.put_server(ServerPart::of(part));
        crate::remote::set(Some(engine.clone()));
        let stop = Arc::new(AtomicBool::new(false));
        // the server's pictures arrive apart from the scan of this computer's folders
        let send = self.send.clone();
        let active = stop.clone();
        let to_window: Arc<dyn Fn(Done) + Send + Sync> = Arc::new(move |d| {
            if !active.load(Ordering::Relaxed) {
                match d {
                    Done::Scan(found, _, _) => send(Done::ServerFolders(found, None)),
                    other => send(other),
                }
            }
        });
        engine.clone().run(to_window, stop.clone());
        self.server = Some(Server { engine, stop });
        Ok(())
    }

    /// Stop showing the server: its notes are saved and taken out of `store`.
    fn leave(&mut self, store: &mut Store) -> Result<(), String> {
        if self.server.is_some() {
            // the server stays shown, with its notes and waiting changes, until they are saved
            let kept = |e: String| tr!("immich-leave-failed", error = e);
            self.save(store, true);
            self.take_saved(true).transpose().map_err(kept)?;
            if let Some(server) = &self.server {
                server.engine.retire_after(|| Ok(())).map_err(kept)?;
            }
            self.close_server();
            drop(store.take_server());
        }
        Ok(())
    }

    /// Stop the server's engine (its notes saved already, or not in the window's store).
    fn close_server(&mut self) {
        if let Some(s) = self.server.take() {
            s.stop.store(true, Ordering::Relaxed);
            self.deferred_server_changes = false;
            crate::remote::set(None);
        }
    }

    fn finish_server_save(&mut self, wait: bool) -> Option<Result<(), String>> {
        if !self.saving.as_ref().is_some_and(|job| wait || job.is_finished()) {
            return None;
        }
        let result = self.saving.take()?.join().unwrap_or_else(|_| Err("the save stopped unexpectedly".into()));
        if std::mem::take(&mut self.deferred_server_changes) {
            (self.send)(Done::ServerChanged);
        }
        Some(result)
    }

    fn not_here(&self, task: Task) {
        let mut r = Report::failed(tr!("immich-not-here"));
        r.task = Some(task.id);
        (self.send)(Done::Report(r));
    }
}

impl Library for ImmichLibrary {
    fn load(&mut self) -> Loaded {
        self.local.load()
    }

    fn save(&mut self, store: &mut Store, now: bool) {
        let Some(engine) = self.server.as_ref().map(|server| server.engine.clone()) else { return self.local.save(store, now) };
        if let Some(Err(e)) = self.finish_server_save(true) {
            self.saved = Some(Err(e));
        }
        let mut notes = store.server_part();
        notes.server_generation = engine.given();
        let save = move || {
            if engine.queue_from(notes)? > 0 {
                engine.send_soon();
            }
            Ok(())
        };
        if now {
            self.saved = Some(save());
        } else {
            self.saving = Some(std::thread::spawn(save));
        }
        // the settings with this computer's notes, in library.json as always
        let local = &mut self.local;
        store.without_server(|s| local.save(s, now));
    }

    fn relocate(&mut self, store: &mut Store, folder: Option<PathBuf>) -> Result<library::Relocated, String> {
        let local = &mut self.local;
        store.without_server(|s| local.relocate(s, folder))
    }

    fn open_library_in(&mut self, folder: Option<PathBuf>) -> Result<Store, String> {
        // the window saved its notes first; the opened library says whether to show a server
        let Some(server) = &self.server else { return self.local.open_library_in(folder) };
        let local = &mut self.local;
        let store = server.engine.retire_after(|| local.open_library_in(folder))?;
        self.close_server();
        Ok(store)
    }

    fn library_in(&self, folder: Option<&Path>) -> bool {
        self.local.library_in(folder)
    }

    fn suggested_folder(&self) -> Option<String> {
        self.local.suggested_folder()
    }

    fn saving(&self) -> bool {
        self.saving.is_some() || self.local.saving()
    }

    fn take_saved(&mut self, wait: bool) -> Option<Result<(), String>> {
        let local = self.local.take_saved(wait);
        let server = self.saved.take().or_else(|| self.finish_server_save(wait));
        match (server, local) {
            (Some(Err(e)), _) | (_, Some(Err(e))) => Some(Err(e)),
            (Some(Ok(())), _) | (_, Some(Ok(()))) => Some(Ok(())),
            _ => None,
        }
    }

    fn tidy(&self) {
        self.local.tidy();
    }

    fn cache_sizes(&self) {
        self.local.cache_sizes();
    }

    fn watch_folder(&self, folder: Option<String>, excluded: Vec<String>) {
        self.local.watch_folder(folder, excluded);
    }

    fn list_folders(&self, roots: Vec<String>) {
        self.local.list_folders(roots.into_iter().filter(|r| !is_remote(r)).collect());
    }

    fn clear_cache(&self, which: library::Cache) {
        self.local.clear_cache(which);
    }

    fn scan(&self, roots: Vec<String>, excluded: Vec<String>, ini_done: Vec<String>) {
        // the engine answers with Done::ServerFolders after its next sync (at once when offline)
        if let Some(s) = &self.server {
            s.engine.poke();
        }
        self.local.scan(roots.into_iter().filter(|r| !is_remote(r)).collect(), excluded, ini_done);
    }

    fn cached(&self, roots: Vec<String>, excluded: Vec<String>) {
        if let Some(s) = &self.server {
            let (folders, known) = s.engine.folders();
            if !folders.is_empty() {
                (self.send)(Done::ServerFolders(folders, Some(known)));
            }
        }
        let roots: Vec<String> = roots.into_iter().filter(|r| !is_remote(r)).collect();
        if !roots.is_empty() {
            self.local.cached(roots, excluded);
        }
    }

    fn save_catalogue(&self, mut cat: crate::catalogue::Catalogue, now: bool) {
        // for a server, the mirror is the catalogue; the cache file is this computer's folders'
        cat.folders.retain(|f| !is_remote(&f.path));
        self.local.save_catalogue(cat, now);
    }

    fn request(&self, job: Job, urgent: bool) {
        self.local.request(job, urgent);
    }

    fn source_dims(&self, key: &str) -> Option<(u32, u32)> {
        self.local.source_dims(key)
    }

    fn camera_info(&self, key: &str) -> Option<CameraInfo> {
        self.local.camera_info(key)
    }

    fn file_gps(&self, key: &str) -> Option<LatLon> {
        self.local.file_gps(key)
    }

    fn index_gps(&self, files: Vec<FileStamp>, stop: Arc<AtomicBool>) -> GpsBatches {
        self.local.index_gps(files, stop)
    }

    fn pictures(&self) -> Pictures {
        self.local.pictures()
    }

    fn export(&self, task: Task, jobs: Vec<crate::commands::ExportJob>, dir: PathBuf, opts: crate::export::Options, with_location: bool) {
        self.local.export(task, jobs, dir, opts, with_location);
    }

    fn trash(&self, task: Task, files: Vec<String>) {
        let (server, local): (Vec<String>, Vec<String>) = files.into_iter().partition(|k| is_remote(k));
        if server.is_empty() {
            return self.local.trash(task, local);
        }
        let Some(s) = &self.server else { return self.not_here(task) };
        // server pictures to Immich's trash, where they can be restored; this computer's to
        // the system's trash, as always (its report follows)
        let (engine, send) = (s.engine.clone(), self.send.clone());
        let both = !local.is_empty();
        let task_id = task.id;
        if both {
            self.local.trash(task, local);
        }
        std::thread::spawn(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.trash(&server)));
            let mut report = match r {
                Ok(Ok(n)) => Report::done(tr!("immich-trashed", n = n)),
                Ok(Err(e)) => Report::failed(tr!("immich-failed", error = e.to_string())),
                Err(_) => Report::failed(tr!("fail-trash")),
            };
            // with this computer's pictures too, their report ends the task
            if !both {
                report.task = Some(task_id);
            }
            send(Done::Report(report));
        });
    }

    fn move_path(&self, from: &str, to: &str) -> Result<(), String> {
        if is_remote(from) || is_remote(to) {
            return Err(tr!("immich-not-here"));
        }
        self.local.move_path(from, to)
    }

    fn same_disk(&self, from: &str, to: &str) -> bool {
        !is_remote(from) && !is_remote(to) && self.local.same_disk(from, to)
    }

    fn move_across(&self, task: Task, pairs: Vec<(String, String)>) {
        if pairs.iter().any(|(a, b)| is_remote(a) || is_remote(b)) {
            return self.not_here(task);
        }
        self.local.move_across(task, pairs);
    }

    fn delete_permanently(&self, task: Task, paths: Vec<String>) {
        if paths.iter().any(|p| is_remote(p)) {
            return self.not_here(task);
        }
        self.local.delete_permanently(task, paths);
    }

    fn forget_thumbs(&self, keys: Vec<String>) {
        self.local.forget_thumbs(keys);
    }

    fn open_video(&self, key: &str, at: f64, max_dim: u32) -> crate::video::Playback {
        self.local.open_video(key, at, max_dim)
    }

    fn filmstrip(&self, key: &str, duration: f64, count: usize, max_dim: u32) -> Arc<AtomicBool> {
        self.local.filmstrip(key, duration, count, max_dim)
    }

    fn email(&self, task: Task, jobs: Vec<crate::commands::ExportJob>, subject: String, with_location: bool, opts: crate::export::Options) {
        self.local.email(task, jobs, subject, with_location, opts);
    }

    fn make_gallery(&self, task: Task, items: Vec<crate::gallery::Item>, parent: PathBuf, opts: crate::gallery::Options) {
        self.local.make_gallery(task, items, parent, opts);
    }

    fn make_movie(&self, task: Task, pictures: Vec<(String, Vec<EditOp>)>, destination: crate::movie::Destination, size: (u32, u32), settings: SlideSettings) {
        self.local.make_movie(task, pictures, destination, size, settings);
    }

    fn make_collage(&self, task: Task, job: crate::collage::Job, out: PathBuf, px_long: u32) {
        self.local.make_collage(task, job, out, px_long);
    }

    fn list_import(&self, source: PathBuf, library: Vec<(String, u64)>) {
        self.local.list_import(source, library);
    }

    fn import(&self, files: Vec<String>, dest: PathBuf, stop: Arc<AtomicBool>) {
        self.local.import(files, dest, stop);
    }

    fn import_sources(&self) -> Vec<(String, PathBuf)> {
        self.local.import_sources()
    }

    fn analyse(&self, files: Vec<FileStamp>) {
        // Immich analyses its own pictures (faces, smart search)
        self.local.analyse(files.into_iter().filter(|f| !is_remote(&f.0)).collect());
    }

    fn pause_analysis(&self, paused: bool) {
        self.local.pause_analysis(paused);
    }

    fn model_packs(&self) -> Vec<crate::analysis::PackState> {
        self.local.model_packs()
    }

    fn download_pack(&self, task: Task, id: String) {
        self.local.download_pack(task, id);
    }

    fn remove_pack(&self, id: &str) -> Result<(), String> {
        self.local.remove_pack(id)
    }

    fn use_search_pack(&self, pack: Option<String>) {
        self.local.use_search_pack(pack);
    }

    fn looks_like(&self, pack: String, query: crate::smart_search::Query) {
        self.local.looks_like(pack, query);
    }

    fn propose_tags(&self, pack: String, asked: u64, examples: Arc<crate::tag_proposals::Examples>, targets: Vec<crate::tag_proposals::Picture>) {
        self.local.propose_tags(pack, asked, examples, targets);
    }

    fn index_xmp(&self, files: Vec<FileStamp>, seen: crate::xmp_sync::Known, stop: Arc<AtomicBool>) {
        // a server's pictures have no sidecar files on this computer
        let files: Vec<FileStamp> = files.into_iter().filter(|f| !is_remote(&f.0)).collect();
        self.local.index_xmp(files, seen, stop);
    }

    fn write_xmp(&self, task: Task, jobs: Vec<(String, crate::xmp::XmpNotes)>, embedded_ok: bool) {
        let jobs: Vec<(String, crate::xmp::XmpNotes)> = jobs.into_iter().filter(|j| !is_remote(&j.0)).collect();
        if jobs.is_empty() {
            return self.not_here(task);
        }
        self.local.write_xmp(task, jobs, embedded_ok);
    }

    fn use_faces(&self, on: bool) {
        self.local.use_faces(on);
    }

    fn exclude_from_faces(&self, excluded: Vec<String>) {
        self.local.exclude_from_faces(excluded);
    }

    fn delete_face_data(&self) -> Result<(), String> {
        self.local.delete_face_data()
    }

    fn group_faces(&self, decided: crate::faces::Decided, named: std::collections::HashSet<u32>) {
        self.local.group_faces(decided, named);
    }

    fn read_geotag(&self, asked: u64, gpx: Vec<PathBuf>, photos: Vec<(String, Option<crate::taken::DateTime>, Option<crate::geo::Place>)>) {
        self.local.read_geotag(asked, gpx, photos);
    }

    fn import_lut(&self, file: PathBuf, apply_to: Option<String>) {
        self.local.import_lut(file, apply_to);
    }

    fn load_luts(&self, ids: Vec<String>) {
        self.local.load_luts(ids);
    }

    fn copy_from_server(&self, task: Task, jobs: Vec<crate::immich::copy::Job>, dest: PathBuf) {
        let Some(s) = &self.server else { return self.not_here(task) };
        let (engine, send) = (s.engine.clone(), self.send.clone());
        std::thread::spawn(move || {
            let step = |done: usize, total: usize| {
                send(Done::Progress { task: task.id, done, total });
                !task.stop.load(Ordering::Relaxed)
            };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.copy_originals(&jobs, &dest, &step)));
            let mut report = match r {
                Ok(c) => {
                    let (copied, already) = (c.copied.len(), c.already);
                    let folder = crate::files::name_of(&dest.to_string_lossy());
                    let mut text = tr!("immich-copied", copied = copied, already = already, folder = folder);
                    if c.stopped {
                        text.push('\n');
                        text.push_str(&tr!("immich-copy-was-stopped"));
                    }
                    for f in c.failed.iter().take(10) {
                        text.push_str("\n• ");
                        text.push_str(f);
                    }
                    if c.failed.len() > 10 {
                        text.push_str(&format!("\n… +{}", c.failed.len() - 10));
                    }
                    send(Done::CopiedFromServer(c.copied));
                    let r = if c.failed.is_empty() { Report::done(text) } else { Report::failed(text) };
                    r.showing(dest.clone())
                }
                Err(_) => Report::failed(tr!("immich-failed", error = "unexpected")),
            };
            report.task = Some(task.id);
            send(Done::Report(report));
        });
    }

    fn sync_server(&self) {
        if let Some(s) = &self.server {
            s.engine.poke();
        }
    }

    fn server_search(&self, query: crate::smart_search::Query) -> bool {
        let Some(s) = &self.server else { return false };
        if s.engine.status().signed_out {
            return false;
        }
        let (engine, send) = (s.engine.clone(), self.send.clone());
        std::thread::spawn(move || {
            let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| engine.smart_search(&query))).unwrap_or_else(|_| Err(tr!("search-failed")));
            send(Done::ServerLooksLike(query, found));
        });
        true
    }

    fn server_people(&self, hidden: bool) -> Vec<crate::immich::people::ServerPerson> {
        self.server.as_ref().map(|s| s.engine.people(hidden)).unwrap_or_default()
    }

    fn name_server_person(&self, person: &str, name: &str, pictures: &[String]) -> Result<crate::immich::people::Named, String> {
        let Some(s) = &self.server else { return Err(tr!("immich-not-here")) };
        s.engine.name_person(person, name, pictures)
    }

    fn server_shared(&self) -> crate::immich::Shared {
        self.server.as_ref().map(|s| s.engine.shared()).unwrap_or_default()
    }

    fn server_texts(&self) -> std::collections::HashMap<String, String> {
        self.server.as_ref().map(|s| s.engine.texts()).unwrap_or_default()
    }

    fn server_faces(&self, key: &str) -> Vec<crate::immich::people::PictureFace> {
        self.server.as_ref().map(|s| s.engine.picture_faces(key)).unwrap_or_default()
    }

    fn name_server_face(&self, key: &str, face: &str, name: &str) -> Result<crate::immich::people::FaceNamed, String> {
        let Some(s) = &self.server else { return Err(tr!("immich-not-here")) };
        s.engine.name_face(key, face, name)
    }

    fn hide_server_person(&self, person: &str, hidden: bool) -> Result<(), String> {
        let Some(s) = &self.server else { return Err(tr!("immich-not-here")) };
        s.engine.hide_person(person, hidden)
    }

    fn recover_immich_write(&self, retry: bool) -> Result<(), String> {
        let Some(server) = &self.server else { return Err(tr!("immich-not-here")) };
        server.engine.resolve_interrupted(retry)
    }

    fn remote_status(&self) -> Option<Status> {
        self.server.as_ref().map(|s| s.engine.status())
    }

    fn report(&self, r: Report) {
        (self.send)(Done::Report(r));
    }

    fn send_to_server(&self, task: Task, account: Account, jobs: Vec<crate::immich::send::Job>) {
        let send = self.send.clone();
        std::thread::spawn(move || {
            let step = |done: usize, total: usize| {
                send(Done::Progress { task: task.id, done, total });
                !task.stop.load(Ordering::Relaxed)
            };
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::immich::send::send(&account, &jobs, &step)));
            let mut report = match r {
                Ok(Ok(s)) => {
                    let mut text = tr!("immich-sent", uploaded = s.uploaded, already = s.already);
                    if s.stopped {
                        text.push('\n');
                        text.push_str(&tr!("immich-send-was-stopped"));
                    }
                    for f in s.failed.iter().take(10) {
                        text.push_str("\n• ");
                        text.push_str(f);
                    }
                    if s.failed.len() > 10 {
                        text.push_str(&format!("\n… +{}", s.failed.len() - 10));
                    }
                    if s.failed.is_empty() { Report::done(text) } else { Report::failed(text) }
                }
                Ok(Err(e)) => Report::failed(tr!("immich-failed", error = e)),
                Err(_) => Report::failed(tr!("immich-failed", error = "unexpected")),
            };
            report.task = Some(task.id);
            send(Done::Report(report));
        });
    }

    fn publish_edited(&self, task: Task, jobs: Vec<crate::commands::ExportJob>, opts: crate::export::Options, with_location: bool) {
        let Some(s) = &self.server else { return self.not_here(task) };
        let (engine, send) = (s.engine.clone(), self.send.clone());
        std::thread::spawn(move || {
            let work = || {
                let dir = std::env::temp_dir().join(format!("albumcraft-publish-{}-{}", std::process::id(), task.id));
                let mut ok = 0;
                let mut failed = vec![];
                for (i, job) in jobs.iter().enumerate() {
                    send(Done::Progress { task: task.id, done: i, total: jobs.len() });
                    if task.stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let _ = std::fs::create_dir_all(&dir);
                    // the full picture, edited here, as an export would make it
                    let r = crate::export::export_one(&job.key, &job.edits, &dir, &format!("{} (edited)", job.stem()), &opts, &job.carried(with_location), None)
                        .and_then(|file| {
                            let r = engine.publish(&job.key, &file).map_err(|e| e.to_string());
                            let _ = std::fs::remove_file(&file);
                            r
                        });
                    match r {
                        Ok(_) => ok += 1,
                        Err(e) => failed.push(format!("{}: {e}", job.name)),
                    }
                }
                let _ = std::fs::remove_dir_all(&dir);
                let mut text = tr!("immich-published", n = ok);
                for f in failed.iter().take(10) {
                    text.push_str("\n• ");
                    text.push_str(f);
                }
                if failed.is_empty() { Report::done(text) } else { Report::failed(text) }
            };
            let mut report = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| Report::failed(tr!("immich-failed", error = "unexpected")));
            report.task = Some(task.id);
            send(Done::Report(report));
        });
    }

    fn server_changes(&mut self, store: &Store) -> Option<crate::immich::Changes> {
        if self.saving.is_some() {
            self.deferred_server_changes = true;
            return None;
        }
        match self.server.as_ref()?.engine.take_changes(Some(store)) {
            Ok(changes) => Some(changes).filter(|c| !c.is_empty()),
            Err(e) => {
                (self.send)(Done::Report(Report::failed(e)));
                None
            }
        }
    }

    fn show_server(&mut self, store: &mut Store, account: Option<Account>) -> Result<(), String> {
        self.leave(store)?;
        match account {
            Some(a) => self.enter(store, a),
            None => Ok(()),
        }
    }
}
