//! Batch renames as transactions: what makes a rename safe to stop, to recover and to undo.
//!
//! - **Identity** (`Ident`): a file is known by its size and date and, on Unix, by its disk and
//!   file number, which a rename keeps. Undo and recovery move a file only when it is still the
//!   one renamed.
//! - **The journal** (`Tx`): before the first rename, every step (the file's name before, its
//!   temporary name if it needs one, its new name, its identity) is written to
//!   `.albumcraft-rename-journal/<id>.json` beside the library file, with a random id. A lock file beside it is
//!   held while the transaction runs, so a recovery in another AlbumCraft never touches a
//!   transaction still going on.
//! - **The commit** is the library file: `rename::apply` moves the notes, adds a `Record` of the
//!   renames to `Store.rename_log`, saves the library (`Host::commit`), and only then removes the
//!   journal. A journal left behind (AlbumCraft stopped, the disk full) is finished at the next
//!   start by `recover`: the renames the saved library knows of are completed, every other file
//!   goes back to its name before. A file that is not where the journal says, or a name taken by
//!   another file, is never guessed at: the journal is kept and the user told.
//! - **Undo** (`undo_check`) names a transaction by its id, never a list of paths given by the
//!   caller: only the renames recorded can be put back, each file must be the one renamed, and
//!   an XMP sidecar changed since (by Write notes to XMP, or another program) is put back only
//!   when that is accepted explicitly.

use crate::rename::{self, Move};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// What tells a file apart from another of the same name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ident {
    pub len: u64,
    /// Last change, nanoseconds since 1970.
    pub modified: i128,
    /// The disk and the file's number on it (Unix; 0 elsewhere): kept by a rename.
    pub dev: u64,
    pub ino: u64,
    /// Where there is no file number (Windows): a fingerprint of the content (`fingerprint`), so
    /// files of the same size and date are still told apart. 0: not taken. Kept as hex text: a
    /// JSON number this big would not read back.
    #[serde(skip_serializing_if = "is_zero", with = "hex128")]
    pub sum: u128,
}

/// A `u128` as 32 hex digits in JSON.
mod hex128 {
    pub fn serialize<S: serde::Serializer>(n: &u128, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{n:032x}"))
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u128, D::Error> {
        let text = <String as serde::Deserialize>::deserialize(d)?;
        u128::from_str_radix(&text, 16).map_err(serde::de::Error::custom)
    }
}

fn is_zero(n: &u128) -> bool {
    *n == 0
}

/// The first 16 bytes of the SHA-1 of a file's size, first 64 KB and last 64 KB (never 0).
/// Whether this thread's tests act as on Windows (`tests::NO_FILE_NUMBERS`).
#[cfg(test)]
pub(crate) fn no_file_numbers() -> bool {
    tests::NO_FILE_NUMBERS.with(|n| n.get())
}

pub(crate) fn fingerprint(path: &Path, len: u64) -> Option<u128> {
    use sha1::Digest;
    use std::io::{Read, Seek, SeekFrom};
    const PART: u64 = 64 * 1024;
    let mut file = std::fs::File::open(path).ok()?;
    let mut hash = sha1::Sha1::new();
    hash.update(len.to_le_bytes());
    let mut buf = Vec::new();
    (&mut file).take(PART).read_to_end(&mut buf).ok()?;
    hash.update(&buf);
    if len > PART {
        file.seek(SeekFrom::Start(len.saturating_sub(PART).max(PART))).ok()?;
        buf.clear();
        file.take(PART).read_to_end(&mut buf).ok()?;
        hash.update(&buf);
    }
    let digest = hash.finalize();
    let mut first = [0u8; 16];
    first.copy_from_slice(&digest[..16]);
    Some(u128::from_le_bytes(first).max(1))
}

impl Ident {
    /// A regular file's identity now (None: nothing there, a folder or a link).
    pub fn of(path: &Path) -> Option<Ident> {
        let m = std::fs::symlink_metadata(path).ok()?;
        if !m.is_file() {
            return None;
        }
        #[cfg(unix)]
        let (dev, ino) = {
            use std::os::unix::fs::MetadataExt;
            (m.dev(), m.ino())
        };
        #[cfg(not(unix))]
        let (dev, ino) = (0, 0);
        #[cfg(test)]
        let (dev, ino) = if tests::NO_FILE_NUMBERS.with(|n| n.get()) { (0, 0) } else { (dev, ino) };
        // without a file number, the content tells files of one size and date apart
        let sum = if ino == 0 { fingerprint(path, m.len())? } else { 0 };
        Some(Ident { len: m.len(), modified: rename::nanos(m.modified()), dev, ino, sum })
    }


    /// Known to be one file: the same disk and number (Unix only).
    pub fn same_file(&self, other: &Ident) -> bool {
        self.ino != 0 && self.dev == other.dev && self.ino == other.ino
    }

    /// The same file, unchanged: same size and date, the same file number where known, and the
    /// same content fingerprint where both have one.
    pub fn unchanged(&self, other: &Ident) -> bool {
        self.len == other.len && self.modified == other.modified && (self.ino == 0 || other.ino == 0 || self.same_file(other)) && self.same_sum(other)
    }

    fn same_sum(&self, other: &Ident) -> bool {
        self.sum == 0 || other.sum == 0 || self.sum == other.sum
    }

    /// The file a journal step is about: unchanged (a rename keeps the size and date), and the
    /// same file number where known. A number alone is not enough: a file removed and another
    /// made may get the same number.
    fn is(&self, other: &Ident) -> bool {
        self.unchanged(other)
    }
}

/// One rename done.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    pub from: String,
    pub to: String,
    /// The file as it was renamed.
    #[serde(default)]
    pub ident: Ident,
    /// An XMP sidecar (other programs may change it later).
    #[serde(default, skip_serializing_if = "is_false")]
    pub sidecar: bool,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A batch rename (or the Undo of one) that was done and saved with the library.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    pub id: String,
    /// When, Unix seconds.
    pub at: i64,
    pub moves: Vec<Done>,
    /// The transaction this one put back (an Undo).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undoes: Option<String>,
    /// The transaction that put this one back.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub undone_by: Option<String>,
    /// How this rename moved a camera's counter (camera numbering), saved in the same commit as
    /// the renames; its Undo puts the counter back from here, never from what a caller says.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub counter: Option<crate::camera_numbers::CounterChange>,
}

/// How many transactions the library keeps (older ones can't be undone any more).
pub const LOG_LIMIT: usize = 100;

/// Add a record, dropping the oldest beyond `LOG_LIMIT`.
pub fn log(list: &mut Vec<Record>, record: Record) {
    log_keeping(list, record, &|_| false);
}

/// `log`, never dropping the record of a transaction whose journal is still there (`live`): its
/// recovery decides by that record, and a dropped one would undo a rename that was saved.
pub fn log_keeping(list: &mut Vec<Record>, record: Record, live: &dyn Fn(&str) -> bool) {
    list.push(record);
    let mut extra = list.len().saturating_sub(LOG_LIMIT);
    list.retain(|r| {
        if extra > 0 && !live(&r.id) {
            extra -= 1;
            false
        } else {
            true
        }
    });
}

/// The transactions with a journal beside the library file `library` (still to finish, or
/// finished but their journal not removed yet).
pub fn journals(library: &Path) -> std::collections::HashSet<String> {
    let Ok(list) = std::fs::read_dir(journal_dir(library)) else { return Default::default() };
    list.flatten().filter_map(|e| e.file_name().to_str().and_then(|n| n.strip_suffix(".json")).map(str::to_string)).collect()
}

/// A rename of this library stopped half way is still to be finished (its journal is there).
pub fn pending(library: &Path) -> bool {
    !journals(library).is_empty()
}

/// A new transaction id: 128 random bits (the time and process when the system gives none).
pub fn new_id() -> String {
    let mut b = [0u8; 16];
    if getrandom::fill(&mut b).is_err() {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let t = rename::nanos(Ok(std::time::SystemTime::now())) as u128;
        let n = N.fetch_add(1, Ordering::Relaxed) as u128;
        let x = t ^ ((std::process::id() as u128) << 64) ^ (n << 96);
        b = x.to_le_bytes();
    }
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Where the journals of the library file `library` are kept: beside it, so a transaction is
/// finished by the library that recorded it.
pub fn journal_dir(library: &Path) -> PathBuf {
    library.parent().unwrap_or(Path::new(".")).join(".albumcraft-rename-journal")
}

/// `recover` for the library file `library` and its saved transactions.
pub fn recover_library(library: &Path, log: &[Record]) -> Recovered {
    recover(&journal_dir(library), &library.to_string_lossy(), log, &[])
}

/// `recover` for the library file `library` as loaded in `store` (its records, and those it could
/// not read).
pub fn recover_store(library: &Path, store: &crate::library::Store) -> Recovered {
    recover(&journal_dir(library), &library.to_string_lossy(), &store.rename_log, &store.rename_log_unreadable)
}

/// The journal of one transaction.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Journal {
    pub about: String,
    pub version: u32,
    pub id: String,
    /// The library file the transaction belongs to: only its recovery finishes it.
    pub library: String,
    pub steps: Vec<Step>,
}

/// One rename of a journal.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    pub from: String,
    pub temporary: Option<String>,
    pub to: String,
    pub ident: Ident,
}

const JOURNAL_VERSION: u32 = 1;

/// A transaction under way: its id and journal, and the lock that marks it live.
pub struct Tx {
    pub id: String,
    dir: Option<PathBuf>,
    library: String,
    lock: Option<(PathBuf, std::fs::File)>,
}

impl Tx {
    /// Start a transaction with its journal in `dir` (None: no journal, as for tests that only
    /// look at the renames) for the library file `library`.
    pub fn begin(dir: Option<PathBuf>, library: &str) -> Result<Tx, String> {
        let mut tx = Tx { id: new_id(), dir, library: library.to_string(), lock: None };
        if let Some(d) = &tx.dir {
            let fail = |e: std::io::Error| crate::msg!("rename-journal-failed", "Could not keep the list of renames ({error}): nothing was renamed.", error = e.to_string()).to_string();
            std::fs::create_dir_all(d).map_err(fail)?;
            let path = d.join(format!("{}.lock", tx.id));
            let file = std::fs::OpenOptions::new().write(true).create_new(true).open(&path).map_err(fail)?;
            if let Err(e) = file.try_lock() {
                let _ = std::fs::remove_file(&path);
                return Err(fail(match e {
                    std::fs::TryLockError::Error(e) => e,
                    std::fs::TryLockError::WouldBlock => std::io::Error::from(std::io::ErrorKind::WouldBlock),
                }));
            }
            tx.lock = Some((path, file));
        }
        Ok(tx)
    }

    /// The journal's file.
    pub fn journal_path(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(format!("{}.json", self.id)))
    }

    /// Write the journal (before anything is renamed), flushed to the disk.
    pub(crate) fn write(&self, steps: &[Step]) -> Result<(), String> {
        let Some(path) = self.journal_path() else { return Ok(()) };
        let j = Journal {
            about: "AlbumCraft was renaming these files. AlbumCraft finishes or undoes it when it starts again; a file under its temporary name belongs at `from` (or `to`).".into(),
            version: JOURNAL_VERSION,
            id: self.id.clone(),
            library: self.library.clone(),
            steps: steps.to_vec(),
        };
        let text = serde_json::to_vec_pretty(&j).map_err(|e| e.to_string())?;
        craft_atomic::atomic_write(&path, &text)
            .map_err(|e| crate::msg!("rename-journal-failed", "Could not keep the list of renames ({error}): nothing was renamed.", error = e.to_string()).to_string())
    }

    /// The transaction is over and saved, or changed nothing: its journal goes.
    pub fn finish(mut self) {
        if let Some(p) = self.journal_path() {
            let _ = std::fs::remove_file(p);
        }
        if let Some((path, file)) = self.lock.take() {
            drop(file);
            let _ = std::fs::remove_file(path);
        }
    }

    /// The transaction must be finished later (files left under a temporary name, or the library
    /// not saved): the journal stays, and the lock goes with this process.
    pub fn keep(self) {}
}

// ---------------------------------------------------------------------------------------------
// recovery

/// What `recover` did.
#[derive(Clone, Debug, Default)]
pub struct Recovered {
    /// Journals finished and removed.
    pub finished: usize,
    /// Files moved to finish or undo them, (where it was, where it is now).
    pub moved: Vec<(String, String)>,
    /// Journals kept because a file could not be placed without guessing: one text each.
    pub kept: Vec<String>,
}

/// Finish the transactions left by an AlbumCraft that stopped, for the library file `library`
/// whose saved transactions are `log`. The renames the library knows of are completed, the
/// others undone. Journals of another library, of a newer version, or of a transaction still
/// running (its lock held) are left alone. `unreadable`: records of the library that could not
/// be read; a journal that may be one of them is left alone too (whether it was saved is not
/// known: undoing a saved rename would leave its notes under the new names).
pub fn recover(dir: &Path, library: &str, log: &[Record], unreadable: &[serde_json::Value]) -> Recovered {
    let mut out = Recovered::default();
    let Ok(list) = std::fs::read_dir(dir) else { return out };
    let mut journals: Vec<PathBuf> = list.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    journals.sort();
    for path in journals {
        let Some(stem) = path.file_stem().map(|s| s.to_string_lossy().into_owned()) else { continue };
        let journal: Journal = match std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
            Some(j) => j,
            None => {
                out.kept.push(crate::msg!("rename-recover-unreadable", "The list of renames {path} can't be read: look at it before removing it.", path = path.display().to_string()).into());
                continue;
            }
        };
        if journal.library != library || journal.version > JOURNAL_VERSION || journal.id != stem {
            continue;
        }
        // a transaction still running holds its lock
        let lock_path = dir.join(format!("{stem}.lock"));
        let Ok(lock) = std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(&lock_path) else { continue };
        if lock.try_lock().is_err() {
            continue;
        }
        let record = log.iter().find(|r| r.id == journal.id);
        let maybe_unreadable = || unreadable.iter().any(|v| v.get("id").and_then(serde_json::Value::as_str).is_none_or(|id| id == journal.id));
        if record.is_none() && maybe_unreadable() {
            out.kept.push(
                crate::msg!(
                    "rename-recover-undecided",
                    "The library's record of a batch rename can't be read, so the renames in {path} are left as they are: look at both before removing it.",
                    path = path.display().to_string()
                )
                .into(),
            );
            continue;
        }
        let committed = |s: &Step| record.is_some_and(|r| r.moves.iter().any(|d| d.from == s.from && d.to == s.to));
        let wants: Vec<bool> = journal.steps.iter().map(committed).collect();
        let (moved, problems) = settle(&journal.id, &journal.steps, &wants);
        out.moved.extend(moved);
        if problems.is_empty() {
            let _ = std::fs::remove_file(&path);
            drop(lock);
            let _ = std::fs::remove_file(&lock_path);
            out.finished += 1;
        } else {
            out.kept.push(
                crate::msg!(
                    "rename-recover-kept",
                    "Some renames stopped half way could not be finished without guessing: {list}. The list is in {path}.",
                    list = problems.join("; "),
                    path = path.display().to_string()
                )
                .into(),
            );
        }
    }
    out
}

/// A folder entry exactly as it is listed: its folder (resolved) and its name as stored. None
/// when the name is not listed as written: another spelling of a name (`case.jpg` on a disk that
/// ignores case, `./Case.jpg`), which is not a second entry, whatever the file it leads to.
#[derive(Default)]
struct Listings(std::collections::HashMap<PathBuf, std::collections::HashSet<std::ffi::OsString>>);

impl Listings {
    fn entry(&mut self, path: &str) -> Option<(PathBuf, std::ffi::OsString)> {
        let p = Path::new(path);
        let name = p.file_name()?.to_os_string();
        let dir = std::fs::canonicalize(p.parent()?).ok()?;
        let names = match self.0.get(&dir) {
            Some(n) => n,
            None => {
                let n = std::fs::read_dir(&dir).ok()?.flatten().map(|e| e.file_name()).collect();
                self.0.entry(dir.clone()).or_insert(n)
            }
        };
        names.contains(&name).then_some((dir, name))
    }

    /// Something was renamed: list the folders again when asked.
    fn forget(&mut self) {
        self.0.clear();
    }
}

/// How many names a file has (Unix; 1 elsewhere, where hard links are never undone here).
fn links(path: &str) -> u64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        std::fs::symlink_metadata(path).map_or(0, |m| m.nlink())
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        1
    }
}

/// Put each step's file at its name before (`want_to` false) or its new name, by identity.
/// Answers the moves done and a text per step that could not be settled. Every name a file is
/// moved to is one the journal lists, so a recovery stopped half way is finished by the next.
/// A name is removed only when it is proven a second entry of the file (a hard link the rename
/// made): never another spelling of the one entry. Each file is checked under its name at the
/// end.
pub(crate) fn settle(id: &str, steps: &[Step], want_to: &[bool]) -> (Vec<(String, String)>, Vec<String>) {
    let mut moved = vec![];
    let mut problems = vec![];
    let mut lists = Listings::default();
    // temporary names an earlier version of the recovery made up (`-r1.part`): looked at too
    let mut legacy: Vec<String> = vec![];
    for d in steps.iter().filter_map(|s| rename::dir_and_name(&s.from).map(|(d, _)| d)).collect::<std::collections::HashSet<_>>() {
        let prefix = format!(".albumcraft-rename-{id}-r");
        if let Ok(rd) = std::fs::read_dir(&d) {
            for e in rd.flatten() {
                if e.file_name().to_str().is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".part")) {
                    legacy.push(Path::new(&d).join(e.file_name()).to_string_lossy().into_owned());
                }
            }
        }
    }
    // the names each step's file may be under
    let places: Vec<Vec<String>> = steps
        .iter()
        .map(|s| {
            let mut v = vec![s.from.clone()];
            if let Some(t) = &s.temporary {
                v.push(t.clone());
            }
            if !v.contains(&s.to) {
                v.push(s.to.clone());
            }
            v.extend(legacy.iter().cloned());
            v
        })
        .collect();
    let mut done = vec![false; steps.len()];
    let mut failed = vec![false; steps.len()];
    // moves made for each step: a file that never shows under its name as listed stops there
    let mut tries = vec![0u8; steps.len()];
    let target = |i: usize| if want_to.get(i).copied().unwrap_or(false) { &steps[i].to } else { &steps[i].from };
    let name = |p: &str| crate::files::name_of(p);
    let is_step = |p: &str, s: &Step| Ident::of(Path::new(p)).is_some_and(|id| id.is(&s.ident));
    loop {
        let mut progress = false;
        let mut waiting = None;
        for i in 0..steps.len() {
            if done[i] {
                continue;
            }
            let s = &steps[i];
            let want = target(i).clone();
            let here: Vec<String> = places[i].iter().filter(|p| is_step(p, s)).cloned().collect();
            let mut fail = |text: String| {
                problems.push(text);
                failed[i] = true;
            };
            // the real entries among the names found, each once
            let mut entries: Vec<(String, (PathBuf, std::ffi::OsString))> = vec![];
            for p in &here {
                if let Some(e) = lists.entry(p)
                    && !entries.iter().any(|(_, x)| *x == e)
                {
                    entries.push((p.clone(), e));
                }
            }
            let want_entry = lists.entry(&want);
            if tries[i] >= 4 {
                fail(crate::msg!("rename-recover-missing", "{name} is not where it was left", name = name(&want)).into());
                done[i] = true;
                continue;
            }
            match entries.as_slice() {
                [] => {
                    fail(crate::msg!("rename-recover-missing", "{name} is not where it was left", name = name(&s.from)).into());
                    done[i] = true;
                }
                [(_, e)] if want_entry.as_ref() == Some(e) => done[i] = true,
                [(p, _)] => {
                    let p = p.clone();
                    if std::fs::symlink_metadata(&want).is_err() {
                        match rename::rename_no_replace(Path::new(&p), Path::new(&want)) {
                            Ok(()) => {
                                moved.push((p, want.clone()));
                                lists.forget();
                                tries[i] += 1;
                                progress = true;
                            }
                            Err(e) => {
                                fail(format!("{} → {}: {e}", name(&p), name(&want)));
                                done[i] = true;
                            }
                        }
                    } else if is_step(&want, s) {
                        // the one entry, under a name that differs only by case from the one wanted
                        // (a disk that ignores case): through the journal's temporary name
                        match s.temporary.as_ref().filter(|t| **t != p && std::fs::symlink_metadata(t).is_err()) {
                            Some(t) => match rename::rename_no_replace(Path::new(&p), Path::new(t)) {
                                Ok(()) => {
                                    moved.push((p, t.clone()));
                                    lists.forget();
                                    tries[i] += 1;
                                    progress = true;
                                }
                                Err(e) => {
                                    fail(format!("{} → {}: {e}", name(&p), name(t)));
                                    done[i] = true;
                                }
                            },
                            None => {
                                fail(crate::msg!("rename-recover-twice", "{name} is under several names", name = name(&s.from)).into());
                                done[i] = true;
                            }
                        }
                    } else if (0..steps.len()).any(|j| j != i && !done[j] && is_step(&want, &steps[j])) {
                        // taken by another step's file, which will move: wait for it
                        waiting.get_or_insert(i);
                    } else {
                        fail(crate::msg!("rename-recover-taken", "{name} is taken by another file", name = name(&want)).into());
                        done[i] = true;
                    }
                }
                several => {
                    // entries of one file (a hard link made, the old name not removed yet): the
                    // others go, only when proven entries of this very file and not the one kept
                    let one_file = several.iter().all(|(p, _)| Ident::of(Path::new(p)).is_some_and(|id| id.same_file(&s.ident)));
                    let keep = several.iter().find(|(_, e)| want_entry.as_ref() == Some(e));
                    if one_file && keep.is_some() {
                        for (p, e) in several.iter().filter(|(_, e)| want_entry.as_ref() != Some(e)) {
                            let still = lists.entry(p).as_ref() == Some(e) && links(p) >= 2 && Ident::of(Path::new(p)).is_some_and(|id| id.same_file(&s.ident));
                            if still && std::fs::remove_file(p).is_ok() {
                                moved.push((p.clone(), want.clone()));
                                lists.forget();
                            }
                        }
                        done[i] = true;
                        progress = true;
                    } else {
                        fail(crate::msg!("rename-recover-twice", "{name} is under several names", name = name(&s.from)).into());
                        done[i] = true;
                    }
                }
            }
        }
        if progress {
            continue;
        }
        // a cycle (a → b, b → a): one file out of the way, under its temporary name from the
        // journal (never a name only this recovery knows: stopped there, it would be lost)
        let Some(i) = waiting else { break };
        let Some(p) = places[i].iter().find(|p| is_step(p, &steps[i])).cloned() else { break };
        match steps[i].temporary.as_ref().filter(|t| **t != p && std::fs::symlink_metadata(t).is_err()) {
            Some(t) => match rename::rename_no_replace(Path::new(&p), Path::new(t)) {
                Ok(()) => {
                    moved.push((p, t.clone()));
                    lists.forget();
                }
                Err(e) => {
                    problems.push(format!("{}: {e}", name(&p)));
                    failed[i] = true;
                    done[i] = true;
                }
            },
            None => {
                problems.push(crate::msg!("rename-recover-taken", "{name} is taken by another file", name = name(target(i))).into());
                failed[i] = true;
                done[i] = true;
            }
        }
    }
    // each file where it belongs, under its name exactly as wanted, before the journal goes
    lists.forget();
    for (i, s) in steps.iter().enumerate().filter(|(i, _)| !failed[*i]) {
        let want = target(i);
        if !(is_step(want, s) && lists.entry(want).is_some()) {
            problems.push(crate::msg!("rename-recover-missing", "{name} is not where it was left", name = name(want)).into());
        }
    }
    (moved, problems)
}

// ---------------------------------------------------------------------------------------------
// undo

/// Why an Undo can't be done as asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Refused: nothing changed.
    No(String),
    /// These XMP sidecars changed since the rename: put back only if accepted.
    ModifiedSidecars(Vec<String>),
}

/// The renames that put back the transaction `id` of the library, checked: the transaction is
/// in the log and not undone yet, every renamed file is still there, unchanged and (for
/// pictures) still in the library (`in_library`), and changed sidecars are accepted.
pub fn undo_check(log: &[Record], id: &str, accept_sidecars: bool, in_library: &dyn Fn(&str) -> bool) -> Result<Vec<Move>, Refused> {
    let no = |s: String| Refused::No(s);
    let record = log.iter().find(|r| r.id == id).ok_or_else(|| no(crate::msg!("rename-undo-unknown", "This rename is not known to the library (it can't be undone any more).").into()))?;
    if record.undone_by.is_some() {
        return Err(no(crate::msg!("rename-undo-twice", "This rename was undone already.").into()));
    }
    if record.undoes.is_some() {
        return Err(no(crate::msg!("rename-undo-undo", "An Undo can't be undone: rename the files again instead.").into()));
    }
    let mut moves = vec![];
    let mut changed = vec![];
    for d in record.moves.iter().rev() {
        let now = Ident::of(Path::new(&d.to)).ok_or_else(|| no(crate::msg!("move-missing", "{path} is not there any more.", path = d.to.as_str()).into()))?;
        if d.sidecar {
            // written again since (XMP writers replace the file): only when accepted
            if !now.unchanged(&d.ident) {
                changed.push(d.to.clone());
            }
        } else {
            if !now.unchanged(&d.ident) {
                return Err(no(crate::msg!("rename-undo-changed", "{name} changed since it was renamed: it is left as it is.", name = crate::files::name_of(&d.to)).into()));
            }
            if !in_library(&d.to) {
                return Err(no(crate::msg!("rename-undo-gone", "{name} is not in the library any more.", name = crate::files::name_of(&d.to)).into()));
            }
        }
        moves.push(Move { from: d.to.clone(), to: d.from.clone(), len: now.len, modified: now.modified, id: 0, sidecar: d.sidecar });
    }
    if !changed.is_empty() && !accept_sidecars {
        return Err(Refused::ModifiedSidecars(changed));
    }
    Ok(moves)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("albumcraft-tx-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn s(p: &Path) -> String {
        p.to_string_lossy().into_owned()
    }

    /// A record with content fingerprints is read back from the library file as saved: a lost
    /// record would lose the commit (the files rolled back under notes that moved).
    #[test]
    fn records_with_fingerprints_read_back() {
        let d = tmp("fingerprint-record");
        std::fs::write(d.join("a"), b"AAAA").unwrap();
        let mut ident = Ident::of(&d.join("a")).unwrap();
        ident.sum = fingerprint(&d.join("a"), ident.len).unwrap();
        assert_ne!(ident.sum, 0);
        // above u64::MAX, as most fingerprints are
        ident.sum |= 1 << 127;
        let mut store = crate::library::Store::default();
        let done = Done { from: s(&d.join("a")), to: s(&d.join("b")), ident, sidecar: false };
        log(&mut store.rename_log, Record { id: "x".into(), at: 1, moves: vec![done.clone()], ..Default::default() });
        store.save_to(&d.join("library.json")).unwrap();
        let crate::library::Loaded::Store(back) = crate::library::Store::load_from(&d.join("library.json")) else { panic!("unreadable") };
        assert_eq!(back.rename_log.len(), 1);
        assert_eq!(back.rename_log[0].moves, vec![done]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Set this thread's `NO_FILE_NUMBERS` (from other modules' tests).
    pub(crate) fn set_no_file_numbers(on: bool) {
        NO_FILE_NUMBERS.with(|n| n.set(on));
    }

    thread_local! {
        /// This thread's `Ident::of` (and `rename::file_id_at`) acts as on Windows: no disk and
        /// file numbers.
        pub(super) static NO_FILE_NUMBERS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// Where files have no number (Windows), files of the same size and date are told apart by
    /// their content: a cycle of three such files stopped half way is finished or undone, and a
    /// stranger of the same size and date in the way is never taken for the file renamed.
    #[test]
    fn without_file_numbers_the_content_tells_files_apart() {
        NO_FILE_NUMBERS.with(|n| n.set(true));
        let when = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        let write = |p: &Path, text: &[u8]| {
            std::fs::write(p, text).unwrap();
            std::fs::File::options().write(true).open(p).unwrap().set_modified(when).unwrap();
        };
        for forward in [false, true] {
            let d = tmp(&format!("nonumbers-{forward}"));
            for (n, c) in [("a", b"AAAA"), ("b", b"BBBB"), ("c", b"CCCC")] {
                write(&d.join(n), c);
            }
            let steps = vec![step(&d, "a", Some("t0"), "b"), step(&d, "b", Some("t1"), "c"), step(&d, "c", Some("t2"), "a")];
            assert!(steps.iter().all(|s| s.ident.ino == 0 && s.ident.sum != 0));
            assert!(!steps[0].ident.unchanged(&steps[1].ident), "same size and date, other content");
            std::fs::rename(d.join("a"), d.join("t0")).unwrap();
            std::fs::rename(d.join("b"), d.join("t1")).unwrap();
            std::fs::rename(d.join("c"), d.join("a")).unwrap();
            let (_, problems) = settle("x", &steps, &[forward; 3]);
            assert!(problems.is_empty(), "{problems:?}");
            let read = |n: &str| std::fs::read(d.join(n)).unwrap();
            let want: [(&str, &[u8]); 3] = if forward { [("b", b"AAAA"), ("c", b"BBBB"), ("a", b"CCCC")] } else { [("a", b"AAAA"), ("b", b"BBBB"), ("c", b"CCCC")] };
            for (n, c) in want {
                assert_eq!(read(n), c, "{n} (forward {forward})");
            }
            let _ = std::fs::remove_dir_all(&d);
        }
        let d = tmp("nonumbers-stranger");
        write(&d.join("a"), b"mine");
        let steps = vec![step(&d, "a", None, "b")];
        std::fs::rename(d.join("a"), d.join("b")).unwrap();
        write(&d.join("a"), b"them");
        let (moved, problems) = settle("x", &steps, &[false]);
        assert!(moved.is_empty() && problems.len() == 1, "{problems:?}");
        assert_eq!((std::fs::read(d.join("a")).unwrap(), std::fs::read(d.join("b")).unwrap()), (b"them".to_vec(), b"mine".to_vec()));
        NO_FILE_NUMBERS.with(|n| n.set(false));
        let _ = std::fs::remove_dir_all(&d);
    }

    fn step(d: &Path, from: &str, temp: Option<&str>, to: &str) -> Step {
        let f = d.join(from);
        Step { from: s(&f), temporary: temp.map(|t| s(&d.join(t))), to: s(&d.join(to)), ident: Ident::of(&f).unwrap() }
    }

    #[test]
    fn ids_are_unique_and_long() {
        let a = new_id();
        assert_eq!(a.len(), 32);
        assert_ne!(a, new_id());
    }

    #[test]
    fn a_cycle_stopped_half_way_goes_back_or_forward() {
        // a → b → c → a, stopped after a went to its temporary name and c to a
        for forward in [false, true] {
            let d = tmp(&format!("cycle-{forward}"));
            for (n, c) in [("a", "A"), ("b", "B"), ("c", "C")] {
                std::fs::write(d.join(n), c.repeat(3 + c.len())).unwrap();
            }
            std::fs::write(d.join("b"), b"BBBBB").unwrap();
            std::fs::write(d.join("c"), b"CCCCCCC").unwrap();
            let steps = vec![step(&d, "a", Some("t0"), "b"), step(&d, "b", Some("t1"), "c"), step(&d, "c", Some("t2"), "a")];
            std::fs::rename(d.join("a"), d.join("t0")).unwrap();
            std::fs::rename(d.join("b"), d.join("t1")).unwrap();
            std::fs::rename(d.join("c"), d.join("a")).unwrap();
            let (_, problems) = settle("x", &steps, &[forward; 3]);
            assert!(problems.is_empty(), "{problems:?}");
            let read = |n: &str| std::fs::read(d.join(n)).unwrap();
            if forward {
                assert_eq!((read("b"), read("c"), read("a")), (b"AAAA".to_vec(), b"BBBBB".to_vec(), b"CCCCCCC".to_vec()));
            } else {
                assert_eq!((read("a"), read("b"), read("c")), (b"AAAA".to_vec(), b"BBBBB".to_vec(), b"CCCCCCC".to_vec()));
            }
            let left: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.starts_with('.') || n.starts_with('t')).collect();
            assert!(left.is_empty(), "no temporary name left: {left:?}");
            let _ = std::fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn a_stranger_in_the_way_is_never_moved() {
        let d = tmp("stranger");
        std::fs::write(d.join("a"), b"mine").unwrap();
        let steps = vec![step(&d, "a", None, "b")];
        std::fs::rename(d.join("a"), d.join("b")).unwrap();
        // someone else put a file at the old name meanwhile
        std::fs::write(d.join("a"), b"theirs!").unwrap();
        let (moved, problems) = settle("x", &steps, &[false]);
        assert!(moved.is_empty());
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(std::fs::read(d.join("a")).unwrap(), b"theirs!");
        assert_eq!(std::fs::read(d.join("b")).unwrap(), b"mine");
        // another file in the journal's place is not taken for the one renamed, even of the same
        // size and when the disk gives it the number the removed one had
        std::fs::remove_file(d.join("b")).unwrap();
        std::fs::write(d.join("b"), b"mine").unwrap();
        let later = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        std::fs::File::options().write(true).open(d.join("b")).unwrap().set_modified(later).unwrap();
        let (moved, problems) = settle("x", &steps, &[true]);
        assert!(moved.is_empty() && problems.len() == 1, "{moved:?} {problems:?}");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[cfg(unix)]
    #[test]
    fn a_hard_link_left_half_way_is_finished() {
        let d = tmp("link");
        std::fs::write(d.join("a"), b"pic").unwrap();
        let steps = vec![step(&d, "a", None, "b")];
        std::fs::hard_link(d.join("a"), d.join("b")).unwrap();
        let (_, problems) = settle("x", &steps, &[true]);
        assert!(problems.is_empty());
        assert!(!d.join("a").exists() && d.join("b").exists());
        std::fs::hard_link(d.join("b"), d.join("a")).unwrap();
        let (_, problems) = settle("x", &steps, &[false]);
        assert!(problems.is_empty());
        assert!(d.join("a").exists() && !d.join("b").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn recovery_leaves_live_and_foreign_journals() {
        let d = tmp("live");
        let files = d.join("pics");
        std::fs::create_dir_all(&files).unwrap();
        std::fs::write(files.join("a"), b"pic").unwrap();
        let journals = d.join("journal");
        let tx = Tx::begin(Some(journals.clone()), "/lib.json").unwrap();
        tx.write(&[step(&files, "a", None, "b")]).unwrap();
        std::fs::rename(files.join("a"), files.join("b")).unwrap();
        // still running: left alone
        let r = recover(&journals, "/lib.json", &[], &[]);
        assert_eq!((r.finished, r.moved.len()), (0, 0));
        // another library's: left alone
        let id = tx.id.clone();
        tx.keep();
        let r = recover(&journals, "/other.json", &[], &[]);
        assert_eq!(r.finished, 0);
        // not saved with the library: undone
        let r = recover(&journals, "/lib.json", &[], &[]);
        assert_eq!(r.finished, 1, "{:?}", r.kept);
        assert!(files.join("a").exists() && !files.join("b").exists());
        assert!(!journals.join(format!("{id}.json")).exists() && !journals.join(format!("{id}.lock")).exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn undo_needs_a_known_unchanged_transaction() {
        let d = tmp("undo");
        std::fs::write(d.join("b.jpg"), b"pic").unwrap();
        std::fs::write(d.join("b.jpg.xmp"), b"<x/>").unwrap();
        let done = |from: &str, to: &str, sidecar| Done { from: s(&d.join(from)), to: s(&d.join(to)), ident: Ident::of(&d.join(to)).unwrap(), sidecar };
        let log = vec![Record { id: "t1".into(), moves: vec![done("a.jpg", "b.jpg", false), done("a.jpg.xmp", "b.jpg.xmp", true)], ..Default::default() }];
        let all = |_: &str| true;
        assert!(matches!(undo_check(&log, "nope", false, &all), Err(Refused::No(_))));
        let moves = undo_check(&log, "t1", false, &all).unwrap();
        assert_eq!(moves.len(), 2);
        assert!(moves.iter().all(|m| m.to.ends_with("a.jpg") || m.to.ends_with("a.jpg.xmp")));
        // a picture no longer in the library
        assert!(matches!(undo_check(&log, "t1", false, &|k: &str| !k.ends_with("b.jpg")), Err(Refused::No(_))));
        // the sidecar rewritten (Write notes to XMP): only when accepted
        std::fs::write(d.join("b.jpg.xmp"), b"<x>notes</x>").unwrap();
        assert_eq!(undo_check(&log, "t1", false, &all), Err(Refused::ModifiedSidecars(vec![s(&d.join("b.jpg.xmp"))])));
        assert!(undo_check(&log, "t1", true, &all).is_ok());
        // the picture replaced by another file of the same name: refused even when accepted
        std::fs::remove_file(d.join("b.jpg")).unwrap();
        std::fs::write(d.join("b.jpg"), b"other").unwrap();
        assert!(matches!(undo_check(&log, "t1", true, &all), Err(Refused::No(_))));
        // undone already
        let mut undone = log.clone();
        undone[0].undone_by = Some("t2".into());
        assert!(matches!(undo_check(&undone, "t1", true, &all), Err(Refused::No(_))));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The pictures of the crash test: a cycle a → b → c → a, and d.jpg with its sidecar to e.
    /// Each file holds its first name; each picture's caption is that name too.
    fn crash_library(dir: &Path) -> PathBuf {
        let pics = dir.join("pics");
        std::fs::create_dir_all(&pics).unwrap();
        let mut store = crate::library::Store::default();
        store.roots.push(s(&pics));
        for n in ["a", "b", "c", "d"] {
            let f = pics.join(format!("{n}.jpg"));
            image::RgbImage::from_pixel(8, 8, image::Rgb([shade(n), 0, 0])).save(&f).unwrap();
            store.meta.entry(s(&f)).or_default().caption = n.into();
        }
        std::fs::write(pics.join("d.jpg.xmp"), b"<x>d</x>").unwrap();
        // a camera whose counter the rename moves (camera numbering)
        store.camera_profiles.push(crate::camera_numbers::Profile { id: 1, name: "Cam".into(), counter: Some(crash_counter(1)), ..Default::default() });
        store.save_to(&dir.join("library.json")).unwrap();
        pics
    }

    /// A red each first name's picture is painted with, far apart (JPEG changes them a little).
    fn shade(name: &str) -> u8 {
        match name {
            "a" => 30,
            "b" => 100,
            "c" => 170,
            _ => 240,
        }
    }

    /// The camera's counter before the crash test's rename (frame 1) and after it (frame 9).
    fn crash_counter(frame: u32) -> crate::camera_numbers::Counter {
        crate::camera_numbers::Counter { cycle: 2, frame, taken: Some(frame as i64 * 100) }
    }

    fn crash_moves(pics: &Path) -> Vec<Move> {
        let mv = |a: &str, b: &str, sidecar| {
            let id = Ident::of(&pics.join(a)).unwrap();
            Move { from: s(&pics.join(a)), to: s(&pics.join(b)), len: id.len, modified: id.modified, id: 0, sidecar }
        };
        vec![mv("a.jpg", "b.jpg", false), mv("b.jpg", "c.jpg", false), mv("c.jpg", "a.jpg", false), mv("d.jpg", "e.jpg", false), mv("d.jpg.xmp", "e.jpg.xmp", true)]
    }

    /// The child of `a_rename_stopped_at_any_step_is_finished_or_undone`: one transaction,
    /// stopped at step ALBUMCRAFT_CRASH_AT as a crash would.
    #[test]
    #[ignore]
    fn crash_child() {
        let (Ok(dir), Ok(at)) = (std::env::var("ALBUMCRAFT_CRASH_DIR"), std::env::var("ALBUMCRAFT_CRASH_AT")) else { return };
        crate::rename::crash::AT.store(at.parse().unwrap(), std::sync::atomic::Ordering::SeqCst);
        NO_FILE_NUMBERS.with(|n| n.set(std::env::var_os("ALBUMCRAFT_CRASH_NO_NUMBERS").is_some()));
        let dir = PathBuf::from(dir);
        let mut h = crate::commands::Headless::open(dir.join("library.json")).unwrap();
        let group = (s(&dir.join("pics")), "e".to_string());
        let numbered = crate::camera_numbers::Numbered { places: [(group.clone(), crash_counter(9))].into_iter().collect(), before: Some(crash_counter(1)), ..Default::default() };
        let groups: std::collections::HashSet<(String, String)> = [group].into_iter().collect();
        let ex = crate::rename::apply_counting(&mut h, &crash_moves(&dir.join("pics")), &groups, Some((1, &numbered)));
        assert!(ex.error.is_none(), "{ex:?}");
        assert!(ex.counter.is_some(), "{ex:?}");
        std::process::exit(0);
    }

    /// Stopped after the journal, after each rename, after the notes moved, after the library
    /// was saved and after the journal went: the next start (here, opening the library) leaves
    /// every file under its old name with its old notes, or under its new name with its notes,
    /// never a mix, nothing under a temporary name and no journal.
    #[test]
    fn a_rename_stopped_at_any_step_is_finished_or_undone() {
        // with file numbers, and as on Windows without them (the content tells the files apart)
        for numbers in [true, false] {
            stopped_at_any_step(numbers);
        }
    }

    fn stopped_at_any_step(numbers: bool) {
        let Ok(exe) = std::env::current_exe() else { return };
        NO_FILE_NUMBERS.with(|n| n.set(!numbers));
        let mut stops = 0;
        let mut finished = false;
        for at in 1..40 {
            let dir = tmp(&format!("crash-{at}-{numbers}"));
            let pics = crash_library(&dir);
            let mut child = std::process::Command::new(&exe);
            child.args(["--exact", "rename_tx::tests::crash_child", "--ignored", "--test-threads=1", "--quiet"]).env("ALBUMCRAFT_CRASH_DIR", &dir).env("ALBUMCRAFT_CRASH_AT", at.to_string());
            if !numbers {
                child.env("ALBUMCRAFT_CRASH_NO_NUMBERS", "1");
            }
            let out = child.output().unwrap();
            match out.status.code() {
                Some(86) => stops += 1,
                Some(0) => finished = true,
                other => panic!("the child failed at step {at} ({other:?}): {}", String::from_utf8_lossy(&out.stdout)),
            }
            let h = crate::commands::Headless::open(dir.join("library.json")).unwrap();
            let committed = h.store.rename_log.len() == 1;
            // the camera's counter is saved with the rename's record, never without it
            let counter = h.store.camera_profiles[0].counter;
            assert_eq!(counter, Some(crash_counter(if committed { 9 } else { 1 })), "step {at}: the counter (committed {committed})");
            if committed {
                let change = h.store.rename_log[0].counter.clone();
                assert_eq!(change.map(|c| (c.before, c.after)), Some((Some(crash_counter(1)), Some(crash_counter(9)))), "step {at}: the record keeps the change");
            }
            let want: &[(&str, &str)] =
                if committed { &[("b.jpg", "a"), ("c.jpg", "b"), ("a.jpg", "c"), ("e.jpg", "d")] } else { &[("a.jpg", "a"), ("b.jpg", "b"), ("c.jpg", "c"), ("d.jpg", "d")] };
            for (name, first) in want {
                let f = pics.join(name);
                let red = image::open(&f).unwrap_or_else(|e| panic!("step {at}: {name}: {e}")).to_rgb8().get_pixel(0, 0)[0];
                assert!(red.abs_diff(shade(first)) < 10, "step {at}: {name} holds {first}'s picture (committed {committed}, red {red})");
                assert_eq!(h.store.meta.get(&s(&f)).map(|m| m.caption.as_str()), Some(*first), "step {at}: the notes of {name}");
            }
            let xmp = if committed { "e.jpg.xmp" } else { "d.jpg.xmp" };
            assert_eq!(std::fs::read(pics.join(xmp)).unwrap(), b"<x>d</x>", "step {at}");
            let mut left: Vec<String> = std::fs::read_dir(&pics).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
            left.sort();
            assert_eq!(left.len(), 5, "step {at}: {left:?}");
            let journals = journal_dir(&dir.join("library.json"));
            assert!(std::fs::read_dir(&journals).map(|d| d.count()).unwrap_or(0) == 0, "step {at}: the journal is gone");
            let _ = std::fs::remove_dir_all(&dir);
            if finished {
                assert!(committed);
                break;
            }
        }
        assert!(finished, "the transaction ends");
        // the journal, 8 renames (3 out of the way, 2 straight, 3 home), notes, saved, journal gone
        assert_eq!(stops, 12);
        NO_FILE_NUMBERS.with(|n| n.set(false));
    }

    /// The renames on a real disk, such as a memory card's exFAT (`ALBUMCRAFT_RENAME_DIR=<an
    /// empty folder on it> cargo test -p albumcraft-core real_disk_renames -- --ignored
    /// --nocapture`): a cycle, a case-only change, a name taken, a rename stopped half way.
    #[test]
    #[ignore]
    fn real_disk_renames() {
        let Ok(root) = std::env::var("ALBUMCRAFT_RENAME_DIR") else { return };
        let d = PathBuf::from(root).join(format!("albumcraft-rename-check-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let native = {
            std::fs::write(d.join("probe1"), b"1").unwrap();
            std::fs::write(d.join("probe2"), b"2").unwrap();
            let r = crate::rename::rename_no_replace(&d.join("probe1"), &d.join("probe2"));
            println!("rename onto a taken name: {r:?}");
            assert!(r.is_err() && std::fs::read(d.join("probe2")).unwrap() == b"2", "never replaced");
            let r = crate::rename::rename_no_replace(&d.join("probe1"), &d.join("probe3"));
            println!("rename to a free name: {r:?}");
            let _ = std::fs::remove_file(d.join("probe2"));
            let _ = std::fs::remove_file(d.join("probe3"));
            let _ = std::fs::remove_file(d.join("probe1"));
            r.is_ok()
        };
        if !native {
            println!("this disk has no safe rename: batch renames are refused there");
            let _ = std::fs::remove_dir_all(&d);
            return;
        }
        for (n, c) in [("a.jpg", "A"), ("b.jpg", "BB"), ("c.jpg", "CCC"), ("Case.jpg", "D")] {
            std::fs::write(d.join(n), c).unwrap();
        }
        let mv = |a: &str, b: &str| {
            let id = Ident::of(&d.join(a)).unwrap();
            Move { from: s(&d.join(a)), to: s(&d.join(b)), len: id.len, modified: id.modified, id: 0, sidecar: false }
        };
        let tx = Tx::begin(Some(d.join(".journal")), "real").unwrap();
        let ex = crate::rename::execute(&[mv("a.jpg", "b.jpg"), mv("b.jpg", "c.jpg"), mv("c.jpg", "a.jpg"), mv("Case.jpg", "case.jpg")], &tx);
        tx.finish();
        assert!(ex.error.is_none(), "{ex:?}");
        let read = |n: &str| std::fs::read_to_string(d.join(n)).unwrap();
        assert_eq!((read("b.jpg"), read("c.jpg"), read("a.jpg")), ("A".into(), "BB".into(), "CCC".into()));
        let names: Vec<String> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert!(names.contains(&"case.jpg".to_string()) && !names.contains(&"Case.jpg".to_string()), "{names:?}");
        // a name taken: nothing moves
        let tx = Tx::begin(Some(d.join(".journal")), "real").unwrap();
        let ex = crate::rename::execute(&[mv("a.jpg", "x.jpg"), mv("b.jpg", "c.jpg")], &tx);
        tx.finish();
        assert!(ex.error.is_some() && ex.done.is_empty());
        // stopped half way through a swap: put back from the journal
        let tx = Tx::begin(Some(d.join(".journal")), "real").unwrap();
        let count = std::cell::Cell::new(0);
        let ex = crate::rename::execute_with(&[mv("a.jpg", "b.jpg"), mv("b.jpg", "a.jpg")], &tx, &|_, _| {}, &|a, b| {
            count.set(count.get() + 1);
            if count.get() >= 3 { Err(std::io::Error::other("unplugged")) } else { crate::rename::rename_no_replace(a, b) }
        });
        assert!(!ex.stranded.is_empty(), "{ex:?}");
        tx.keep();
        let r = recover(&d.join(".journal"), "real", &[], &[]);
        assert_eq!(r.finished, 1, "{:?}", r.kept);
        assert_eq!((read("b.jpg"), read("a.jpg")), ("A".into(), "CCC".into()));
        println!("ok: {}", d.display());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_log_keeps_the_newest() {
        let mut list = vec![];
        for i in 0..(LOG_LIMIT + 5) {
            log(&mut list, Record { id: i.to_string(), ..Default::default() });
        }
        assert_eq!(list.len(), LOG_LIMIT);
        assert_eq!(list[0].id, "5");
    }
}
