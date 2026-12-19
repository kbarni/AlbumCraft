//! The colour lookup tables (LUTs) the user brought in: each file is copied once, under a name
//! made from its content (`<id>.cube` or `<id>.png`), into a folder beside the library file, so
//! the library holds only the id. The presets kept in the Presets tab are `Store.lut_presets`;
//! a LUT applied to one picture only is in the folder all the same.
//!
//! `install` tells the edit crate how to find a table by its id (`lut::set_lut_resolver`); tables
//! are read once and kept in memory. A picture whose LUT is not here is shown without it.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use albumcraft_edit::lut::{self, Lut};
use sha1::Digest;

/// The largest `.cube` file read (a 144³ table in text).
const MAX_CUBE_BYTES: u64 = 128 << 20;
/// The largest Hald CLUT picture file read.
const MAX_HALD_BYTES: u64 = 64 << 20;
/// Tables kept in memory at most; past it the cache starts again.
const KEPT: usize = 48;

/// The kinds of file read, by extension.
pub const EXTENSIONS: [&str; 2] = ["cube", "png"];

/// The LUT folder beside a library file: `luts` beside `library.json` in the app's data folder,
/// `albumcraft-luts` beside a library in a folder the user chose (it should say whose it is).
pub fn dir_for(library_file: &Path) -> Option<PathBuf> {
    let parent = library_file.parent()?;
    let name = if library_file.file_name().is_some_and(|n| n == crate::library::LIBRARY_FILE) { "albumcraft-luts" } else { "luts" };
    Some(parent.join(name))
}

/// The folders a LUT is looked for in: the library's, then the app's data folder's (a library
/// moved elsewhere still finds the LUTs it had).
fn dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = [crate::library::store_path(), crate::library::default_store_path()].into_iter().flatten().filter_map(|p| dir_for(&p)).collect();
    v.dedup();
    v
}

fn cache() -> &'static Mutex<HashMap<String, Option<Arc<Lut>>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<Arc<Lut>>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Let the edit crate find LUTs by id (also for `--mcp` and exports).
pub fn install() {
    lut::set_lut_resolver(get);
}

/// The LUT of this id, read from its folder the first time.
pub fn get(id: &str) -> Option<Arc<Lut>> {
    if !lut::valid_id(id) {
        return None;
    }
    if let Some(known) = cache().lock().unwrap_or_else(PoisonError::into_inner).get(id) {
        return known.clone();
    }
    let found = dirs().iter().find_map(|d| read_in(d, id)).map(Arc::new);
    remember(id, found.clone());
    found
}

/// Whether the LUT of this id was read already (Some(false): looked for, not here), without
/// reading anything; None until `get` looked for it.
pub fn known(id: &str) -> Option<bool> {
    cache().lock().unwrap_or_else(PoisonError::into_inner).get(id).map(Option::is_some)
}

/// Keep a table made in memory under `id` (the samples of `--screenshot`).
pub fn keep(id: &str, lut: Lut) {
    remember(id, Some(Arc::new(lut)));
}

/// Whether this computer has the LUT of this id.
pub fn has(id: &str) -> bool {
    get(id).is_some()
}

fn remember(id: &str, lut: Option<Arc<Lut>>) {
    let mut c = cache().lock().unwrap_or_else(PoisonError::into_inner);
    if c.len() >= KEPT {
        c.clear();
    }
    c.insert(id.to_string(), lut);
}

/// The table of `id` in `dir`, when its file is there and can be read.
fn read_in(dir: &Path, id: &str) -> Option<Lut> {
    EXTENSIONS.iter().find_map(|ext| {
        let p = dir.join(format!("{id}.{ext}"));
        let bytes = read_limited(&p).ok()?;
        parse(&bytes, ext).ok().map(|(l, _)| l)
    })
}

fn read_limited(path: &Path) -> Result<Vec<u8>, String> {
    let len = std::fs::metadata(path).map_err(|e| format!("{}: {e}", path.display()))?.len();
    if len > MAX_CUBE_BYTES.max(MAX_HALD_BYTES) {
        return Err(crate::msg!("lut-too-big", "{file} is too large for a LUT.", file = path.display().to_string()).into());
    }
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Read a LUT file's bytes (`ext`: "cube" or "png"); the `.cube` title, if any.
fn parse(bytes: &[u8], ext: &str) -> Result<(Lut, Option<String>), String> {
    match ext {
        "cube" => {
            if bytes.len() as u64 > MAX_CUBE_BYTES {
                return Err("too large".into());
            }
            let text = std::str::from_utf8(bytes).map_err(|_| String::from("not a text file"))?;
            Lut::parse_cube(text.trim_start_matches('\u{feff}'))
        }
        "png" => {
            if bytes.len() as u64 > MAX_HALD_BYTES {
                return Err("too large".into());
            }
            let img = image::load_from_memory_with_format(bytes, image::ImageFormat::Png).map_err(|e| e.to_string())?;
            let (w, h) = (img.width(), img.height());
            // refuse before converting: a cube side of 144 at most
            if (w as u64) * (h as u64) > (lut::MAX_3D as u64).pow(3) {
                return Err(crate::msg!("lut-not-hald", "This picture is not a Hald CLUT.").into());
            }
            let px: Vec<[f32; 3]> = img.to_rgb32f().pixels().map(|p| p.0).collect();
            Lut::from_hald(w, h, &px).map(|l| (l, None))
        }
        _ => Err(crate::msg!("lut-kind", "Only .cube files and Hald CLUT pictures (.png) can be read as LUTs.").into()),
    }
}

/// A LUT brought in: its id and the name it suggests (the `.cube` title, else the file's name).
#[derive(Clone, Debug, PartialEq)]
pub struct Imported {
    pub id: String,
    pub name: String,
}

/// The LUT folder of the library in use.
pub fn library_dir() -> Option<PathBuf> {
    crate::library::store_path().and_then(|p| dir_for(&p))
}

/// Read a LUT file, check it, and copy it into the LUT folder `dir` (`library_dir`; once: the
/// same content twice is one file). Its id names it in edits and presets.
pub fn import_into(file: &Path, dir: &Path) -> Result<Imported, String> {
    let ext = file.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).unwrap_or_default();
    if !EXTENSIONS.contains(&ext.as_str()) {
        return Err(crate::msg!("lut-kind", "Only .cube files and Hald CLUT pictures (.png) can be read as LUTs.").into());
    }
    let bytes = read_limited(file)?;
    let (table, title) = parse(&bytes, &ext).map_err(|e| crate::msg!("lut-unreadable", "{file} can't be read as a LUT: {error}", file = file.display().to_string(), error = e).to_string())?;
    let hash = sha1::Sha1::digest(&bytes);
    let id: String = hash.iter().take(8).map(|b| format!("{b:02x}")).collect();
    let target = dir.join(format!("{id}.{ext}"));
    if !target.is_file() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        match craft_atomic::write_new(&target, &bytes) {
            Ok(()) => {}
            // written meanwhile by another copy of the program: the same content
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(format!("{}: {e}", target.display())),
        }
    }
    remember(&id, Some(Arc::new(table)));
    let stem = file.file_stem().map(|s| s.to_string_lossy().replace(['_', '-'], " ").trim().to_string()).unwrap_or_default();
    let name = title.filter(|t| !t.is_empty()).unwrap_or(if stem.is_empty() { "LUT".into() } else { stem });
    Ok(Imported { id, name: name.chars().take(80).collect() })
}

/// Copy the LUT files of the folder beside `old` (a library file) to the one beside `new`, for a
/// library moved there. Files already there are left alone.
pub fn copy_beside(old: &Path, new: &Path) {
    let (Some(from), Some(to)) = (dir_for(old), dir_for(new)) else { return };
    if from == to {
        return;
    }
    let Ok(entries) = std::fs::read_dir(&from) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let ok = p.extension().and_then(|x| x.to_str()).is_some_and(|x| EXTENSIONS.contains(&x)) && p.file_stem().and_then(|s| s.to_str()).is_some_and(lut::valid_id);
        if !ok {
            continue;
        }
        let (Some(name), Ok(bytes)) = (p.file_name(), std::fs::read(&p)) else { continue };
        let target = to.join(name);
        if !target.exists() && std::fs::create_dir_all(&to).is_ok() {
            let _ = craft_atomic::write_new(&target, &bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("albumcraft-luts-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const INVERT: &str = "TITLE \"Negative\"\nLUT_3D_SIZE 2\n1 1 1\n0 1 1\n1 0 1\n0 0 1\n1 1 0\n0 1 0\n1 0 0\n0 0 0\n";

    #[test]
    fn a_cube_file_is_copied_once_under_its_content() {
        let d = temp_dir("cube");
        let src = d.join("my_film-look.CUBE");
        std::fs::write(&src, INVERT).unwrap();
        let store = d.join("luts");
        let a = import_into(&src, &store).unwrap();
        assert_eq!(a.name, "Negative");
        assert!(lut::valid_id(&a.id));
        assert!(store.join(format!("{}.cube", a.id)).is_file());
        // the same content again: the same id, one file
        let again = d.join("copy.cube");
        std::fs::write(&again, INVERT).unwrap();
        assert_eq!(import_into(&again, &store).unwrap().id, a.id);
        assert_eq!(std::fs::read_dir(&store).unwrap().count(), 1);
        assert!(read_in(&store, &a.id).is_some());
        // without a title, the file's name
        let plain = d.join("warm_sunset.cube");
        std::fs::write(&plain, INVERT.replace("TITLE \"Negative\"\n", "")).unwrap();
        assert_eq!(import_into(&plain, &store).unwrap().name, "warm sunset");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_hald_picture_is_read() {
        let d = temp_dir("hald");
        let n = 4u32;
        let img = image::RgbImage::from_fn(8, 8, |x, y| {
            let i = y * 8 + x;
            let f = |v: u32| (v * 255 / (n - 1)) as u8;
            image::Rgb([f(i % n), f(i / n % n), f(i / n / n)])
        });
        let src = d.join("identity.png");
        img.save(&src).unwrap();
        let got = import_into(&src, &d.join("luts")).unwrap();
        assert_eq!(read_in(&d.join("luts"), &got.id).map(|l| l.size()), Some(4));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn other_files_are_refused_and_nothing_is_copied() {
        let d = temp_dir("bad");
        let store = d.join("luts");
        for (name, bytes) in [("a.txt", b"x".to_vec()), ("b.cube", b"LUT_3D_SIZE 2\n0 0 0\n".to_vec()), ("c.cube", vec![0xff, 0xfe, 0x00]), ("d.png", b"not a png".to_vec())] {
            let p = d.join(name);
            std::fs::write(&p, bytes).unwrap();
            assert!(import_into(&p, &store).is_err(), "{name}");
        }
        assert!(!store.exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_folder_is_beside_the_library() {
        assert_eq!(dir_for(Path::new("/d/AlbumCraft/library.json")), Some(PathBuf::from("/d/AlbumCraft/luts")));
        assert_eq!(dir_for(Path::new("/p/albumcraft-library.json")), Some(PathBuf::from("/p/albumcraft-luts")));
        assert_eq!(get("../../etc/passwd"), None);
    }

    #[test]
    fn moving_the_library_copies_its_luts() {
        let d = temp_dir("move");
        let old = d.join("a").join("library.json");
        let new = d.join("b").join(crate::library::LIBRARY_FILE);
        let src = d.join("x.cube");
        std::fs::write(&src, INVERT).unwrap();
        let got = import_into(&src, &dir_for(&old).unwrap()).unwrap();
        std::fs::write(dir_for(&old).unwrap().join("notes.txt"), "x").unwrap();
        copy_beside(&old, &new);
        let to = dir_for(&new).unwrap();
        assert!(to.join(format!("{}.cube", got.id)).is_file());
        assert!(!to.join("notes.txt").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
