//! Keeping the notes in step with the pictures' XMP (`xmp.rs`).
//!
//! - Reading: after a scan, `index` reads the XMP of the pictures whose file or sidecar changed
//!   since last time (`Seen` stamps) on a thread of its own and sends what it found. The window
//!   applies it with `apply`: the first time a picture's XMP is seen it only fills what the
//!   notes don't have; afterwards each field that changed in the XMP since it was last seen
//!   replaces the notes' value, field by field.
//! - Writing: `to_write` gives the notes to put in a picture's XMP; `write` puts them there
//!   (sidecar, or the packet inside the file, see `xmp::write_for`) and returns the new `Seen`.

use crate::library::{Flag, MAX_RATING, Meta};
use crate::tags::key;
use crate::xmp::{self, XmpNotes};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// A file's date (seconds) and size, to tell when it changed.
pub type Stamp = (i64, u64);

/// What AlbumCraft last read from, or wrote to, a picture's XMP (`Store.xmp_seen`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Seen {
    /// The picture file when it was read.
    pub file: Stamp,
    /// Its sidecar, when it had one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidecar: Option<Stamp>,
    /// What its XMP said (normalized).
    pub notes: XmpNotes,
    /// A write succeeded but could not be verified. Keep this observation for comparison.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub retry: bool,
}

/// A successful observation by the index. None means the picture has no XMP notes.
#[derive(Clone, Debug)]
pub struct Read {
    pub key: String,
    pub file: Stamp,
    pub sidecar: Option<Stamp>,
    pub notes: Option<XmpNotes>,
    pub partial: bool,
}

/// The last complete and partial observations supplied by the library.
#[derive(Default)]
pub struct Known {
    pub complete: HashMap<String, (Stamp, Option<Stamp>)>,
    pub recovered: HashMap<String, Stamp>,
    pub retry: HashSet<String>,
}

fn stamp_of(path: &Path) -> Option<Stamp> {
    let m = std::fs::metadata(path).ok()?;
    let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    Some((t, m.len()))
}

/// Where `index` remembers the pictures that had no XMP (and no sidecar), so they aren't read
/// again while they don't change: only a cache.
pub fn none_cache_path() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join("AlbumCraft").join("xmp-none.json"))
}

/// Read the XMP of these pictures (key, date, size) where it may have changed since `seen`
/// (the stamps last seen, by key), handing batches to `send` (false: stop) until `stop`.
/// Returns the number of failed reads, or zero when cancelled.
/// Pictures whose file and sidecar are as last seen are not read and not sent, nor are those
/// `cache` knows had no XMP at the same date and size.
pub fn index(files: Vec<(String, i64, u64)>, seen: Known, cache: Option<PathBuf>, send: &dyn Fn(Vec<Read>) -> bool, stop: Arc<AtomicBool>) -> usize {
    let old_none: HashMap<String, Stamp> = cache.as_deref().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let mut none: HashMap<String, Stamp> = HashMap::new();
    // one listing per folder to find the sidecars, rather than a file test per picture
    let mut listings: HashMap<PathBuf, Option<HashSet<PathBuf>>> = HashMap::new();
    let mut batch = vec![];
    let mut last_send = std::time::Instant::now();
    let mut read_any = false;
    let mut failed = 0;
    let mut failure = |path: &Path, error: &str| {
        failed += 1;
        if failed <= 5 {
            eprintln!("XMP read failed for {path:?}: {error}");
        }
    };
    for (key, modified, bytes) in files {
        if stop.load(Ordering::Relaxed) {
            return 0;
        }
        if key.starts_with(crate::imaging::SAMPLE_PREFIX) {
            continue;
        }
        let pic = Path::new(&key);
        let Some(dir) = pic.parent() else { continue };
        let names = listings.entry(dir.to_path_buf()).or_insert_with(|| {
            let mut names = HashSet::new();
            for entry in std::fs::read_dir(dir).ok()? {
                let path = entry.ok()?.path();
                if path.extension().is_some_and(|x| x.eq_ignore_ascii_case("xmp")) {
                    names.insert(path);
                }
            }
            Some(names)
        });
        let Some(names) = names else {
            failure(pic, "could not list the picture folder");
            continue;
        };
        let sidecar = xmp::sidecar_of(pic, &|p| names.contains(p));
        let side_stamp = match sidecar.as_deref() {
            Some(path) => {
                let Some(stamp) = stamp_of(path) else {
                    failure(path, "could not read the file attributes");
                    continue;
                };
                Some(stamp)
            }
            None => None,
        };
        let file = (modified, bytes);
        let known = seen.complete.get(&key);
        let retry = seen.retry.contains(&key);
        if (sidecar.is_none() && seen.recovered.get(&key) == Some(&file)) || (!retry && known == Some(&(file, side_stamp))) {
            continue;
        }
        if !retry && known.is_none() && side_stamp.is_none() && old_none.get(&key) == Some(&file) {
            none.insert(key, file);
            continue;
        }
        read_any = true;
        // a hostile file must not stop the index
        let source = sidecar.as_deref().unwrap_or(pic);
        let found = match std::panic::catch_unwind(|| xmp::read_for(pic, sidecar.as_deref())) {
            Ok(Ok(found)) => found,
            Ok(Err(error)) => {
                failure(source, &error);
                continue;
            }
            Err(_) => {
                failure(source, "unexpected error");
                continue;
            }
        };
        if sidecar.as_deref().and_then(stamp_of) != side_stamp {
            failure(source, "the sidecar changed while it was being read");
            continue;
        }
        if !found.partial && found.notes.is_none() && side_stamp.is_none() {
            none.insert(key.clone(), file);
            if known.is_none() && !retry {
                continue;
            }
        }
        batch.push(Read { key, file, sidecar: side_stamp, notes: found.notes, partial: found.partial });
        if batch.len() >= 256 || last_send.elapsed().as_millis() > 250 {
            if !send(std::mem::take(&mut batch)) {
                return 0;
            }
            last_send = std::time::Instant::now();
        }
    }
    if !batch.is_empty() && !send(batch) {
        return 0;
    }
    if let Some(p) = cache
        && (read_any || none.len() != old_none.len())
        && let Ok(json) = serde_json::to_vec(&none)
    {
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = craft_atomic::atomic_write(&p, &json);
    }
    if stop.load(Ordering::Relaxed) { 0 } else { failed }
}

/// Apply what a picture's XMP says now (`new`) to its notes, given what it said when last seen
/// (`old`, None the first time). Returns whether the notes changed. The tags' hierarchy is
/// learnt separately (`learn_hierarchy`).
pub fn apply(meta: &mut Meta, new: &XmpNotes, old: Option<&XmpNotes>) -> bool {
    let before = meta.clone();
    match old {
        None => fill(meta, new),
        Some(old) => changes(meta, new, old),
    }
    *meta != before
}

/// The first time: only what the notes don't have yet.
fn fill(meta: &mut Meta, new: &XmpNotes) {
    if meta.flag == Flag::None {
        match (new.flag, new.rating) {
            (Some(f), _) => meta.flag = f,
            (None, Some(-1)) => meta.flag = Flag::Reject,
            _ => {}
        }
    }
    if meta.rating == 0
        && let Some(r) = new.rating.filter(|r| *r > 0)
    {
        meta.rating = (r as u8).min(MAX_RATING);
    }
    if meta.caption.trim().is_empty()
        && let Some(c) = &new.caption
    {
        meta.caption = c.clone();
    }
    if let Some(tags) = &new.tags {
        add_missing(&mut meta.tags, leaves(tags));
    }
    if let Some(people) = &new.people {
        add_missing(&mut meta.people, people.clone());
    }
    if meta.place.is_none()
        && let Some([lat, lon]) = new.gps
        && let Some(at) = crate::geo::LatLon::new(lat, lon)
    {
        meta.place = Some(crate::geo::Place::set(at, ""));
    }
    if meta.edits.is_empty()
        && let Some(e) = &new.edits
    {
        meta.edits = e.clone();
    }
    if meta.taken.is_none() {
        meta.taken = new.date;
    }
}

/// Later: each field that changed in the XMP replaces the notes' value.
fn changes(meta: &mut Meta, new: &XmpNotes, old: &XmpNotes) {
    if new.rating != old.rating || new.flag != old.flag {
        let flag = match (new.flag, new.rating) {
            (Some(f), _) => f,
            (None, Some(-1)) => Flag::Reject,
            // the XMP no longer says rejected
            (None, _) if meta.flag == Flag::Reject && old.rating == Some(-1) => Flag::None,
            (None, _) => meta.flag,
        };
        meta.flag = flag;
        if new.rating != old.rating {
            meta.rating = new.rating.filter(|r| *r > 0).map_or(0, |r| (r as u8).min(MAX_RATING));
        }
    }
    if new.caption != old.caption {
        meta.caption = new.caption.clone().unwrap_or_default();
    }
    let old_tags = old.tags.clone().map(|mut t| {
        xmp::drop_ancestors(&mut t);
        t
    });
    if new.tags != old_tags {
        meta.tags = new.tags.as_ref().map(|t| leaves(t)).unwrap_or_default();
    } else if new.tags != old.tags {
        // read before the levels above a tag were told apart from the tags: they were added
        // as tags of their own (Sport beside Plongee); only those go
        let now: HashSet<String> = new.tags.as_deref().map(leaves).unwrap_or_default().iter().map(|t| key(t)).collect();
        let gone: HashSet<String> = old.tags.as_deref().map(leaves).unwrap_or_default().iter().map(|t| key(t)).filter(|t| !now.contains(t)).collect();
        meta.tags.retain(|t| !gone.contains(&key(t)));
    }
    if new.people != old.people {
        meta.people = new.people.clone().unwrap_or_default();
        dedup_keep_order(&mut meta.people);
    }
    if new.gps != old.gps {
        meta.place = match new.gps.and_then(|[lat, lon]| crate::geo::LatLon::new(lat, lon)) {
            Some(at) => Some(crate::geo::Place::set(at, "")),
            None => Some(crate::geo::Place::Removed),
        };
    }
    if new.edits != old.edits
        && let Some(e) = &new.edits
    {
        // an edit list removed elsewhere is kept: AlbumCraft's own edits are only undone here
        meta.edits = e.clone();
    }
    if new.date != old.date {
        // None: the XMP says the file's own date again
        meta.taken = new.date;
    }
}

/// Whether these notes were read when the levels above a tag were taken as tags of their own
/// (`xmp::drop_ancestors`): the picture is read again to undo it.
pub fn has_ancestors(notes: &XmpNotes) -> bool {
    notes.tags.as_ref().is_some_and(|t| {
        let mut d = t.clone();
        xmp::drop_ancestors(&mut d);
        d.len() != t.len()
    })
}

/// The tags themselves (the last level of each path), each once.
fn leaves(paths: &[Vec<String>]) -> Vec<String> {
    let mut out: Vec<String> = paths.iter().filter_map(|p| p.last().cloned()).collect();
    dedup_keep_order(&mut out);
    out
}

fn dedup_keep_order(v: &mut Vec<String>) {
    let mut seen = HashSet::new();
    v.retain(|t| seen.insert(key(t)));
}

fn add_missing(list: &mut Vec<String>, more: Vec<String>) {
    let have: HashSet<String> = list.iter().map(|t| key(t)).collect();
    let mut seen = have;
    for t in more {
        if seen.insert(key(&t)) {
            list.push(t);
        }
    }
}

/// Put tags under the parents their XMP paths give, for tags that have no parent yet (a tag the
/// user already placed stays where it is). Never makes a loop.
pub fn learn_hierarchy<'a>(tag_parents: &mut BTreeMap<String, String>, paths: impl IntoIterator<Item = &'a Vec<String>>) {
    let mut parent_of: HashMap<String, String> = tag_parents.iter().filter(|(_, p)| !p.is_empty()).map(|(c, p)| (key(c), key(p))).collect();
    for path in paths {
        for pair in path.windows(2) {
            let (parent, child) = (&pair[0], &pair[1]);
            let (pk, ck) = (key(parent), key(child));
            if pk == ck || parent_of.contains_key(&ck) {
                continue;
            }
            // no loop: the child must not be the parent or above it
            let mut up = Some(pk.clone());
            let mut steps = 0;
            let mut looped = false;
            while let Some(u) = up {
                if u == ck {
                    looped = true;
                    break;
                }
                steps += 1;
                if steps > 64 {
                    looped = true;
                    break;
                }
                up = parent_of.get(&u).cloned();
            }
            if looped {
                continue;
            }
            tag_parents.retain(|c, _| key(c) != ck);
            tag_parents.insert(child.clone(), parent.clone());
            parent_of.insert(ck, pk);
        }
    }
}

/// The path of a tag from the top of the hierarchy: `["Places", "France", "Bordeaux"]`.
pub fn path_of(tag: &str, tag_parents: &BTreeMap<String, String>) -> Vec<String> {
    let by_key: HashMap<String, &String> = tag_parents.iter().filter(|(_, p)| !p.is_empty()).map(|(c, p)| (key(c), p)).collect();
    let mut out = vec![tag.to_string()];
    let mut cur = key(tag);
    while let Some(p) = by_key.get(&cur) {
        if out.len() > 32 || out.iter().any(|t| key(t) == key(p)) {
            break;
        }
        out.push((*p).clone());
        cur = key(p);
    }
    out.reverse();
    out
}

/// The notes to write into a picture's XMP: every field AlbumCraft has (empty ones remove the
/// property). The position only when the user set or removed one (else the file's own GPS is
/// left alone).
pub fn to_write(meta: &Meta, tag_parents: &BTreeMap<String, String>) -> XmpNotes {
    let rating = if meta.flag == Flag::Reject { -1 } else { meta.rating.min(MAX_RATING) as i8 };
    let (gps, gps_removed) = match &meta.place {
        Some(crate::geo::Place::Set { lat, lon, .. }) => (Some([*lat, *lon]), false),
        Some(crate::geo::Place::Removed) => (None, true),
        None => (None, false),
    };
    XmpNotes {
        rating: Some(rating),
        flag: Some(meta.flag),
        caption: Some(meta.caption.trim().to_string()),
        tags: Some(meta.tags.iter().map(|t| path_of(t, tag_parents)).collect()),
        people: Some(meta.people.clone()),
        gps,
        gps_removed,
        edits: Some(meta.edits.clone()),
        // the file's own date is left alone (see `commands::xmp_notes_of` for removing one
        // written earlier)
        date: meta.taken,
        date_removed: false,
        regions: vec![],
    }
}

/// The notes an exported copy carries in its XMP: rating, caption, tags (with their
/// hierarchy), people and the date the user set. Not the pick / reject flag (a choice about the original) nor the
/// edits (already applied); the position follows the export's location setting.
pub fn for_copy(meta: &Meta, tag_parents: &BTreeMap<String, String>) -> XmpNotes {
    let some = |v: Vec<String>| (!v.is_empty()).then_some(v);
    XmpNotes {
        rating: (meta.rating > 0).then(|| meta.rating.min(MAX_RATING) as i8),
        caption: Some(meta.caption.trim().to_string()).filter(|c| !c.is_empty()),
        tags: some(meta.tags.clone()).map(|t| t.iter().map(|t| path_of(t, tag_parents)).collect()),
        people: some(meta.people.clone()),
        date: meta.taken,
        ..Default::default()
    }
}

/// Write the notes into a picture's XMP (`xmp::write_for`) and say what is there now, to be
/// kept as `Store.xmp_seen` so that the next scan doesn't take AlbumCraft's own writing for a
/// change made elsewhere.
pub fn write(key: &str, notes: &XmpNotes, embedded_ok: bool) -> Result<(xmp::Written, Option<Seen>), String> {
    write_and_verify(key, notes, embedded_ok, verify_write)
}

fn write_and_verify(
    key: &str, notes: &XmpNotes, embedded_ok: bool,
    verify: impl FnOnce(&Path, Option<&Path>) -> Option<Seen> + std::panic::UnwindSafe,
) -> Result<(xmp::Written, Option<Seen>), String> {
    let pic = Path::new(key);
    if key.starts_with(crate::imaging::SAMPLE_PREFIX) {
        return Err("a sample picture has no file".into());
    }
    let sidecar = xmp::sidecar_of(pic, &|p| match std::fs::symlink_metadata(p) {
        Ok(_) => true,
        Err(e) => e.kind() != std::io::ErrorKind::NotFound,
    });
    let written = xmp::write_for(pic, sidecar.as_deref(), notes, embedded_ok)?;
    let side = match &written {
        xmp::Written::Sidecar(side) => Some(side.as_path()),
        xmp::Written::Embedded => None,
    };
    let seen = std::panic::catch_unwind(|| verify(pic, side)).ok().flatten();
    // Only the readback knows the merged notes and resulting file stamps. Until a
    // rescan verifies them, keep the old observation and the user's library notes.
    Ok((written, seen))
}

fn verify_write(pic: &Path, side: Option<&Path>) -> Option<Seen> {
    let file = stamp_of(pic)?;
    let sidecar = match side {
        Some(path) => Some(stamp_of(path)?),
        None => None,
    };
    let found = xmp::read_for(pic, side).ok()?;
    if found.partial || stamp_of(pic) != Some(file) || side.and_then(stamp_of) != sidecar {
        return None;
    }
    Some(Seen { file, sidecar, notes: found.notes.unwrap_or_default(), retry: false })
}

/// Record a verified write, or preserve the previous observation until a new scan.
pub fn record_write(store: &mut crate::library::Store, key: String, seen: Option<Seen>) {
    store.xmp_recovered.remove(&key);
    if let Some(seen) = seen {
        store.xmp_seen.insert(key, seen);
    } else if let Some(previous) = store.xmp_seen.get_mut(&key) {
        previous.retry = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn first_sight_only_fills() {
        let mut m = Meta { rating: 2, caption: "mine".into(), tags: s(&["sea"]), ..Default::default() };
        let x = XmpNotes { rating: Some(5), caption: Some("theirs".into()), tags: Some(vec![s(&["Sea"]), s(&["Places", "Spain"])]), people: Some(s(&["Ann"])), ..Default::default() };
        assert!(apply(&mut m, &x, None));
        assert_eq!(m.rating, 2);
        assert_eq!(m.caption, "mine");
        assert_eq!(m.tags, s(&["sea", "Spain"]));
        assert_eq!(m.people, s(&["Ann"]));
        // nothing new: no change
        assert!(!apply(&mut m, &x, None));
    }

    #[test]
    fn failed_sidecar_read_preserves_notes_on_restart() {
        let dir = std::env::temp_dir().join(format!("albumcraft-xmp-restart-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let picture = crate::export::export_one("sample://2", &[], &dir, "picnic", &Default::default(), &Default::default(), None).unwrap();
        let key = picture.to_str().unwrap();
        let path = dir.join("library.json");
        let cache = dir.join("xmp-none.json");
        let mut store = crate::library::Store::default();
        let notes = XmpNotes {
            rating: Some(5),
            caption: Some("Family picnic".into()),
            tags: Some(vec![s(&["Summer"])]),
            people: Some(s(&["Ann"])),
            gps: Some([46.0, 14.0]),
            date: Some(crate::taken::parse("1978").unwrap()),
            ..Default::default()
        };
        let (xmp::Written::Sidecar(side), original) = write(key, &notes, false).unwrap() else { panic!("expected a sidecar") };
        let original = original.unwrap();
        let saved_packet = std::fs::read(&side).unwrap();
        let mut meta = Meta::default();
        assert!(apply(&mut meta, &original.notes, None));
        store.meta.insert(key.into(), meta.clone());
        store.xmp_seen.insert(key.into(), original.clone());
        store.save_to(&path).unwrap();
        let scan = || {
            let (time, size) = stamp_of(&picture).unwrap();
            let results = std::cell::RefCell::new(Vec::new());
            let failed = index(
                vec![(key.into(), time, size)],
                Known { complete: HashMap::from([(key.into(), (original.file, original.sidecar))]), ..Default::default() },
                Some(cache.clone()),
                &|batch| { results.borrow_mut().extend(batch); true },
                Arc::new(AtomicBool::new(false)),
            );
            (results.into_inner(), failed)
        };
        let reload = || match crate::library::Store::load_from(&path) {
            crate::library::Loaded::Store(store) => *store,
            _ => panic!("expected a saved library"),
        };
        let assert_preserved = || {
            let mut store = reload();
            let (reads, failed) = scan();
            assert!(reads.is_empty());
            assert_eq!(failed, 1, "failed reads must reach the aggregate diagnostic");
            store.save_to(&path).unwrap();
            let reopened = reload();
            assert_eq!(reopened.meta[key], meta);
            assert_eq!(reopened.xmp_seen[key], original);
            let negative: HashMap<String, Stamp> = serde_json::from_slice(&std::fs::read(&cache).unwrap()).unwrap();
            assert!(!negative.contains_key(key));
        };
        for broken in [b"\xff\xfe".as_slice(), b"<rdf:RDF>", b"<bad></mismatched>", &saved_packet[..saved_packet.len() - 13]] {
            std::fs::write(&side, broken).unwrap();
            assert_preserved();
        }
        let oversized = std::fs::File::create(&side).unwrap();
        oversized.set_len(xmp::MAX_PACKET as u64 + 1).unwrap();
        drop(oversized);
        assert_preserved();
        std::fs::remove_file(&side).unwrap();
        std::fs::create_dir(&side).unwrap(); // present, but not a readable sidecar
        assert_preserved();
        std::fs::remove_dir(&side).unwrap();

        let mut removed = scan().0;
        assert_eq!(removed.len(), 1);
        assert!(removed.pop().unwrap().notes.is_none());

        std::fs::write(&side, xmp::merge(None, &XmpNotes::default(), true).unwrap()).unwrap();
        let empty = scan().0.pop().unwrap().notes.unwrap();
        assert!(empty.is_empty());
        let mut cleared = meta.clone();
        assert!(apply(&mut cleared, &empty, Some(&original.notes)));
        assert_eq!((cleared.rating, cleared.caption.as_str(), cleared.tags.len()), (0, "", 0));

        let corrected = XmpNotes { caption: Some("Corrected caption".into()), ..notes };
        std::fs::write(&side, xmp::merge(None, &corrected, true).unwrap()).unwrap();
        let observed = scan().0.pop().unwrap().notes.unwrap();
        assert_eq!(observed.caption, corrected.caption);
        assert_eq!(observed.rating, Some(5));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn embedded_recovery_fills_gaps_without_replacing_the_observation() {
        let dir = std::env::temp_dir().join(format!("albumcraft-xmp-recovery-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let picture = crate::export::export_one("sample://2", &[], &dir, "recovery", &Default::default(), &Default::default(), None).unwrap();
        let key = picture.to_str().unwrap();
        let cache = dir.join("none.json");
        let jpeg = std::fs::read(&picture).unwrap();
        let packet = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#" xmlns:xmp="http://ns.adobe.com/xap/1.0/"><rdf:Description xmp:Rating="3"/>"#;
        std::fs::write(&picture, xmp::jpeg_with_xmp(&jpeg, packet).unwrap()).unwrap();
        let (time, size) = stamp_of(&picture).unwrap();
        let scan = |known| {
            let reads = std::cell::RefCell::new(Vec::new());
            let failed = index(vec![(key.into(), time, size)], known, Some(cache.clone()),
                &|batch| { reads.borrow_mut().extend(batch); true }, Arc::new(AtomicBool::new(false)));
            assert_eq!(failed, 0, "the usable packet was recovered");
            reads.into_inner()
        };
        let observed = scan(Known::default()).pop().unwrap();
        assert!(observed.partial);
        let recovered = observed.notes.unwrap();
        assert_eq!(recovered.rating, Some(3));
        let mut fresh = Meta::default();
        apply(&mut fresh, &recovered, None);
        assert_eq!(fresh.rating, 3);

        let previous = XmpNotes { rating: Some(5), caption: Some("Kept".into()), tags: Some(vec![s(&["Family"])]), ..Default::default() };
        let mut existing = Meta::default();
        apply(&mut existing, &previous, None);
        let before = existing.clone();
        let known = Known { complete: [(key.into(), ((0, 0), None))].into(), ..Default::default() };
        let read = scan(known).pop().unwrap();
        apply(&mut existing, &read.notes.unwrap(), Some(&previous).filter(|_| !read.partial));
        assert_eq!(existing, before);
        assert!(scan(Known { recovered: [(key.into(), (time, size))].into(), ..Default::default() }).is_empty());
        let absent: HashMap<String, Stamp> = serde_json::from_slice(&std::fs::read(cache).unwrap()).unwrap();
        assert!(!absent.contains_key(key));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn committed_write_survives_failed_readback() {
        let dir = std::env::temp_dir().join(format!("albumcraft-xmp-unverified-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let picture = crate::export::export_one("sample://2", &[], &dir, "write", &Default::default(), &Default::default(), None).unwrap();
        let key = picture.to_str().unwrap();
        let (_, before) = write(key, &XmpNotes { rating: Some(5), ..Default::default() }, false).unwrap();
        let mut store = crate::library::Store::default();
        record_write(&mut store, key.into(), before.clone());
        let intended = XmpNotes { rating: Some(3), ..Default::default() };
        let (xmp::Written::Sidecar(side), observation) = write_and_verify(key, &intended, false, |_, _| None).unwrap() else { panic!("expected a committed sidecar") };
        assert!(observation.is_none());
        record_write(&mut store, key.into(), observation);
        let previous = store.xmp_seen.get(key).unwrap();
        assert!(previous.retry);
        assert_eq!(Seen { retry: false, ..previous.clone() }, before.unwrap());
        assert_eq!(xmp::read_for(&picture, Some(&side)).unwrap().notes.unwrap().rating, Some(3));
        // Retry even if the filesystem's coarse stamps cannot distinguish the two writes.
        let (m, bytes) = stamp_of(&picture).unwrap();
        let stamps = ((m, bytes), stamp_of(&side));
        let known = Known { complete: [(key.into(), stamps)].into(), retry: [key.into()].into(), ..Default::default() };
        let reads = std::cell::RefCell::new(Vec::new());
        assert_eq!(index(vec![(key.into(), m, bytes)], known, None,
            &|batch| { reads.borrow_mut().extend(batch); true }, Arc::new(AtomicBool::new(false))), 0);
        assert_eq!(reads.into_inner().pop().unwrap().notes.unwrap().rating, Some(3));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn later_only_what_changed() {
        let old = XmpNotes { rating: Some(3), caption: Some("a".into()), ..Default::default() };
        let mut m = Meta { rating: 4, caption: "changed here".into(), ..Default::default() };
        // the caption changed elsewhere, the rating didn't: AlbumCraft's rating stays
        let new = XmpNotes { rating: Some(3), caption: Some("b".into()), ..Default::default() };
        assert!(apply(&mut m, &new, Some(&old)));
        assert_eq!((m.rating, m.caption.as_str()), (4, "b"));
        // rejected elsewhere, then not any more
        let rej = XmpNotes { rating: Some(-1), ..new.clone() };
        apply(&mut m, &rej, Some(&new));
        assert_eq!((m.flag, m.rating), (Flag::Reject, 0));
        let back = XmpNotes { rating: Some(2), ..new.clone() };
        apply(&mut m, &back, Some(&rej));
        assert_eq!((m.flag, m.rating), (Flag::None, 2));
        // the caption removed elsewhere
        let gone = XmpNotes { caption: None, ..back.clone() };
        apply(&mut m, &gone, Some(&back));
        assert_eq!(m.caption, "");
    }

    #[test]
    fn dates_are_kept_in_step() {
        let d = |t: &str| Some(crate::taken::parse(t).unwrap());
        // first sight: fills a date not set here, never replaces one
        let mut m = Meta::default();
        assert!(apply(&mut m, &XmpNotes { date: d("1978"), ..Default::default() }, None));
        assert_eq!(m.taken, d("1978"));
        let mut mine = Meta { taken: d("1980-05"), ..Default::default() };
        assert!(!apply(&mut mine, &XmpNotes { date: d("1978"), ..Default::default() }, None));
        // later: changed elsewhere, or gone back to the file's own date
        let old = XmpNotes { date: d("1978"), ..Default::default() };
        let new = XmpNotes { date: d("1978-07"), ..Default::default() };
        assert!(apply(&mut m, &new, Some(&old)));
        assert_eq!(m.taken, d("1978-07"));
        assert!(apply(&mut m, &XmpNotes::default(), Some(&new)));
        assert_eq!(m.taken, None);
        // unchanged in the XMP: the date set here stays
        let mut here = Meta { taken: d("1990"), ..Default::default() };
        assert!(!apply(&mut here, &old, Some(&old)));
        // written and copied
        assert_eq!(to_write(&here, &BTreeMap::new()).date, d("1990"));
        assert_eq!(for_copy(&here, &BTreeMap::new()).date, d("1990"));
    }

    #[test]
    fn levels_once_taken_as_tags_are_removed() {
        // read before: Sport (only the level above Plongee) became a tag; sea was added here
        let old = XmpNotes { tags: Some(vec![s(&["Sport"]), s(&["Sport", "Plongee"])]), rating: Some(2), ..Default::default() };
        assert!(has_ancestors(&old));
        let mut m = Meta { tags: s(&["Sport", "Plongee", "sea"]), rating: 4, ..Default::default() };
        let new = XmpNotes { tags: Some(vec![s(&["Sport", "Plongee"])]), rating: Some(2), ..Default::default() };
        assert!(!has_ancestors(&new));
        assert!(apply(&mut m, &new, Some(&old)));
        assert_eq!((m.tags, m.rating), (s(&["Plongee", "sea"]), 4));
    }

    #[test]
    fn hierarchy_learnt_without_loops_or_moving_placed_tags() {
        let mut tp = BTreeMap::new();
        tp.insert("Bordeaux".to_string(), "Gironde".to_string());
        let paths = [s(&["Places", "France", "Bordeaux"]), s(&["France", "Places"]), s(&["a", "a"])];
        learn_hierarchy(&mut tp, &paths);
        assert_eq!(tp.get("Bordeaux").map(String::as_str), Some("Gironde"));
        assert_eq!(tp.get("France").map(String::as_str), Some("Places"));
        assert!(tp.get("Places").is_none_or(|p| p.is_empty()));
        assert_eq!(path_of("bordeaux", &tp), s(&["Gironde", "bordeaux"]));
        assert_eq!(path_of("France", &tp), s(&["Places", "France"]));
    }

    #[test]
    fn written_notes_read_back_the_same() {
        let mut tp = BTreeMap::new();
        tp.insert("Spain".to_string(), "Places".to_string());
        let m = Meta { flag: Flag::Pick, rating: 3, caption: "c".into(), tags: s(&["Spain", "sea"]), people: s(&["Ann"]), ..Default::default() };
        let w = to_write(&m, &tp);
        let packet = xmp::merge(None, &w, true).unwrap();
        let back = xmp::parse(&packet).unwrap();
        let mut m2 = Meta::default();
        apply(&mut m2, &back, None);
        let mut tp2 = BTreeMap::new();
        learn_hierarchy(&mut tp2, back.tags.iter().flatten());
        assert_eq!((m2.flag, m2.rating, m2.caption.as_str()), (Flag::Pick, 3, "c"));
        let mut tags = m2.tags.clone();
        tags.sort();
        assert_eq!(tags, s(&["Spain", "sea"]));
        assert_eq!(tp2.get("Spain").map(String::as_str), Some("Places"));
    }

    #[test]
    fn index_reads_only_what_changed() {
        let dir = std::env::temp_dir().join(format!("albumcraft-xmp-index-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let pic = dir.join("p.jpg");
        let img = image::RgbImage::new(4, 4);
        img.save(&pic).unwrap();
        std::fs::write(dir.join("p.jpg.xmp"), xmp::merge(None, &XmpNotes { rating: Some(4), ..Default::default() }, true).unwrap()).unwrap();
        let key = pic.to_string_lossy().into_owned();
        let (m, b) = stamp_of(&pic).unwrap();
        let cache = dir.join("none.json");
        let run = |seen: HashMap<String, (Stamp, Option<Stamp>)>| {
            let got = std::sync::Mutex::new(vec![]);
            index(vec![(key.clone(), m, b)], Known { complete: seen, ..Default::default() }, Some(cache.clone()), &|b| { got.lock().unwrap().extend(b); true }, Arc::new(AtomicBool::new(false)));
            got.into_inner().unwrap()
        };
        let got = run(HashMap::new());
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].notes.as_ref().and_then(|n| n.rating), Some(4));
        let again = run(HashMap::from([(key.clone(), (got[0].file, got[0].sidecar))]));
        assert!(again.is_empty());
        // without its sidecar: sent once with no notes (it had some), then cached as having none
        std::fs::remove_file(dir.join("p.jpg.xmp")).unwrap();
        let gone = run(HashMap::from([(key.clone(), (got[0].file, got[0].sidecar))]));
        assert_eq!(gone.len(), 1);
        assert!(gone[0].notes.is_none());
        assert!(run(HashMap::new()).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
