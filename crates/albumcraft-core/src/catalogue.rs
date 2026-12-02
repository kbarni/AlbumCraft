//! The catalogue cache: what the last scan found (folders, files with their date and size) and
//! what was read from each file's header since (its shape and the date it was taken), kept in
//! `dirs::cache_dir()/AlbumCraft/catalogue.json`.
//!
//! At start-up the window shows the cached catalogue at once, while the folders are scanned
//! again in the background; the scan's result then replaces it, keeping what is known about
//! files that did not change (same date and size). Like the thumbnail cache, the file can be
//! deleted at any time: it only makes the start quicker. It never holds notes (those are in
//! `library.json`).

use crate::imaging;
use crate::library::{self, Folder, Photo, ScannedFolder};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Bump when the meaning of a field changes; a cache of another version is ignored.
pub const VERSION: u32 = 2;

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct Catalogue {
    pub version: u32,
    pub folders: Vec<CachedFolder>,
}

#[derive(Serialize, Deserialize, Default, Debug)]
#[serde(default)]
pub struct CachedFolder {
    pub path: String,
    pub files: Vec<CachedFile>,
}

/// One picture. Short field names: a large library has hundreds of thousands of them.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct CachedFile {
    /// The file's path after its folder's path (usually the separator and the file name).
    #[serde(rename = "n")]
    pub rest: String,
    #[serde(rename = "m")]
    pub modified: i64,
    #[serde(rename = "b")]
    pub bytes: u64,
    /// The shape as shown (after the EXIF orientation), when it was read.
    #[serde(rename = "d", skip_serializing_if = "Option::is_none")]
    pub dims: Option<(u32, u32)>,
    /// When the picture was taken (Unix seconds; the file's date when it has no EXIF date), when
    /// it was read.
    #[serde(rename = "t", skip_serializing_if = "Option::is_none")]
    pub taken: Option<i64>,
    /// A video's length in seconds, when it was read.
    #[serde(rename = "s", skip_serializing_if = "Option::is_none")]
    pub secs: Option<f32>,
}

/// What the header of a picture says: its shape and when it was taken. Either is None when the
/// header can't be read.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Details {
    pub dims: Option<(u32, u32)>,
    pub taken: Option<i64>,
    /// A video's length in seconds (None for pictures).
    pub secs: Option<f32>,
}

/// (key, details) of a cached picture whose header was read before.
pub type KnownDetails = Vec<(String, Details)>;

pub fn path() -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join("AlbumCraft").join("catalogue.json"))
}

/// Read the shape and the date taken from the picture's header (JPEG: the first segments only).
pub fn read_details(key: &str) -> Details {
    if let Some(d) = crate::remote::ask(key, |s| s.details(key)) {
        return d.unwrap_or_default();
    }
    if let Some(seed) = key.strip_prefix(imaging::SAMPLE_PREFIX) {
        return Details { dims: seed.parse().ok().map(imaging::sample_size), ..Details::default() };
    }
    if crate::video::is_video(key) {
        let info = crate::video::probe(key);
        return Details { dims: info.as_ref().map(|i| (i.width, i.height)), taken: info.as_ref().and_then(|i| i.taken), secs: info.map(|i| i.duration as f32) };
    }
    if !crate::raw::is_raw(key)
        && let Some(head) = imaging::jpeg_head(key)
    {
        let taken = head.metadata().and_then(|m| crate::import::taken_of(&m));
        return Details { dims: Some(head.oriented_dims()), taken, secs: None };
    }
    Details { dims: library::source_dims(key), taken: crate::import::date_taken(key), secs: None }
}

impl Catalogue {
    /// The catalogue of what the window shows: its folders, and for each picture what `known`
    /// says was read from it.
    pub fn of(folders: &[Folder], photos: &[Photo], known: impl Fn(usize) -> Details) -> Catalogue {
        let folders = folders
            .iter()
            .map(|f| CachedFolder {
                path: f.path.clone(),
                files: f
                    .photos
                    .iter()
                    .filter_map(|&id| {
                        let p = photos.get(id)?;
                        let rest = p.key.strip_prefix(f.path.as_str())?.to_string();
                        let d = known(id);
                        Some(CachedFile { rest, modified: p.modified, bytes: p.bytes, dims: d.dims, taken: d.taken, secs: d.secs })
                    })
                    .collect(),
            })
            .collect();
        Catalogue { version: VERSION, folders }
    }

    /// The folders inside these roots, as a scan would give them, and the details known for
    /// their pictures. At most `limit` pictures.
    pub fn within(self, roots: &[String], limit: usize) -> (Vec<ScannedFolder>, KnownDetails) {
        self.within_except(roots, &[], limit)
    }

    /// `within`, leaving out the `excluded` folders and everything under them.
    pub fn within_except(self, roots: &[String], excluded: &[String], limit: usize) -> (Vec<ScannedFolder>, KnownDetails) {
        let roots = library::distinct_roots(roots);
        let mut scanned = vec![];
        let mut known = vec![];
        let mut remaining = limit;
        for f in self.folders {
            if remaining == 0 {
                break;
            }
            if !roots.iter().any(|r| Path::new(&f.path).starts_with(r)) || f.files.is_empty() || library::is_excluded(Path::new(&f.path), excluded) {
                continue;
            }
            let len = f.files.len().min(remaining);
            let mut files = Vec::with_capacity(len);
            for c in f.files.into_iter().take(len) {
                let key = format!("{}{}", f.path, c.rest);
                if c.dims.is_some() || c.taken.is_some() {
                    known.push((key.clone(), Details { dims: c.dims, taken: c.taken, secs: c.secs }));
                }
                files.push((key, c.modified, c.bytes));
            }
            remaining -= len;
            scanned.push((f.path, files));
        }
        (scanned, known)
    }
}

/// Read the cache at `path`. None when there is none, or it can't be used (damaged, another
/// version): it is only a cache, the scan finds everything again.
pub fn load_from(path: &Path) -> Option<Catalogue> {
    let bytes = std::fs::read(path).ok()?;
    let cat: Catalogue = serde_json::from_slice(&bytes).ok()?;
    (cat.version == VERSION).then_some(cat)
}

/// Write the cache at `path` (to a temporary file, then renamed over it; one write at a time,
/// as they share the temporary file).
pub fn save_to(path: &Path, cat: &Catalogue) -> Result<(), String> {
    static WRITING: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let bytes = serde_json::to_vec(cat).map_err(|e| e.to_string())?;
    let _one = WRITING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    library::write_library(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn photo(key: &str, folder: usize) -> Photo {
        Photo { key: key.into(), name: key.rsplit('/').next().unwrap_or(key).into(), folder, modified: 100, bytes: 2000 }
    }

    #[test]
    fn a_catalogue_comes_back_as_it_was_saved() {
        let dir = std::env::temp_dir().join(format!("albumcraft-catalogue-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let photos = vec![photo("/pics/a/1.jpg", 0), photo("/pics/a/2.jpg", 0), photo("/other/b/3.jpg", 1)];
        let folders = vec![
            Folder { path: "/pics/a".into(), name: "a".into(), date: 100, photos: vec![0, 1] },
            Folder { path: "/other/b".into(), name: "b".into(), date: 100, photos: vec![2] },
        ];
        let cat = Catalogue::of(&folders, &photos, |id| if id == 1 { Details { dims: Some((30, 20)), taken: Some(42), secs: None } } else { Details::default() });
        let path = dir.join("catalogue.json");
        save_to(&path, &cat).unwrap();
        let back = load_from(&path).expect("readable");
        // only the folders inside the library's folders now
        let (scanned, known) = back.within(&["/pics".into()], 1000);
        assert_eq!(scanned, vec![("/pics/a".to_string(), vec![("/pics/a/1.jpg".to_string(), 100, 2000), ("/pics/a/2.jpg".to_string(), 100, 2000)])]);
        assert_eq!(known, vec![("/pics/a/2.jpg".to_string(), Details { dims: Some((30, 20)), taken: Some(42), secs: None })]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn equivalent_roots_restore_the_same_pictures_as_a_scan() {
        let dir = std::env::temp_dir().join(format!("albumcraft-catalogue-roots-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let root = dir.join("pictures");
        let excluded = root.join("excluded");
        std::fs::create_dir_all(&excluded).unwrap();
        std::fs::write(root.join("kept.jpg"), b"x").unwrap();
        std::fs::write(excluded.join("omitted.jpg"), b"x").unwrap();
        let root = root.to_string_lossy().into_owned();
        let excluded = [excluded.to_string_lossy().into_owned()];
        let (expected, _) = library::scan_roots_except(std::slice::from_ref(&root), &[], 10);
        let mut photos = Vec::new();
        let mut folders = Vec::new();
        for (path, files) in &expected {
            let first = photos.len();
            for (key, modified, bytes) in files {
                photos.push(Photo { modified: *modified, bytes: *bytes, ..photo(key, folders.len()) });
            }
            folders.push(Folder { path: path.clone(), name: String::new(), date: 0, photos: (first..photos.len()).collect() });
        }
        let roots = [root.clone(), format!("{root}/"), format!("{root}/.")];
        let (scanned, _) = library::scan_roots_except(&roots, &excluded, 10);
        let (cached, _) = Catalogue::of(&folders, &photos, |_| Details::default()).within_except(&roots, &excluded, 10);
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(expected.len(), 2);
        assert_eq!(scanned.len(), 1);
        assert!(scanned[0].1[0].0.ends_with("kept.jpg"));
        assert_eq!(cached, scanned);
    }

    #[test]
    fn a_damaged_or_other_version_cache_is_ignored() {
        let dir = std::env::temp_dir().join(format!("albumcraft-catalogue-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("catalogue.json");
        std::fs::write(&path, b"{\"version\":1,\"folders\":[{\"path\":").unwrap();
        assert!(load_from(&path).is_none());
        std::fs::write(&path, format!("{{\"version\":{},\"folders\":[]}}", VERSION + 1)).unwrap();
        assert!(load_from(&path).is_none());
        assert!(load_from(&dir.join("missing.json")).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_limit_is_kept() {
        let photos: Vec<Photo> = (0..130)
            .map(|i| {
                let folder = usize::from(i >= 80);
                photo(&format!("/p/{folder}/{i:03}.jpg"), folder)
            })
            .collect();
        let folders = vec![
            Folder { path: "/p/0".into(), name: "0".into(), date: 0, photos: (0..80).collect() },
            Folder { path: "/p/1".into(), name: "1".into(), date: 0, photos: (80..130).collect() },
            Folder { path: "/p/empty".into(), name: "empty".into(), date: 0, photos: vec![] },
        ];
        let details = |id| Details { dims: Some((30, 20)), taken: Some(id as i64), secs: None };
        let catalogue = || Catalogue::of(&folders, &photos, details);
        let roots = ["/p/1".into(), "/p".into(), "/p".into()];
        let (scanned, known) = catalogue().within(&roots, 100);
        assert_eq!(scanned.iter().map(|f| f.1.len()).sum::<usize>(), 100);
        assert_eq!(scanned.iter().map(|f| (f.0.as_str(), f.1.len())).collect::<Vec<_>>(), vec![("/p/0", 80), ("/p/1", 20)]);
        let files: Vec<_> = scanned.into_iter().flat_map(|(_, files)| files).collect();
        let expected: Vec<_> = photos[..100].iter().map(|p| (p.key.clone(), p.modified, p.bytes)).collect();
        assert_eq!(files, expected);
        assert_eq!(known, photos[..100].iter().enumerate().map(|(id, p)| (p.key.clone(), details(id))).collect::<Vec<_>>());

        let excluded = ["/p/0".into()];
        let (scanned, known) = catalogue().within_except(&roots, &excluded, 100);
        assert_eq!(scanned.len(), 1);
        assert_eq!(scanned[0].0, "/p/1");
        assert_eq!(scanned[0].1.len(), 50);
        assert_eq!(known.first().map(|d| d.0.as_str()), Some("/p/1/080.jpg"));
        assert_eq!(known.len(), 50);
        let (exact, _) = catalogue().within(&roots, 80);
        assert_eq!(exact.len(), 1);
        assert_eq!(exact[0].1.len(), 80);
        assert_eq!(catalogue().within(&roots, 0), (vec![], vec![]));
        assert_eq!(Catalogue::default().within(&roots, 100), (vec![], vec![]));
    }

    /// `cargo test --release -p albumcraft-core perf_catalogue -- --ignored --nocapture`: writing
    /// and reading the cache of a library at the scan limit.
    #[test]
    #[ignore]
    fn perf_catalogue() {
        let n = library::SCAN_LIMIT;
        let photos: Vec<Photo> = (0..n).map(|i| photo(&format!("/home/someone/Pictures/{}/IMG_{i:06}.JPG", i / 200), i / 200)).collect();
        let folders: Vec<Folder> = (0..n / 200)
            .map(|f| Folder { path: format!("/home/someone/Pictures/{f}"), name: f.to_string(), date: 0, photos: (f * 200..f * 200 + 200).collect() })
            .collect();
        let dir = std::env::temp_dir().join(format!("albumcraft-catalogue-perf-{}", std::process::id()));
        let path = dir.join("catalogue.json");
        let t = std::time::Instant::now();
        let cat = Catalogue::of(&folders, &photos, |_| Details { dims: Some((4032, 3024)), taken: Some(1_600_000_000), secs: None });
        let built = t.elapsed();
        save_to(&path, &cat).unwrap();
        let saved = t.elapsed() - built;
        let t = std::time::Instant::now();
        let (scanned, known) = load_from(&path).unwrap().within(&["/home/someone/Pictures".into()], n);
        let loaded = t.elapsed();
        let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        println!("{n} pictures: built {built:?} (window thread), written {saved:?}, read {loaded:?}; {} MB", size / 1_000_000);
        assert_eq!((scanned.iter().map(|f| f.1.len()).sum::<usize>(), known.len()), (n, n));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn details_of_a_jpeg_come_from_its_header() {
        let dir = std::env::temp_dir().join(format!("albumcraft-details-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("demo.jpg");
        crate::exifinfo::write_demo_jpeg(&path).unwrap();
        let d = read_details(&path.to_string_lossy());
        assert!(d.dims.is_some_and(|(w, h)| w > 0 && h > 0));
        assert_eq!(d.taken, crate::import::parse_exif_date("2006:08:18 10:34:25"));
        assert_eq!(read_details("/no/such/file.jpg"), Details::default());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
