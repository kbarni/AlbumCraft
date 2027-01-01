//! Saving the library when another AlbumCraft (a second window, `--mcp` without a window) saved
//! it since it was read: nobody's changes are written over unseen.
//!
//! A `Store` keeps the library file as it last read or wrote it (`Base`). `save` takes the
//! library's lock (`.<file name>.lock` beside it, an OS file lock held only while the file is
//! compared and written) and looks at the file: still the same, it is written as always;
//! changed, the two sets of changes are brought together, each found by comparing with the base:
//! pictures, folders, albums, tags and settings changed on one side only keep that change, and
//! lists of names take what either side added or removed. Where both changed the same value
//! differently, the one being saved (the newer) is kept, and the file as the other left it is
//! first copied beside the library (`Saved::copy`), so nothing is lost.
//!
//! What others changed is not shown by a window already open: it stays in the file, and the
//! window's later saves keep it there (the base is what the window holds, not the file).

use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The library file as a `Store` last read or wrote it, and which file that was. Shared with the
/// thread that writes (`share`); a copied `Store` has its own.
#[derive(Default)]
pub struct Base(Arc<Mutex<Option<Known>>>);

#[derive(Clone)]
struct Known {
    path: PathBuf,
    bytes: Arc<Vec<u8>>,
}

impl Clone for Base {
    fn clone(&self) -> Base {
        Base(Arc::new(Mutex::new(self.get())))
    }
}

impl std::fmt::Debug for Base {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Base")
    }
}

impl Base {
    /// The same base, for the thread that saves.
    pub fn share(&self) -> Base {
        Base(self.0.clone())
    }

    fn get(&self) -> Option<Known> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// The library is now `bytes` in `path`, as far as this `Store` knows.
    pub(crate) fn set(&self, path: &Path, bytes: Vec<u8>) {
        *self.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(Known { path: path.to_path_buf(), bytes: Arc::new(bytes) });
    }

    fn of(&self, path: &Path) -> Option<Arc<Vec<u8>>> {
        self.get().filter(|k| k.path == path).map(|k| k.bytes)
    }
}

/// What a save did.
#[derive(Debug, Default, PartialEq)]
pub struct Saved {
    /// Both sides had changed the same thing: the library as the other one left it is here.
    pub copy: Option<PathBuf>,
}

/// The library's lock, held until dropped. None on a disk that has no locks (some network
/// shares): the library is saved there all the same, as before.
pub struct Held {
    _file: Option<std::fs::File>,
}

/// Wait for the lock every AlbumCraft holds while it writes the library file `path`.
pub fn lock(path: &Path) -> Result<Held, String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let at = dir.join(format!(".{}.lock", path.file_name().unwrap_or_default().to_string_lossy()));
    let file = std::fs::OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&at).map_err(|e| format!("{}: {e}", at.display()))?;
    match file.lock() {
        Ok(()) => Ok(Held { _file: Some(file) }),
        Err(e) if e.kind() == std::io::ErrorKind::Unsupported => Ok(Held { _file: None }),
        Err(e) => Err(format!("{}: {e}", at.display())),
    }
}

/// Write `bytes` (a `Store::snapshot`) to the library file `path`, with what others changed
/// there since `base` (see the module's documentation).
pub fn save(path: &Path, bytes: Vec<u8>, base: &Base) -> Result<Saved, String> {
    let _held = lock(path)?;
    let (merged, saved) = with_changes(path, &bytes, base)?;
    crate::library::write_library(path, merged.as_deref().unwrap_or(&bytes))?;
    base.set(path, bytes);
    Ok(saved)
}

/// The library file was there when this `Store` read it and is gone: moved to another folder,
/// or removed.
pub fn is_gone(path: &Path, base: &Base) -> bool {
    base.of(path).is_some() && std::fs::symlink_metadata(path).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
}

/// `bytes` with what others changed in `path` since `base` (None: nothing). The caller holds
/// the lock.
pub(crate) fn with_changes(path: &Path, bytes: &[u8], base: &Base) -> Result<(Option<Vec<u8>>, Saved), String> {
    let now = match std::fs::read(path) {
        Ok(now) => now,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok((None, Saved::default())),
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let base = base.of(path);
    if now == bytes || base.as_ref().is_some_and(|b| **b == now) {
        return Ok((None, Saved::default()));
    }
    let unusable = || -> String { crate::msg!("library-changed-unusable", "{path} was changed by another program and can't be read any more: it was not written over.", path = path.display().to_string()).into() };
    let theirs: Value = serde_json::from_slice(&now).map_err(|_| unusable())?;
    // a newer AlbumCraft's library is never written over
    if !theirs.is_object() || theirs.get("version").and_then(Value::as_u64).unwrap_or(0) > crate::library::FORMAT_VERSION as u64 {
        return Err(unusable());
    }
    let mine: Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
    // never read: what a new library holds, so that only what was set counts as a change
    let base: Value = match base {
        Some(b) => serde_json::from_slice(&b).map_err(|e| e.to_string())?,
        None => serde_json::to_value(crate::library::Store::default()).map_err(|e| e.to_string())?,
    };
    let mut clash = false;
    let merged = merge(&LIBRARY, Some(&base), Some(&mine), Some(&theirs), &mut clash).unwrap_or(mine);
    let merged = serde_json::to_vec(&merged).map_err(|e| e.to_string())?;
    // never write what can't be read back
    serde_json::from_slice::<crate::library::Store>(&merged).map_err(|e| e.to_string())?;
    let copy = if clash { Some(keep_copy(path, &now)?) } else { None };
    Ok((Some(merged), Saved { copy }))
}

/// The library as another AlbumCraft left it, beside it under a name of its own.
fn keep_copy(path: &Path, bytes: &[u8]) -> Result<PathBuf, String> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut n = 1;
    loop {
        let more = if n > 1 { format!("-{n}") } else { String::new() };
        let copy = path.with_file_name(format!("{stem}.other-{stamp}{more}.json"));
        match craft_atomic::write_new(&copy, bytes) {
            Ok(_) => return Ok(copy),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 1000 => n += 1,
            Err(e) => return Err(format!("{}: {e}", copy.display())),
        }
    }
}

/// How a value of the library is brought together when both sides changed it.
enum Kind {
    /// As a whole: one side's or the other's.
    Whole,
    /// Only a record of what happened (each side dates an import it applies itself): mine.
    Mine,
    /// How far something got: the further of the two.
    Highest,
    /// A list without an order that matters: what either side added or removed.
    Set,
    /// Each entry by its name.
    Map(&'static Kind),
    /// The fields named here each their own way, the others as a whole.
    Fields(&'static [(&'static str, Kind)]),
    /// A list of records, known by these fields.
    Records(&'static [&'static str], &'static Kind),
}

const LIBRARY: Kind = Kind::Fields(&[
    ("roots", Kind::Set),
    ("excluded", Kind::Set),
    ("meta", Kind::Map(&Kind::Fields(&[("tags", Kind::Set), ("not_tags", Kind::Set), ("people", Kind::Set)]))),
    ("albums", Kind::Records(&["name", "server"], &Kind::Fields(&[("keys", Kind::Set)]))),
    ("smart_albums", Kind::Records(&["id"], &Kind::Fields(&[]))),
    ("folder_notes", Kind::Map(&Kind::Whole)),
    ("folder_captions", Kind::Map(&Kind::Whole)),
    ("imported_ini", Kind::Set),
    ("closed_sections", Kind::Set),
    ("tag_parents", Kind::Map(&Kind::Whole)),
    ("info_sections", Kind::Map(&Kind::Whole)),
    ("unstacked", Kind::Set),
    ("stack_covers", Kind::Set),
    ("lut_presets", Kind::Records(&["id"], &Kind::Fields(&[]))),
    ("person_names", Kind::Map(&Kind::Whole)),
    ("person_texts", Kind::Map(&Kind::Whole)),
    ("person_merged", Kind::Map(&Kind::Whole)),
    ("refused_names", Kind::Set),
    ("refused_merges", Kind::Set),
    ("hidden_groups", Kind::Set),
    ("faces_excluded", Kind::Set),
    ("xmp_seen", Kind::Map(&Kind::Whole)),
    ("rename_presets", Kind::Records(&["name"], &Kind::Fields(&[]))),
    ("camera_profiles", Kind::Records(&["id"], &Kind::Fields(&[("history", Kind::Mine)]))),
    ("rename_log", Kind::Records(&["id"], &Kind::Fields(&[]))),
    ("rename_log_unreadable", Kind::Set),
    ("imports", Kind::Fields(&[("imports", Kind::Map(&Kind::Fields(&[("commits", Kind::Highest), ("done", Kind::Highest)])))])),
]);

/// `mine` and `theirs`, both made from `base` (None: not there). `clash`: both changed the same
/// thing differently, and mine was taken.
fn merge(kind: &Kind, base: Option<&Value>, mine: Option<&Value>, theirs: Option<&Value>, clash: &mut bool) -> Option<Value> {
    if mine == theirs || theirs == base {
        return mine.cloned();
    }
    if mine == base {
        return theirs.cloned();
    }
    let whole = |clash: &mut bool| {
        *clash = true;
        mine.cloned()
    };
    match kind {
        Kind::Whole => whole(clash),
        Kind::Mine => mine.cloned(),
        Kind::Highest => {
            let n = |v: Option<&Value>| v.and_then(|v| v.as_u64().or(v.as_bool().map(u64::from)));
            if n(theirs) > n(mine) { theirs.cloned() } else { mine.cloned() }
        }
        Kind::Set => {
            let list = |v: Option<&Value>| v.map_or(Some(vec![]), |v| v.as_array().cloned());
            let (Some(b), Some(m), Some(t)) = (list(base), list(mine), list(theirs)) else { return whole(clash) };
            let mut out: Vec<Value> = m.iter().filter(|v| t.contains(v) || !b.contains(v)).cloned().collect();
            out.extend(t.iter().filter(|v| !b.contains(v) && !m.contains(v)).cloned());
            Some(Value::Array(out))
        }
        Kind::Map(_) | Kind::Fields(_) => {
            let none = Map::new();
            let map = |v: Option<&'_ Value>| -> Option<Map<String, Value>> { v.map_or(Some(none.clone()), |v| v.as_object().cloned()) };
            // one side removed it whole (a picture moved, an album deleted), the other changed it
            if base.is_some() && (mine.is_none() || theirs.is_none()) {
                return whole(clash);
            }
            let (Some(b), Some(m), Some(t)) = (map(base), map(mine), map(theirs)) else { return whole(clash) };
            let mut out = Map::new();
            for k in m.keys().chain(t.keys().filter(|k| !m.contains_key(*k))) {
                let kind = match kind {
                    Kind::Map(each) => each,
                    Kind::Fields(named) => named.iter().find(|(n, _)| n == k).map_or(&Kind::Whole, |(_, kind)| kind),
                    _ => &Kind::Whole,
                };
                if let Some(v) = merge(kind, b.get(k), m.get(k), t.get(k), clash) {
                    out.insert(k.clone(), v);
                }
            }
            Some(Value::Object(out))
        }
        Kind::Records(by, each) => {
            let records = |v: Option<&Value>| -> Option<Vec<(String, Value)>> {
                let list = v.map_or(Some(vec![]), |v| v.as_array().cloned())?;
                let named: Vec<(String, Value)> = list.into_iter().map(|r| (by.iter().map(|f| r.get(f).unwrap_or(&Value::Null).to_string()).collect::<Vec<_>>().join("\n"), r)).collect();
                // two of one name can't be told apart
                let names: std::collections::HashSet<&String> = named.iter().map(|(n, _)| n).collect();
                (names.len() == named.len()).then_some(named)
            };
            let (Some(b), Some(m), Some(t)) = (records(base), records(mine), records(theirs)) else { return whole(clash) };
            let find = |list: &[(String, Value)], n: &str| list.iter().find(|(name, _)| name == n).map(|(_, r)| r.clone());
            let names = m.iter().chain(t.iter().filter(|(n, _)| !m.iter().any(|(x, _)| x == n)));
            Some(Value::Array(names.filter_map(|(n, _)| merge(each, find(&b, n).as_ref(), find(&m, n).as_ref(), find(&t, n).as_ref(), clash)).collect()))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::library::{Album, Loaded, Store};
    use std::path::{Path, PathBuf};

    fn folder(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("albumcraft-saving-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn read(path: &Path) -> Store {
        match Store::load_from(path) {
            Loaded::Store(s) => *s,
            other => panic!("{other:?}"),
        }
    }

    fn copies(d: &Path) -> Vec<PathBuf> {
        std::fs::read_dir(d).unwrap().flatten().map(|e| e.path()).filter(|p| p.to_string_lossy().contains(".other-")).collect()
    }

    #[test]
    fn changes_of_two_writers_are_both_kept() {
        let d = folder("both");
        let path = d.join("library.json");
        let mut first = Store::default();
        first.meta.entry("/p/a.jpg".into()).or_default().tags = vec!["old".into(), "sea".into()];
        first.albums.push(Album::new("Shared", vec!["/p/a.jpg".into()]));
        first.albums.push(Album::new("Gone", vec![]));
        first.save_to(&path).unwrap();
        let (mut a, mut b) = (read(&path), read(&path));
        a.albums.push(Album::new("Album A", vec![]));
        a.albums[0].keys.push("/p/b.jpg".into());
        a.meta.get_mut("/p/a.jpg").unwrap().rating = 4;
        a.meta.get_mut("/p/a.jpg").unwrap().tags = vec!["sea".into(), "summer".into()];
        b.albums.retain(|x| x.name != "Gone");
        b.albums.push(Album::new("Album B", vec![]));
        b.albums[0].keys.push("/p/c.jpg".into());
        b.meta.get_mut("/p/a.jpg").unwrap().caption = "Beach".into();
        b.meta.get_mut("/p/a.jpg").unwrap().tags.push("wind".into());
        b.meta.entry("/p/n.jpg".into()).or_default().rating = 2;
        b.theme = "dark".into();
        a.save_to(&path).unwrap();
        b.save_to(&path).unwrap();
        // a late save of the first one, which never saw the second one's changes
        a.language = "fr".into();
        a.save_to(&path).unwrap();
        for _ in 0..2 {
            let s = read(&path);
            let mut names: Vec<&str> = s.albums.iter().map(|x| x.name.as_str()).collect();
            names.sort_unstable();
            assert_eq!(names, ["Album A", "Album B", "Shared"]);
            let shared = s.albums.iter().find(|x| x.name == "Shared").unwrap();
            assert_eq!(shared.keys.len(), 3, "{:?}", shared.keys);
            let m = &s.meta["/p/a.jpg"];
            assert_eq!((m.rating, m.caption.as_str()), (4, "Beach"));
            let mut tags = m.tags.clone();
            tags.sort_unstable();
            assert_eq!(tags, ["sea", "summer", "wind"]);
            assert_eq!(s.meta["/p/n.jpg"].rating, 2);
            assert_eq!((s.theme.as_str(), s.language.as_str()), ("dark", "fr"));
        }
        assert!(copies(&d).is_empty());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_same_value_changed_twice_keeps_a_copy() {
        let d = folder("clash");
        let path = d.join("library.json");
        Store::default().save_to(&path).unwrap();
        let (mut a, mut b) = (read(&path), read(&path));
        a.meta.entry("/p/a.jpg".into()).or_default().caption = "One".into();
        b.meta.entry("/p/a.jpg".into()).or_default().caption = "Two".into();
        a.save_to(&path).unwrap();
        b.save_to(&path).unwrap();
        assert_eq!(read(&path).meta["/p/a.jpg"].caption, "Two");
        let kept = copies(&d);
        assert_eq!(kept.len(), 1);
        assert_eq!(read(&kept[0]).meta["/p/a.jpg"].caption, "One");
        // said once: the next save has nothing new to keep
        b.meta.get_mut("/p/a.jpg").unwrap().rating = 1;
        b.save_to(&path).unwrap();
        assert_eq!(copies(&d).len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A library that appeared after the start of a window that found none.
    #[test]
    fn a_library_made_meanwhile_is_not_written_over() {
        let d = folder("fresh");
        let path = d.join("library.json");
        let mut late = Store::default();
        let mut early = Store::default();
        early.albums.push(Album::new("Early", vec![]));
        early.theme = "dark".into();
        early.save_to(&path).unwrap();
        late.albums.push(Album::new("Late", vec![]));
        late.save_to(&path).unwrap();
        let s = read(&path);
        assert_eq!(s.albums.len(), 2);
        assert_eq!(s.theme, "dark");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_unreadable_or_newer_library_is_not_written_over() {
        let d = folder("unusable");
        let path = d.join("library.json");
        Store::default().save_to(&path).unwrap();
        let mut a = read(&path);
        a.theme = "dark".into();
        for other in ["{ broken".to_string(), format!(r#"{{"version":{}}}"#, crate::library::FORMAT_VERSION + 1)] {
            std::fs::write(&path, &other).unwrap();
            assert!(a.save_to(&path).is_err());
            assert_eq!(std::fs::read_to_string(&path).unwrap(), other);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn many_writers_at_once_lose_nothing() {
        let d = folder("many");
        let path = d.join("library.json");
        Store::default().save_to(&path).unwrap();
        std::thread::scope(|s| {
            for w in 0..6 {
                let path = &path;
                s.spawn(move || {
                    for i in 0..5 {
                        let mut store = read(path);
                        store.albums.push(Album::new(format!("{w}-{i}"), vec![]));
                        store.save_to(path).unwrap();
                    }
                });
            }
        });
        assert_eq!(read(&path).albums.len(), 30);
        let _ = std::fs::remove_dir_all(&d);
    }
}
