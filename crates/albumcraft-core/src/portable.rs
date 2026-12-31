//! A library that moves with its pictures (issue #37). The library file notes the folder it is
//! saved in (`Store.saved_in`). When it is found in another folder (the photo folder was moved,
//! renamed, restored from a backup, or is on a disk now plugged into another computer), the
//! library folders are looked for at the same place *relative to the library file*, and every path
//! in the library follows.
//!
//! The paths stay whole in the file, so that older versions still read it. They change only when
//! pictures the library knows are found at the new place: a library file copied somewhere on its
//! own keeps pointing to the pictures where they are.

use crate::library::Store;
use std::path::{Path, PathBuf};

/// Pictures looked for at the new place of a library folder before giving up.
const TRIES: usize = 500;

/// A path saved by this computer or by another one, perhaps with another system: whether its
/// parts are separated as on Windows, and the parts (a Windows drive is the first).
fn is_windows(path: &str) -> bool {
    let b = path.as_bytes();
    path.starts_with(r"\\") || (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/'))
}

fn parts(path: &str, windows: bool) -> Vec<&str> {
    path.split(|c| c == '/' || (windows && c == '\\')).filter(|p| !p.is_empty()).collect()
}

/// Where `path` is now, when the library's folder was `old` (in parts) and is `new`: at the same
/// place relative to it. None when it has no such place (another disk).
fn at_new_place(path: &str, old: &[&str], windows: bool, new: &Path) -> Option<PathBuf> {
    if is_windows(path) != windows {
        return None;
    }
    let p = parts(path, windows);
    let same = p.iter().zip(old).take_while(|(a, b)| a == b).count();
    if same == 0 {
        return None;
    }
    let mut to = new.to_path_buf();
    for _ in same..old.len() {
        if !to.pop() {
            return None;
        }
    }
    to.extend(&p[same..]);
    Some(to)
}

fn text(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// The same folder, whichever way it is written (through a link, relative…).
fn same_folder(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.canonicalize(), b.canonicalize()), (Ok(x), Ok(y)) if x == y)
}

/// The folder of the library file `path`, whole.
fn folder_of(path: &Path) -> Option<PathBuf> {
    std::path::absolute(path).ok()?.parent().map(Path::to_path_buf)
}

impl Store {
    /// The library is about to be saved as `path`: note its folder. One noted already is kept
    /// when it is the same folder written another way (the paths in the library go with it).
    pub(crate) fn note_library_folder(&mut self, path: &Path) {
        let Some(dir) = folder_of(path) else { return };
        if self.saved_in.is_empty() || !same_folder(Path::new(&self.saved_in), &dir) {
            self.saved_in = text(&dir);
        }
    }

    /// The library was read from `path`: when that is not the folder it was saved in, its
    /// folders and everything noted in them follow, where the pictures are found. Returns
    /// whether something changed.
    pub(crate) fn follow_library(&mut self, path: &Path) -> bool {
        let Some(new) = folder_of(path) else { return false };
        if self.saved_in.is_empty() || same_folder(Path::new(&self.saved_in), &new) {
            return false;
        }
        let saved_in = self.saved_in.clone();
        let windows = is_windows(&saved_in);
        let old = parts(&saved_in, windows);
        // the library folders that moved: their old path (in parts) and the new one
        let mut moves: Vec<(Vec<String>, PathBuf)> = vec![];
        let mut inside = false;
        for root in &self.roots {
            let Some(to) = at_new_place(root, &old, windows, &new) else { continue };
            let from = parts(root, windows);
            // a folder kept with the library goes with it, also when the old one is still there
            // (a copy); one elsewhere only when it is gone from where it was
            let with_library = from.starts_with(&old);
            if (!with_library && Path::new(root).is_dir()) || !to.is_dir() || !self.pictures_are_at(&from, windows, &to) {
                continue;
            }
            inside |= with_library;
            moves.push((from.iter().map(|s| s.to_string()).collect(), to));
        }
        if moves.is_empty() {
            return false;
        }
        // notes kept with the library but in none of its folders any more
        if inside {
            moves.push((old.iter().map(|s| s.to_string()).collect(), new.clone()));
        }
        // the innermost folder says where a path goes
        moves.sort_by_key(|(from, _)| std::cmp::Reverse(from.len()));
        let new_path = |k: &str| -> Option<String> {
            if is_windows(k) != windows || crate::remote::is_remote(k) || k.starts_with(crate::imaging::SAMPLE_PREFIX) {
                return None;
            }
            let p = parts(k, windows);
            let (from, to) = moves.iter().find(|(from, _)| p.len() >= from.len() && p.iter().zip(from).all(|(a, b)| a == b))?;
            let mut to = to.clone();
            to.extend(&p[from.len()..]);
            Some(text(&to))
        };
        self.rename_paths(&new_path);
        for folder in [Some(&mut self.hot_folder), self.export_to.as_mut(), self.import_to.as_mut()].into_iter().flatten() {
            if let Some(n) = new_path(folder) {
                *folder = n;
            }
        }
        // renames that can still be undone, when both names moved
        for d in self.rename_log.iter_mut().flat_map(|r| &mut r.moves) {
            if let (Some(from), Some(to)) = (new_path(&d.from), new_path(&d.to)) {
                (d.from, d.to) = (from, to);
            }
        }
        self.saved_in = text(&new);
        true
    }

    /// Whether one of the pictures noted under the folder `from` (in parts) is at its place
    /// under `to`.
    fn pictures_are_at(&self, from: &[&str], windows: bool, to: &Path) -> bool {
        let known = self.meta.keys().chain(self.albums.iter().flat_map(|a| &a.keys)).chain(self.xmp_seen.keys());
        known
            .filter(|k| is_windows(k) == windows)
            .filter_map(|k| {
                let p = parts(k, windows);
                p.starts_with(from).then(|| to.join(p[from.len()..].iter().collect::<PathBuf>()))
            })
            .take(TRIES)
            .any(|p| p.is_file())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{Album, Loaded, Meta, LIBRARY_FILE};

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("albumcraft-portable-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d.canonicalize().unwrap()
    }

    fn picture(p: &Path) -> String {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, b"x").unwrap();
        text(p)
    }

    fn noted(caption: &str) -> Meta {
        Meta { caption: caption.into(), ..Default::default() }
    }

    fn load(path: &Path) -> Store {
        let Loaded::Store(s) = Store::load_from(path) else { panic!("not loaded") };
        *s
    }

    #[test]
    fn a_batch_rename_can_be_undone_after_the_folder_moved() {
        use crate::rename_tx::{undo_check, Done, Ident, Record};
        let d = temp("rename-log");
        let (old, new) = (d.join("Photos"), d.join("Moved"));
        let b = picture(&old.join("b.jpg"));
        let mut s = Store { roots: vec![text(&old)], ..Default::default() };
        s.meta.insert(b.clone(), noted("b"));
        let ident = Ident::of(Path::new(&b)).unwrap();
        let elsewhere = Done { from: text(&d.join("Other/x.jpg")), to: text(&d.join("Other/y.jpg")), ident: ident.clone(), sidecar: false };
        s.rename_log.push(Record { id: "t".into(), moves: vec![Done { from: text(&old.join("a.jpg")), to: b, ident, sidecar: false }], ..Default::default() });
        s.rename_log.push(Record { id: "u".into(), moves: vec![elsewhere.clone()], ..Default::default() });
        s.save_to(&old.join(LIBRARY_FILE)).unwrap();
        std::fs::rename(&old, &new).unwrap();
        let back = load(&new.join(LIBRARY_FILE));
        let Ok(moves) = undo_check(&back.rename_log, "t", false, &|k| back.meta.contains_key(k)) else { panic!("can't be undone") };
        assert_eq!((moves[0].from.clone(), moves[0].to.clone()), (text(&new.join("b.jpg")), text(&new.join("a.jpg"))));
        assert_eq!(back.rename_log[1].moves, vec![elsewhere], "a folder that stayed");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_moved_photo_folder_keeps_its_notes() {
        let d = temp("moved");
        let (old, new) = (d.join("Photos"), d.join("Disk").join("My photos"));
        let elsewhere = picture(&d.join("Other").join("b.jpg"));
        let a = picture(&old.join("2020").join("a.jpg"));
        let mut s = Store { roots: vec![text(&old), text(&d.join("Other"))], excluded: vec![text(&old.join("raw"))], ..Default::default() };
        s.meta.insert(a.clone(), noted("a"));
        s.meta.insert(elsewhere.clone(), noted("b"));
        s.albums.push(Album::new("best", vec![a.clone(), elsewhere.clone()]));
        s.folder_captions.insert(text(&old.join("2020")), "year".into());
        s.hot_folder = text(&old.join("new"));
        s.export_to = Some(text(&d.join("Exports")));
        s.save_to(&old.join(LIBRARY_FILE)).unwrap();
        // nothing changes while it stays
        assert_eq!(load(&old.join(LIBRARY_FILE)).roots, s.roots);

        std::fs::create_dir_all(new.parent().unwrap()).unwrap();
        std::fs::rename(&old, &new).unwrap();
        let mut back = load(&new.join(LIBRARY_FILE));
        let a2 = text(&new.join("2020").join("a.jpg"));
        assert_eq!(back.roots, [text(&new), text(&d.join("Other"))]);
        assert_eq!((back.meta[&a2].caption.as_str(), back.meta[&elsewhere].caption.as_str(), back.meta.len()), ("a", "b", 2));
        assert_eq!(back.albums[0].keys, [a2.clone(), elsewhere]);
        assert_eq!(back.excluded, [text(&new.join("raw"))]);
        assert_eq!(back.folder_captions[&text(&new.join("2020"))], "year");
        assert_eq!(back.hot_folder, text(&new.join("new")));
        assert_eq!(back.export_to, Some(text(&d.join("Exports"))), "it is not in the photo folder");
        // saved there, it can move again
        back.save_to(&new.join(LIBRARY_FILE)).unwrap();
        std::fs::rename(&new, &old).unwrap();
        assert_eq!(load(&old.join(LIBRARY_FILE)).meta[&a].caption, "a");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_library_file_on_its_own_leaves_the_pictures_where_they_are() {
        let d = temp("alone");
        let a = picture(&d.join("Photos").join("a.jpg"));
        let mut s = Store { roots: vec![text(&d.join("Photos"))], ..Default::default() };
        s.meta.insert(a.clone(), noted("a"));
        s.save_to(&d.join("Photos").join(LIBRARY_FILE)).unwrap();
        std::fs::create_dir_all(d.join("Backup")).unwrap();
        std::fs::copy(d.join("Photos").join(LIBRARY_FILE), d.join("Backup").join(LIBRARY_FILE)).unwrap();
        // without the pictures, also while their disk is away
        for away in [false, true] {
            if away {
                std::fs::rename(d.join("Photos"), d.join("Away")).unwrap();
            }
            let back = load(&d.join("Backup").join(LIBRARY_FILE));
            assert_eq!((back.roots, back.meta.contains_key(&a)), (s.roots.clone(), true));
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_library_beside_or_inside_its_photo_folder() {
        let d = temp("beside");
        let home = d.join("home");
        let pics = home.join("Pictures");
        let a = picture(&pics.join("a.jpg"));
        let mut s = Store { roots: vec![text(&pics)], ..Default::default() };
        s.meta.insert(a.clone(), noted("a"));
        // in a folder of its own inside the photo folder, and in another folder of the same home
        for place in [pics.join("notes"), home.join("data").join("AlbumCraft")] {
            let file = place.join(LIBRARY_FILE);
            s.save_to(&file).unwrap();
            let (moved, there) = (d.join("moved"), file.strip_prefix(&home).unwrap());
            // a copy, while the pictures are still where they were: those stay in use
            assert!(std::fs::create_dir_all(moved.join(there).parent().unwrap()).is_ok());
            std::fs::copy(&file, moved.join(there)).unwrap();
            assert_eq!(load(&moved.join(there)).roots, s.roots);
            std::fs::remove_dir_all(&moved).unwrap();
            // moved: they are found from the library file
            std::fs::rename(&home, &moved).unwrap();
            let back = load(&moved.join(there));
            assert_eq!(back.roots, [text(&moved.join("Pictures"))]);
            assert_eq!(back.meta[&text(&moved.join("Pictures").join("a.jpg"))].caption, "a");
            std::fs::rename(&moved, &home).unwrap();
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_library_from_another_system() {
        let d = temp("system");
        picture(&d.join("2020").join("a.jpg"));
        let (root, key) = (r"E:\Photos", r"E:\Photos\2020\a.jpg");
        let mut s = Store { roots: vec![root.into(), r"C:\Users\me\Pictures".into()], saved_in: root.into(), ..Default::default() };
        s.meta.insert(key.into(), noted("a"));
        s.meta.insert(r"C:\Users\me\Pictures\b.jpg".into(), noted("b"));
        assert!(s.follow_library(&d.join(LIBRARY_FILE)));
        assert_eq!(s.roots, [text(&d), r"C:\Users\me\Pictures".into()]);
        assert_eq!(s.meta[&text(&d.join("2020").join("a.jpg"))].caption, "a");
        assert_eq!(s.meta[r"C:\Users\me\Pictures\b.jpg"].caption, "b");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn places_relative_to_the_library() {
        let at = |path: &str, old: &str, new: &str| at_new_place(path, &parts(old, is_windows(old)), is_windows(old), Path::new(new)).map(|p| p.to_string_lossy().replace('\\', "/"));
        assert_eq!(at("/a/b/c", "/a/b", "/x/y").as_deref(), Some("/x/y/c"));
        assert_eq!(at("/a/c/d", "/a/b", "/x/y").as_deref(), Some("/x/c/d"));
        assert_eq!(at("/a/bc", "/a/b", "/x/y").as_deref(), Some("/x/bc"), "a name that only starts the same");
        assert_eq!(at("/other/c", "/a/b", "/x/y"), None);
        assert_eq!(at("/a/c", "/a/b/b/b", "/x"), None, "above the disk");
        assert_eq!(at(r"D:\c", r"E:\b", "/x"), None, "another disk");
        assert_eq!(at(r"\\nas\photos\2020", r"\\nas\photos", "/mnt/nas").as_deref(), Some("/mnt/nas/2020"));
        // a backslash is a letter like any other on Linux and macOS
        assert_eq!(parts(r"/a/b\c", false), ["a", r"b\c"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_link_to_the_same_folder_changes_nothing() {
        let d = temp("link");
        let a = picture(&d.join("Photos").join("a.jpg"));
        std::os::unix::fs::symlink(d.join("Photos"), d.join("link")).unwrap();
        let mut s = Store { roots: vec![text(&d.join("Photos"))], ..Default::default() };
        s.meta.insert(a.clone(), noted("a"));
        s.save_to(&d.join("Photos").join(LIBRARY_FILE)).unwrap();
        let mut back = load(&d.join("link").join(LIBRARY_FILE));
        assert_eq!(back.roots, s.roots);
        back.save_to(&d.join("link").join(LIBRARY_FILE)).unwrap();
        assert_eq!(back.saved_in, text(&d.join("Photos")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
