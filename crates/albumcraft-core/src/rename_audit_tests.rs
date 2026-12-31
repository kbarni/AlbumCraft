//! Regression tests from the independent review of batch renaming (Astra-6.3, December 2026):
//! each checks one way the rename engine lost a file, notes or a decision, end to end (plan,
//! rename, recovery, rescan, reopen, Undo) on real files in a temporary folder.

use crate::commands::{Headless, Host};
use crate::library::Store;
use crate::rename::{self, Problem, Rule, Status};
use crate::rename_tx::{self as tx, Ident, Journal, Step};
use crate::xmp::{self, XmpNotes};
use crate::xmp_sync::{self, Known};
use std::fs;
use std::path::{Path, PathBuf};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("albumcraft-audit-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn key(p: &Path) -> String {
    p.to_str().unwrap().to_owned()
}

fn rule(new: &str) -> Rule {
    Rule { find: "old".into(), replace: new.into(), ..Default::default() }
}

fn plan(p: &Path, new: &str) -> rename::Plan {
    let keys = [key(p)];
    rename::plan(&keys, &rule(new), &rename::identified(rename::snapshot(&rename::dirs_of(&keys)), &keys))
}

fn open(d: &Path) -> Headless {
    let db = d.join("library.json");
    Store { roots: vec![key(d)], ..Default::default() }.save_to(&db).unwrap();
    Headless::open(db).unwrap()
}

fn journal(d: &Path, id: &str, steps: Vec<Step>) {
    let db = d.join("library.json");
    let jd = tx::journal_dir(&db);
    fs::create_dir_all(&jd).unwrap();
    let j = Journal { version: 1, id: id.into(), library: key(&db), steps, ..Default::default() };
    fs::write(jd.join(format!("{id}.json")), serde_json::to_vec(&j).unwrap()).unwrap();
}

/// Two spellings of one folder entry (`./Case.jpg`; `case.jpg` on a disk that ignores case) are
/// not two hard links: recovery must not remove one of them, which deletes the picture.
#[test]
#[cfg(unix)]
fn recovery_never_unlinks_a_single_directory_entry_seen_twice() {
    let d = dir("alias");
    let a = d.join("Case.jpg");
    fs::write(&a, b"photo").unwrap();
    let alias = if d.join("case.jpg").is_file() { key(&d.join("case.jpg")) } else { format!("{}/./Case.jpg", d.display()) };
    let id = tx::new_id();
    journal(&d, &id, vec![Step { from: key(&a), temporary: Some(key(&d.join(format!(".albumcraft-rename-{id}-0.part")))), to: alias, ident: Ident::of(&a).unwrap() }]);
    let result = tx::recover_library(&d.join("library.json"), &[]);
    assert_eq!(fs::read(&a).ok().as_deref(), Some(&b"photo"[..]), "{result:?}");
    let _ = fs::remove_dir_all(&d);
}

/// A real second name (a hard link the rename made) is still removed.
#[test]
#[cfg(unix)]
fn recovery_keeps_two_distinct_hard_links_separate_from_aliases() {
    let d = dir("links");
    let (a, b) = (d.join("old.jpg"), d.join("new.jpg"));
    fs::write(&a, b"photo").unwrap();
    fs::hard_link(&a, &b).unwrap();
    journal(&d, &tx::new_id(), vec![Step { from: key(&a), to: key(&b), temporary: None, ident: Ident::of(&a).unwrap() }]);
    let r = tx::recover_library(&d.join("library.json"), &[]);
    assert_eq!(fs::read(&a).unwrap(), b"photo");
    assert!(!b.exists() && r.kept.is_empty(), "{r:?}");
    let _ = fs::remove_dir_all(&d);
}

/// Recovery stopped in the middle of putting a swap back is finished by the next one: its moves
/// use only names the journal lists (and the names an earlier version made up are looked at).
#[test]
fn retry_recovery_after_interruption_in_cycle_break() {
    let d = dir("cycle");
    let (a, b) = (d.join("a.jpg"), d.join("b.jpg"));
    fs::write(&a, b"A").unwrap();
    fs::write(&b, b"B").unwrap();
    let id = tx::new_id();
    let stage = |i| d.join(format!(".albumcraft-rename-{id}-{i}.part"));
    let step = |src: &Path, dst: &Path, i| Step { from: key(src), to: key(dst), temporary: Some(key(&stage(i))), ident: Ident::of(src).unwrap() };
    journal(&d, &id, vec![step(&a, &b, 0), step(&b, &a, 1)]);
    // the swap was done but not saved; an earlier recovery moved one file to its own name and stopped
    fs::rename(&a, stage(0)).unwrap();
    fs::rename(&b, &a).unwrap();
    fs::rename(stage(0), &b).unwrap();
    fs::rename(&b, d.join(format!(".albumcraft-rename-{id}-r1.part"))).unwrap();
    let result = tx::recover_library(&d.join("library.json"), &[]);
    assert_eq!(fs::read(&a).ok().as_deref(), Some(&b"A"[..]), "{result:?}");
    assert_eq!(fs::read(&b).unwrap(), b"B");
    let _ = fs::remove_dir_all(&d);
}

/// The same swap put back from the start, recovery stopped after each of its moves and run
/// again: every file ends at its name, never lost.
#[test]
fn a_recovery_stopped_after_any_move_is_finished_by_the_next() {
    for stop_after in 0..4 {
        let d = dir(&format!("cycle-stop-{stop_after}"));
        let (a, b) = (d.join("a.jpg"), d.join("b.jpg"));
        fs::write(&a, b"A").unwrap();
        fs::write(&b, b"B").unwrap();
        let id = tx::new_id();
        let stage = |i| d.join(format!(".albumcraft-rename-{id}-{i}.part"));
        let (ia, ib) = (Ident::of(&a).unwrap(), Ident::of(&b).unwrap());
        let steps = vec![
            Step { from: key(&a), to: key(&b), temporary: Some(key(&stage(0))), ident: ia },
            Step { from: key(&b), to: key(&a), temporary: Some(key(&stage(1))), ident: ib },
        ];
        // the swap done, not saved: recovery must put it back
        fs::rename(&a, stage(0)).unwrap();
        fs::rename(&b, &a).unwrap();
        fs::rename(stage(0), &b).unwrap();
        // replay the recovery's own moves up to `stop_after`, as if it had stopped there
        let (moved, _) = tx::settle(&id, &steps, &[false, false]);
        assert!(moved.len() >= 3, "{moved:?}");
        let back: Vec<_> = moved.iter().skip(stop_after).rev().cloned().collect();
        for (from, to) in back {
            fs::rename(&to, &from).unwrap();
        }
        journal(&d, &id, steps);
        let r = tx::recover_library(&d.join("library.json"), &[]);
        assert!(r.kept.is_empty(), "{r:?}");
        assert_eq!(fs::read(&a).unwrap(), b"A");
        assert_eq!(fs::read(&b).unwrap(), b"B");
        let _ = fs::remove_dir_all(&d);
    }
}

/// A new name the scan passes over (`$trip.jpg`, `.trip.jpg`) would make the picture vanish
/// from the library and from Undo: refused at the preview.
#[test]
fn a_name_the_scan_hides_is_refused() {
    let d = dir("hidden");
    let p = d.join("old.jpg");
    fs::write(&p, b"photo").unwrap();
    for new in ["$trip", ".trip"] {
        let plan = plan(&p, new);
        assert!(plan.moves().is_empty());
        assert!(matches!(plan.rows[0].status, Status::Skipped(Problem::Invalid(_))), "{:?}", plan.rows[0]);
    }
    let _ = fs::remove_dir_all(&d);
}

/// `old.xmp` shared with `old.txt` can't go with the picture, and leaving it behind made the
/// picture's notes read as removed at the next scan: the group stays. Its notes are kept through
/// a scan, a save and a reopen.
#[test]
fn shared_sidecar_does_not_clear_notes_on_rescan() {
    let d = dir("shared");
    let p = d.join("old.jpg");
    image::RgbImage::new(8, 8).save(&p).unwrap();
    fs::write(d.join("old.txt"), b"document").unwrap();
    let notes = XmpNotes { rating: Some(5), caption: Some("Picnic".into()), tags: Some(vec![vec!["Summer".into()]]), ..Default::default() };
    fs::write(d.join("old.xmp"), xmp::merge(None, &notes, true).unwrap()).unwrap();
    let mut h = open(&d);
    let (_, seen) = xmp_sync::write(&key(&p), &notes, false).unwrap();
    let seen = seen.unwrap();
    xmp_sync::apply(h.store_mut().meta.entry(key(&p)).or_default(), &seen.notes, None);
    h.store_mut().xmp_seen.insert(key(&p), seen);
    h.save().unwrap();
    let plan = plan(&p, "new");
    assert!(plan.moves().is_empty(), "{plan:#?}");
    // the picture keeps its name, its sidecar and its notes through a scan and a reopen
    let k = key(&p);
    let old = h.store().xmp_seen.get(&k).cloned();
    let mut known = Known::default();
    if let Some(old) = &old {
        known.complete.insert(k.clone(), (old.file, old.sidecar));
    }
    let photo = &h.photos()[h.find(&k).unwrap()];
    let (send, recv) = std::sync::mpsc::channel();
    let failed = xmp_sync::index(vec![(k.clone(), photo.modified, photo.bytes)], known, None, &|batch| send.send(batch).is_ok(), Default::default());
    assert_eq!(failed, 0);
    for r in recv.try_iter().flatten() {
        let baseline = old.as_ref().map(|s| &s.notes).filter(|_| !r.partial);
        xmp_sync::apply(h.store_mut().meta.entry(k.clone()).or_default(), &r.notes.unwrap_or_default(), baseline);
    }
    h.save().unwrap();
    let reloaded = Headless::open(d.join("library.json")).unwrap();
    let m = reloaded.store().meta.get(&k).cloned().unwrap_or_default();
    assert_eq!((m.rating, m.caption, m.tags), (5, "Picnic".to_owned(), vec!["Summer".to_owned()]));
    let _ = fs::remove_dir_all(&d);
}

/// Another file put at the picture's path after the preview, with the same size and date, is
/// not the one previewed: by its file number, and without numbers (Windows, which may even give
/// it the old file's creation time) by its content.
#[test]
fn replacement_with_same_length_and_timestamp_invalidates_preview() {
    for numbers in [true, false] {
        crate::rename_tx::tests::set_no_file_numbers(!numbers);
        replaced_file_is_refused(numbers);
    }
    crate::rename_tx::tests::set_no_file_numbers(false);
}

fn replaced_file_is_refused(numbers: bool) {
    let d = dir(if numbers { "replaced" } else { "replaced-no-numbers" });
    let p = d.join("old.jpg");
    fs::write(&p, b"one").unwrap();
    let before = plan(&p, "new");
    let time = p.metadata().unwrap().modified().unwrap();
    fs::rename(&p, d.join("backup.bin")).unwrap();
    fs::write(&p, b"two").unwrap();
    fs::OpenOptions::new().write(true).open(&p).unwrap().set_modified(time).unwrap();
    let after = plan(&p, "new");
    assert_ne!(before.fingerprint(), after.fingerprint());
    assert!(rename::check(&before.moves()).is_err());
    // the file previewed, untouched, still passes
    assert!(rename::check(&after.moves()).is_ok(), "numbers: {numbers}");
    let _ = fs::remove_dir_all(&d);
}

/// Notes the library keeps for a path (a picture deleted outside AlbumCraft) are neither taken
/// over nor overwritten: the preview holds the picture back, and the rename refuses it.
#[test]
fn destination_with_detached_notes_does_not_lose_them() {
    let d = dir("detached");
    let (a, b) = (d.join("old.jpg"), d.join("new.jpg"));
    fs::write(&a, b"photo").unwrap();
    let mut h = open(&d);
    h.store_mut().meta.entry(key(&a)).or_default().caption = "A".into();
    h.store_mut().meta.entry(key(&b)).or_default().caption = "B".into();
    h.save().unwrap();
    let keys = [key(&a)];
    let snap = rename::with_claims(rename::snapshot(&rename::dirs_of(&keys)), h.store());
    let preview = rename::plan(&keys, &rule("new"), &snap);
    assert_eq!(preview.rows[0].status, Status::Skipped(Problem::NotesThere));
    // the moves of a preview made without the library's notes are refused too
    let ex = rename::apply(&mut h, &plan(&a, "new").moves(), None, &mut |_, _| {});
    assert!(ex.done.is_empty() && ex.error.is_some(), "{ex:?}");
    assert!(a.exists() && !b.exists());
    let saved = Headless::open(d.join("library.json")).unwrap();
    assert_eq!(saved.store().meta.get(&key(&b)).map(|m| m.caption.as_str()), Some("B"));
    assert_eq!(saved.store().meta.get(&key(&a)).map(|m| m.caption.as_str()), Some("A"));
    let _ = fs::remove_dir_all(&d);
}

/// A picture renamed beside another file's sidecar (`new.xmp`, `new.jpg.xmp`) would read it as
/// its own.
#[test]
fn old_name_must_not_implicitly_adopt_an_unrelated_sidecar() {
    for sidecar in ["new.xmp", "new.jpg.xmp", "NEW.JPG.XMP"] {
        let d = dir("adopt");
        let a = d.join("old.jpg");
        fs::write(&a, b"photo").unwrap();
        fs::write(d.join(sidecar), b"unrelated notes").unwrap();
        let plan = plan(&a, "new");
        assert!(plan.moves().is_empty(), "would adopt {sidecar}: {plan:#?}");
        assert_eq!(plan.rows[0].status, Status::Skipped(Problem::NameInUse));
        let _ = fs::remove_dir_all(&d);
    }
}

/// Without a library that is saved there is no journal and nothing to commit to: nothing moves.
#[test]
fn host_without_library_cannot_move_files() {
    use crate::geo::LatLon;
    use crate::library::{Folder, Photo};
    use std::collections::HashMap;
    #[derive(Default)]
    struct ReadOnly(Store, HashMap<String, Option<LatLon>>);
    impl Host for ReadOnly {
        fn store(&self) -> &Store {
            &self.0
        }
        fn store_mut(&mut self) -> &mut Store {
            &mut self.0
        }
        fn photos(&self) -> &[Photo] {
            &[]
        }
        fn folders(&self) -> &[Folder] {
            &[]
        }
        fn smart_pictures(&mut self, _: u32) -> Vec<usize> {
            vec![]
        }
        fn find(&self, _: &str) -> Option<usize> {
            None
        }
        fn file_gps(&mut self) -> &HashMap<String, Option<LatLon>> {
            &self.1
        }
        fn rescan(&mut self) {}
    }
    let d = dir("readonly");
    let a = d.join("old.jpg");
    fs::write(&a, b"original").unwrap();
    let mut h = ReadOnly::default();
    let ex = rename::apply(&mut h, &plan(&a, "new").moves(), None, &mut |_, _| {});
    assert!(ex.done.is_empty() && a.exists() && ex.error.is_some(), "{ex:?}");
    let _ = fs::remove_dir_all(&d);
}

/// One damaged record of the rename history must neither lose the others nor let recovery undo
/// a rename that was saved.
#[test]
fn unreadable_log_record_cannot_reverse_a_committed_rename() {
    let d = dir("damaged");
    let db = d.join("library.json");
    let (a, b) = (d.join("old.jpg"), d.join("new.jpg"));
    fs::write(&a, b"photo").unwrap();
    let mut h = open(&d);
    h.store_mut().meta.entry(key(&a)).or_default().caption = "Saved".into();
    let ex = rename::apply(&mut h, &plan(&a, "new").moves(), None, &mut |_, _| {});
    let id = ex.transaction.unwrap();
    // as if AlbumCraft stopped after saving, before removing the journal
    journal(&d, &id, vec![Step { from: key(&a), to: key(&b), temporary: None, ident: Ident::of(&b).unwrap() }]);
    let mut saved: serde_json::Value = serde_json::from_slice(&fs::read(&db).unwrap()).unwrap();
    saved["rename_log"].as_array_mut().unwrap().insert(0, serde_json::json!({"id":"older","moves":"corrupt"}));
    fs::write(&db, serde_json::to_vec(&saved).unwrap()).unwrap();
    let h = Headless::open(db.clone()).unwrap();
    assert!(b.is_file() && !a.exists());
    assert_eq!(h.store().meta.get(&key(&b)).map(|m| m.caption.as_str()), Some("Saved"));
    assert!(h.store().rename_log.iter().any(|r| r.id == id));
    assert_eq!(h.store().rename_log_unreadable.len(), 1);
    // and the damaged record is kept when the library is saved again
    let mut h = h;
    h.save().unwrap();
    let again: serde_json::Value = serde_json::from_slice(&fs::read(&db).unwrap()).unwrap();
    assert_eq!(again["rename_log_unreadable"][0]["id"], "older");
    let _ = fs::remove_dir_all(&d);
}

/// When the damaged record may be the transaction's own, whether it was saved is not known: the
/// files are left as they are and the journal kept, never rolled back.
#[test]
fn a_journal_whose_record_may_be_the_damaged_one_is_left_alone() {
    let d = dir("undecided");
    let db = d.join("library.json");
    let (a, b) = (d.join("old.jpg"), d.join("new.jpg"));
    fs::write(&b, b"photo").unwrap();
    let id = tx::new_id();
    journal(&d, &id, vec![Step { from: key(&a), to: key(&b), temporary: None, ident: Ident::of(&b).unwrap() }]);
    for unreadable in [serde_json::json!({"id": id, "moves": "corrupt"}), serde_json::json!("garbage")] {
        let r = tx::recover(&tx::journal_dir(&db), &key(&db), &[], std::slice::from_ref(&unreadable));
        assert_eq!(r.finished, 0);
        assert_eq!(r.kept.len(), 1, "{r:?}");
        assert!(b.is_file() && !a.exists());
    }
    let _ = fs::remove_dir_all(&d);
}

/// The history is bounded, but a record whose journal is still there is never dropped.
#[test]
fn the_history_keeps_the_records_of_journals_still_there() {
    let rec = |id: &str| tx::Record { id: id.into(), ..Default::default() };
    let mut list: Vec<tx::Record> = (0..tx::LOG_LIMIT).map(|i| rec(&format!("t{i}"))).collect();
    tx::log_keeping(&mut list, rec("new"), &|id| id == "t0");
    assert_eq!(list.len(), tx::LOG_LIMIT);
    assert_eq!(list[0].id, "t0");
    assert_eq!(list[1].id, "t2");
    assert_eq!(list.last().unwrap().id, "new");
}

/// Recovery finishes a case-only rename through the journal's temporary name on a disk that
/// ignores case, and leaves a file whose name is already right alone.
#[test]
fn recovery_finishes_a_case_only_rename() {
    let d = dir("caseonly");
    let (from, to) = (d.join("IMG.jpg"), d.join("img.jpg"));
    fs::write(&from, b"photo").unwrap();
    let id = tx::new_id();
    let t = d.join(format!(".albumcraft-rename-{id}-0.part"));
    let steps = vec![Step { from: key(&from), to: key(&to), temporary: Some(key(&t)), ident: Ident::of(&from).unwrap() }];
    let (_, problems) = tx::settle(&id, &steps, &[true]);
    assert!(problems.is_empty(), "{problems:?}");
    let names: Vec<String> = fs::read_dir(&d).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["img.jpg".to_string()]);
    assert_eq!(fs::read(&to).unwrap(), b"photo");
    let _ = fs::remove_dir_all(&d);
}

/// A library left with a rename to finish is not moved away from its journal.
#[test]
fn a_library_with_a_rename_to_finish_is_not_relocated() {
    let d = dir("pending");
    let db = d.join("library.json");
    assert!(!tx::pending(&db));
    journal(&d, &tx::new_id(), vec![]);
    assert!(tx::pending(&db));
    let _ = fs::remove_dir_all(&d);
}
