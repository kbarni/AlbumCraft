//! Named imports as transactions: copying a plan (`import_plan`) so that a crash, a pulled card,
//! a full disk or another AlbumCraft never leaves half a capture, a copy under a name nobody
//! approved, or a camera counter that disagrees with the files.
//!
//! **Where things are.** Everything AlbumCraft keeps about imports is in the library's own folder,
//! `<library folder>/.albumcraft-import/` (the *ledger*), never on the card:
//!
//! - `writer.lock`: held (an OS file lock) by whoever writes the library file or a commit, in any
//!   AlbumCraft process (`writer_lock`, `save_library_file`);
//! - `import.lock`: held for a whole named import, and by recovery (`import_lock`): one import
//!   into a library at a time, so two can't give the same camera numbers;
//! - `live/<id>/`: an import under way: `intent.json` (every capture with its files, their
//!   names, staging names and identities, written before anything else), `lock` (held while it
//!   runs), `s<group>.json` (each staged copy's identity, written as soon as it exists) and
//!   `c<n>.json`, the commits;
//! - `receipts/<id>.json`: what an import did, kept: each capture's outcome, every copy with its
//!   source, its SHA-1 and identity, the counters before and after.
//!
//! **One capture at a time.** For each capture copied: (1) its hidden staging files are made in the
//! destination (`.albumcraft-import-<id>-<group>-<n>.part`, never over a file), each holding the
//! import's mark (`stage_mark`), and which files they are is written to `s<group>.json` (`Made`);
//! then each file is copied from the card into its own, flushed, the source checked unchanged
//! after reading, the copy read back and its SHA-1 compared, its identity written there too;
//! (2) each staging file gets its final name with `rename::rename_no_replace`, which never replaces a file (a name taken
//! meanwhile stops the import: the plan no longer holds); the folder is synced; (3) **the
//! commit**: under the writer lock, the library's cameras, the destination and the copies are
//! looked at once more (`Watch::check`: what others changed stops the import), then
//! `c<n>.json`, written new (`write_new`), names the capture, its
//! copies, its camera place, and for the first one the folder to add to the library. That file
//! is the capture's import: nothing else decides it. A cancel waits for the capture under way.
//!
//! **The library follows the ledger.** Nothing about an import is written into `library.json` by
//! the import itself. `reconcile` applies to a `Store` the commits it has not applied yet
//! (`Store.imports` counts them per import): each camera's counter moves on (`advance`, only
//! forward, once per batch applied), and the destination becomes a library folder with the first
//! commit. Every write of the library file goes through `save_library_file`, which holds the
//! writer lock and, when the bytes to write are behind the ledger, applies the missing commits
//! first: a window that loaded the library before an import and saves late can't take the
//! counter back. Opening a library (`Headless::open`, the window, `open_library_in`) recovers and
//! reconciles first.
//!
//! **Recovery** (`recover`, under the import lock, for imports whose lock is free): committed
//! captures stay (a second name a crash left on a staging file, proven the same file, goes);
//! a capture not committed is taken back: its staging files and published copies go only when
//! they are still the files recorded in `s<group>.json` (or hold the import's mark, before that
//! is written); what a file holds never proves who made it. Anything else, a file changed or
//! put there by someone else, an unreadable record, stays, the import stays live,
//! and the user is told. Then the receipt is written and `live/<id>` removed. A card that is gone
//! changes nothing: recovery never reads it.
//!
//! **Not done:** Undo of an import (the receipt lists every copy; removing them is left to the
//! user); receipts are kept, never pruned.

use crate::camera_numbers::Counter;
use crate::import_plan::{Phase, Plan, Reason};
use crate::rename_tx::Ident;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const LEDGER: &str = ".albumcraft-import";
const VERSION: u32 = 1;

/// The ledger of the library file `library`.
pub fn ledger_dir(library: &Path) -> PathBuf {
    library.parent().unwrap_or(Path::new(".")).join(LEDGER)
}

fn live_dir(library: &Path) -> PathBuf {
    ledger_dir(library).join("live")
}

fn receipts_dir(library: &Path) -> PathBuf {
    ledger_dir(library).join("receipts")
}

/// One library file, whatever spelling of its folder names it.
fn same_library(a: &str, b: &Path) -> bool {
    let a = Path::new(a);
    a == b || (a.file_name() == b.file_name() && a.parent().and_then(|p| p.canonicalize().ok()).is_some_and(|p| Some(p) == b.parent().and_then(|q| q.canonicalize().ok())))
}

/// Counts the commits and recoveries made in this process: the window applies the ledger
/// again when it changes (`App::logic`).
static GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn generation() -> u64 {
    GENERATION.load(Ordering::SeqCst)
}

fn bump() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

#[inline]
fn crash_point() {
    #[cfg(test)]
    crate::rename::crash::point();
}

// ---------------------------------------------------------------------------------------------
// locks

/// A lock held until dropped.
pub struct Held {
    _file: std::fs::File,
}

fn lock_at(path: &Path, wait: bool) -> Result<Option<Held>, String> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    if wait {
        file.lock().map_err(|e| format!("{}: {e}", path.display()))?;
        return Ok(Some(Held { _file: file }));
    }
    match file.try_lock() {
        Ok(()) => Ok(Some(Held { _file: file })),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(e)) => Err(format!("{}: {e}", path.display())),
    }
}

/// The lock every writer of the library file and of a commit holds (waits for it).
pub fn writer_lock(library: &Path) -> Result<Held, String> {
    lock_at(&ledger_dir(library).join("writer.lock"), true)?.ok_or_else(|| "the library's lock can't be taken".to_string())
}

/// The lock of a named import or a recovery; None while another one runs.
pub fn import_lock(library: &Path) -> Result<Option<Held>, String> {
    lock_at(&ledger_dir(library).join("import.lock"), false)
}

// ---------------------------------------------------------------------------------------------
// records

/// One file of a capture as the import intends it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct IntentFile {
    pub from: String,
    pub to: String,
    pub staging: String,
    pub sidecar: bool,
    /// The source as planned: size, date (nanoseconds) and identity (`rename::file_id`, hex).
    pub len: u64,
    pub modified: i128,
    pub id: String,
    /// Its content as approved (`import_plan::File::sample`, hex).
    pub sample: String,
    /// When anything about it last changed (`import_plan::File::changed`; 0: not known).
    pub changed: i128,
}

/// One capture as the import intends it.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct IntentGroup {
    pub group: usize,
    pub key: String,
    pub folder: String,
    pub stem: String,
    pub files: Vec<IntentFile>,
    pub profile: Option<u32>,
    pub place: Option<Counter>,
}

/// An import's intent, written before anything is made.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Intent {
    pub about: String,
    pub version: u32,
    pub id: String,
    pub library: String,
    pub request_id: Option<String>,
    pub fingerprint: String,
    pub source: String,
    pub destination: String,
    /// The destination was there before: it is never removed.
    pub destination_existed: bool,
    pub started: i64,
    pub groups: Vec<IntentGroup>,
    /// The counters as the import started, per profile.
    pub before: BTreeMap<u32, Option<Counter>>,
    /// Random text only this import knows: each staging file holds it from the moment it is
    /// made until its identity is recorded (`stage_mark`).
    pub token: String,
}

/// Which file a staging file is, taken from the open file as it was made (`create_new`: nothing
/// was at the name): what proves an unfinished copy is the import's own.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Made {
    /// The disk and the file's number on it; 0 where there is none (nothing is then proven).
    #[serde(with = "hex_id")]
    pub id: u128,
    /// When it was made, where that never changes later (Linux; 0 elsewhere): a file number may
    /// be given again after a file is removed.
    pub at: i128,
}

mod hex_id {
    pub fn serialize<S: serde::Serializer>(n: &u128, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{n:x}"))
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u128, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(d)?;
        u128::from_str_radix(&text, 16).map_err(serde::de::Error::custom)
    }
}

impl Made {
    fn of(file: &std::fs::File) -> std::io::Result<Made> {
        // not the creation date on Windows: it gives a file made under a name just left the old
        // one's
        #[cfg(windows)]
        let id = {
            let i = winapi_util::file::information(file)?;
            ((i.volume_serial_number() as u128) << 64) | i.file_index() as u128
        };
        #[cfg(not(windows))]
        let id = crate::rename::file_id(&file.metadata()?);
        // macOS moves the creation date back with the modification date
        let at = if cfg!(target_os = "linux") { file.metadata()?.created().map_or(0, |t| crate::rename::nanos(Ok(t))) } else { 0 };
        Ok(Made { id, at })
    }

    /// The file at `at` is the one made.
    fn is_at(&self, at: &Path) -> bool {
        self.id != 0 && std::fs::symlink_metadata(at).is_ok_and(|m| m.is_file()) && std::fs::File::open(at).and_then(|f| Made::of(&f)).is_ok_and(|m| m == *self)
    }
}

/// A staged file: recorded once it is made, empty, and before anything is copied into it
/// (`made`), then with its identity and the SHA-1 of its content once checked (`ident`).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct StagedFile {
    pub staging: String,
    pub to: String,
    pub made: Option<Made>,
    pub ident: Option<Ident>,
    pub sha1: String,
}

/// One copy of a committed capture.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Copied {
    pub from: String,
    pub to: String,
    pub len: u64,
    pub sha1: String,
    /// The first and last 64 KB (`rename_tx::fingerprint`), as hex: how a later import of
    /// the same card finds it (`imported_sources`).
    pub sample: String,
    pub ident: Ident,
    pub sidecar: bool,
}

/// A capture committed: from this record on, it is imported.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Commit {
    pub seq: usize,
    pub group: usize,
    pub key: String,
    pub folder: String,
    pub stem: String,
    pub files: Vec<Copied>,
    pub profile: Option<u32>,
    pub place: Option<Counter>,
    /// The folder the library takes in with this commit (the first of an import).
    pub root: Option<String>,
    pub at: i64,
}

/// How an import ended.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Every capture of the plan was copied.
    #[default]
    Complete,
    /// Stopped by the user between captures.
    Stopped,
    /// Something changed since the plan (a source, a name taken): stopped, a new preview needed.
    Diverged,
    /// A copy failed (disk full, card pulled…): the capture was taken back, the import stopped.
    Failed,
    /// Finished by a later start after AlbumCraft stopped.
    Recovered,
}

/// What happened to one capture.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct GroupOutcome {
    pub group: usize,
    pub key: String,
    /// "committed", "skipped", "failed", "taken_back", "not_started".
    pub outcome: String,
    pub detail: Option<String>,
}

/// A camera's counter before and after an import.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct CounterOutcome {
    pub profile: u32,
    pub before: Option<Counter>,
    pub after: Option<Counter>,
}

/// What an import did, kept in `receipts/<id>.json`.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Receipt {
    pub version: u32,
    pub id: String,
    pub library: String,
    pub request_id: Option<String>,
    pub fingerprint: String,
    pub source: String,
    pub destination: String,
    pub started: i64,
    pub finished: i64,
    pub status: Status,
    pub message: Option<String>,
    pub committed: Vec<Commit>,
    pub outcomes: Vec<GroupOutcome>,
    pub counters: Vec<CounterOutcome>,
    /// Kept for the user to look at: what recovery could not decide (the import stays live).
    pub attention: Vec<String>,
}

impl Receipt {
    pub fn files(&self) -> usize {
        self.committed.iter().map(|c| c.files.len()).sum()
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn write_json(path: &Path, v: &impl Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(v).map_err(|e| e.to_string())?;
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("{}: {e}", d.display()))?;
    }
    craft_atomic::atomic_write(path, &bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn sync_dir(dir: &Path) {
    #[cfg(unix)]
    if let Ok(f) = std::fs::File::open(dir) {
        let _ = f.sync_all();
    }
    #[cfg(not(unix))]
    let _ = dir;
}

/// The commits of a live import, in order (an unreadable one stops the list: the import is
/// left for the user).
fn live_commits(dir: &Path) -> Result<Vec<Commit>, String> {
    let mut seqs: Vec<usize> = std::fs::read_dir(dir)
        .map(|rd| rd.flatten().filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_prefix('c')?.strip_suffix(".json")?.parse().ok())).collect())
        .unwrap_or_default();
    seqs.sort_unstable();
    let mut out = vec![];
    for s in seqs {
        let p = dir.join(format!("c{s}.json"));
        let c: Commit = read_json(&p).ok_or_else(|| crate::msg!("import-commit-unreadable", "The record {path} can't be read: look at it before removing it.", path = p.display().to_string()).to_string())?;
        out.push(c);
    }
    Ok(out)
}

/// Every import of `library` the ledger knows: (id, its commits, finished). Receipts first,
/// then live ones; `known` are imports already applied whole (not read again).
fn ledger(library: &Path, known: &dyn Fn(&str) -> bool) -> Vec<(String, Vec<Commit>, bool)> {
    let mut out = vec![];
    let mut seen = HashSet::new();
    if let Ok(rd) = std::fs::read_dir(receipts_dir(library)) {
        let mut paths: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        paths.sort();
        for p in paths {
            let Some(id) = p.file_stem().map(|s| s.to_string_lossy().into_owned()) else { continue };
            seen.insert(id.clone());
            if known(&id) {
                continue;
            }
            if let Some(r) = read_json::<Receipt>(&p).filter(|r| same_library(&r.library, library)) {
                out.push((id, r.committed, true));
            }
        }
    }
    if let Ok(rd) = std::fs::read_dir(live_dir(library)) {
        let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        for d in dirs {
            let Some(id) = d.file_name().map(|s| s.to_string_lossy().into_owned()) else { continue };
            if seen.contains(&id) {
                continue;
            }
            let Some(intent) = read_json::<Intent>(&d.join("intent.json")).filter(|i| same_library(&i.library, library)) else { continue };
            if let Ok(c) = live_commits(&d) {
                out.push((intent.id, c, false));
            }
        }
    }
    out
}

/// The sources earlier imports of `library` copied, (size, first and last 64 KB) → import.
pub fn imported_sources(library: &Path) -> HashMap<(u64, u128), String> {
    let mut out = HashMap::new();
    for (id, commits, _) in ledger(library, &|_| false) {
        for f in commits.iter().flat_map(|c| &c.files).filter(|f| !f.sidecar) {
            if let Ok(s) = u128::from_str_radix(&f.sample, 16) {
                out.entry((f.len, s)).or_insert_with(|| id.clone());
            }
        }
    }
    out
}

/// The receipts of `library`, newest first (at most `limit`), and the imports still live.
pub fn receipts(library: &Path, limit: usize) -> Vec<Receipt> {
    let mut out: Vec<Receipt> = std::fs::read_dir(receipts_dir(library))
        .map(|rd| rd.flatten().filter_map(|e| read_json::<Receipt>(&e.path())).filter(|r| same_library(&r.library, library)).collect())
        .unwrap_or_default();
    out.sort_by_key(|r| std::cmp::Reverse((r.finished, r.started)));
    out.truncate(limit);
    out
}

/// The receipt of the import `id`, or of the request `request_id`.
pub fn receipt(library: &Path, id: Option<&str>, request_id: Option<&str>) -> Option<Receipt> {
    if let Some(id) = id {
        return read_json::<Receipt>(&receipts_dir(library).join(format!("{id}.json"))).filter(|r| same_library(&r.library, library));
    }
    let rid = request_id?;
    receipts(library, usize::MAX).into_iter().find(|r| r.request_id.as_deref() == Some(rid))
}

/// An import of `library` is under way or was stopped by a crash.
pub fn pending(library: &Path) -> bool {
    std::fs::read_dir(live_dir(library)).is_ok_and(|mut rd| rd.next().is_some())
}

// ---------------------------------------------------------------------------------------------
// the library follows the ledger

/// How far a library (`Store.imports`) has applied each import's commits.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Applied {
    pub imports: BTreeMap<String, AppliedImport>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct AppliedImport {
    /// Its first `commits` commits are applied.
    pub commits: usize,
    /// It is finished (its receipt written) and applied whole: not read again.
    pub done: bool,
}

impl Applied {
    pub fn is_empty(&self) -> bool {
        self.imports.is_empty()
    }
}

/// Apply to `store` the commits of `library`'s imports it has not applied: the cameras'
/// counters move on, and an import's destination becomes a library folder with its first
/// commit. Idempotent. Returns how many commits were applied.
pub fn reconcile(store: &mut crate::library::Store, library: &Path) -> usize {
    let applied = store.imports.clone();
    let known = |id: &str| applied.imports.get(id).is_some_and(|a| a.done);
    let mut count = 0;
    for (id, commits, done) in ledger(library, &known) {
        let from = applied.imports.get(&id).map_or(0, |a| a.commits);
        let new = commits.get(from..).unwrap_or_default();
        if from == 0
            && let Some(root) = new.iter().find_map(|c| c.root.clone())
            && !store.roots.iter().any(|r| Path::new(&root).starts_with(r))
        {
            let _ = store.add_root(&root);
        }
        let mut by_profile: BTreeMap<u32, Vec<&Commit>> = BTreeMap::new();
        for c in new {
            if let Some(p) = c.profile {
                by_profile.entry(p).or_default().push(c);
            }
        }
        for (profile, list) in by_profile {
            let places: Vec<((String, String), Counter)> = list.iter().filter_map(|c| Some(((c.folder.clone(), c.stem.clone()), c.place?))).collect();
            crate::camera_numbers::advance_places(&mut store.camera_profiles, profile, &places, "import");
        }
        count += new.len();
        store.imports.imports.insert(id, AppliedImport { commits: commits.len().max(from), done });
    }
    count
}

/// The library file's bytes are behind the ledger (`applied` misses commits).
fn behind(library: &Path, applied: &Applied) -> bool {
    let known = |id: &str| applied.imports.get(id).is_some_and(|a| a.done);
    ledger(library, &known).iter().any(|(id, commits, _)| applied.imports.get(id).is_none_or(|a| a.commits < commits.len()))
}

/// The camera profiles of a library file and the imports they have applied.
#[derive(Clone, Debug, Default)]
pub struct Saved {
    pub profiles: Vec<crate::camera_numbers::Profile>,
    pub applied: Applied,
}

impl Saved {
    pub fn of(store: &crate::library::Store) -> Saved {
        Saved { profiles: store.camera_profiles.clone(), applied: store.imports.clone() }
    }
}

/// Library files as this process last read or wrote them.
fn seen() -> &'static std::sync::Mutex<HashMap<PathBuf, Saved>> {
    static SEEN: std::sync::OnceLock<std::sync::Mutex<HashMap<PathBuf, Saved>>> = std::sync::OnceLock::new();
    SEEN.get_or_init(Default::default)
}

/// One key for a library file, whatever spelling of its folder names it.
fn seen_key(library: &Path) -> PathBuf {
    match (library.parent().and_then(|p| p.canonicalize().ok()), library.file_name()) {
        (Some(dir), Some(name)) => dir.join(name),
        _ => library.to_path_buf(),
    }
}

/// This process read `library`, or wrote it, with these profiles in it.
pub(crate) fn note_seen(library: &Path, saved: Saved) {
    seen().lock().unwrap_or_else(|e| e.into_inner()).insert(seen_key(library), saved);
}

/// The profiles of `library` as this process last read or wrote the file: what is there now and
/// is neither these nor the ones an import was planned with was put there by someone else.
pub(crate) fn last_seen(library: &Path) -> Option<Saved> {
    seen().lock().unwrap_or_else(|e| e.into_inner()).get(&seen_key(library)).cloned()
}

/// Write the library file: under the writer lock, with the import commits the bytes miss
/// applied first (`reconcile`), so no save can take back a committed import, and with what
/// others saved since `base` (`saving::save`). `saved`: what the bytes hold.
pub fn save_library_file(library: &Path, bytes: Vec<u8>, saved: Saved, base: &crate::saving::Base) -> Result<crate::saving::Saved, String> {
    let _held = writer_lock(library)?;
    let (bytes, saved) = if behind(library, &saved.applied) {
        let mut store: crate::library::Store = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        reconcile(&mut store, library);
        (store.snapshot()?, Saved::of(&store))
    } else {
        (bytes, saved)
    };
    let done = crate::saving::save(library, bytes, base)?;
    note_seen(library, saved);
    Ok(done)
}

/// The library file with every committed import applied, written only when it misses some
/// (under the writer lock): what a process that changed nothing but importing does after an
/// import, in place of saving the copy it loaded before (edits others saved meanwhile stay).
/// A library of a newer format is left as it is.
pub fn settle(library: &Path) -> Result<(), String> {
    let _held = writer_lock(library)?;
    let _saving = crate::saving::lock(library)?;
    let bytes = match std::fs::read(library) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e.to_string()),
    };
    let mut store: crate::library::Store = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if store.version > crate::library::FORMAT_VERSION || !behind(library, &store.imports) {
        return Ok(());
    }
    reconcile(&mut store, library);
    crate::library::write_library(library, &store.snapshot()?)?;
    note_seen(library, Saved::of(&store));
    Ok(())
}

/// The library moved from `old` to `new` (`library::relocate_library`): its receipts go with it
/// (an earlier import is still known when the same card comes again). Never over a receipt there.
pub fn move_receipts(old: &Path, new: &Path) {
    let Ok(rd) = std::fs::read_dir(receipts_dir(old)) else { return };
    let to = receipts_dir(new);
    for e in rd.flatten() {
        let Some(mut r) = read_json::<Receipt>(&e.path()).filter(|r| same_library(&r.library, old)) else { continue };
        r.library = new.to_string_lossy().into_owned();
        let Ok(bytes) = serde_json::to_vec_pretty(&r) else { continue };
        let _ = std::fs::create_dir_all(&to);
        if craft_atomic::write_new(&to.join(e.file_name()), &bytes).is_ok() {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// The camera profiles with the commits `applied` misses applied.
pub fn profiles_now(profiles: &[crate::camera_numbers::Profile], applied: &Applied, library: &Path) -> Vec<crate::camera_numbers::Profile> {
    if !behind(library, applied) {
        return profiles.to_vec();
    }
    let mut store = crate::library::Store { camera_profiles: profiles.to_vec(), imports: applied.clone(), ..Default::default() };
    reconcile(&mut store, library);
    store.camera_profiles
}

/// The library's bytes with the commits they miss applied (relocation writes them elsewhere).
pub fn reconciled(library: &Path, bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut store: crate::library::Store = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    if !behind(library, &store.imports) {
        return Ok(bytes.to_vec());
    }
    reconcile(&mut store, library);
    store.snapshot()
}

// ---------------------------------------------------------------------------------------------
// running an import

/// What the user approved: the plan by its fingerprint, the profiles whose doubts they
/// confirmed, and whether captures held back for a conflict may stay behind.
#[derive(Clone, Debug, Default)]
pub struct Approval {
    pub fingerprint: String,
    pub confirmed: Vec<u32>,
    pub accept_skips: bool,
    /// The caller's own name for this request: asked again (a reply lost), the receipt of the
    /// first is given back instead of importing twice.
    pub request_id: Option<String>,
}

/// Why an import did not start.
#[derive(Clone, Debug)]
pub enum Refused {
    /// Another import into this library runs: try again when it ends.
    Busy,
    /// The plan came out different: here is the new one, to preview again.
    Stale(Box<Plan>),
    /// These profiles' doubts must be confirmed first.
    Confirm(Vec<u32>),
    /// Captures are held back for a conflict: skip them explicitly, or change the plan.
    Conflicts(usize),
    /// An earlier import could not be finished: what it left needs the user first (one text
    /// each, naming the path).
    Unresolved(Vec<String>),
    Error(String),
}

impl Refused {
    pub fn text(&self) -> String {
        match self {
            Refused::Busy => crate::msg!("import-busy", "Another import into this library is running: try again when it ends.").into(),
            Refused::Stale(_) => crate::msg!("import-stale", "Something changed since the preview (a file, a name, a camera's counter): look at the new preview.").into(),
            Refused::Confirm(_) => crate::msg!("import-confirm", "Check the camera numbering's doubts and confirm them first.").into(),
            Refused::Conflicts(n) => crate::msg!("import-conflicts", "{n} pictures can't be copied under the names shown: leave them out, or change the names.", n = *n).into(),
            Refused::Unresolved(left) => {
                let head: String = crate::msg!("import-unresolved", "An earlier import into this library could not be finished; nothing is imported until these are looked at:").into();
                format!("{head}\n{}", left.join("\n"))
            }
            Refused::Error(e) => e.clone(),
        }
    }
}

/// How the import reports and is stopped, and (tests) how files are published.
pub struct Run<'a> {
    pub progress: &'a (dyn Fn(Phase, usize, usize) + Sync),
    pub stop: &'a AtomicBool,
    pub publish: &'a dyn Fn(&Path, &Path) -> std::io::Result<()>,
}

/// Plan again under the import lock, check it is the plan approved, then copy it. The plan
/// is made from the library as the ledger leaves it.
pub fn run(req: &crate::import_plan::Request, approval: &Approval, lib: &crate::import_plan::Library, applied: &Applied, read: &crate::import_plan::Reader, run: &Run) -> Result<Receipt, Refused> {
    let library = lib.file.clone().ok_or_else(|| Refused::Error(crate::msg!("import-name-no-library", "Naming while importing needs a library that is saved.").into()))?;
    let Some(_lock) = import_lock(&library).map_err(Refused::Error)? else { return Err(Refused::Busy) };
    // imports a crash stopped are finished first: their commits count. One that can't be
    // finished (files kept for the user) holds every import back: its copies and reserved
    // names are in the way, and nothing may be written over them
    let left = recover_locked(&library);
    if !left.kept.is_empty() {
        return Err(Refused::Unresolved(left.kept));
    }
    // asked again after a reply was lost: the import that request made, only when it is the
    // same import (the same approved plan); the id used for another one is refused
    if let Some(rid) = &approval.request_id
        && let Some(r) = receipt(&library, None, Some(rid))
    {
        if r.fingerprint == approval.fingerprint {
            return Ok(r);
        }
        return Err(Refused::Error(crate::msg!("import-request-reused", "The request id {id} was used for another import ({transaction}): use a new id for a new import.", id = rid.clone(), transaction = r.id.clone()).into()));
    }
    let lib = crate::import_plan::Library { profiles: profiles_now(&lib.profiles, applied, &library), ..lib.clone() };
    let plan = crate::import_plan::plan_reading(req, &lib, read, crate::import_plan::Samples::Fresh).map_err(Refused::Error)?;
    if plan.fingerprint() != approval.fingerprint {
        return Err(Refused::Stale(Box::new(plan)));
    }
    if plan.truncated {
        return Err(Refused::Error(crate::msg!("import-named-truncated", "The folder has more pictures than one import lists: choose a smaller folder.").into()));
    }
    let unconfirmed: Vec<u32> = plan.to_confirm().into_iter().filter(|p| !approval.confirmed.contains(p)).collect();
    if !unconfirmed.is_empty() {
        return Err(Refused::Confirm(unconfirmed));
    }
    if plan.conflicts() > 0 && !approval.accept_skips {
        return Err(Refused::Conflicts(plan.conflicts()));
    }
    if plan.totals.captures == 0 {
        return Err(Refused::Error(crate::msg!("import-nothing", "Nothing to copy.").into()));
    }
    let before: BTreeMap<u32, Option<Counter>> = plan.profiles.iter().map(|p| (p.id, p.before)).collect();
    // the cameras as the file had them when the library planned from was read: what another
    // program saved since then, also before the first copy, is noticed (`Watch`)
    let used: HashSet<u32> = plan.copied().filter_map(|g| g.profile).collect();
    let of = |list: Vec<crate::camera_numbers::Profile>| -> Vec<crate::camera_numbers::Profile> { list.into_iter().filter(|p| used.contains(&p.id)).collect() };
    let planned = of(lib.profiles);
    let baseline = match &lib.saved {
        Some(s) => of(profiles_now(&s.profiles, &s.applied, &library)),
        // not known: only the plan's own cameras are accepted
        None => planned.clone(),
    };
    Ok(execute(&plan, &library, approval.request_id.clone(), before, Cameras { planned, baseline }, run))
}

/// The cameras a plan numbers with: as planned, and as the library file had them then.
struct Cameras {
    planned: Vec<crate::camera_numbers::Profile>,
    baseline: Vec<crate::camera_numbers::Profile>,
}

/// What a staging file holds from the moment it is made until its identity is recorded: a file
/// at a reserved name with this text is the import's, stopped in between.
fn stage_mark(token: &str, group: usize, n: usize) -> String {
    format!("AlbumCraft import {token} {group} {n}\n")
}

/// A file at a reserved name holds just its mark.
fn is_marked(at: &Path, token: &str, group: usize, n: usize) -> bool {
    let mark = stage_mark(token, group, n);
    !token.is_empty() && std::fs::symlink_metadata(at).is_ok_and(|m| m.is_file() && m.len() == mark.len() as u64) && std::fs::read(at).is_ok_and(|b| b == mark.as_bytes())
}

/// The staging name of a file: hidden (scans pass over it), in the destination, named by the
/// import and the file's place in it.
fn staging_name(dest: &Path, id: &str, group: usize, n: usize) -> String {
    dest.join(format!(".albumcraft-import-{id}-{group}-{n}.part")).to_string_lossy().into_owned()
}

/// Check, once per import, that the destination can give a file its name without replacing
/// one: a hidden file made and renamed the way copies are.
fn probe(dest: &Path, id: &str, publish: &dyn Fn(&Path, &Path) -> std::io::Result<()>) -> Result<(), String> {
    let a = dest.join(format!(".albumcraft-import-{id}-probe.part"));
    let b = dest.join(format!(".albumcraft-import-{id}-probe2.part"));
    craft_atomic::write_new(&a, b"probe").map_err(|e| e.to_string())?;
    let made = Ident::of(&a);
    let sum = sha1_of(&a).map(|(s, _)| s).unwrap_or_default();
    let r = publish(&a, &b);
    // only the probe goes: a file that took either name meanwhile stays
    if let Some(made) = &made {
        for p in [&a, &b] {
            if owned(p, made, &sum) == Owned::Ours {
                let _ = std::fs::remove_file(p);
            }
        }
    }
    r.map_err(|e| crate::msg!("import-dest-unsafe", "Copies can't be named in {folder} without the risk of replacing a file ({error}): choose a folder on another disk.", folder = dest.display().to_string(), error = e.to_string()).to_string())
}

/// Why a capture stopped: the plan no longer holds (`diverged`), or copying failed.
struct GroupError {
    diverged: bool,
    text: String,
    /// What could not be taken back (the import then stays live for recovery).
    stuck: Vec<String>,
}

/// Copy a plan as one import (see the module's documentation). The caller holds the import
/// lock and checked the plan is the one approved.
fn execute(plan: &Plan, library: &Path, request_id: Option<String>, before: BTreeMap<u32, Option<Counter>>, cameras: Cameras, run: &Run) -> Receipt {
    let id = crate::rename_tx::new_id();
    let dest = PathBuf::from(&plan.destination);
    let mut receipt = Receipt {
        version: VERSION,
        id: id.clone(),
        library: library.to_string_lossy().into_owned(),
        request_id: request_id.clone(),
        fingerprint: plan.fingerprint(),
        source: plan.source.clone(),
        destination: plan.destination.clone(),
        started: now(),
        ..Default::default()
    };
    let fail = |mut r: Receipt, e: String| {
        r.status = Status::Failed;
        r.message = Some(e);
        r.finished = now();
        r
    };
    let live = live_dir(library).join(&id);
    if let Err(e) = std::fs::create_dir_all(&live) {
        return fail(receipt, e.to_string());
    }
    let lock = match lock_at(&live.join("lock"), false) {
        Ok(Some(l)) => l,
        Ok(None) => return fail(receipt, "the import's lock is held".into()),
        Err(e) => return fail(receipt, e),
    };
    // in the order they were taken (each camera's numbers in order), so a stop leaves the
    // counter where the captures committed take it
    let mut order: Vec<&crate::import_plan::Group> = plan.copied().collect();
    order.sort_by(|a, b| {
        let at = |g: &crate::import_plan::Group| (g.place.and_then(|c| c.taken), g.place.map(|c| (c.cycle, c.frame)));
        at(a).cmp(&at(b)).then_with(|| a.key.cmp(&b.key))
    });
    let groups: Vec<IntentGroup> = order
        .into_iter()
        .map(|g| IntentGroup {
            group: g.id,
            key: g.key.clone(),
            folder: g.folder.clone(),
            stem: g.stem.clone(),
            files: g
                .files
                .iter()
                .enumerate()
                .map(|(n, f)| IntentFile {
                    from: f.from.clone(),
                    to: f.to.clone(),
                    staging: staging_name(&dest, &id, g.id, n),
                    sidecar: f.role == crate::rename::Role::Sidecar,
                    len: f.len,
                    modified: f.modified,
                    id: format!("{:x}", f.id),
                    sample: format!("{:x}", f.sample),
                    changed: f.changed,
                })
                .collect(),
            profile: g.profile,
            place: g.place,
        })
        .collect();
    let intent = Intent {
        about: "AlbumCraft was importing these pictures. AlbumCraft finishes it when it opens this library again: committed pictures (c*.json) stay, the others are taken back.".into(),
        version: VERSION,
        id: id.clone(),
        library: receipt.library.clone(),
        request_id,
        fingerprint: receipt.fingerprint.clone(),
        source: plan.source.clone(),
        destination: plan.destination.clone(),
        destination_existed: plan.destination_exists,
        started: receipt.started,
        groups: groups.clone(),
        before: before.clone(),
        token: crate::rename_tx::new_id(),
    };
    if let Err(e) = write_json(&live.join("intent.json"), &intent) {
        let _ = std::fs::remove_dir_all(&live);
        return fail(receipt, e);
    }
    sync_dir(&live);
    crash_point();
    if !plan.destination_exists
        && let Err(e) = std::fs::create_dir(&dest)
    {
        drop(lock);
        let _ = std::fs::remove_dir_all(&live);
        return fail(receipt, crate::msg!("import-mkdir-fail", "The folder {path} could not be made: {error}", path = dest.display().to_string(), error = e.to_string()).into());
    }
    if let Err(e) = probe(&dest, &id, run.publish) {
        finish_empty(&intent, &dest);
        drop(lock);
        let _ = std::fs::remove_dir_all(&live);
        return fail(receipt, e);
    }
    let total = groups.len();
    let mut watch = Watch::new(cameras, &plan.destination);
    let mut status = Status::Complete;
    let mut message = None;
    // nothing is copied from a plan another program's save has overtaken
    let overtaken = match writer_lock(library) {
        Ok(_held) => watch.library_changed(library),
        Err(e) => Some(e),
    };
    if let Some(why) = overtaken {
        status = Status::Diverged;
        message = Some(why);
    }
    let mut stuck: Vec<String> = vec![];
    let skipped: HashMap<usize, &Reason> = plan.groups.iter().filter_map(|g| Some((g.id, g.skip.as_ref()?))).collect();
    let mut outcome: BTreeMap<usize, GroupOutcome> = plan
        .groups
        .iter()
        .map(|g| (g.id, GroupOutcome { group: g.id, key: g.key.clone(), outcome: if skipped.contains_key(&g.id) { "skipped".into() } else { "not_started".into() }, detail: skipped.get(&g.id).map(|r| r.text()) }))
        .collect();
    let copy: &[IntentGroup] = if message.is_none() { &groups } else { &[] };
    for (i, g) in copy.iter().enumerate() {
        if run.stop.load(Ordering::Relaxed) {
            status = Status::Stopped;
            break;
        }
        (run.progress)(Phase::Copying, i, total);
        match copy_group(g, &intent, library, &live, receipt.committed.len(), run, &mut watch) {
            Ok(c) => {
                if let Some(o) = outcome.get_mut(&g.group) {
                    o.outcome = "committed".into();
                }
                receipt.committed.push(c);
            }
            Err(e) => {
                if let Some(o) = outcome.get_mut(&g.group) {
                    o.outcome = if e.stuck.is_empty() { "taken_back".into() } else { "failed".into() };
                    o.detail = Some(e.text.clone());
                }
                status = if e.diverged { Status::Diverged } else { Status::Failed };
                message = Some(e.text);
                stuck = e.stuck;
                break;
            }
        }
    }
    (run.progress)(Phase::Committing, receipt.committed.len(), total);
    receipt.status = status;
    receipt.message = message;
    receipt.outcomes = outcome.into_values().collect();
    receipt.counters = counters(&before, &receipt.committed);
    receipt.finished = now();
    if !stuck.is_empty() {
        // left for recovery, which proves what is ours before removing anything
        receipt.attention = stuck;
        return receipt;
    }
    if receipt.committed.is_empty() {
        finish_empty(&intent, &dest);
    }
    if let Err(e) = write_json(&receipts_dir(library).join(format!("{id}.json")), &receipt) {
        receipt.attention.push(e);
        return receipt;
    }
    crash_point();
    drop(lock);
    let _ = std::fs::remove_dir_all(&live);
    crash_point();
    receipt
}

/// The counters each profile goes to with these commits (as `reconcile` moves them).
fn counters(before: &BTreeMap<u32, Option<Counter>>, committed: &[Commit]) -> Vec<CounterOutcome> {
    before
        .iter()
        .map(|(id, b)| {
            let mut profiles = vec![crate::camera_numbers::Profile { id: *id, counter: *b, ..Default::default() }];
            let places: Vec<((String, String), Counter)> = committed.iter().filter(|c| c.profile == Some(*id)).filter_map(|c| Some(((c.folder.clone(), c.stem.clone()), c.place?))).collect();
            if !places.is_empty() {
                crate::camera_numbers::advance_places(&mut profiles, *id, &places, "import");
            }
            CounterOutcome { profile: *id, before: *b, after: profiles[0].counter }
        })
        .collect()
}

/// A destination made by an import that copied nothing goes again (only when empty).
fn finish_empty(intent: &Intent, dest: &Path) {
    if !intent.destination_existed {
        let _ = std::fs::remove_dir(dest);
    }
}

/// The SHA-1 of a file's content, as hex, and its length.
fn sha1_of(path: &Path) -> std::io::Result<(String, u64)> {
    use sha1::Digest;
    let mut f = std::fs::File::open(path)?;
    let mut h = sha1::Sha1::new();
    let mut buf = vec![0u8; 1 << 20];
    let mut n = 0u64;
    loop {
        let k = f.read(&mut buf)?;
        if k == 0 {
            break;
        }
        h.update(&buf[..k]);
        n += k as u64;
    }
    Ok((h.finalize().iter().map(|b| format!("{b:02x}")).collect(), n))
}

/// What is at a path a record names, compared with the record.
#[derive(Debug, PartialEq)]
enum Owned {
    /// The file recorded, its content the content recorded: it may be removed.
    Ours,
    /// Nothing there.
    Gone,
    /// The file recorded, changed since (or its content can't be proven: no digest, a read
    /// failure): kept, and the user told.
    Changed,
    /// Another file.
    Other,
}

/// Whether `at` is the file `ident` and `sha1` record. The identity alone (size, date, file
/// number) is not proof: a file rewritten in place keeps its number, and its size and date can
/// be put back. The content is read and compared with the digest taken when it was made.
fn owned(at: &Path, ident: &Ident, sha1: &str) -> Owned {
    let Some(now) = Ident::of(at) else {
        return if std::fs::symlink_metadata(at).is_ok() { Owned::Other } else { Owned::Gone };
    };
    if !now.unchanged(ident) {
        // without file numbers (Windows) another file at the name and this one changed look
        // the same: taken as changed (kept and reported, never left unsaid)
        return if now.same_file(ident) || ident.ino == 0 { Owned::Changed } else { Owned::Other };
    }
    if sha1.is_empty() {
        return Owned::Changed;
    }
    match sha1_of(at) {
        Ok((sum, len)) if sum == sha1 && len == ident.len => Owned::Ours,
        _ => Owned::Changed,
    }
}

/// A file of the card as it is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SourceNow {
    len: u64,
    modified: i128,
    id: u128,
    changed: i128,
}

impl SourceNow {
    /// Still the file planned (what was not known then is not compared).
    fn is_planned(&self, f: &IntentFile) -> bool {
        let id = u128::from_str_radix(&f.id, 16).unwrap_or(0);
        self.len == f.len && self.modified == f.modified && (id == 0 || self.id == id) && (f.changed == 0 || self.changed == f.changed)
    }
}

/// The source as it is now, when it is a regular file.
fn source_now(path: &str) -> Option<SourceNow> {
    let m = std::fs::symlink_metadata(path).ok().filter(std::fs::Metadata::is_file)?;
    Some(SourceNow { len: m.len(), modified: crate::rename::nanos(m.modified()), id: crate::rename::file_id(&m), changed: change_time(&m) })
}

/// When anything about a file last changed, nanoseconds since 1970 (Unix; 0 elsewhere). Unlike
/// the date of the last change to its content, a program can't put it back.
pub(crate) fn change_time(m: &std::fs::Metadata) -> i128 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        m.ctime() as i128 * 1_000_000_000 + m.ctime_nsec() as i128
    }
    #[cfg(not(unix))]
    {
        let _ = m;
        0
    }
}

fn change_time_at(path: &Path) -> i128 {
    std::fs::symlink_metadata(path).map_or(0, |m| change_time(&m))
}

/// Whether a published copy is still the file that was checked. `at` is its change time
/// right after it got its name: when that and its identity are the same, nothing touched it
/// (no reading: this runs under the writer lock); else, or where there is no change time, its
/// content is read again.
fn still_ours(path: &Path, c: &Copied, at: i128) -> bool {
    if at != 0 && change_time_at(path) == at && Ident::of(path).is_some_and(|now| now.unchanged(&c.ident)) {
        return true;
    }
    owned(path, &c.ident, &c.sha1) == Owned::Ours
}

// ---------------------------------------------------------------------------------------------
// what other windows and programs change meanwhile

/// What another window or program may change in the library while an import copies: the
/// cameras' profiles it numbers with (a counter set by hand, a camera removed, a batch rename
/// numbering with it) and notes put on the names it is giving. Looked at before each commit,
/// under the writer lock; the library file is read again only when it changed since.
struct Watch {
    file: Option<Ident>,
    /// The profiles as the file had them when last read, moved on by the commits since.
    disk: Vec<crate::camera_numbers::Profile>,
    /// The profiles the plan numbered with, moved on by the import's commits.
    planned: Vec<crate::camera_numbers::Profile>,
    /// The names in the destination the library keeps notes for, folded.
    claims: HashSet<String>,
    dirs: HashSet<String>,
}

/// A profile as numbering sees it (its history is only a record).
fn numbering(profiles: &[crate::camera_numbers::Profile], id: u32) -> Option<crate::camera_numbers::Profile> {
    profiles.iter().find(|p| p.id == id).map(|p| crate::camera_numbers::Profile { history: vec![], ..p.clone() })
}

/// The library file as an import sees it: its identity, its profiles with the committed
/// imports applied, and the names in the destination it keeps notes for, folded.
type LibraryNow = (Option<Ident>, Vec<crate::camera_numbers::Profile>, HashSet<String>);

/// The library file now (the caller holds the writer lock).
fn library_now(library: &Path, dirs: &HashSet<String>) -> Result<LibraryNow, String> {
    let file = Ident::of(library);
    let bytes = match std::fs::read(library) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((None, vec![], HashSet::new())),
        Err(e) => return Err(e.to_string()),
    };
    let mut store: crate::library::Store = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    reconcile(&mut store, library);
    // the notes in the destination's folder, by name: its path may be spelled another way
    let claims = store.claims_in(dirs).iter().map(|c| crate::rename::fold(&crate::files::name_of(c))).collect();
    Ok((file, store.camera_profiles, claims))
}

impl Watch {
    fn new(cameras: Cameras, dest: &str) -> Watch {
        let mut dirs = HashSet::new();
        dirs.insert(dest.to_string());
        if let Ok((_, d)) = crate::import_plan::destination_of(dest) {
            dirs.insert(d.to_string_lossy().into_owned());
        }
        // no file read yet: the first look reads it and compares it with the baseline
        Watch { file: None, disk: cameras.baseline, planned: cameras.planned, claims: HashSet::new(), dirs }
    }

    /// The library file looked at again when it changed (the caller holds the writer lock): why
    /// the import must stop, if it must. A profile of the plan that is now neither as it was nor
    /// as the plan has it was changed by someone else (a save of this window's own newer
    /// profile is the plan's: no stop).
    fn library_changed(&mut self, library: &Path) -> Option<String> {
        let now = Ident::of(library);
        if now.is_some() && now == self.file {
            return None;
        }
        let (file, disk, claims) = match library_now(library, &self.dirs) {
            Ok(x) => x,
            Err(e) => return Some(crate::msg!("import-library-unreadable", "The library could not be read during the import ({error}): the pictures copied so far stay.", error = e).into()),
        };
        for p in &self.planned {
            let (was, is, planned) = (numbering(&self.disk, p.id), numbering(&disk, p.id), numbering(&self.planned, p.id));
            if is != was && is != planned {
                return Some(crate::msg!("import-profile-changed", "The camera {name} was changed in another window or program during the import: the pictures copied so far stay; preview again to import the rest.", name = p.name.clone()).into());
            }
        }
        (self.file, self.disk, self.claims) = (file, disk, claims);
        None
    }

    /// Before committing `g`, its copies under their names and the writer lock held: why the
    /// import must stop, if it must. `at`: each copy's change time (`still_ours`).
    fn check(&mut self, library: &Path, dest: &Path, g: &IntentGroup, copied: &[Copied], at: &[i128]) -> Option<String> {
        if let Some(why) = self.library_changed(library) {
            return Some(why);
        }
        if let Some(f) = g.files.iter().find(|f| self.claims.contains(&crate::rename::fold(&crate::files::name_of(&f.to)))) {
            return Some(crate::msg!("import-name-claimed", "{name} got notes in the library during the import: preview again to import the rest.", name = crate::files::name_of(&f.to)).into());
        }
        match self.arrived(dest, g, copied) {
            Ok(None) => {}
            Ok(Some(name)) => return Some(crate::msg!("import-name-appeared", "{name} appeared in the folder since the preview.", name = name).into()),
            Err(e) => return Some(crate::msg!("import-dest-unreadable", "The folder {folder} can't be read: {error}", folder = dest.display().to_string(), error = e.to_string()).into()),
        }
        let gone = copied.iter().zip(at).find(|(c, at)| !still_ours(Path::new(&c.to), c, **at))?.0;
        Some(crate::msg!("import-copy-changed", "{name} was changed, replaced or removed in the folder while it was being imported: what is there now stays.", name = crate::files::name_of(&gone.to)).into())
    }

    /// A file in the destination, not one of this capture's copies, that would share a name, a
    /// stack or an XMP sidecar with it (`import_plan::Taken`, the planner's rules).
    ///
    /// The folder is listed for every capture, however large: a name can be spelled in more ways
    /// (`.PnG`, `.Xmp`) than could be asked for one by one, and a folder's own date is too
    /// coarse to tell that nothing came.
    fn arrived(&self, dest: &Path, g: &IntentGroup, copied: &[Copied]) -> std::io::Result<Option<String>> {
        let taken = crate::import_plan::Taken::of(g.files.iter().map(|f| (crate::files::name_of(&f.to), f.sidecar)));
        let own: HashSet<String> = g.files.iter().map(|f| crate::files::name_of(&f.to)).collect();
        // one of the copies, its name spelled another way by the disk
        // (without file numbers, by its content, size and date)
        let ours = |name: &str| own.contains(name) || Ident::of(&dest.join(name)).is_some_and(|i| copied.iter().any(|c| i.same_file(&c.ident) || (i.ino == 0 && i.unchanged(&c.ident))));
        for e in std::fs::read_dir(dest)? {
            let name = e?.file_name();
            let name = name.to_string_lossy();
            if taken.by(&name) && !ours(&name) {
                return Ok(Some(name.into_owned()));
            }
        }
        Ok(None)
    }

    /// A capture committed: its counter moves on as `reconcile` moves it.
    fn committed(&mut self, c: &Commit) {
        if let (Some(id), Some(place)) = (c.profile, c.place) {
            let places = [((c.folder.clone(), c.stem.clone()), place)];
            crate::camera_numbers::advance_places(&mut self.disk, id, &places, "import");
            crate::camera_numbers::advance_places(&mut self.planned, id, &places, "import");
        }
    }
}

/// Copy, check, publish and commit one capture; on any failure take back what it made.
fn copy_group(g: &IntentGroup, intent: &Intent, library: &Path, live: &Path, seq: usize, run: &Run, watch: &mut Watch) -> Result<Commit, GroupError> {
    let dest = Path::new(&intent.destination);
    let evidence = live.join(format!("s{}.json", g.group));
    let mut staged: Vec<StagedFile> = vec![];
    let mut copied: Vec<Copied> = vec![];
    // take back what this capture made: only files still as recorded; the others are reported
    let take_back = |staged: &[StagedFile], published: usize, e: String, diverged: bool| -> GroupError {
        let mut stuck = vec![];
        for (i, s) in staged.iter().enumerate() {
            let Some(ident) = &s.ident else {
                // not finished: removed when it is the file made here
                if s.made.is_some_and(|m| m.is_at(Path::new(&s.staging))) && std::fs::remove_file(&s.staging).is_err() {
                    stuck.push(s.staging.clone());
                }
                continue;
            };
            let at = if i < published { &s.to } else { &s.staging };
            // removed only when proven the copy made (identity and content); anything else
            // stays, and the import stays live for recovery to report
            match owned(Path::new(at), ident, &s.sha1) {
                Owned::Ours => {
                    if std::fs::remove_file(at).is_err() {
                        stuck.push(at.clone());
                    }
                }
                Owned::Gone => {}
                Owned::Other if i < published => {}
                Owned::Changed | Owned::Other => stuck.push(at.clone()),
            }
        }
        sync_dir(dest);
        if stuck.is_empty() {
            let _ = std::fs::remove_file(&evidence);
        }
        GroupError { diverged, text: e, stuck }
    };
    let changed = |f: &IntentFile| crate::msg!("import-source-changed", "{name} changed on the card since the preview.", name = crate::files::name_of(&f.from)).to_string();
    let failed = |f: &IntentFile, e: std::io::Error| crate::msg!("import-copy-failed", "{name} could not be copied: {error}", name = crate::files::name_of(&f.from), error = e.to_string()).to_string();
    // the capture's staging files, made (never over a file) before anything is copied, and
    // recorded with their identity: that, not what they hold, is how recovery knows them. Until
    // the record is written each holds the import's mark (one record for the capture, not one
    // per file: each is a file and a folder flushed)
    staged.extend(g.files.iter().map(|f| StagedFile { staging: f.staging.clone(), to: f.to.clone(), ..Default::default() }));
    let mut open: Vec<std::fs::File> = vec![];
    for (i, f) in g.files.iter().enumerate() {
        let made = std::fs::OpenOptions::new().write(true).create_new(true).open(&f.staging).and_then(|mut out| {
            staged[i].made = Some(Made::of(&out)?);
            out.write_all(stage_mark(&intent.token, g.group, i).as_bytes())?;
            Ok(out)
        });
        match made {
            Ok(out) => open.push(out),
            Err(e) => {
                drop(open);
                return Err(take_back(&staged, 0, failed(f, e), false));
            }
        }
    }
    crash_point();
    if let Err(e) = write_json(&evidence, &staged) {
        drop(open);
        return Err(take_back(&staged, 0, e, false));
    }
    crash_point();
    let mut open = open.into_iter();
    // each copy's change time as it was checked
    let mut checked: Vec<i128> = vec![];
    for (i, f) in g.files.iter().enumerate() {
        let Some(mut out) = open.next() else { break };
        // the card's file is still the one previewed
        let before = match source_now(&f.from) {
            Some(now) if now.is_planned(f) => now,
            Some(_) => {
                drop((out, open));
                return Err(take_back(&staged, 0, changed(f), true));
            }
            None => {
                drop((out, open));
                return Err(take_back(&staged, 0, crate::msg!("import-source-gone", "{name} can't be read any more.", name = crate::files::name_of(&f.from)).into(), true));
            }
        };
        let mut src_sha = String::new();
        let mut read = 0u64;
        let made = (|| {
            use sha1::Digest;
            use std::io::Seek;
            out.set_len(0)?;
            out.rewind()?;
            let mut src = std::fs::File::open(&f.from)?;
            let mut h = sha1::Sha1::new();
            let mut buf = vec![0u8; 1 << 20];
            loop {
                let k = src.read(&mut buf)?;
                if k == 0 {
                    break;
                }
                h.update(&buf[..k]);
                out.write_all(&buf[..k])?;
                read += k as u64;
            }
            src_sha = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
            if let Ok(t) = src.metadata().and_then(|m| m.modified()) {
                let _ = out.set_modified(t);
            }
            out.sync_all()
        })();
        drop(out);
        if let Err(e) = made {
            drop(open);
            return Err(take_back(&staged, 0, failed(f, e), false));
        }
        if !staged[i].made.is_some_and(|m| m.is_at(Path::new(&f.staging))) {
            // another file took the staging name while it was written
            drop(open);
            return Err(take_back(&staged, 0, crate::msg!("import-copy-changed", "{name} was changed, replaced or removed in the folder while it was being imported: what is there now stays.", name = crate::files::name_of(&f.staging)).into(), true));
        }
        // what was made, and what it holds (the bytes written): from here on it can be
        // proven ours, in this process; recovery has only the record written below
        staged[i].ident = Ident::of(Path::new(&f.staging));
        staged[i].sha1 = src_sha.clone();
        crash_point();
        // the bytes copied are the content approved (a file replaced in place since the
        // preview keeps its size, date and number)
        let approved = u128::from_str_radix(&f.sample, 16).unwrap_or(0);
        if approved == 0 || crate::rename_tx::fingerprint(Path::new(&f.staging), read) != Some(approved) {
            return Err(take_back(&staged, 0, changed(f), true));
        }
        // the card's file did not change while it was read, and the copy is what was read
        if source_now(&f.from) != Some(before) || read != before.len {
            return Err(take_back(&staged, 0, changed(f), true));
        }
        checked.push(change_time_at(Path::new(&f.staging)));
        match sha1_of(Path::new(&f.staging)) {
            Ok((sum, len)) if sum == src_sha && len == read => {}
            Ok(_) => return Err(take_back(&staged, 0, crate::msg!("import-verify-failed", "The copy of {name} is not the same as the original: the disk may be failing.", name = crate::files::name_of(&f.from)).into(), false)),
            Err(e) => return Err(take_back(&staged, 0, e.to_string(), false)),
        }
        let sample = crate::rename_tx::fingerprint(Path::new(&f.staging), read).map(|s| format!("{s:x}")).unwrap_or_default();
        copied.push(Copied { from: f.from.clone(), to: f.to.clone(), len: read, sha1: src_sha.clone(), sample, ident: staged[i].ident.unwrap_or_default(), sidecar: f.sidecar });
    }
    // every copy with its identity and checksum, before any takes its name: recovery takes
    // back only files proven to be these
    if let Err(e) = write_json(&evidence, &staged) {
        return Err(take_back(&staged, 0, e, false));
    }
    crash_point();
    // every file under its name, never over another file
    let mut at: Vec<i128> = vec![];
    for (i, s) in staged.iter().enumerate() {
        let untouched = change_time_at(Path::new(&s.staging)) == checked[i];
        if let Err(e) = (run.publish)(Path::new(&s.staging), Path::new(&s.to)) {
            let diverged = e.kind() == std::io::ErrorKind::AlreadyExists;
            let text = if diverged {
                crate::msg!("import-name-appeared", "{name} appeared in the folder since the preview.", name = crate::files::name_of(&s.to)).into()
            } else {
                crate::msg!("import-publish-failed", "{name} could not be given its name: {error}", name = crate::files::name_of(&s.to), error = e.to_string()).into()
            };
            return Err(take_back(&staged, i, text, diverged));
        }
        // its new name changed the time; 0: touched before that, so its content is read again
        at.push(if untouched { change_time_at(Path::new(&s.to)) } else { 0 });
        crash_point();
    }
    sync_dir(dest);
    // the commit: from here on the capture is imported
    let commit = Commit {
        seq,
        group: g.group,
        key: g.key.clone(),
        folder: g.folder.clone(),
        stem: g.stem.clone(),
        files: copied,
        profile: g.profile,
        place: g.place,
        root: (seq == 0).then(|| dest.to_string_lossy().into_owned()),
        at: now(),
    };
    // Err((true, why)): something changed under the import; Err((false, error)): not written
    let written = (|| {
        let _held = writer_lock(library).map_err(|e| (false, e))?;
        // nothing another window or program changed since the plan stands in its way, and the
        // copies are there as they were checked
        if let Some(why) = watch.check(library, dest, g, &commit.files, &at) {
            return Err((true, why));
        }
        let bytes = serde_json::to_vec_pretty(&commit).map_err(|e| (false, e.to_string()))?;
        craft_atomic::write_new(&live.join(format!("c{seq}.json")), &bytes).map_err(|e| (false, e.to_string()))?;
        sync_dir(live);
        Ok::<(), (bool, String)>(())
    })();
    match written {
        Ok(()) => {}
        Err((true, why)) => return Err(take_back(&staged, staged.len(), why, true)),
        Err((false, e)) => return Err(take_back(&staged, staged.len(), crate::msg!("import-commit-failed", "The import could not be recorded ({error}): the picture was taken back.", error = e).into(), false)),
    }
    watch.committed(&commit);
    bump();
    crash_point();
    let _ = std::fs::remove_file(&evidence);
    Ok(commit)
}

// ---------------------------------------------------------------------------------------------
// recovery

/// What `recover` did.
#[derive(Clone, Debug, Default)]
pub struct Recovered {
    pub finished: usize,
    /// Files removed: copies of captures that were not committed.
    pub taken_back: Vec<String>,
    /// What needs the user: one text each; the import stays live.
    pub kept: Vec<String>,
}

/// Finish the imports of `library` a crash stopped (see the module's documentation). Does
/// nothing while another import or recovery runs.
pub fn recover(library: &Path) -> Recovered {
    if !pending(library) {
        return Recovered::default();
    }
    match import_lock(library) {
        Ok(Some(_lock)) => recover_locked(library),
        _ => Recovered::default(),
    }
}

fn recover_locked(library: &Path) -> Recovered {
    let mut out = Recovered::default();
    let Ok(rd) = std::fs::read_dir(live_dir(library)) else { return out };
    let mut dirs: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    for d in dirs {
        let Ok(Some(lock)) = lock_at(&d.join("lock"), false) else { continue };
        let Some(intent) = read_json::<Intent>(&d.join("intent.json")) else {
            out.kept.push(crate::msg!("import-recover-unreadable", "The record of an import in {path} can't be read: look at it before removing it.", path = d.display().to_string()).into());
            continue;
        };
        if !same_library(&intent.library, library) || intent.version > VERSION {
            continue;
        }
        match recover_one(&d, &intent, library) {
            Ok(taken) => {
                out.taken_back.extend(taken);
                drop(lock);
                let _ = std::fs::remove_dir_all(&d);
                out.finished += 1;
                bump();
            }
            Err(kept) => out.kept.extend(kept),
        }
    }
    out
}

/// A capture's evidence: None when there is none (then at most its staging files were made,
/// with nothing copied into them: `stage_mark`), an error when it is there but can't be read or makes no sense.
fn read_evidence(path: &Path, g: &IntentGroup) -> Result<Option<Vec<StagedFile>>, String> {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(crate::msg!("import-recover-evidence", "The record {path} of an import can't be read ({error}): its copies are kept.", path = path.display().to_string(), error = e.to_string()).into()),
    };
    let staged: Vec<StagedFile> = serde_json::from_slice(&bytes).map_err(|e| crate::msg!("import-recover-evidence", "The record {path} of an import can't be read ({error}): its copies are kept.", path = path.display().to_string(), error = e.to_string()).to_string())?;
    let unusable = |why: &str| -> Result<Option<Vec<StagedFile>>, String> { Err(crate::msg!("import-recover-evidence", "The record {path} of an import can't be read ({error}): its copies are kept.", path = path.display().to_string(), error = why.to_string()).into()) };
    // each entry one of the capture's files, as the intent planned it
    let planned: HashMap<&str, &str> = g.files.iter().map(|f| (f.staging.as_str(), f.to.as_str())).collect();
    if staged.iter().any(|s| planned.get(s.staging.as_str()) != Some(&s.to.as_str())) {
        return unusable("files the import did not plan");
    }
    // every file once: it is always written whole, so anything less proves nothing about the rest
    let entries: HashSet<&str> = staged.iter().map(|s| s.staging.as_str()).collect();
    if staged.len() != g.files.len() || entries.len() != planned.len() {
        return unusable("not every file of the capture, once each");
    }
    // written when the files were made, then again when all of them were copied
    let copied = staged.iter().filter(|s| s.ident.is_some()).count();
    if (copied != 0 && copied != staged.len()) || staged.iter().any(|s| if s.ident.is_some() { s.sha1.is_empty() } else { s.made.is_none() }) {
        return unusable("incomplete");
    }
    Ok(Some(staged))
}

/// One stopped import: committed captures stay, the others are taken back where proven ours.
/// Anything not proven is kept and reported, and the import stays pending.
fn recover_one(live: &Path, intent: &Intent, library: &Path) -> Result<Vec<String>, Vec<String>> {
    let receipt_path = receipts_dir(library).join(format!("{}.json", intent.id));
    let commits = live_commits(live).map_err(|e| vec![e])?;
    let committed: HashSet<usize> = commits.iter().map(|c| c.group).collect();
    // one after another, each capture once: with one missing, a capture that was imported would
    // be taken for one that was not
    if let Some(n) = commits.iter().enumerate().position(|(n, c)| c.seq != n) {
        return Err(vec![crate::msg!("import-commit-unreadable", "The record {path} can't be read: look at it before removing it.", path = live.join(format!("c{n}.json")).display().to_string()).into()]);
    }
    let mut taken = vec![];
    let mut kept: Vec<String> = vec![];
    let dest = Path::new(&intent.destination);
    let changed = |path: &str| -> String { crate::msg!("import-recover-changed", "{path} changed since AlbumCraft made it: look at it before removing it.", path = path.to_string()).into() };
    let unproven = |path: &str| -> String { crate::msg!("import-recover-unproven", "{path} is at a name an import reserved, but AlbumCraft did not make it: look at it before removing it.", path = path.to_string()).into() };
    for g in &intent.groups {
        let done = committed.contains(&g.group);
        let staged = match read_evidence(&live.join(format!("s{}.json", g.group)), g) {
            Ok(s) => s.unwrap_or_default(),
            Err(e) => {
                kept.push(e);
                continue;
            }
        };
        let recorded: HashSet<&str> = staged.iter().map(|s| s.staging.as_str()).collect();
        for s in &staged {
            match &s.ident {
                Some(ident) => {
                    // committed: the copy stays, a second name of it (a link fallback) goes;
                    // not committed: the copy goes too, wherever it got to
                    let places: &[&String] = if done { &[&s.staging] } else { &[&s.staging, &s.to] };
                    for at in places {
                        match owned(Path::new(at.as_str()), ident, &s.sha1) {
                            Owned::Ours => {
                                if std::fs::remove_file(at.as_str()).is_ok() {
                                    taken.push((*at).clone());
                                } else {
                                    kept.push(changed(at));
                                }
                            }
                            Owned::Gone => {}
                            // another file under the final name: someone else's, left as it is
                            Owned::Other if *at == &s.to => {}
                            Owned::Other => kept.push(unproven(at)),
                            Owned::Changed => kept.push(changed(at)),
                        }
                    }
                }
                // being copied when AlbumCraft stopped: removed only when it is the file made
                // here (its identity, recorded before anything was copied), never for what it
                // holds: a copy of the card's file may be anyone's
                None => {
                    let at = Path::new(&s.staging);
                    // already under its final name, which no such record allows: not taken for
                    // nothing copied
                    if !done && s.made.is_some_and(|m| m.is_at(Path::new(&s.to))) {
                        kept.push(unproven(&s.to));
                        continue;
                    }
                    if std::fs::symlink_metadata(at).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
                        continue;
                    }
                    if s.made.is_some_and(|m| m.is_at(at)) && std::fs::remove_file(at).is_ok() {
                        taken.push(s.staging.clone());
                    } else {
                        kept.push(unproven(&s.staging));
                    }
                }
            }
        }
        // a file at a staging name with no record: the import's when it holds its mark (stopped
        // between making it and recording it), else someone else's
        for (n, f) in g.files.iter().enumerate().filter(|(_, f)| !recorded.contains(f.staging.as_str())) {
            let at = Path::new(&f.staging);
            if std::fs::symlink_metadata(at).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
                continue;
            }
            if is_marked(at, &intent.token, g.group, n) && std::fs::remove_file(at).is_ok() {
                taken.push(f.staging.clone());
            } else {
                kept.push(unproven(&f.staging));
            }
        }
    }
    sync_dir(dest);
    if !kept.is_empty() {
        return Err(kept);
    }
    if commits.is_empty() && !intent.destination_existed {
        let _ = std::fs::remove_dir(dest);
    }
    if !receipt_path.exists() {
        let mut receipt = Receipt {
            version: VERSION,
            id: intent.id.clone(),
            library: intent.library.clone(),
            request_id: intent.request_id.clone(),
            fingerprint: intent.fingerprint.clone(),
            source: intent.source.clone(),
            destination: intent.destination.clone(),
            started: intent.started,
            finished: now(),
            status: Status::Recovered,
            message: Some(crate::msg!("import-recovered", "AlbumCraft stopped during this import; it was finished when the library was opened again.").into()),
            counters: counters(&intent.before, &commits),
            ..Default::default()
        };
        receipt.outcomes = intent
            .groups
            .iter()
            .map(|g| GroupOutcome { group: g.group, key: g.key.clone(), outcome: if committed.contains(&g.group) { "committed".into() } else { "taken_back".into() }, detail: None })
            .collect();
        receipt.committed = commits;
        write_json(&receipt_path, &receipt).map_err(|e| vec![e])?;
    }
    Ok(taken)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::import_plan::{Library, Mode, Naming, Reader, Request};

    pub(crate) fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("albumcraft-import-tx-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    pub(crate) fn dzz(counter: Option<Counter>) -> crate::camera_numbers::Profile {
        crate::camera_numbers::Profile {
            id: 7,
            name: "Z".into(),
            model: "Z 8".into(),
            patterns: vec!["DSC_####".into()],
            prefix: "DZZ30".into(),
            cycle_digits: 1,
            first_cycle: 1,
            counter,
            ..Default::default()
        }
    }

    /// A card with three pictures of a Z 8 around its counter's end, and a library at 1/9997.
    pub(crate) fn card(dir: &Path) -> (PathBuf, PathBuf) {
        let card = dir.join("card/DCIM/100ND850");
        std::fs::create_dir_all(&card).unwrap();
        crate::camera_numbers::write_test_jpeg(&card.join("DSC_9998.JPG"), "Z 8", "", "2024:05:01 10:00:00");
        crate::camera_numbers::write_test_jpeg(&card.join("DSC_9999.JPG"), "Z 8", "", "2024:05:01 10:00:01");
        crate::camera_numbers::write_test_jpeg(&card.join("DSC_0001.JPG"), "Z 8", "", "2024:05:01 10:00:02");
        std::fs::write(card.join("DSC_0001.JPG.xmp"), b"<x/>").unwrap();
        let library = dir.join("library.json");
        let store = crate::library::Store { camera_profiles: vec![dzz(Some(Counter { cycle: 1, frame: 9997, taken: Some(0) }))], ..Default::default() };
        let mut s = store;
        s.save_to(&library).unwrap();
        (dir.join("card"), library)
    }

    pub(crate) fn request(card: &Path, dest: &Path) -> Request {
        Request {
            source: card.to_string_lossy().into(),
            destination: dest.to_string_lossy().into(),
            naming: Naming { mode: Mode::Camera, profile: Some(7), lowercase_extension: true, ..Default::default() },
            ..Default::default()
        }
    }

    pub(crate) fn lib_of(store: &crate::library::Store, library: &Path, dest: &Path) -> Library {
        Library::of(store, Some(library.to_path_buf()), Default::default(), &dest.to_string_lossy())
    }

    pub(crate) fn preview(req: &Request, lib: &Library) -> Plan {
        let stop = AtomicBool::new(false);
        crate::import_plan::plan(req, lib, &Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop }).unwrap()
    }

    pub(crate) fn import_with(library: &Path, req: &Request, approval: &Approval, publish: &dyn Fn(&Path, &Path) -> std::io::Result<()>) -> Result<Receipt, Refused> {
        let store = match crate::library::Store::load_from(library) {
            crate::library::Loaded::Store(s) => *s,
            _ => crate::library::Store::default(),
        };
        let lib = lib_of(&store, library, Path::new(&req.destination));
        let stop = AtomicBool::new(false);
        let reader = Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
        run(req, approval, &lib, &store.imports, &reader, &Run { progress: &|_, _, _| {}, stop: &stop, publish })
    }

    /// `dir` is a library folder (kept canonical: `/private/var` on macOS, `\\?\` on Windows).
    pub(crate) fn has_root(roots: &[String], dir: &Path) -> bool {
        let canonical = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        roots.iter().any(|r| Path::new(r) == dir || Path::new(r) == canonical)
    }

    pub(crate) fn open(library: &Path) -> crate::library::Store {
        crate::commands::Headless::open(library.to_path_buf()).unwrap().store
    }

    fn listing(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect()).unwrap_or_default();
        v.sort();
        v
    }

    pub(crate) fn approve(p: &Plan) -> Approval {
        Approval { fingerprint: p.fingerprint(), confirmed: p.to_confirm(), accept_skips: false, request_id: None }
    }

    /// The whole import: the copies under their names with their sidecar, byte for byte, the
    /// card untouched, the counter at 2/0001 and the destination a library folder, after the
    /// library is opened again (twice); the same card again copies nothing.
    #[test]
    fn named_import_end_to_end() {
        let d = temp("e2e");
        let (card, library) = card(&d);
        let dest = d.join("Photos/Trip");
        std::fs::create_dir_all(d.join("Photos")).unwrap();
        let before_card: Vec<(String, Vec<u8>)> = listing(&card.join("DCIM/100ND850")).into_iter().map(|n| (n.clone(), std::fs::read(card.join("DCIM/100ND850").join(&n)).unwrap())).collect();
        let req = request(&card, &dest);
        let store = open(&library);
        let p = preview(&req, &lib_of(&store, &library, &dest));
        assert_eq!(p.totals.captures, 3);
        let r = import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)).unwrap();
        assert_eq!(r.status, Status::Complete, "{:?}", r.message);
        assert_eq!(listing(&dest), vec!["DZZ3019998.jpg", "DZZ3019999.jpg", "DZZ3020001.jpg", "DZZ3020001.jpg.xmp"]);
        assert_eq!(std::fs::read(dest.join("DZZ3020001.jpg")).unwrap(), std::fs::read(card.join("DCIM/100ND850/DSC_0001.JPG")).unwrap());
        for (n, bytes) in &before_card {
            assert_eq!(&std::fs::read(card.join("DCIM/100ND850").join(n)).unwrap(), bytes, "the card is unchanged");
        }
        assert_eq!(listing(&card.join("DCIM/100ND850")).len(), 4, "nothing written on the card");
        for _ in 0..2 {
            let s = open(&library);
            assert_eq!(s.camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some((2, 1)));
            assert!(has_root(&s.roots, &dest), "{:?}", s.roots);
            assert_eq!(s.camera_profiles[0].history.iter().filter(|h| h.how == "import").count(), 1);
        }
        assert!(!pending(&library));
        assert_eq!(receipts(&library, 10).len(), 1);
        // again: everything was imported already
        let s = open(&library);
        let p2 = preview(&req, &lib_of(&s, &library, &dest));
        assert_eq!(p2.totals.captures, 0);
        assert!(p2.groups.iter().all(|g| matches!(g.skip, Some(Reason::Imported { .. }))), "{:?}", p2.groups.iter().map(|g| &g.skip).collect::<Vec<_>>());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A stale approval is refused (a file changed on the card since the preview, same size,
    /// same date); a name taken in the destination after the preview stops the import with
    /// the captures before it committed, the counter where those leave it.
    #[test]
    fn stale_approval_and_a_name_taken_meanwhile() {
        let d = temp("stale");
        let (card, library) = card(&d);
        let dest = d.join("out");
        let req = request(&card, &dest);
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        // the counter moved by hand meanwhile
        let mut s = open(&library);
        crate::camera_numbers::set_counter(&mut s.camera_profiles, 7, Some(Counter { cycle: 1, frame: 9990, taken: None }), "set");
        s.save_to(&library).unwrap();
        assert!(matches!(import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)), Err(Refused::Stale(_))));
        let s = open(&library);
        let p = preview(&req, &lib_of(&s, &library, &dest));
        // the third name is taken just before it is published
        let publish = |a: &Path, b: &Path| {
            if b.file_name().is_some_and(|n| n == "DZZ3020001.jpg") {
                std::fs::write(b, b"someone else's").unwrap();
            }
            crate::rename::rename_no_replace(a, b)
        };
        let r = import_with(&library, &req, &approve(&p), &publish).unwrap();
        assert_eq!(r.status, Status::Diverged);
        assert_eq!(r.committed.len(), 2);
        assert_eq!(listing(&dest), vec!["DZZ3019998.jpg", "DZZ3019999.jpg", "DZZ3020001.jpg"]);
        assert_eq!(std::fs::read(dest.join("DZZ3020001.jpg")).unwrap(), b"someone else's");
        let s = open(&library);
        assert_eq!(s.camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some((1, 9999)));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A save made from a library loaded before the import can't take the counter back: the
    /// writer applies the ledger's commits first.
    #[test]
    fn a_late_save_keeps_the_import() {
        let d = temp("late");
        let (card, library) = card(&d);
        let dest = d.join("out");
        let stale = open(&library);
        let req = request(&card, &dest);
        let p = preview(&req, &lib_of(&stale, &library, &dest));
        import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)).unwrap();
        let mut stale = stale;
        stale.meta.entry("/x.jpg".into()).or_default().caption = "unrelated".into();
        stale.save_to(&library).unwrap();
        let s = open(&library);
        assert_eq!(s.camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some((2, 1)));
        assert_eq!(s.meta.get("/x.jpg").map(|m| m.caption.as_str()), Some("unrelated"));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The child of `an_import_stopped_at_any_step`: imports and is stopped at a step.
    #[test]
    #[ignore]
    fn import_crash_child() {
        let (Ok(dir), Ok(at)) = (std::env::var("ALBUMCRAFT_IMPORT_CRASH_DIR"), std::env::var("ALBUMCRAFT_CRASH_AT")) else { return };
        let dir = PathBuf::from(dir);
        let library = dir.join("library.json");
        let dest = dir.join("out");
        let req = request(&dir.join("card"), &dest);
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        crate::rename::crash::AT.store(at.parse().unwrap(), std::sync::atomic::Ordering::SeqCst);
        let r = import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)).unwrap();
        assert_eq!(r.status, Status::Complete);
    }

    /// Stopped (the process ends) at each step of an import: once the library is opened again,
    /// each capture is either committed (copied, counted, the folder in the library) or not
    /// there at all, nothing staged is left, and the import is finished with a receipt.
    #[test]
    fn an_import_stopped_at_any_step() {
        let Ok(exe) = std::env::current_exe() else { return };
        let mut stops = 0;
        let mut finished = false;
        for at in 1..60 {
            let dir = temp(&format!("crash-{at}"));
            let (card, library) = card(&dir);
            let card_files = listing(&card.join("DCIM/100ND850"));
            let out = std::process::Command::new(&exe)
                .args(["--exact", "import_tx::tests::import_crash_child", "--ignored", "--test-threads=1", "--quiet"])
                .env("ALBUMCRAFT_IMPORT_CRASH_DIR", &dir)
                .env("ALBUMCRAFT_CRASH_AT", at.to_string())
                .output()
                .unwrap();
            match out.status.code() {
                Some(86) => stops += 1,
                Some(0) => finished = true,
                other => panic!("step {at}: the child failed ({other:?}): {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)),
            }
            for _ in 0..2 {
                let s = open(&library);
                let r = receipts(&library, 10);
                let committed: Vec<&Commit> = r.iter().flat_map(|r| &r.committed).collect();
                let names = listing(&dir.join("out"));
                assert!(names.iter().all(|n| !n.starts_with('.')), "step {at}: nothing staged is left: {names:?}");
                let want: Vec<String> = {
                    let mut v: Vec<String> = committed.iter().flat_map(|c| c.files.iter().map(|f| crate::files::name_of(&f.to))).collect();
                    v.sort();
                    v
                };
                assert_eq!(names, want, "step {at}: only committed captures are there");
                let frame = match committed.len() {
                    0 => (1, 9997),
                    1 => (1, 9998),
                    2 => (1, 9999),
                    _ => (2, 1),
                };
                assert_eq!(s.camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some(frame), "step {at}");
                assert_eq!(has_root(&s.roots, &dir.join("out")), !committed.is_empty(), "step {at}: the folder joins with the first commit");
                assert!(!pending(&library), "step {at}: recovered");
                assert!(s.camera_profiles[0].history.iter().filter(|h| h.how == "import").count() <= 1, "step {at}: one advance");
                assert_eq!(listing(&card.join("DCIM/100ND850")), card_files, "step {at}: the card is unchanged");
            }
            let _ = std::fs::remove_dir_all(&dir);
            if finished {
                break;
            }
        }
        assert!(finished, "the import ends");
        // the intent; per capture: its staging files made, recorded, then each copy made, its
        // copies verified, each file's name, the commit (3 captures, 4 files); the receipt; the
        // record retired
        assert_eq!(stops, 1 + 3 * 3 + 4 + 4 + 3 + 2, "{stops} steps");
    }

    /// A child import of `card` stopped at step `at` (see `an_import_stopped_at_any_step`;
    /// the first capture, one file: 2 its staging file made, 3 recorded, 4 the copy made,
    /// 5 verified, 6 named, 7 committed). Returns (folder, card, library, the live record's folder).
    fn stopped_at(name: &str, at: u32) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
        let exe = std::env::current_exe().unwrap();
        let dir = temp(name);
        let (card, library) = card(&dir);
        let out = std::process::Command::new(&exe)
            .args(["--exact", "import_tx::tests::import_crash_child", "--ignored", "--test-threads=1", "--quiet"])
            .env("ALBUMCRAFT_IMPORT_CRASH_DIR", &dir)
            .env("ALBUMCRAFT_CRASH_AT", at.to_string())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(86), "{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
        let live = std::fs::read_dir(live_dir(&library)).unwrap().flatten().map(|e| e.path()).next().unwrap();
        (dir, card, library, live)
    }

    fn intent_of(live: &Path) -> Intent {
        read_json(&live.join("intent.json")).unwrap()
    }

    /// Bytes changed in place in a file, its size and date put back (its number kept).
    fn rewrite_in_place(path: &Path) {
        use std::io::{Seek, SeekFrom, Write};
        let modified = std::fs::metadata(path).unwrap().modified().unwrap();
        let len = std::fs::metadata(path).unwrap().len();
        let mut f = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        // in the picture data before the end marker: the EXIF (date, camera) stays as it was,
        // so only the content tells the files apart
        f.seek(SeekFrom::Start(len - 12)).unwrap();
        f.write_all(b"0123456789").unwrap();
        f.set_modified(modified).unwrap();
        drop(f);
        assert_eq!(std::fs::metadata(path).unwrap().len(), len);
    }

    /// Astra 1: a copy named but not committed, then changed in place (same number, size and
    /// date): recovery keeps it and the record, says so, and no import starts meanwhile.
    #[test]
    fn recovery_keeps_a_copy_changed_since() {
        let (dir, card, library, live) = stopped_at("changed-copy", 6);
        let copy = dir.join("out/DZZ3019998.jpg");
        assert!(copy.exists());
        rewrite_in_place(&copy);
        let want = std::fs::read(&copy).unwrap();
        for _ in 0..2 {
            let r = recover(&library);
            assert!(r.kept.iter().any(|k| k.contains("DZZ3019998.jpg")), "{r:?}");
            let _ = open(&library);
            assert_eq!(std::fs::read(&copy).unwrap(), want, "the changed file stays");
            assert!(live.join("intent.json").exists() && pending(&library), "the record stays");
        }
        let req = request(&card, &dir.join("out"));
        let p = preview(&req, &lib_of(&open(&library), &library, &dir.join("out")));
        assert!(matches!(import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)), Err(Refused::Unresolved(_))));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Astra 2 and its second audit's 4: at a reserved staging name, recovery removes only the
    /// file the import made (its identity, or its mark before that is recorded), with or without
    /// the card. Any other file there stays, whatever it holds (something else, nothing, the
    /// start of the card's file, a whole copy of it), and so does the record.
    #[test]
    fn recovery_keeps_files_it_did_not_make() {
        // the import's own: marked, recorded, copied; all go, the card away
        for at in [2, 3, 4] {
            let (dir, _card, library, live) = stopped_at(&format!("own-stage-{at}"), at);
            let staging = PathBuf::from(&intent_of(&live).groups[0].files[0].staging);
            assert!(staging.exists(), "step {at}");
            std::fs::rename(dir.join("card"), dir.join("card-away")).unwrap();
            let r = recover(&library);
            assert!(r.kept.is_empty(), "step {at}: {r:?}");
            assert!(!staging.exists() && !pending(&library), "step {at}");
            let _ = std::fs::remove_dir_all(&dir);
        }
        // someone else's file put in its place
        for at in [2, 3, 4] {
            for what in ["other", "empty", "start", "copy"] {
                let (dir, _card, library, live) = stopped_at(&format!("other-stage-{at}-{what}"), at);
                let f = intent_of(&live).groups[0].files[0].clone();
                let staging = PathBuf::from(&f.staging);
                let source = std::fs::read(&f.from).unwrap();
                let bytes: &[u8] = match what {
                    "other" => b"someone else's",
                    "empty" => b"",
                    "start" => &source[..2],
                    _ => &source,
                };
                let theirs = dir.join("theirs");
                std::fs::write(&theirs, bytes).unwrap();
                std::fs::rename(&theirs, &staging).unwrap();
                let tmp = staging.with_file_name(format!(".{}.own-notes.craft_tmp", staging.file_name().unwrap().to_string_lossy()));
                std::fs::write(&tmp, &source[..2]).unwrap();
                for _ in 0..2 {
                    let r = recover(&library);
                    assert_eq!(r.kept.len(), 1, "step {at}, {what}: {r:?}");
                    assert!(r.kept[0].contains(&*staging.to_string_lossy()), "{r:?}");
                    let _ = open(&library);
                    assert_eq!(std::fs::read(&staging).unwrap(), bytes, "step {at}, {what}");
                    assert_eq!(std::fs::read(&tmp).unwrap(), &source[..2], "step {at}, {what}");
                    assert!(pending(&library), "step {at}, {what}");
                }
                let _ = std::fs::remove_dir_all(&dir);
            }
        }
    }

    /// Astra, third check: a capture's record that can be read but leaves a file out, has one
    /// twice or has lost what proves the copies, and a commit's record gone: nothing is removed,
    /// the import stays pending however often the library is opened, and with the record put
    /// back recovery ends as it always did.
    #[test]
    fn an_incomplete_record_takes_nothing_back() {
        // the third capture (a picture and its sidecar), both files named, not committed
        let (dir, _card, library, live) = stopped_at("incomplete-record", 20);
        let out = dir.join("out");
        let names = listing(&out);
        assert_eq!(names, ["DZZ3019998.jpg", "DZZ3019999.jpg", "DZZ3020001.jpg", "DZZ3020001.jpg.xmp"]);
        let group = intent_of(&live).groups.iter().find(|g| g.files.len() == 2).unwrap().group;
        let evidence = live.join(format!("s{group}.json"));
        let commit = live.join("c0.json");
        let whole: Vec<serde_json::Value> = read_json(&evidence).unwrap();
        assert_eq!(whole.len(), 2);
        let without = |field: &str, n: usize| {
            let mut v = whole.clone();
            v.iter_mut().take(n).for_each(|s| {
                s.as_object_mut().unwrap().remove(field);
            });
            v
        };
        let damaged = [
            (&evidence, Some(vec![])),
            (&evidence, Some(vec![whole[0].clone()])),
            (&evidence, Some(vec![whole[1].clone()])),
            (&evidence, Some(vec![whole[0].clone(), whole[0].clone()])),
            (&evidence, Some(vec![whole[0].clone(), whole[1].clone(), whole[1].clone()])),
            (&evidence, Some(without("ident", 1))),
            (&evidence, Some(without("ident", 2))),
            (&evidence, Some(without("sha1", 1))),
            (&commit, None),
        ];
        for (n, (record, with)) in damaged.iter().enumerate() {
            let good = std::fs::read(record).unwrap();
            match with {
                Some(v) => std::fs::write(record, serde_json::to_vec(v).unwrap()).unwrap(),
                None => std::fs::remove_file(record).unwrap(),
            }
            for _ in 0..2 {
                let r = recover(&library);
                assert!(!r.kept.is_empty() && r.taken_back.is_empty(), "{n}: {r:?}");
                let _ = open(&library);
                assert_eq!(listing(&out), names, "{n}");
                assert!(pending(&library) && receipts(&library, 10).is_empty(), "{n}");
            }
            std::fs::write(record, good).unwrap();
        }
        let r = recover(&library);
        assert!(r.kept.is_empty() && r.taken_back.len() == 2, "{r:?}");
        assert_eq!(listing(&out), names[..2]);
        assert!(!pending(&library) && recover(&library).taken_back.is_empty());
        assert_eq!(receipts(&library, 10)[0].committed.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Run the approved import of `card` with `publish`, planned from `lib`.
    fn run_with(req: &Request, lib: &Library, applied: &Applied, p: &Plan, publish: &dyn Fn(&Path, &Path) -> std::io::Result<()>) -> Receipt {
        let stop = AtomicBool::new(false);
        let reader = Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
        run(req, &approve(p), lib, applied, &reader, &Run { progress: &|_, _, _| {}, stop: &stop, publish }).unwrap()
    }

    fn frame_of(library: &Path) -> Option<(u32, u32)> {
        open(library).camera_profiles.first().and_then(|p| p.counter).map(|c| (c.cycle, c.frame))
    }

    /// Astra, second audit, 1: the camera changed by another program after this one read the
    /// library, before the first copy: nothing is copied, and the other program's change stays
    /// (also when this window has a change of its own not saved yet). The window's own change,
    /// saved or not, and changes to other cameras are no reason to stop.
    #[test]
    fn a_camera_changed_before_the_first_copy_stops_the_import() {
        type Change = fn(&mut crate::library::Store);
        let set: Change = |s| {
            crate::camera_numbers::set_counter(&mut s.camera_profiles, 7, Some(Counter { cycle: 1, frame: 23, taken: None }), "hand");
        };
        let remove: Change = |s| s.camera_profiles.retain(|p| p.id != 7);
        let rename: Change = |s| s.camera_profiles[0].name = "renamed in this window".into();
        let other: Change = |s| {
            s.camera_profiles.push(crate::camera_numbers::Profile { id: 9, ..dzz(None) });
            s.meta.entry("/x.jpg".into()).or_default().caption = "unrelated".into();
        };
        let nothing: Change = |_| {};
        // (what, this window's unsaved change, what is saved meanwhile, the import goes on)
        let cases: [(&str, Change, Change, bool); 7] = [
            ("counter", nothing, set, false),
            ("removed", nothing, remove, false),
            ("counter, unsaved here", rename, set, false),
            ("removed, unsaved here", rename, remove, false),
            ("unsaved here", rename, nothing, true),
            ("own change saved", rename, rename, true),
            ("unrelated", nothing, other, true),
        ];
        for (what, own, meanwhile, goes_on) in cases {
            let d = temp(&format!("before-{}", what.replace([' ', ','], "-")));
            let (card, library) = card(&d);
            let dest = d.join("out");
            let req = request(&card, &dest);
            let mut store = open(&library);
            own(&mut store);
            let lib = lib_of(&store, &library, &dest);
            let p = preview(&req, &lib);
            edit_elsewhere(&library, meanwhile);
            let r = run_with(&req, &lib, &store.imports, &p, &|a, b| crate::rename::rename_no_replace(a, b));
            let s = open(&library);
            if goes_on {
                assert_eq!((r.status, r.committed.len()), (Status::Complete, 3), "{what}: {:?}", r.message);
                assert_eq!(frame_of(&library), Some((2, 1)), "{what}");
                continue;
            }
            assert_eq!((r.status, r.committed.len()), (Status::Diverged, 0), "{what}");
            assert!(r.message.as_deref().is_some_and(|m| m.contains("was changed in another window")), "{what}: {:?}", r.message);
            assert!(!dest.exists() && !pending(&library), "{what}: nothing is left");
            if what.starts_with("removed") {
                assert!(s.camera_profiles.is_empty(), "{what}");
            } else {
                assert_eq!(frame_of(&library), Some((1, 23)), "{what}");
            }
            let _ = std::fs::remove_dir_all(&d);
        }
        // the library can't be read: nothing is copied
        let d = temp("before-unreadable");
        let (card, library) = card(&d);
        let dest = d.join("out");
        let req = request(&card, &dest);
        let store = open(&library);
        let lib = lib_of(&store, &library, &dest);
        let p = preview(&req, &lib);
        std::fs::write(&library, b"{ not json").unwrap();
        let r = run_with(&req, &lib, &store.imports, &p, &|a, b| crate::rename::rename_no_replace(a, b));
        assert_eq!((r.status, r.committed.len()), (Status::Diverged, 0), "{:?}", r.message);
        assert!(!dest.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Astra, second audit, 2: a file put in the folder while the import runs that would be the
    /// second capture's sidecar or join its stack: that capture is taken back, the file stays.
    #[test]
    fn a_late_sidecar_or_stack_member_stops_the_import() {
        for name in ["DZZ3019999.xmp", "DZZ3019999.XMP", "DZZ3019999.jpg.xmp", "DZZ3019999.png", "dzz3019999.PnG", "DZZ3019999.NEF", "DZZ3019999.txt"] {
            let d = temp(&format!("late-{name}"));
            let (card, library) = card(&d);
            let dest = d.join("out");
            let req = request(&card, &dest);
            let store = open(&library);
            let lib = lib_of(&store, &library, &dest);
            let p = preview(&req, &lib);
            // it arrives as the second capture gets its name
            let publish = |a: &Path, b: &Path| {
                if b.file_name().is_some_and(|n| n == "DZZ3019999.jpg") {
                    std::fs::write(dest.join(name), b"someone else's").unwrap();
                }
                crate::rename::rename_no_replace(a, b)
            };
            let r = run_with(&req, &lib, &store.imports, &p, &publish);
            assert_eq!((r.status, r.committed.len()), (Status::Diverged, 1), "{name}: {:?}", r.message);
            assert!(r.message.as_deref().is_some_and(|m| m.contains(name)), "{:?}", r.message);
            assert_eq!(std::fs::read(dest.join(name)).unwrap(), b"someone else's");
            let mut want = vec!["DZZ3019998.jpg".to_string(), name.to_string()];
            want.sort();
            assert_eq!(listing(&dest), want);
            assert_eq!(frame_of(&library), Some((1, 9998)), "{name}");
            assert!(!pending(&library));
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// Astra, third check: the same in a folder of thousands of files and in any spelling (a
    /// large folder was asked for likely names only, which `.PnG` and `.Xmp` are not).
    #[test]
    fn a_large_folder_is_looked_through_whole() {
        let d = temp("large-folder");
        let g = IntentGroup { files: vec![IntentFile { to: d.join("DZZ3019999.jpg").to_string_lossy().into(), ..Default::default() }], ..Default::default() };
        for i in 0..3000 {
            std::fs::write(d.join(format!("existing-{i:05}.txt")), b"").unwrap();
        }
        std::fs::write(d.join("DZZ3019999.jpg"), b"the copy").unwrap();
        for other in ["DZZ3019998.xmp", "DZZ30199990.jpg", "DZZ3019999-2.jpg", "D", "\u{e9}t\u{e9}.jpg"] {
            std::fs::write(d.join(other), b"another capture's").unwrap();
        }
        let copied = [Copied { ident: Ident::of(&d.join("DZZ3019999.jpg")).unwrap(), ..Default::default() }];
        let w = Watch::new(Cameras { planned: vec![], baseline: vec![] }, &d.to_string_lossy());
        for name in ["DZZ3019999.xmp", "DZZ3019999.Xmp", "dZz3019999.jPg.xMp", "DZZ3019999.PnG", "dzz3019999.nEf", "DZZ3019999.mOv", "DZZ3019999"] {
            assert_eq!(w.arrived(&d, &g, &copied).unwrap(), None, "before {name}");
            std::fs::write(d.join(name), b"x").unwrap();
            assert!(w.arrived(&d, &g, &copied).unwrap().is_some_and(|n| n.eq_ignore_ascii_case(name)), "{name}");
            std::fs::remove_file(d.join(name)).unwrap();
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Astra, second audit, 3: a copy replaced, removed or changed in place (its size and date
    /// put back) between getting its name and the commit: the capture does not count, what is
    /// there stays, the counter does not move.
    #[test]
    fn a_copy_changed_before_its_commit_does_not_count() {
        for what in ["replaced", "removed", "edited"] {
            let d = temp(&format!("before-commit-{what}"));
            let (card, library) = card(&d);
            let dest = d.join("out");
            let req = request(&card, &dest);
            let store = open(&library);
            let lib = lib_of(&store, &library, &dest);
            let p = preview(&req, &lib);
            let left: std::cell::RefCell<Option<Vec<u8>>> = Default::default();
            let publish = |a: &Path, b: &Path| {
                // changed once the import noted the copy under its name: as another program
                // does while it waits for the writer lock
                crate::rename::rename_no_replace(a, b)?;
                if b.file_name().is_some_and(|n| n == "DZZ3019998.jpg") {
                    let (b, d) = (b.to_path_buf(), d.clone());
                    let held = writer_lock(&d.join("library.json")).unwrap();
                    let t = std::thread::spawn(move || {
                        let _held = held;
                        std::thread::sleep(std::time::Duration::from_millis(150));
                        match what {
                            "replaced" => {
                                std::fs::write(d.join("theirs"), b"another photo").unwrap();
                                std::fs::rename(d.join("theirs"), &b).unwrap();
                            }
                            "removed" => std::fs::remove_file(&b).unwrap(),
                            _ => rewrite_in_place(&b),
                        }
                        std::fs::read(&b).ok()
                    });
                    THREAD.with(|x| *x.borrow_mut() = Some(t));
                }
                Ok(())
            };
            thread_local!(static THREAD: std::cell::RefCell<Option<std::thread::JoinHandle<Option<Vec<u8>>>>> = const { std::cell::RefCell::new(None) });
            let r = run_with(&req, &lib, &store.imports, &p, &publish);
            *left.borrow_mut() = THREAD.with(|x| x.borrow_mut().take()).unwrap().join().unwrap();
            assert_eq!((r.status, r.committed.len()), (Status::Diverged, 0), "{what}: {:?}", r.message);
            assert!(r.message.as_deref().is_some_and(|m| m.contains("DZZ3019998.jpg")), "{:?}", r.message);
            for _ in 0..2 {
                assert_eq!(frame_of(&library), Some((1, 9997)), "{what}");
                assert_eq!(std::fs::read(dest.join("DZZ3019998.jpg")).ok(), *left.borrow(), "{what}: what is there stays");
            }
            // the import's own file with other content: kept, with the record, for the user
            assert!(what != "edited" || pending(&library));
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    /// Astra, second audit, 5: a change in the middle of a photo, outside the sample, its size
    /// and date put back: noticed by the file's change time, before the import and during it.
    #[test]
    #[cfg(unix)]
    fn a_change_in_the_middle_is_noticed() {
        use std::io::{Seek, SeekFrom, Write};
        let d = temp("middle");
        let (card, library) = card(&d);
        let dir = card.join("DCIM/100ND850");
        for n in ["DSC_9998.JPG", "DSC_9999.JPG"] {
            let mut bytes = std::fs::read(dir.join(n)).unwrap();
            bytes.resize(200_000, 0);
            std::fs::write(dir.join(n), bytes).unwrap();
        }
        let rewrite = |p: &Path| {
            // a coarse file clock would give the same time twice
            std::thread::sleep(std::time::Duration::from_millis(20));
            let before = (Ident::of(p).unwrap(), crate::rename_tx::fingerprint(p, 200_000));
            let modified = std::fs::metadata(p).unwrap().modified().unwrap();
            let mut f = std::fs::OpenOptions::new().write(true).open(p).unwrap();
            f.seek(SeekFrom::Start(100_000)).unwrap();
            f.write_all(b"changed").unwrap();
            f.set_modified(modified).unwrap();
            drop(f);
            assert_eq!((Ident::of(p).unwrap(), crate::rename_tx::fingerprint(p, 200_000)), before, "nothing else tells");
        };
        let dest = d.join("out");
        let req = request(&card, &dest);
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        rewrite(&dir.join("DSC_9998.JPG"));
        let r = import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b));
        assert!(matches!(r, Err(Refused::Stale(_))), "{r:?}");
        assert!(!dest.exists());
        // a new preview does not take the old sample for it
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        let publish = |a: &Path, b: &Path| {
            if b.file_name().is_some_and(|n| n == "DZZ3019998.jpg") {
                rewrite(&dir.join("DSC_9999.JPG"));
            }
            crate::rename::rename_no_replace(a, b)
        };
        let r = import_with(&library, &req, &approve(&p), &publish).unwrap();
        assert_eq!((r.status, r.committed.len()), (Status::Diverged, 1), "{:?}", r.message);
        assert_eq!(listing(&dest), ["DZZ3019998.jpg"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Astra 3: the capture's record damaged after its copy was named: the copy and the record
    /// stay, the import stays pending, and new imports are refused until it is looked at.
    #[test]
    fn a_damaged_record_keeps_the_import_pending() {
        let (dir, card, library, live) = stopped_at("damaged-record", 6);
        let g = intent_of(&live).groups[0].group;
        std::fs::write(live.join(format!("s{g}.json")), b"{ not json").unwrap();
        let copy = dir.join("out/DZZ3019998.jpg");
        for _ in 0..2 {
            let r = recover(&library);
            assert!(r.kept.iter().any(|k| k.contains(&format!("s{g}.json"))), "{r:?}");
            let _ = open(&library);
            assert!(copy.exists() && live.join("intent.json").exists() && pending(&library));
        }
        let req = request(&card, &dir.join("out"));
        let p = preview(&req, &lib_of(&open(&library), &library, &dir.join("out")));
        match import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)) {
            Err(Refused::Unresolved(left)) => assert!(left.iter().any(|k| k.contains(&format!("s{g}.json")))),
            other => panic!("{other:?}"),
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Astra 4: a card's file replaced in place after the preview (same size, date and number):
    /// the approval is stale; replaced while the import runs, that capture is not copied.
    #[test]
    fn a_file_replaced_in_place_is_noticed() {
        let d = temp("in-place");
        let (card, library) = card(&d);
        let dest = d.join("out");
        let req = request(&card, &dest);
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        let first = card.join("DCIM/100ND850/DSC_9998.JPG");
        let ino = Ident::of(&first).unwrap();
        rewrite_in_place(&first);
        let now = Ident::of(&first).unwrap();
        // the case Astra found: size, date and number the same (Windows has no file number, and
        // its identity is the content: a change shows there already)
        #[cfg(unix)]
        assert!(now.unchanged(&ino), "size, date and number are the same");
        let _ = (&now, &ino);
        let r = import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b));
        assert!(matches!(r, Err(Refused::Stale(_))), "{r:?}");
        assert!(!dest.exists());

        // approved again, then the second capture replaced as the import reaches it
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        let second = card.join("DCIM/100ND850/DSC_9999.JPG");
        let stop = AtomicBool::new(false);
        let progress = |phase: Phase, i: usize, _: usize| {
            if phase == Phase::Copying && i == 1 {
                rewrite_in_place(&second);
            }
        };
        let reader = Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
        let store = open(&library);
        let r = run(&req, &approve(&p), &lib_of(&store, &library, &dest), &store.imports, &reader, &Run { progress: &progress, stop: &stop, publish: &|a, b| crate::rename::rename_no_replace(a, b) }).unwrap();
        assert_eq!(r.status, Status::Diverged, "{r:?}");
        assert_eq!(r.committed.len(), 1);
        assert_eq!(listing(&dest), ["DZZ3019998.jpg"]);
        let s = open(&library);
        assert_eq!(s.camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some((1, 9998)));
        assert!(!pending(&library));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Astra 5: a request id answers its own import again (a lost reply), and is refused for
    /// another one (another folder), which is not made.
    #[test]
    fn a_request_id_is_one_import() {
        let d = temp("request-id");
        let (card, library) = card(&d);
        let a = d.join("a");
        let req = request(&card, &a);
        let p = preview(&req, &lib_of(&open(&library), &library, &a));
        let approval = Approval { request_id: Some("agent-7".into()), ..approve(&p) };
        let first = import_with(&library, &req, &approval, &|a, b| crate::rename::rename_no_replace(a, b)).unwrap();
        assert_eq!(first.status, Status::Complete);
        let again = import_with(&library, &req, &approval, &|a, b| crate::rename::rename_no_replace(a, b)).unwrap();
        assert_eq!(again.id, first.id, "the lost reply answered");
        let b = d.join("b");
        let req_b = Request { skip_duplicates: false, ..request(&card, &b) };
        let p_b = preview(&req_b, &lib_of(&open(&library), &library, &b));
        assert!(p_b.totals.captures > 0);
        let r = import_with(&library, &req_b, &Approval { request_id: Some("agent-7".into()), ..approve(&p_b) }, &|a, b| crate::rename::rename_no_replace(a, b));
        match r {
            Err(Refused::Error(e)) => assert!(e.contains("agent-7") && e.contains(&first.id), "{e}"),
            other => panic!("{other:?}"),
        }
        assert!(!b.exists(), "the other folder is not made");
        assert_eq!(receipts(&library, 10).len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The destination's probe removes only its own files: one that took the second name
    /// meanwhile stays.
    #[test]
    fn the_probe_leaves_other_files() {
        let d = temp("probe");
        let taken = d.join(".albumcraft-import-t-probe2.part");
        let r = probe(&d, "t", &|_, b| {
            std::fs::write(b, b"not the probe").unwrap();
            Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists))
        });
        assert!(r.is_err());
        assert_eq!(std::fs::read(&taken).unwrap(), b"not the probe");
        assert!(!d.join(".albumcraft-import-t-probe.part").exists(), "its own file goes");
        let ok = d.join("ok");
        std::fs::create_dir_all(&ok).unwrap();
        assert!(probe(&ok, "u", &|a, b| crate::rename::rename_no_replace(a, b)).is_ok());
        assert!(listing(&ok).is_empty(), "the probe leaves nothing");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// After the name taken meanwhile is cleared, the same import again copies the last capture
    /// and moves the counter once more, to 2/0001: one advance per committed capture, never twice.
    #[test]
    fn a_retry_after_a_stop_advances_once() {
        let d = temp("retry");
        let (card, library) = card(&d);
        let dest = d.join("out");
        let req = request(&card, &dest);
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        let publish = |a: &Path, b: &Path| {
            if b.file_name().is_some_and(|n| n == "DZZ3020001.jpg") {
                return Err(std::io::Error::other("the disk was pulled"));
            }
            crate::rename::rename_no_replace(a, b)
        };
        let r = import_with(&library, &req, &approve(&p), &publish).unwrap();
        assert_eq!(r.status, Status::Failed);
        assert_eq!(r.committed.len(), 2);
        assert_eq!(listing(&dest), vec!["DZZ3019998.jpg", "DZZ3019999.jpg"], "the failed capture was taken back whole");
        assert_eq!(open(&library).camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some((1, 9999)));
        // again: the two copied are known, the third goes on from the counter
        let s = open(&library);
        let p = preview(&req, &lib_of(&s, &library, &dest));
        assert_eq!(p.totals.captures, 1);
        assert_eq!(p.copied().next().map(|g| crate::files::name_of(&g.files[0].to)), Some("DZZ3020001.jpg".to_string()));
        let r = import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)).unwrap();
        assert_eq!(r.status, Status::Complete);
        for _ in 0..2 {
            let s = open(&library);
            assert_eq!(s.camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some((2, 1)));
            assert_eq!(s.camera_profiles[0].history.iter().filter(|h| h.how == "import").count(), 2, "one entry per import");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A second card with another camera (Z 9, profile 8), for the races.
    fn second_card(dir: &Path) -> PathBuf {
        let c = dir.join("card-b/DCIM/100ND9");
        std::fs::create_dir_all(&c).unwrap();
        for (i, n) in ["DSC_0100.JPG", "DSC_0101.JPG", "DSC_0102.JPG"].iter().enumerate() {
            crate::camera_numbers::write_test_jpeg(&c.join(n), "Z 9", "", &format!("2024:06:01 10:00:0{i}"));
        }
        dir.join("card-b")
    }

    fn race_library(dir: &Path) -> PathBuf {
        let (_, library) = card(dir);
        second_card(dir);
        let mut s = open(&library);
        let mut z9 = dzz(Some(Counter { cycle: 1, frame: 99, taken: Some(0) }));
        z9.id = 8;
        z9.model = "Z 9".into();
        z9.prefix = "DZZ40".into();
        s.camera_profiles.push(z9);
        s.save_to(&library).unwrap();
        library
    }

    /// The child of `imports_and_a_stale_writer_race`: an import of one card (`a`, `b`), or a
    /// writer that saves a library it loaded before the imports, many times (`saver`).
    #[test]
    #[ignore]
    fn import_race_child() {
        let (Ok(dir), Ok(role)) = (std::env::var("ALBUMCRAFT_RACE_DIR"), std::env::var("ALBUMCRAFT_RACE_ROLE")) else { return };
        let dir = PathBuf::from(dir);
        let library = dir.join("library.json");
        let stale = open(&library);
        let go = dir.join("go");
        let t0 = std::time::Instant::now();
        while !go.exists() && t0.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        if role == "saver" {
            // saved as the window saves: bytes of an old snapshot, its old idea of the imports
            let mut s = stale;
            for i in 0..40 {
                s.meta.entry(format!("/notes/{i}.jpg")).or_default().caption = format!("note {i}");
                let bytes = s.snapshot().unwrap();
                save_library_file(&library, bytes, Saved::of(&s), &s.base).unwrap();
                std::thread::sleep(std::time::Duration::from_millis(3));
            }
            return;
        }
        let (card, profile) = if role == "a" { (dir.join("card"), 7) } else { (dir.join("card-b"), 8) };
        let dest = dir.join(format!("out-{role}"));
        let mut req = request(&card, &dest);
        req.naming.profile = Some(profile);
        for _ in 0..2000 {
            let s = open(&library);
            let p = preview(&req, &lib_of(&s, &library, &dest));
            match import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b)) {
                Ok(r) => {
                    assert_eq!(r.status, Status::Complete, "{:?}", r.message);
                    println!("RACE-TX {}", r.id);
                    return;
                }
                // the other import holds the library, or changed it under this plan: again
                Err(Refused::Busy) | Err(Refused::Stale(_)) => std::thread::sleep(std::time::Duration::from_millis(5)),
                Err(e) => panic!("{}", e.text()),
            }
        }
        panic!("never imported");
    }

    /// Separate processes on one library: two imports of different cameras and a writer saving
    /// a snapshot it loaded before them, started together. After all end, each import is there
    /// once (files, receipt, counter, folder) and the writer's notes too: no lost update.
    #[test]
    fn imports_and_a_stale_writer_race() {
        let Ok(exe) = std::env::current_exe() else { return };
        for round in 0..3 {
            let dir = temp(&format!("race-{round}"));
            let library = race_library(&dir);
            let children: Vec<std::process::Child> = ["a", "b", "saver"]
                .iter()
                .map(|role| {
                    std::process::Command::new(&exe)
                        .args(["--exact", "import_tx::tests::import_race_child", "--ignored", "--test-threads=1", "--nocapture"])
                        .env("ALBUMCRAFT_RACE_DIR", &dir)
                        .env("ALBUMCRAFT_RACE_ROLE", role)
                        .stdout(std::process::Stdio::piped())
                        .stderr(std::process::Stdio::piped())
                        .spawn()
                        .unwrap()
                })
                .collect();
            std::thread::sleep(std::time::Duration::from_millis(300));
            std::fs::write(dir.join("go"), b"").unwrap();
            let mut ids = HashSet::new();
            let mut log = String::new();
            for c in children {
                let out = c.wait_with_output().unwrap();
                let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
                assert!(out.status.success(), "round {round}: {text}");
                ids.extend(text.lines().filter_map(|l| Some(l[l.find("RACE-TX ")? + 8..].split_whitespace().next()?.to_string())));
                log += &text;
            }
            assert_eq!(ids.len(), 2, "round {round}: two imports, two receipts: {log}");
            for _ in 0..2 {
                let s = open(&library);
                let counter = |id: u32| s.camera_profiles.iter().find(|p| p.id == id).and_then(|p| p.counter).map(|c| (c.cycle, c.frame));
                assert_eq!(counter(7), Some((2, 1)), "round {round}");
                assert_eq!(counter(8), Some((1, 102)), "round {round}");
                for r in ["out-a", "out-b"] {
                    assert!(has_root(&s.roots, &dir.join(r)), "round {round}: {r} {:?}", s.roots);
                }
                assert_eq!((0..40).filter(|i| s.meta.contains_key(&format!("/notes/{i}.jpg"))).count(), 40, "round {round}: the writer's notes");
                assert_eq!(receipts(&library, 10).len(), 2);
            }
            assert_eq!(listing(&dir.join("out-a")).len(), 4);
            assert_eq!(listing(&dir.join("out-b")).len(), 3);
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    /// The child of the tests below: an import that waits before its second capture until the
    /// test (another process) has changed the library. With `ALBUMCRAFT_PAUSE_UNSAVED`, it plans
    /// with a camera name its own copy has and the file not yet, as the window does before its
    /// next save.
    #[test]
    #[ignore]
    fn import_pause_child() {
        let Ok(dir) = std::env::var("ALBUMCRAFT_PAUSE_DIR") else { return };
        let dir = PathBuf::from(dir);
        let library = dir.join("library.json");
        let dest = dir.join("out");
        let req = request(&dir.join("card"), &dest);
        let mut s = open(&library);
        if std::env::var("ALBUMCRAFT_PAUSE_UNSAVED").is_ok() {
            s.camera_profiles[0].name = "D850 (renamed here)".into();
        }
        let lib = lib_of(&s, &library, &dest);
        let p = preview(&req, &lib);
        let stop = AtomicBool::new(false);
        let reader = Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
        let pause = |phase: Phase, i: usize, _: usize| {
            if phase == Phase::Copying && i == 1 {
                std::fs::write(dir.join("paused"), b"").unwrap();
                let t0 = std::time::Instant::now();
                while !dir.join("go").exists() && t0.elapsed().as_secs() < 60 {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
        };
        let r = run(&req, &approve(&p), &lib, &s.imports, &reader, &Run { progress: &pause, stop: &stop, publish: &|a, b| crate::rename::rename_no_replace(a, b) }).unwrap();
        println!("PAUSE-RECEIPT {}", serde_json::to_string(&r).unwrap());
    }

    /// An import in another process, paused after its first capture while `edit` changes the
    /// library here; its receipt.
    fn paused_import(name: &str, unsaved: bool, edit: impl FnOnce(&Path, &Path)) -> Option<(PathBuf, PathBuf, Receipt)> {
        let exe = std::env::current_exe().ok()?;
        let d = temp(name);
        let (_, library) = card(&d);
        let mut cmd = std::process::Command::new(&exe);
        cmd.args(["--exact", "import_tx::tests::import_pause_child", "--ignored", "--test-threads=1", "--nocapture"]).env("ALBUMCRAFT_PAUSE_DIR", &d);
        if unsaved {
            cmd.env("ALBUMCRAFT_PAUSE_UNSAVED", "1");
        }
        let mut child = cmd.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
        let t0 = std::time::Instant::now();
        while !d.join("paused").exists() {
            if let Ok(Some(_)) = child.try_wait() {
                let out = child.wait_with_output().unwrap();
                panic!("the import ended before pausing: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            }
            assert!(t0.elapsed().as_secs() < 60, "the import never paused");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let live = std::fs::read_dir(live_dir(&library)).unwrap().flatten().next().unwrap().path();
        edit(&library, &live);
        std::fs::write(d.join("go"), b"").unwrap();
        let out = child.wait_with_output().unwrap();
        let text = String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
        assert!(out.status.success(), "{text}");
        let json = text.lines().find_map(|l| Some(l[l.find("PAUSE-RECEIPT ")? + 14..].to_string())).expect(&text);
        Some((d.clone(), library, serde_json::from_str(&json).unwrap()))
    }

    /// The child of `a_named_import_keeps_what_others_saved_meanwhile` (mcp.rs): another
    /// process's edits, a note and another camera, saved into the library.
    #[test]
    #[ignore]
    fn library_edit_child() {
        let Ok(library) = std::env::var("ALBUMCRAFT_EDIT_LIBRARY") else { return };
        edit_elsewhere(Path::new(&library), |s| {
            s.meta.entry("/x.jpg".into()).or_default().caption = "unrelated".into();
            let mut other = dzz(None);
            other.id = 9;
            s.camera_profiles.push(other);
        });
    }

    /// The library as another process saves it: loaded now, changed, saved.
    pub(crate) fn edit_elsewhere(library: &Path, change: impl FnOnce(&mut crate::library::Store)) {
        let mut s = open(library);
        change(&mut s);
        s.save_to(library).unwrap();
    }

    pub(crate) fn caption_of(s: &crate::library::Store) -> Option<&str> {
        s.meta.get("/x.jpg").map(|m| m.caption.as_str())
    }

    /// The pictures of the commits are in the destination under their names, and nothing else.
    fn only_committed(d: &Path, r: &Receipt) {
        let mut want: Vec<String> = r.committed.iter().flat_map(|c| c.files.iter().map(|f| crate::files::name_of(&f.to))).collect();
        want.sort();
        assert_eq!(listing(&d.join("out")), want);
        assert!(!live_dir(&d.join("library.json")).read_dir().is_ok_and(|mut rd| rd.next().is_some()), "the import is finished");
    }

    /// A counter set by hand in another process while an import copies: the import stops before
    /// its next commit (a new preview is needed), keeps what it committed, and the counter set
    /// by hand and the other process's other edits stay.
    #[test]
    fn a_counter_set_by_hand_meanwhile_stops_the_import() {
        let Some((d, library, r)) = paused_import("hand-counter", false, |library, _| {
            edit_elsewhere(library, |s| {
                crate::camera_numbers::set_counter(&mut s.camera_profiles, 7, Some(Counter { cycle: 3, frame: 50, taken: None }), "hand");
                s.meta.entry("/x.jpg".into()).or_default().caption = "unrelated".into();
            })
        }) else {
            return;
        };
        assert_eq!(r.status, Status::Diverged, "{:?}", r.message);
        assert_eq!(r.committed.len(), 1);
        assert!(r.message.as_deref().is_some_and(|m| m.contains("was changed in another window")), "{:?}", r.message);
        only_committed(&d, &r);
        for _ in 0..2 {
            let s = open(&library);
            assert_eq!(s.camera_profiles[0].counter.map(|c| (c.cycle, c.frame)), Some((3, 50)));
            assert_eq!(caption_of(&s), Some("unrelated"));
            assert!(has_root(&s.roots, &d.join("out")));
        }
        assert_eq!(receipts(&library, 10).len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A camera removed in another process while an import numbers with it: the import stops,
    /// the camera stays removed (its commits don't bring it back), the other edits stay.
    #[test]
    fn a_camera_removed_meanwhile_stops_the_import() {
        let Some((d, library, r)) = paused_import("removed-camera", false, |library, _| {
            edit_elsewhere(library, |s| {
                s.camera_profiles.retain(|p| p.id != 7);
                s.meta.entry("/x.jpg".into()).or_default().caption = "unrelated".into();
            })
        }) else {
            return;
        };
        assert_eq!(r.status, Status::Diverged, "{:?}", r.message);
        assert_eq!(r.committed.len(), 1);
        only_committed(&d, &r);
        for _ in 0..2 {
            let s = open(&library);
            assert!(s.camera_profiles.iter().all(|p| p.id != 7), "{:?}", s.camera_profiles);
            assert_eq!(caption_of(&s), Some("unrelated"));
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Notes put in another process on a name the import is about to give: it stops there.
    #[test]
    fn notes_on_a_coming_name_meanwhile_stop_the_import() {
        let Some((d, _library, r)) = paused_import("claimed", false, |library, live| {
            let intent = intent_of(live);
            let next = intent.groups[1].files[0].to.clone();
            edit_elsewhere(library, |s| s.meta.entry(next).or_default().caption = "a note".into())
        }) else {
            return;
        };
        assert_eq!(r.status, Status::Diverged, "{:?}", r.message);
        assert_eq!(r.committed.len(), 1);
        assert!(r.message.as_deref().is_some_and(|m| m.contains("got notes")), "{:?}", r.message);
        only_committed(&d, &r);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Edits in another process that change nothing the import uses (notes, another camera):
    /// the import goes on to the end, and those edits stay.
    #[test]
    fn unrelated_edits_meanwhile_leave_the_import_alone() {
        let Some((d, library, r)) = paused_import("unrelated", false, |library, _| {
            edit_elsewhere(library, |s| {
                s.meta.entry("/x.jpg".into()).or_default().caption = "unrelated".into();
                let mut other = dzz(None);
                other.id = 9;
                other.name = "Another camera".into();
                s.camera_profiles.push(other);
            })
        }) else {
            return;
        };
        assert_eq!(r.status, Status::Complete, "{:?}", r.message);
        assert_eq!(r.committed.len(), 3);
        only_committed(&d, &r);
        for _ in 0..2 {
            let s = open(&library);
            assert_eq!(s.camera_profiles.iter().find(|p| p.id == 7).and_then(|p| p.counter).map(|c| (c.cycle, c.frame)), Some((2, 1)));
            assert!(s.camera_profiles.iter().any(|p| p.id == 9));
            assert_eq!(caption_of(&s), Some("unrelated"));
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The window importing with a camera changed in its own copy, saved while it imports: that
    /// is the plan's camera, not someone else's change; the import goes on.
    #[test]
    fn the_importing_window_saving_its_own_camera_is_no_change() {
        let Some((d, _library, r)) = paused_import("own-save", true, |library, _| {
            edit_elsewhere(library, |s| s.camera_profiles[0].name = "D850 (renamed here)".into())
        }) else {
            return;
        };
        assert_eq!(r.status, Status::Complete, "{:?}", r.message);
        assert_eq!(r.committed.len(), 3);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// What an import does after its last commit, timed part by part on the bench disk:
    /// the receipt made (pretty JSON, as written; compact for comparison), written
    /// (`write_json`: written, flushed, renamed), and the live folder of one commit file per
    /// capture removed (its files flushed first, as an import leaves them).
    #[test]
    #[ignore]
    fn receipt_step_speed() {
        let Ok(base) = std::env::var("ALBUMCRAFT_BENCH_DIR") else { return };
        let n: usize = std::env::var("ALBUMCRAFT_BENCH_N").ok().and_then(|v| v.parse().ok()).unwrap_or(49_999);
        let root = PathBuf::from(base).join("bench-receipt-step");
        let _ = std::fs::remove_dir_all(&root);
        let dest = root.join("out");
        let card = root.join("card/DCIM/100ND850");
        let commits: Vec<Commit> = (0..n)
            .map(|i| Commit {
                seq: i,
                group: i,
                key: format!("{}/dsc_{i:05}", card.display()),
                folder: card.to_string_lossy().into_owned(),
                stem: format!("dsc_{i:05}"),
                files: vec![Copied {
                    from: format!("{}/DSC_{i:05}.JPG", card.display()),
                    to: format!("{}/DZZ30{i:05}.jpg", dest.display()),
                    len: 762,
                    sha1: "0123456789abcdef0123456789abcdef01234567".into(),
                    sample: "0123456789abcdef0123456789abcdef".into(),
                    ident: Ident { len: 762, modified: 1_797_271_575_704_375_443, dev: 2049, ino: 1_000_000 + i as u64, sum: 0 },
                    sidecar: false,
                }],
                profile: Some(7),
                place: Some(Counter { cycle: 1 + (i / 9999) as u32, frame: (i % 9999 + 1) as u32, taken: Some(1_714_550_400 + i as i64) }),
                root: (i == 0).then(|| dest.to_string_lossy().into_owned()),
                at: 1_797_271_575,
            })
            .collect();
        let receipt = Receipt {
            version: VERSION,
            id: "x".into(),
            library: root.join("library.json").to_string_lossy().into_owned(),
            outcomes: commits.iter().map(|c| GroupOutcome { group: c.group, key: c.key.clone(), outcome: "committed".into(), detail: None }).collect(),
            committed: commits.clone(),
            ..Default::default()
        };
        println!("| rep | make pretty (s, MiB) | make compact (s, MiB) | write receipt (s) | write compact (s) | remove {n} commit files (s) | sync after (s) |");
        let reps = std::env::var("ALBUMCRAFT_BENCH_REPS").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
        for rep in 0..reps {
            let live = root.join(format!("live-{rep}"));
            std::fs::create_dir_all(&live).unwrap();
            // as an import makes them (each flushed, then its folder), or quickly and flushed once
            let as_import = std::env::var("ALBUMCRAFT_BENCH_AS_IMPORT").is_ok();
            for c in &commits {
                let path = live.join(format!("c{}.json", c.seq));
                if as_import {
                    craft_atomic::write_new(&path, &serde_json::to_vec_pretty(c).unwrap()).unwrap();
                    sync_dir(&live);
                } else {
                    std::fs::write(path, serde_json::to_vec_pretty(c).unwrap()).unwrap();
                }
            }
            if !as_import {
                let _ = std::process::Command::new("sync").status();
            }
            let t = std::time::Instant::now();
            let pretty = serde_json::to_vec_pretty(&receipt).unwrap();
            let make_pretty = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            let compact = serde_json::to_vec(&receipt).unwrap();
            let make_compact = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            write_json(&root.join(format!("receipts/r{rep}.json")), &receipt).unwrap();
            let write = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            craft_atomic::atomic_write(&root.join(format!("receipts/c{rep}.json")), &compact).unwrap();
            let write_compact = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            std::fs::remove_dir_all(&live).unwrap();
            let remove = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            let _ = std::process::Command::new("sync").status();
            let sync = t.elapsed().as_secs_f64();
            let mib = |b: &[u8]| b.len() as f64 / 1048576.0;
            println!("| {rep} | {make_pretty:.2}, {:.1} | {make_compact:.2}, {:.1} | {write:.2} | {write_compact:.2} | {remove:.2} | {sync:.2} |", mib(&pretty), mib(&compact));
        }
        let _ = std::fs::remove_dir_all(&root);
    }

    fn peak_rss_mib() -> f64 {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|t| t.lines().find(|l| l.starts_with("VmHWM:")).and_then(|l| l.split_whitespace().nth(1)?.parse::<f64>().ok()))
            .map_or(0.0, |kb| kb / 1024.0)
    }

    /// A card of `n` camera pictures in folders of 5000 (DSC_0001…, one second apart, across
    /// the counter's end), each `pad` bytes bigger than the small JPEG.
    fn bench_card(root: &Path, n: usize, pad: usize) -> PathBuf {
        let card = root.join("card");
        let mut template = vec![];
        let tmp = root.join("template.jpg");
        for i in 0..n {
            let dir = card.join(format!("DCIM/{}ND850", 100 + i / 5000));
            if i % 5000 == 0 {
                std::fs::create_dir_all(&dir).unwrap();
            }
            let secs = i as i64;
            let date = format!("2024:05:{:02} {:02}:{:02}:{:02}", 1 + secs / 86400, (secs / 3600) % 24, (secs / 60) % 60, secs % 60);
            crate::camera_numbers::write_test_jpeg(&tmp, "Z 8", "", &date);
            template.clear();
            template.extend(std::fs::read(&tmp).unwrap());
            template.resize(template.len() + pad, (i % 251) as u8);
            std::fs::write(dir.join(format!("DSC_{:04}.JPG", 1 + i % 9999)), &template).unwrap();
        }
        card
    }

    /// Speed and memory at scale (release build): `ALBUMCRAFT_BENCH_DIR=<empty folder on the disk
    /// to measure> [ALBUMCRAFT_BENCH_SIZES=1000,10000,49999] [ALBUMCRAFT_BENCH_PAD=<bytes>] cargo test
    /// --release -p albumcraft-core import_naming_speed -- --ignored --nocapture`. The library holds
    /// 200,000 pictures (notes in the store, paths and sizes for the duplicate check; synthetic:
    /// no file of the same size, so no sample is read); the card's pictures are real files with
    /// EXIF, copied byte for byte.
    #[test]
    #[ignore]
    fn import_naming_speed() {
        let Ok(base) = std::env::var("ALBUMCRAFT_BENCH_DIR") else { return };
        let sizes: Vec<usize> = std::env::var("ALBUMCRAFT_BENCH_SIZES").unwrap_or("1000,10000,49999".into()).split(',').filter_map(|s| s.trim().parse().ok()).collect();
        let pad: usize = std::env::var("ALBUMCRAFT_BENCH_PAD").ok().and_then(|s| s.parse().ok()).unwrap_or(0);
        println!("| candidates | padding bytes | make card s | preview / again / in the run s | copy, verify, publish, commit | receipt, ledger | reconcile / save s (library) | cancel 300 ms in | peak RSS MiB |");
        for n in sizes {
            let root = PathBuf::from(&base).join(format!("bench-{n}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            std::fs::create_dir_all(&root).unwrap();
            let library = root.join("library.json");
            let mut store = crate::library::Store { camera_profiles: vec![dzz(Some(Counter { cycle: 1, frame: 1, taken: Some(0) }))], ..Default::default() };
            let mut pictures = Vec::with_capacity(200_000);
            for i in 0..200_000u64 {
                let key = format!("/library/{}/IMG_{:06}.jpg", i / 1000, i);
                if i % 4 == 0 {
                    store.meta.entry(key.clone()).or_default().caption = format!("picture {i}");
                }
                pictures.push((key, 50_000_000 + i));
            }
            store.save_to(&library).unwrap();
            let t = std::time::Instant::now();
            let card = bench_card(&root, n, pad);
            let make = t.elapsed().as_secs_f64();
            let dest = root.join("out");
            let req = request(&card, &dest);
            let lib = Library::of(&store, Some(library.clone()), std::sync::Arc::new(pictures), &dest.to_string_lossy());
            let t = std::time::Instant::now();
            let p = preview(&req, &lib);
            let plan_s = t.elapsed().as_secs_f64();
            assert_eq!(p.totals.captures, n.min(crate::import::LIST_LIMIT), "{:?}", p.groups.iter().find_map(|g| g.skip.clone()));
            let t = std::time::Instant::now();
            let again = preview(&req, &lib);
            let reval = t.elapsed().as_secs_f64();
            assert_eq!(again.fingerprint(), p.fingerprint());
            // cancel latency: stop 300 ms into a copy of the same plan into another folder
            let cancel = {
                let dest2 = root.join("cancelled");
                let req2 = request(&card, &dest2);
                let lib2 = Library { claims: Default::default(), ..lib.clone() };
                let p2 = preview(&req2, &lib2);
                let stop = AtomicBool::new(false);
                let stopped_at = std::sync::Mutex::new(None);
                let reader = Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
                let r = std::thread::scope(|sc| {
                    sc.spawn(|| {
                        std::thread::sleep(std::time::Duration::from_millis(300));
                        *stopped_at.lock().unwrap() = Some(std::time::Instant::now());
                        stop.store(true, Ordering::SeqCst);
                    });
                    run(&req2, &approve(&p2), &lib2, &Applied::default(), &reader, &Run { progress: &|_, _, _| {}, stop: &stop, publish: &|a, b| crate::rename::rename_no_replace(a, b) })
                });
                let end = std::time::Instant::now();
                // a cancelled import keeps what it committed; the counter of this test's library
                // must not count it: the folder and its receipt go. Stopped while it planned
                // again, nothing was made.
                let when = match &r {
                    Ok(r) => {
                        assert_eq!(r.status, Status::Stopped);
                        let _ = std::fs::remove_file(receipts_dir(&library).join(format!("{}.json", r.id)));
                        format!("{} of {} committed", r.committed.len(), p2.totals.captures)
                    }
                    Err(Refused::Error(e)) => format!("while planning ({e})"),
                    Err(e) => panic!("{}", e.text()),
                };
                let _ = std::fs::remove_dir_all(&dest2);
                assert!(!pending(&library), "nothing left to recover");
                format!("{:.0} ms, {when}", stopped_at.lock().unwrap().map_or(f64::NAN, |s| end.duration_since(s).as_secs_f64() * 1000.0))
            };
            let bytes: u64 = p.copied().flat_map(|g| &g.files).map(|f| f.len).sum();
            let stop = AtomicBool::new(false);
            // the first capture's copy starts the copying; the receipt's call ends it (each
            // capture is copied, verified, published and committed in turn)
            let first_copy = std::sync::Mutex::new(None::<std::time::Instant>);
            let committed = std::sync::Mutex::new(None::<std::time::Instant>);
            let progress = |phase: Phase, _: usize, _: usize| match phase {
                Phase::Copying => {
                    first_copy.lock().unwrap().get_or_insert_with(std::time::Instant::now);
                }
                Phase::Committing => *committed.lock().unwrap() = Some(std::time::Instant::now()),
                _ => {}
            };
            let reader = Reader { facts: &crate::import_plan::read_facts, progress: &|_, _, _| {}, stop: &stop };
            let t = std::time::Instant::now();
            let r = run(&req, &approve(&p), &lib, &Applied::default(), &reader, &Run { progress: &progress, stop: &stop, publish: &|a, b| crate::rename::rename_no_replace(a, b) }).unwrap();
            let end = std::time::Instant::now();
            assert_eq!(r.status, Status::Complete);
            let first = first_copy.lock().unwrap().unwrap_or(end);
            let in_run_plan = first.duration_since(t).as_secs_f64();
            let copy_s = committed.lock().unwrap().unwrap_or(end).duration_since(first).as_secs_f64().max(1e-9);
            let receipt_s = end.duration_since(committed.lock().unwrap().unwrap_or(end)).as_secs_f64();
            let ledger: u64 = walk_size(&ledger_dir(&library));
            let t = std::time::Instant::now();
            let mut s = open(&library);
            let reconcile_s = t.elapsed().as_secs_f64();
            let t = std::time::Instant::now();
            s.save_to(&library).unwrap();
            let save_s = t.elapsed().as_secs_f64();
            let lib_mib = std::fs::metadata(&library).map(|m| m.len()).unwrap_or(0) as f64 / 1048576.0;
            println!(
                "| {n} | {pad} | {make:.1} | {plan_s:.2} / {reval:.2} / {in_run_plan:.2} | {copy_s:.2} s, {:.0} files/s, {:.1} MiB/s ({:.0} MiB) | {receipt_s:.2} s, ledger {} KiB | {reconcile_s:.2} / {save_s:.2} ({lib_mib:.1} MiB) | {cancel} | {:.0} |",
                n as f64 / copy_s,
                bytes as f64 / 1048576.0 / copy_s,
                bytes as f64 / 1048576.0,
                ledger / 1024,
                peak_rss_mib()
            );
            let _ = std::fs::remove_dir_all(&root);
        }
    }

    fn walk_size(dir: &Path) -> u64 {
        std::fs::read_dir(dir).map(|rd| rd.flatten().map(|e| if e.path().is_dir() { walk_size(&e.path()) } else { e.metadata().map(|m| m.len()).unwrap_or(0) }).sum()).unwrap_or(0)
    }

    /// One picture over what an import lists (`import::LIST_LIMIT`): the plan says it is cut
    /// short and nothing can be imported by name from it (`cargo test -p albumcraft-core
    /// import_list_limit -- --ignored`; writes 50,001 small files).
    #[test]
    #[ignore]
    fn import_list_limit_truncates() {
        let d = temp("limit");
        let card = bench_card(&d, crate::import::LIST_LIMIT + 1, 0);
        let library = d.join("library.json");
        crate::library::Store { camera_profiles: vec![dzz(Some(Counter { cycle: 1, frame: 1, taken: Some(0) }))], ..Default::default() }.save_to(&library).unwrap();
        let dest = d.join("out");
        let req = request(&card, &dest);
        let p = preview(&req, &lib_of(&open(&library), &library, &dest));
        assert!(p.truncated, "the cut is shown");
        let listed: usize = p.groups.iter().map(|g| g.files.len()).sum();
        assert!(listed <= crate::import::LIST_LIMIT);
        let r = import_with(&library, &req, &approve(&p), &|a, b| crate::rename::rename_no_replace(a, b));
        assert!(matches!(r, Err(Refused::Error(_))), "refused");
        assert!(!dest.exists(), "nothing made");
        assert!(receipts(&library, 1).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }
}
