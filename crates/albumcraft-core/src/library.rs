//! The catalogue: scanned folders, per-photo notes (pick/reject, rating, captions, tags, edits) and albums.

use crate::imaging::{self, EditOp, SAMPLE_PREFIX};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::panic::AssertUnwindSafe;
use std::sync::{Arc, Condvar, Mutex, PoisonError};

/// `ALBUMCRAFT_TRACE=1`: print how long the slow steps take (to standard error).
pub fn tracing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("ALBUMCRAFT_TRACE").is_some())
}

/// With `ALBUMCRAFT_TRACE`, print `what` and the time since `start` when it is over `min_ms`.
pub fn trace_since(what: &str, start: std::time::Instant, min_ms: u128) {
    let ms = start.elapsed().as_millis();
    if tracing() && ms >= min_ms {
        eprintln!("[trace] {what}: {ms} ms");
    }
}

pub const EXTENSIONS: [&str; 9] = ["jpg", "jpeg", "png", "gif", "bmp", "webp", "tif", "tiff", "jpe"];

/// Whether a file with this (lower-case) extension is shown in the library: a picture, a raw
/// file, a HEIC or AVIF photo (with the `heif` / `avif` features) or (with the `video` feature) a
/// video.
pub fn is_picture_extension(ext: &str) -> bool {
    EXTENSIONS.contains(&ext) || crate::raw::RAW_EXTENSIONS.contains(&ext) || crate::heif::is_heif_extension(ext) || crate::video::is_video_extension(ext)
}

/// Culling flag: keep it (pick), drop it (reject), or not decided.
#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Flag {
    #[default]
    None,
    Pick,
    Reject,
}

impl Flag {
    pub fn is_none(&self) -> bool {
        *self == Flag::None
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Meta {
    /// Earlier libraries' yes/no star, read once and turned into a pick (see `Store::sanitize`).
    #[serde(skip_serializing)]
    pub star: bool,
    #[serde(skip_serializing_if = "Flag::is_none")]
    pub flag: Flag,
    /// 0 = not rated, 1–5 stars.
    #[serde(skip_serializing_if = "is_zero")]
    pub rating: u8,
    pub caption: String,
    pub tags: Vec<String>,
    /// Proposed tags the user said this picture does not show (tag proposals leave them out
    /// here and lower them for pictures like it).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub not_tags: Vec<String>,
    pub people: Vec<String>,
    pub edits: Vec<EditOp>,
    /// Where the picture was taken, when the user set or removed it (else the file's GPS is used).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<crate::geo::Place>,
    /// When the picture was taken, when the user set it (else the file's date is used); may be
    /// a year or a month alone (`taken.rs`).
    #[serde(default, with = "crate::taken::iso", skip_serializing_if = "Option::is_none")]
    pub taken: Option<craft_metadata::DateTime>,
    /// A video's in and out points and the frame its thumbnail shows, when the user set them.
    #[serde(skip_serializing_if = "crate::video::VideoMeta::is_empty")]
    pub video: crate::video::VideoMeta,
    /// What the user decided about faces of this picture (moved, "not this person", ignored,
    /// not a face), by the face's box: no vectors here.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<crate::faces::FaceNote>,
}

fn is_zero(v: &u8) -> bool {
    *v == 0
}

/// Highest rating.
pub const MAX_RATING: u8 = 5;

impl Meta {
    pub fn is_empty(&self) -> bool {
        !self.star
            && self.flag == Flag::None
            && self.rating == 0
            && self.caption.is_empty()
            && self.tags.is_empty()
            && self.not_tags.is_empty()
            && self.people.is_empty()
            && self.edits.is_empty()
            && self.place.is_none()
            && self.taken.is_none()
            && self.video.is_empty()
            && self.faces.is_empty()
    }

    /// Turn an old yes/no star into a pick, keep the rating in range and drop a damaged place.
    fn upgrade(&mut self) {
        if std::mem::take(&mut self.star) && self.flag == Flag::None {
            self.flag = Flag::Pick;
        }
        self.rating = self.rating.min(MAX_RATING);
        if self.place.as_ref().is_some_and(|p| !p.is_valid()) {
            self.place = None;
        }
        self.video.sanitize();
        self.faces.retain(|f| f.r.iter().all(|v| v.is_finite()) && f.r[2] > 0.0 && f.r[3] > 0.0);
    }
}

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
pub struct Album {
    pub name: String,
    pub keys: Vec<String>,
    /// An album of the Immich server signed in to (kept in its notes and sent to it), as
    /// opposed to one of this computer. A server album holds only that server's pictures.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub server: bool,
}

impl Album {
    /// An album of this computer.
    pub fn new(name: impl Into<String>, keys: Vec<String>) -> Album {
        Album { name: name.into(), keys, server: false }
    }
}

/// The version of `library.json`'s format this program writes. A library saved by a newer
/// version (a higher number) is never saved over: fields this version does not know would be
/// lost.
pub const FORMAT_VERSION: u32 = 1;

/// The order of the pictures of a folder, album, person or Picks.
#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    /// By file name (folders); as arranged (albums).
    #[default]
    Name,
    /// By the date taken (EXIF), oldest first; the file's date when there is none.
    Taken,
    /// Highest rating first, then by name.
    Rating,
}

/// Which colour profile pictures are shown through (`cms::set_display`).
#[derive(Serialize, Deserialize, Default, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum MonitorProfile {
    /// The one the system gives the monitor, where AlbumCraft must apply it itself (Windows,
    /// Linux); on macOS the system already shows the window's colours through it.
    #[default]
    System,
    /// None: pictures are shown as sRGB.
    Off,
    /// An ICC profile file chosen by the user.
    File(String),
}

/// The bar at the bottom of the library.
#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum BarStyle {
    /// One line, shown while something is selected; the buttons lose their names when the
    /// window is narrow.
    #[default]
    Compact,
    /// Always shown: thumbnails of the selection and large buttons.
    Tray,
}

/// How the scroll bar of the library's grid works.
#[derive(Serialize, Deserialize, Default, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum ScrollMode {
    /// The handle's position is the position in the library.
    Position,
    /// The handle rests in the middle of the track; dragging it up or down scrolls, faster the
    /// farther it is dragged, and it springs back when let go.
    #[default]
    Speed,
}

/// A cache on disk that the settings can empty.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cache {
    Thumbs,
    Tiles,
}

/// The bytes of the files in `dir` and its subfolders (0 when it does not exist).
pub fn dir_bytes(dir: &Path) -> u64 {
    let mut total = 0;
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                stack.push(e.path());
            } else {
                total += m.len();
            }
        }
    }
    total
}

/// The bytes used by the thumbnail cache and the map tile cache.
pub fn cache_sizes() -> (u64, u64) {
    let of = |d: Option<PathBuf>| d.map(|d| dir_bytes(&d)).unwrap_or(0);
    (of(crate::thumbcache::cache_dir()), of(crate::online::tile_cache_dir()))
}

/// Remove every file of a cache (they are made or downloaded again when needed).
pub fn clear_cache(which: Cache) -> Result<(), String> {
    let dir = match which {
        Cache::Thumbs => crate::thumbcache::cache_dir(),
        Cache::Tiles => crate::online::tile_cache_dir(),
    };
    match dir {
        Some(d) if d.exists() => std::fs::remove_dir_all(&d).map_err(|e| format!("{}: {e}", d.display())),
        _ => Ok(()),
    }
}

/// The rename records this version can read, each on its own: one damaged record must not take
/// the others with it (`Store::load_from` keeps the unreadable ones in `rename_log_unreadable`).
fn readable_records<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<crate::rename_tx::Record>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(v.as_array().map(|list| list.iter().filter_map(|r| serde_json::from_value(r.clone()).ok()).collect()).unwrap_or_default())
}

/// The rename records of a library file's text that can't be read (see `readable_records`).
fn unreadable_records(text: &str) -> Vec<serde_json::Value> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else { return vec![] };
    match v.get("rename_log") {
        None | Some(serde_json::Value::Null) => vec![],
        Some(serde_json::Value::Array(list)) => list.iter().filter(|r| serde_json::from_value::<crate::rename_tx::Record>((*r).clone()).is_err()).cloned().collect(),
        Some(other) => vec![other.clone()],
    }
}

/// A value from `library.json`, or the default when it holds one this version does not know
/// (a newer version's setting must not make the whole library unreadable).
fn or_default<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned + Default>(d: D) -> Result<T, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(serde_json::from_value(v).unwrap_or_default())
}

/// A preset made from a LUT file: the LUT's id (`luts.rs`) and the name the user gave it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LutPreset {
    pub id: String,
    pub name: String,
}

impl LutPreset {
    /// The look this preset puts on a picture.
    pub fn look(&self) -> crate::looks::Look {
        crate::looks::Look::Lut { id: self.id.clone(), name: self.name.clone() }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Store {
    /// The format version it was saved in (`FORMAT_VERSION`; libraries saved before it was
    /// recorded read as this one).
    pub version: u32,
    /// The folder the library file was in when it was last saved: when it is found in another
    /// one, the paths follow it (`portable.rs`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub saved_in: String,
    pub roots: Vec<String>,
    /// Folders inside the roots that are left out (with everything under them).
    pub excluded: Vec<String>,
    /// Notes by picture (file path). Notes on the built-in sample pictures are not saved.
    #[serde(serialize_with = "without_samples")]
    pub meta: HashMap<String, Meta>,
    pub albums: Vec<Album>,
    /// Saved searches shown as albums (`smart_albums.rs`); they stay on this computer.
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "or_default")]
    pub smart_albums: Vec<crate::smart_albums::SmartAlbum>,
    /// A folder's description (by folder path), shown under its name in the picture grid.
    pub folder_notes: HashMap<String, String>,
    /// A folder's caption (by folder path): one short line under its name in the sidebar and
    /// beside it in the picture grid.
    pub folder_captions: HashMap<String, String>,
    pub thumb_size: f32,
    /// Folders whose .picasa.ini was already imported once.
    pub imported_ini: Vec<String>,
    /// No longer used (a question of the two-version view, removed); kept so that older
    /// libraries load.
    pub dont_ask_end_2up: bool,
    /// Last used print layout or size, the sizes added, fit, border, text, copies and printer.
    #[serde(deserialize_with = "or_default")]
    pub print: crate::print::PrintSettings,
    /// Appearance: "system", "light" or "dark".
    pub theme: String,
    /// The look besides light / dark: "calm" (flat, one-colour icons) or "bright" (gradients,
    /// colour icons); see the window's `theme::Style`.
    pub style: String,
    /// How the sidebar lists the folders: "years" (by year, newest first) or "tree" (as they are
    /// on disk, under each library folder).
    pub folder_view: String,
    /// The sidebar's sections the user has folded away (Albums, People, Tags, Folders).
    pub closed_sections: Vec<String>,
    /// The tag hierarchy: a tag (as spelt in the library) and the tag it is under; an empty
    /// parent keeps a tag that no picture has yet at the top (a group). See `tags`.
    pub tag_parents: std::collections::BTreeMap<String, String>,
    /// The interface's language, as a code ("en", "fr"…); empty = the system's.
    pub language: String,
    /// Slideshow (and movie) settings.
    pub slideshow: crate::slides::SlideSettings,
    /// Online maps (OpenStreetMap tiles and place search): None until the user has been asked.
    pub online_maps: Option<bool>,
    /// Exported copies get the picture's location in their EXIF.
    pub export_location: bool,
    /// Exported copies keep the original's camera information (EXIF: camera, lens, exposure,
    /// date taken), without its GPS position, which follows `export_location`.
    pub export_exif: bool,
    /// Exported and emailed copies carry the picture's notes (rating, caption, tags, people)
    /// in their XMP.
    pub export_notes: bool,
    /// Exported copies keep the original's colour space and profile (Display P3, Adobe RGB…)
    /// instead of sRGB (`export::Options.original_colours`). Emailed copies are always sRGB.
    pub export_original_colours: bool,
    /// Copies in a format (`export::FORMATS`) keep the whole picture, with `export_padding`
    /// around it, instead of being cropped to the shape.
    pub export_fit: bool,
    #[serde(deserialize_with = "or_default")]
    pub export_padding: crate::framing::Padding,
    /// Written into exported and emailed copies (EXIF Artist and Copyright) when not empty.
    pub export_creator: String,
    pub export_copyright: String,
    /// The signature or logo laid on exported pictures.
    #[serde(deserialize_with = "or_default")]
    pub export_signature: crate::export::Signature,
    /// The folder the last export went to (offered first next time).
    pub export_to: Option<String>,
    /// The folder the last import copied into a new folder of (offered first next time).
    pub import_to: Option<String>,
    /// The editor's info panel is shown.
    pub info_open: bool,
    /// Sections of the info panel opened (true) or closed (false) by the user; others use their
    /// default.
    pub info_sections: HashMap<String, bool>,
    /// Videos play without their sound (the editor's sound button, M).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub video_muted: bool,
    /// Last used collage style, page and background.
    pub collage: crate::collage::CollageSettings,
    /// Last used contact sheet settings.
    pub contact_sheet: crate::collage::SheetSettings,
    /// The order of the pictures in the library.
    #[serde(deserialize_with = "or_default")]
    pub sort: Sort,
    /// The bar at the bottom of the library: compact or the tray.
    #[serde(deserialize_with = "or_default")]
    pub bar_style: BarStyle,
    /// The colour profile pictures are shown through (Settings › Interface).
    #[serde(deserialize_with = "or_default")]
    pub monitor_profile: MonitorProfile,
    /// How the library's scroll bar works: the handle's position or its distance from the middle.
    #[serde(deserialize_with = "or_default")]
    pub scroll_mode: ScrollMode,
    /// The Timeline starts with the oldest month instead of the newest.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub timeline_oldest_first: bool,
    /// The hot folder: a library folder (or one inside it) watched for new pictures, such as
    /// the one a tethered camera saves into (empty: none chosen).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub hot_folder: String,
    /// The hot folder is watched.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hot_folder_on: bool,
    /// Each new picture of the hot folder is opened in the viewer.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hot_folder_show: bool,
    /// The date scrubber beside the grid is hidden (its button at the top right of the grid).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub scrubber_hidden: bool,
    /// Pictures whose names differ only in the extension (a raw file and its JPEG) are not
    /// shown as one stack (`stacks.rs`; Settings › Folders).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub no_auto_stacks: bool,
    /// Stacks the user took apart: a stack with any of these pictures is not made.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub unstacked: Vec<String>,
    /// Pictures the user made the cover of their stack.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stack_covers: Vec<String>,
    /// The user's presets made from LUT files (Presets tab › My presets), in the order shown;
    /// the files are in the LUT folder beside the library (`luts.rs`).
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "or_default")]
    pub lut_presets: Vec<LutPreset>,
    /// The editor's Edit tab opens on its sliders (Advanced) rather than the one-click fixes.
    pub edit_advanced: bool,
    /// The editor's histogram shows the red, green and blue curves rather than luminance.
    pub hist_rgb: bool,
    /// Height of the editor's list of edit steps in points (dragged by its handle; 0 = the
    /// starting height).
    pub steps_h: f32,
    /// Widths of the editor's side panels in points, set by dragging their inner edge: the
    /// tools on the left and the info panel on the right (0 = the starting width).
    pub edit_tools_w: f32,
    pub info_w: f32,
    /// The Export dialog's starting size (longest side in pixels, 0 = original) and JPEG quality.
    pub export_size: u32,
    pub export_quality: u8,
    /// The AI features are on (Settings › AI features): background analysis, smart search,
    /// More like this, tag proposals. Off: no network is loaded or run.
    pub ai_enabled: bool,
    /// The user paused the background analysis of the library (AI features).
    pub analysis_paused: bool,
    /// The search pack the user chose (a pack id); empty: Multilingual (`smart_search::DEFAULT_PACK`).
    pub search_pack: String,
    /// Faces are found and grouped by person (AI features): None until the user has been asked
    /// (once, at a start; also in Settings › AI features). Off by default: face vectors are
    /// biometric data, even kept on this computer.
    pub faces_enabled: Option<bool>,
    /// Names of the face groups (`face_groups::GroupId`, kept in the analysis folder). A name
    /// is a person, like the names typed on pictures (`Meta.people`): both are one list.
    pub person_names: std::collections::BTreeMap<u32, String>,
    /// A person's caption and description (like a folder's), by the name's `tags::key`; they
    /// follow the person when it is renamed.
    pub person_texts: std::collections::BTreeMap<String, (String, String)>,
    /// Face groups the user merged: group -> the group it was added to.
    pub person_merged: std::collections::BTreeMap<u32, u32>,
    /// Names proposed for a group and refused (group, name as `tags::key`).
    pub refused_names: Vec<(u32, String)>,
    /// "Same person?" answered No: pairs of groups (smaller number first).
    pub refused_merges: Vec<(u32, u32)>,
    /// Groups of faces kept out of the way (strangers): not listed with the people.
    pub hidden_groups: std::collections::BTreeSet<u32>,
    /// Pictures and folders (with everything under them) not looked at for faces: paintings,
    /// screenshots of games… Their faces are not found, and those found before are left out of
    /// the people (`Store::no_faces`).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub faces_excluded: Vec<String>,
    /// Last used web gallery theme, layout, picture size and captions.
    #[serde(deserialize_with = "or_default")]
    pub gallery: crate::gallery::GallerySettings,
    /// Look for a newer release of AlbumCraft when it starts (Settings > Interface).
    pub check_updates: bool,
    /// The Immich server the user signed in to (no secret here: see `immich::save_secret`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub immich: Option<crate::immich::Account>,
    /// The window shows the Immich server's pictures rather than the folders on this computer.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub use_immich: bool,
    /// "Write notes to XMP" may change the XMP block already inside a picture file (JPEG,
    /// PNG); off: such pictures get a sidecar file instead (Settings › Folders).
    pub xmp_embedded: bool,
    /// What each picture's XMP said when last read or written, by picture (`xmp_sync`), to tell
    /// what another program changed.
    #[serde(skip_serializing_if = "HashMap::is_empty")]
    pub xmp_seen: HashMap<String, crate::xmp_sync::Seen>,
    /// Partial embedded reads already applied in this session.
    #[serde(skip)]
    pub xmp_recovered: HashMap<String, crate::xmp_sync::Stamp>,
    /// Batch rename rules saved under a name (`rename`, the Batch rename dialog).
    #[serde(deserialize_with = "or_default", skip_serializing_if = "Vec::is_empty")]
    pub rename_presets: Vec<crate::rename::Preset>,
    /// Cameras for batch renaming by camera numbering, with their counters (`camera_numbers`).
    #[serde(deserialize_with = "or_default", skip_serializing_if = "Vec::is_empty")]
    pub camera_profiles: Vec<crate::camera_numbers::Profile>,
    /// The batch renames done and undone, oldest first (at most `rename_tx::LOG_LIMIT`): what
    /// Undo may put back, and how a rename stopped half way is finished (`rename_tx`). Saving
    /// the library with a transaction's record commits it.
    #[serde(deserialize_with = "readable_records", skip_serializing_if = "Vec::is_empty")]
    pub rename_log: Vec<crate::rename_tx::Record>,
    /// Records of `rename_log` this version could not read (damaged, or a newer version's), kept
    /// as they were: while one is there, a rename left half way whose record is not readable is
    /// not decided (`rename_tx::recover`), never taken for one that was not saved.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rename_log_unreadable: Vec<serde_json::Value>,
    /// How far the commits of named imports (`import_tx`, kept in the library's ledger) are
    /// applied to this library: a save behind the ledger applies the rest first.
    #[serde(deserialize_with = "or_default", skip_serializing_if = "crate::import_tx::Applied::is_empty")]
    pub imports: crate::import_tx::Applied,
    /// The library file as last read or written, to tell what others changed in it since.
    #[serde(skip)]
    pub base: crate::saving::Base,
}

/// The part of a `Store` that belongs to one library (its pictures' notes, albums, folders),
/// as opposed to the settings. The window's one `Store` holds this computer's part and, once
/// signed in, an Immich server's beside it; each is saved in its own file
/// (`Store::server_part`, `without_server`).
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct LibraryPart {
    pub roots: Vec<String>,
    pub excluded: Vec<String>,
    pub meta: HashMap<String, Meta>,
    pub albums: Vec<Album>,
    pub folder_notes: HashMap<String, String>,
    pub folder_captions: HashMap<String, String>,
    pub imported_ini: Vec<String>,
    pub tag_parents: std::collections::BTreeMap<String, String>,
    /// For a server's part: how many times the window had been given the server's changes
    /// when it was saved (`immich::Engine::given`).
    #[serde(skip_serializing_if = "is_zero_u64")]
    pub server_generation: u64,
}

fn is_zero_u64(n: &u64) -> bool {
    *n == 0
}

/// What `Store::take_server` took out, to put back with `put_server` exactly where it was.
#[derive(Default, Debug)]
pub struct ServerPart {
    pub part: LibraryPart,
    /// Where each server album stood among the albums.
    album_places: Vec<usize>,
}

impl ServerPart {
    /// A server's part read from its file (its albums go after this computer's).
    pub fn of(part: LibraryPart) -> ServerPart {
        ServerPart { part, album_places: vec![] }
    }
}

impl Store {
    /// Take the server's notes, albums and folders out of this store (its pictures' keys and
    /// folders start with `remote::PREFIX`, its albums are marked `server`), leaving this
    /// computer's. The tag hierarchy is shared: it stays, and the part gets a copy.
    pub fn take_server(&mut self) -> ServerPart {
        let remote = crate::remote::is_remote;
        let mut out = ServerPart::default();
        let p = &mut out.part;
        let (srv, local): (Vec<String>, Vec<String>) = std::mem::take(&mut self.roots).into_iter().partition(|r| remote(r));
        (p.roots, self.roots) = (srv, local);
        let keys: Vec<String> = self.meta.keys().filter(|k| remote(k)).cloned().collect();
        for k in keys {
            if let Some(m) = self.meta.remove(&k) {
                p.meta.insert(k, m);
            }
        }
        let mut i = 0;
        let mut at = 0;
        while i < self.albums.len() {
            if self.albums[i].server {
                p.albums.push(self.albums.remove(i));
                out.album_places.push(at);
            } else {
                i += 1;
            }
            at += 1;
        }
        for (from, to) in [(&mut self.folder_notes, &mut p.folder_notes), (&mut self.folder_captions, &mut p.folder_captions)] {
            let keys: Vec<String> = from.keys().filter(|k| remote(k)).cloned().collect();
            for k in keys {
                if let Some(v) = from.remove(&k) {
                    to.insert(k, v);
                }
            }
        }
        p.tag_parents = self.tag_parents.clone();
        out
    }

    /// Put back what `take_server` took (or a server's part read from its file: its albums
    /// then go after this computer's).
    pub fn put_server(&mut self, out: ServerPart) {
        let ServerPart { part, album_places } = out;
        self.roots.extend(part.roots);
        self.meta.extend(part.meta);
        for (n, mut a) in part.albums.into_iter().enumerate() {
            a.server = true;
            match album_places.get(n) {
                Some(&at) if at <= self.albums.len() => self.albums.insert(at, a),
                _ => self.albums.push(a),
            }
        }
        self.folder_notes.extend(part.folder_notes);
        self.folder_captions.extend(part.folder_captions);
        for (child, parent) in part.tag_parents {
            self.tag_parents.entry(child).or_insert(parent);
        }
    }

    /// A copy of the server's part (for its `library.json`), the store unchanged.
    pub fn server_part(&self) -> LibraryPart {
        let remote = crate::remote::is_remote;
        let pick = |m: &HashMap<String, String>| m.iter().filter(|(k, _)| remote(k)).map(|(k, v)| (k.clone(), v.clone())).collect();
        LibraryPart {
            roots: self.roots.iter().filter(|r| remote(r)).cloned().collect(),
            excluded: vec![],
            meta: self.meta.iter().filter(|(k, _)| remote(k)).map(|(k, v)| (k.clone(), v.clone())).collect(),
            albums: self.albums.iter().filter(|a| a.server).cloned().collect(),
            folder_notes: pick(&self.folder_notes),
            folder_captions: pick(&self.folder_captions),
            imported_ini: vec![],
            tag_parents: self.tag_parents.clone(),
            server_generation: 0,
        }
    }

    /// Run `f` on this computer's part alone (to save it, or move it): the server's part is
    /// taken out meanwhile and put back where it was.
    pub fn without_server<R>(&mut self, f: impl FnOnce(&mut Store) -> R) -> R {
        let out = self.take_server();
        let r = f(self);
        self.put_server(out);
        r
    }
}

impl LibraryPart {
    /// Read a library part saved with `save_to` (missing: an empty one; damaged: an error, and
    /// the file is left as it is).
    pub fn load_from(path: &Path) -> Result<LibraryPart, String> {
        match std::fs::read(path) {
            Ok(bytes) => {
                let mut part: LibraryPart = serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
                for m in part.meta.values_mut() {
                    m.upgrade();
                }
                Ok(part)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(LibraryPart::default()),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    pub fn snapshot(&mut self) -> Result<Vec<u8>, String> {
        self.meta.retain(|_, m| !m.is_empty());
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
}

fn without_samples<S: serde::Serializer>(meta: &HashMap<String, Meta>, s: S) -> Result<S::Ok, S::Error> {
    s.collect_map(meta.iter().filter(|(key, _)| !key.starts_with(SAMPLE_PREFIX)))
}

impl Store {
    /// The export settings as `export::Options` at this size and quality (the signature only
    /// when it is switched on).
    pub fn export_options(&self, max_dim: u32, quality: u8) -> crate::export::Options {
        crate::export::Options {
            max_dim,
            quality,
            camera_info: self.export_exif,
            creator: self.export_creator.trim().to_string(),
            copyright: self.export_copyright.trim().to_string(),
            signature: self.export_signature.shows().then(|| self.export_signature.clone()),
            notes: self.export_notes,
            original_colours: self.export_original_colours,
            format: None,
            padding: None,
        }
    }
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: FORMAT_VERSION,
            saved_in: String::new(),
            roots: vec![],
            excluded: vec![],
            meta: HashMap::new(),
            albums: vec![],
            smart_albums: vec![],
            folder_notes: HashMap::new(),
            folder_captions: HashMap::new(),
            thumb_size: 120.0,
            imported_ini: vec![],
            dont_ask_end_2up: false,
            print: Default::default(),
            theme: "system".into(),
            style: "calm".into(),
            folder_view: "years".into(),
            closed_sections: Vec::new(),
            tag_parents: Default::default(),
            language: String::new(),
            slideshow: Default::default(),
            online_maps: None,
            export_location: true,
            export_exif: true,
            export_notes: true,
            export_original_colours: false,
            export_fit: false,
            export_padding: Default::default(),
            export_creator: String::new(),
            export_copyright: String::new(),
            export_signature: Default::default(),
            export_to: None,
            import_to: None,
            info_open: true,
            video_muted: false,
            info_sections: HashMap::new(),
            collage: Default::default(),
            contact_sheet: Default::default(),
            sort: Sort::Name,
            bar_style: BarStyle::Compact,
            monitor_profile: MonitorProfile::System,
            scroll_mode: ScrollMode::Speed,
            timeline_oldest_first: false,
            hot_folder: String::new(),
            hot_folder_on: false,
            hot_folder_show: false,
            scrubber_hidden: false,
            no_auto_stacks: false,
            unstacked: vec![],
            stack_covers: vec![],
            lut_presets: vec![],
            edit_advanced: false,
            hist_rgb: false,
            steps_h: 0.0,
            edit_tools_w: 0.0,
            info_w: 0.0,
            export_size: 0,
            export_quality: 90,
            analysis_paused: false,
            ai_enabled: true,
            search_pack: String::new(),
            faces_enabled: None,
            person_names: Default::default(),
            person_texts: Default::default(),
            person_merged: Default::default(),
            refused_names: vec![],
            refused_merges: vec![],
            hidden_groups: Default::default(),
            faces_excluded: vec![],
            rename_presets: vec![],
            camera_profiles: vec![],
            rename_log: vec![],
            rename_log_unreadable: vec![],
            imports: Default::default(),
            gallery: Default::default(),
            check_updates: true,
            immich: None,
            use_immich: false,
            xmp_embedded: true,
            xmp_seen: HashMap::new(),
            xmp_recovered: HashMap::new(),
            base: Default::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// Per-folder .picasa.ini settings files (imported once, never written):
//   [Picasa]  name= description= location= category= date=
//   [.album:<token>]  name= token= date= ...
//   [<file name>]  star=yes  caption=  keywords=a,b  rotate=rotate(n)  crop=rect64(hex)
//                  faces=rect64(hex),<contact id>;rect64(hex),<contact id>;...
//   [Contacts] / [Contacts2]  <contact id>=<name>[;...]
//                  filters=name=1,args;name=1,args;  albums=token1,token2

#[derive(Default, Debug)]
pub struct IniFolder {
    pub name: Option<String>,
    pub description: Option<String>,
    /// lower-case file name -> path of each picture in the folder, as a scan names it. All of
    /// them, also those a scan left out at its limit: the notes are brought in only once.
    pub files: HashMap<String, String>,
    /// lower-case file name -> notes for that picture
    pub photos: HashMap<String, Meta>,
    /// album token -> album name
    pub albums: Vec<(String, String)>,
    /// (lower-case file name, album token)
    pub memberships: Vec<(String, String)>,
    /// Faces someone marked: (lower-case file name, left / top / right / bottom as fractions,
    /// contact id). Not imported yet (people come with face grouping); read for its tests.
    pub faces: Vec<(String, [f32; 4], u64)>,
    /// The same faces with the box turned the way the picture is shown (the file's EXIF
    /// orientation; the boxes are written in the stored picture): left / top / right / bottom.
    pub upright_faces: Vec<(String, [f32; 4], u64)>,
    /// Contact id -> the person's name.
    pub contacts: HashMap<u64, String>,
}

/// A box (left / top / right / bottom as fractions) written in the stored picture, in the
/// picture as shown, for any of the eight EXIF orientations.
pub fn upright_box(r: [f32; 4], orientation: u8) -> [f32; 4] {
    let [l, t, rr, b] = r;
    match orientation {
        2 => [1.0 - rr, t, 1.0 - l, b],
        3 => [1.0 - rr, 1.0 - b, 1.0 - l, 1.0 - t],
        4 => [l, 1.0 - b, rr, 1.0 - t],
        5 => [t, l, b, rr],
        6 => [1.0 - b, l, 1.0 - t, rr],
        7 => [1.0 - b, 1.0 - rr, 1.0 - t, 1.0 - l],
        8 => [t, 1.0 - rr, b, 1.0 - l],
        _ => r,
    }
}

/// rect64(hex): four 16-bit numbers (left, top, right, bottom) as fractions of 65535.
fn parse_rect64(hex: &str) -> Option<[f32; 4]> {
    let v = u64::from_str_radix(hex.trim(), 16).ok()?;
    let part = |shift: u32| ((v >> shift) & 0xffff) as f32 / 65535.0;
    let r = [part(48), part(32), part(16), part(0)];
    (r[2] > r[0] && r[3] > r[1]).then_some(r)
}

fn parse_filters(list: &str, edits: &mut Vec<EditOp>) {
    use crate::imaging::Effect as E;
    for entry in list.split(';') {
        let Some((name, args)) = entry.trim().split_once('=') else { continue };
        let args: Vec<&str> = args.split(',').map(|s| s.trim()).collect();
        if args.first() == Some(&"0") {
            continue; // switched off
        }
        let arg = |i: usize| args.get(i).and_then(|s| s.parse::<f32>().ok());
        let op = match name.trim() {
            "crop64" => args.get(1).and_then(|h| parse_rect64(h)).map(EditOp::Crop),
            "fill" => Some(EditOp::Tune { fill: arg(1).unwrap_or(0.0).clamp(0.0, 1.0), highlights: 0.0, shadows: 0.0, temp: 0.0 }),
            "autolight" | "autocontrast" => Some(EditOp::AutoContrast),
            "autocolor" | "colorfix" => Some(EditOp::AutoColor),
            "enhance" => Some(EditOp::Lucky),
            "sepia" => Some(EditOp::Effect(E::Sepia)),
            "bw" => Some(EditOp::Effect(E::BlackWhite)),
            "warm" => Some(EditOp::Effect(E::Warmify)),
            "grain" | "grain2" => Some(EditOp::Effect(E::FilmGrain)),
            "tint" => Some(EditOp::Effect(E::Tint)),
            "sat" => Some(EditOp::Effect(E::Saturation)),
            "radblur" => Some(EditOp::Effect(E::SoftFocus)),
            "glow" | "glow2" => Some(EditOp::Effect(E::Glow)),
            "ansel" => Some(EditOp::Effect(E::FilteredBw)),
            "radtint" => Some(EditOp::Effect(E::FocalBw)),
            "dir_tint" => Some(EditOp::Effect(E::GraduatedTint)),
            "unsharp" | "unsharp2" => Some(EditOp::Effect(E::Sharpen)),
            _ => None, // tilt, redeye, finetune, ... : not imported yet
        };
        if let Some(op) = op {
            edits.push(op);
        }
    }
}

pub fn read_picasa_ini(dir: &Path) -> Option<IniFolder> {
    let text = [".picasa.ini", "Picasa.ini"].iter().find_map(|n| std::fs::read(dir.join(n)).ok())?;
    let text = String::from_utf8_lossy(&text);
    let mut out = IniFolder::default();
    let mut section = String::new();
    let mut rotate: HashMap<String, i32> = HashMap::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(s) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = s.to_string();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim(), v.trim());
        if section.eq_ignore_ascii_case("Picasa") {
            match k {
                "name" if !v.is_empty() => out.name = Some(v.to_string()),
                "description" if !v.is_empty() => out.description = Some(v.to_string()),
                _ => {}
            }
        } else if section.eq_ignore_ascii_case("Contacts") || section.eq_ignore_ascii_case("Contacts2") {
            let name = v.split(';').next().unwrap_or("").trim();
            // older files keep a reference to the contact ("account,a long hex number"), not a name
            let reference = name.rsplit_once(',').is_some_and(|(_, h)| (12..=16).contains(&h.len()) && h.bytes().all(|b| b.is_ascii_hexdigit()));
            if let (Ok(id), false, false) = (u64::from_str_radix(k, 16), name.is_empty(), reference) {
                out.contacts.insert(id, name.to_string());
            }
        } else if let Some(token) = section.strip_prefix(".album:") {
            if k == "name" {
                out.albums.push((token.to_string(), v.to_string()));
            }
        } else if !section.is_empty() && section != "encoding" {
            let file = section.to_lowercase();
            let m = out.photos.entry(file.clone()).or_default();
            match k {
                // a star there means "I like this one": a pick
                "star" if v.eq_ignore_ascii_case("yes") => m.flag = Flag::Pick,
                "caption" => m.caption = v.to_string(),
                "keywords" => m.tags = v.split(',').map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect(),
                "rotate" => {
                    if let Some(n) = v.strip_prefix("rotate(").and_then(|s| s.strip_suffix(')')).and_then(|s| s.parse::<i32>().ok()) {
                        rotate.insert(file, n);
                    }
                }
                "crop" => {
                    if let Some(r) = v.strip_prefix("rect64(").and_then(|s| s.strip_suffix(')')).and_then(parse_rect64) {
                        m.edits.insert(0, EditOp::Crop(r));
                    }
                }
                "filters" => parse_filters(v, &mut m.edits),
                "faces" => {
                    for part in v.split(';') {
                        let Some((r, id)) = part.trim().split_once(',') else { continue };
                        let rect = r.strip_prefix("rect64(").and_then(|s| s.strip_suffix(')')).and_then(parse_rect64);
                        // "ffffffffffffffff": a face marked as nobody
                        if let (Some(rect), Ok(id)) = (rect, u64::from_str_radix(id.trim(), 16))
                            && id != u64::MAX
                        {
                            out.faces.push((file.clone(), rect, id));
                        }
                    }
                }
                "albums" => {
                    for t in v.split(',').map(|t| t.trim()).filter(|t| !t.is_empty()) {
                        out.memberships.push((file.clone(), t.to_string()));
                    }
                }
                _ => {}
            }
        }
    }
    // rotate(n) is a quarter-turn count, applied after the filters.
    for (file, n) in rotate {
        if n.rem_euclid(4) != 0 {
            out.photos.entry(file).or_default().edits.push(EditOp::Rotate(n));
        }
    }
    // the files as they are named on disk (the ini lower-cases them)
    out.files = folder_pictures(dir);
    if !out.faces.is_empty() {
        // only the pictures' headers are read
        let mut turn: HashMap<&str, u8> = HashMap::new();
        for (file, rect, id) in &out.faces {
            let o = *turn.entry(file.as_str()).or_insert_with(|| out.files.get(file).and_then(|p| imaging::jpeg_head(p)).map_or(1, |h| h.orientation));
            out.upright_faces.push((file.clone(), upright_box(*rect, o), *id));
        }
    }
    Some(out)
}

/// The side of a face cut out for the People view, in pixels.
pub const FACE_DIM: u32 = 128;

/// Faces cut out of a picture: from the cache, else from the picture (decoded once for all of
/// them) with some room around the face, square.
fn face_crops(key: &str, faces: &[(u16, [f32; 4])]) -> Vec<(u16, Option<RgbaImage>)> {
    let mut picture: Option<Option<RgbaImage>> = None;
    faces
        .iter()
        .map(|&(i, rect)| {
            if let Some(img) = crate::thumbcache::get_face(key, rect, FACE_DIM) {
                return (i, Some(img));
            }
            let pic = picture.get_or_insert_with(|| imaging::load_source(key, BIG_DIM));
            let img = pic.as_ref().map(|p| crop_face(p, rect, FACE_DIM));
            if let Some(img) = &img {
                crate::thumbcache::put_face(key, rect, FACE_DIM, img);
            }
            (i, img)
        })
        .collect()
}

/// A square around the face's box, 1.4 times its larger side, scaled to `dim`; what lies outside
/// the picture is left dark.
pub fn crop_face(pic: &RgbaImage, rect: [f32; 4], dim: u32) -> RgbaImage {
    let (w, h) = (pic.width() as f32, pic.height() as f32);
    let side = ((rect[2] * w).max(rect[3] * h) * 1.4).max(1.0);
    let (cx, cy) = ((rect[0] + rect[2] / 2.0) * w, (rect[1] + rect[3] / 2.0) * h);
    let k = side / dim as f32;
    let (x0, y0) = (cx - side / 2.0, cy - side / 2.0);
    // nearest of a box filter: the face is small, a few source pixels per target pixel at most
    let mut out = RgbaImage::from_pixel(dim, dim, image::Rgba([24, 24, 24, 255]));
    for (x, y, o) in out.enumerate_pixels_mut() {
        let (sx, sy) = (x0 + (x as f32 + 0.5) * k, y0 + (y as f32 + 0.5) * k);
        if sx >= 0.0 && sy >= 0.0 && sx < w && sy < h {
            // average the source pixels under this one
            let (ax, ay) = ((sx - k / 2.0).max(0.0) as u32, (sy - k / 2.0).max(0.0) as u32);
            let (bx, by) = (((sx + k / 2.0) as u32).clamp(ax + 1, pic.width()), ((sy + k / 2.0) as u32).clamp(ay + 1, pic.height()));
            let (mut sum, mut n) = ([0u32; 3], 0u32);
            for yy in ay..by {
                for xx in ax..bx {
                    let p = pic.get_pixel(xx, yy);
                    for c in 0..3 {
                        sum[c] += p[c] as u32;
                    }
                    n += 1;
                }
            }
            if let (Some(r), Some(g), Some(b)) = (sum[0].checked_div(n), sum[1].checked_div(n), sum[2].checked_div(n)) {
                *o = image::Rgba([r as u8, g as u8, b as u8, 255]);
            }
        }
    }
    out
}

/// Where the library file is: `library.json` in the app's data folder, or `LIBRARY_FILE` in the
/// folder the user chose (Settings › Storage, `library_folder`).
pub fn store_path() -> Option<PathBuf> {
    match library_folder() {
        Some(dir) => Some(dir.join(LIBRARY_FILE)),
        None => default_store_path(),
    }
}

/// The library file's name in a folder the user chose (next to the pictures, it should say
/// whose it is).
pub const LIBRARY_FILE: &str = "albumcraft-library.json";

/// The library file when the user has not chosen a folder for it.
pub fn default_store_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("AlbumCraft").join("library.json"))
}

/// The small file, in the app's data folder, that says which folder holds the library.
fn location_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("AlbumCraft").join("library-location.json"))
}

#[derive(Serialize, Deserialize, Default)]
struct Location {
    #[serde(default)]
    folder: String,
}

/// The folder the user chose for the library, or None: the app's data folder.
pub fn library_folder() -> Option<PathBuf> {
    read_location(&location_path()?)
}

fn read_location(path: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(path).ok()?;
    let loc: Location = serde_json::from_str(&text).ok()?;
    (!loc.folder.trim().is_empty()).then(|| PathBuf::from(loc.folder))
}

/// Remember `folder` as the library's (None: back to the app's data folder).
fn set_library_folder(folder: Option<&Path>) -> Result<(), String> {
    write_location(&location_path().ok_or("no folder for application data")?, folder)
}

fn write_location(path: &Path, folder: Option<&Path>) -> Result<(), String> {
    match folder {
        None => match std::fs::remove_file(path) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(format!("{}: {e}", path.display())),
            _ => Ok(()),
        },
        Some(f) => {
            let bytes = serde_json::to_vec_pretty(&Location { folder: f.to_string_lossy().into() }).map_err(|e| e.to_string())?;
            write_library(path, &bytes)
        }
    }
}

/// The library file in `folder` (None: the app's data folder).
pub fn library_file_in(folder: Option<&Path>) -> Option<PathBuf> {
    match folder {
        Some(f) => Some(f.join(LIBRARY_FILE)),
        None => default_store_path(),
    }
}

/// What moving the library to another folder did.
#[derive(Debug, PartialEq)]
pub enum Relocated {
    /// The library is saved there now, and the old file removed.
    Moved(PathBuf),
    /// That folder holds a library already (this path); nothing was changed.
    Exists(PathBuf),
}

/// Save the library (`bytes`, a `Store::snapshot`, with what others changed since `base`) in
/// `folder` (None: the app's data folder), make it the place it is saved from now on, and remove the file it was in. Never writes over
/// a library that is there already: `Relocated::Exists` (see `open_library_in`).
pub fn relocate_library(bytes: &[u8], base: &crate::saving::Base, folder: Option<&Path>) -> Result<Relocated, String> {
    let old = store_path().ok_or("no folder for application data")?;
    let new = match folder {
        Some(f) => f.join(LIBRARY_FILE),
        None => default_store_path().ok_or("no folder for application data")?,
    };
    relocate_between(bytes, base, &old, &new, folder, set_library_folder)
}

/// `relocate_library` from `old` to `new` (the library file in `folder`); `remember` writes
/// where it is.
fn relocate_between(bytes: &[u8], base: &crate::saving::Base, old: &Path, new: &Path, folder: Option<&Path>, remember: impl FnOnce(Option<&Path>) -> Result<(), String>) -> Result<Relocated, String> {
    let (old, new) = (old.to_path_buf(), new.to_path_buf());
    // a rename left half way is finished by the library beside its journal: not moved away from it
    if crate::rename_tx::pending(&old) {
        return Err(crate::msg!("library-rename-pending", "A batch rename stopped half way must be finished first: start AlbumCraft again, then move the library.").into());
    }
    if crate::import_tx::pending(&old) {
        return Err(crate::msg!("library-import-pending", "An import is under way or stopped half way: let it end (or start AlbumCraft again), then move the library.").into());
    }
    if same_file(&old, &new) {
        return Ok(Relocated::Moved(new));
    }
    if new.exists() {
        return Ok(Relocated::Exists(new));
    }
    if let Some(f) = folder
        && !f.is_dir()
    {
        return Err(crate::msg!("library-not-a-folder", "{folder} is not a folder.", folder = f.display().to_string()).into());
    }
    // under the old library's writer lock: no import commits while it moves, and no other
    // AlbumCraft saves it there
    let _held = crate::import_tx::writer_lock(&old)?;
    let held = crate::saving::lock(&old)?;
    let own = bytes;
    let bytes = &crate::import_tx::reconciled(&old, bytes)?[..];
    let (merged, _) = crate::saving::with_changes(&old, bytes, base)?;
    write_library(&new, merged.as_deref().unwrap_or(bytes))?;
    if let Ok(s) = serde_json::from_slice::<Store>(bytes) {
        crate::import_tx::note_seen(&new, crate::import_tx::Saved::of(&s));
    }
    if let Err(e) = remember(folder) {
        let _ = std::fs::remove_file(&new);
        return Err(e);
    }
    // the LUTs the library's edits name go with it (copies: the old ones are left alone)
    crate::luts::copy_beside(&old, &new);
    // the new file is in place and found from now on: the old one would only mislead
    let _ = std::fs::remove_file(&old);
    crate::import_tx::move_receipts(&old, &new);
    drop(held);
    base.set(&new, own.to_vec());
    Ok(Relocated::Moved(new))
}

/// Use the library already saved in `folder` (None: the app's data folder, where a new one is
/// started if there is none) from now on, and give it back. The library in use stays where it
/// was, untouched.
pub fn open_library_in(folder: Option<&Path>) -> Result<Store, String> {
    let path = match folder {
        Some(f) => f.join(LIBRARY_FILE),
        None => default_store_path().ok_or("no folder for application data")?,
    };
    let store = match Store::load_from(&path) {
        Loaded::Store(s) => *s,
        // the app's data folder without a library yet: start a new one there
        Loaded::Fresh if folder.is_none() => Store::default(),
        Loaded::Fresh => return Err(crate::msg!("library-none-there", "There is no library in {path}.", path = path.display().to_string()).into()),
        Loaded::Unreadable { error, backup } => {
            // load_from may have moved a damaged file aside: then there is nothing to open
            let kept = backup.map(|b| format!(" (kept as {})", b.display())).unwrap_or_default();
            return Err(format!("{}: {error}{kept}", path.display()));
        }
    };
    set_library_folder(folder)?;
    // batch renames and imports stopped half way are finished or undone before the library is used
    let r = crate::rename_tx::recover_store(&path, &store);
    if !r.kept.is_empty() {
        eprintln!("{}", r.kept.join("\n"));
    }
    let mut store = store;
    let r = crate::import_tx::recover(&path);
    if !r.kept.is_empty() {
        eprintln!("{}", r.kept.join("\n"));
    }
    crate::import_tx::reconcile(&mut store, &path);
    Ok(store)
}

fn same_file(a: &Path, b: &Path) -> bool {
    a == b || matches!((a.parent().and_then(|p| p.canonicalize().ok()), b.parent().and_then(|p| p.canonicalize().ok())), (Some(x), Some(y)) if x == y && a.file_name() == b.file_name())
}

/// The library saved under the app's earlier working name, PhotoShelf.
fn old_store_path() -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("PhotoShelf").join("library.json"))
}

/// Copy (not move: the old file stays as a backup) a library saved under the earlier name.
fn migrate_old_store(path: &Path) {
    let Some(old) = old_store_path() else { return };
    if path.exists() || !old.is_file() {
        return;
    }
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let _ = std::fs::copy(&old, path);
}

/// What was found where the library is saved.
#[derive(Debug)]
pub enum Loaded {
    /// No library yet (first start).
    Fresh,
    Store(Box<Store>),
    /// The file exists but can't be used. `backup` is where it was moved so that a new library
    /// can be saved without losing it; `None` means it is still in place and must not be overwritten.
    Unreadable { error: String, backup: Option<PathBuf> },
}

impl Store {
    pub fn load() -> Loaded {
        let Some(path) = store_path() else { return Loaded::Fresh };
        if let Some(dir) = library_folder() {
            // a folder the user chose that can't be reached now (a disk not plugged in): never
            // start a new library in its place
            if !dir.is_dir() {
                return Loaded::Unreadable { error: crate::msg!("library-folder-unreachable", "the folder of the library, {folder}, can't be reached", folder = dir.display().to_string()).into(), backup: None };
            }
        } else {
            migrate_old_store(&path);
        }
        Self::load_from(&path)
    }

    pub fn load_from(path: &Path) -> Loaded {
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                crate::import_tx::note_seen(path, Default::default());
                return Loaded::Fresh;
            }
            Err(e) => return Loaded::Unreadable { error: e.to_string(), backup: None },
        };
        // a newer version's library: keep it as it is (this version would drop what it added)
        #[derive(Deserialize)]
        struct Version {
            #[serde(default)]
            version: u32,
        }
        if let Ok(Version { version }) = serde_json::from_str::<Version>(&text)
            && version > FORMAT_VERSION
        {
            return Loaded::Unreadable {
                error: format!("it was saved by a newer version of AlbumCraft (format {version}; this version knows up to {FORMAT_VERSION}). Update AlbumCraft to use it"),
                backup: None,
            };
        }
        match serde_json::from_str::<Store>(&text) {
            Ok(mut store) => {
                crate::import_tx::note_seen(path, crate::import_tx::Saved::of(&store));
                for r in unreadable_records(&text) {
                    if !store.rename_log_unreadable.contains(&r) {
                        store.rename_log_unreadable.push(r);
                    }
                }
                store.follow_library(path);
                store.sanitize();
                store.base.set(path, text.into_bytes());
                Loaded::Store(Box::new(store))
            }
            Err(e) => {
                // Keep the unreadable file next to where it was, under a name that is never overwritten.
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let backup = path.with_file_name(format!("library.unreadable-{stamp}.json"));
                let moved = !backup.exists() && std::fs::rename(path, &backup).is_ok();
                Loaded::Unreadable { error: e.to_string(), backup: moved.then_some(backup) }
            }
        }
    }

    /// Bring values that a hand-edited or damaged file could hold back into range.
    pub fn sanitize(&mut self) {
        self.thumb_size = if self.thumb_size.is_finite() { self.thumb_size.clamp(64.0, 256.0) } else { 120.0 };
        self.print.sanitize();
        for m in self.meta.values_mut() {
            m.upgrade();
        }
        crate::video::sync_posters(&self.meta);
    }

    /// Set a video's in and out points and thumbnail frame (`VideoMeta`), keeping the frames
    /// that thumbnails are read at in step (`video::sync_posters`). Returns whether the
    /// thumbnail's frame changed: its cached thumbnails must then be made again.
    pub fn set_video(&mut self, key: &str, mut v: crate::video::VideoMeta) -> bool {
        v.sanitize();
        let m = self.meta.entry(key.to_string()).or_default();
        let poster_changed = m.video.poster != v.poster;
        m.video = v;
        crate::video::set_poster(key, m.video.poster);
        poster_changed
    }

    /// Save the library in `path`, with what others changed there since it was read (`saving`)
    /// and the imports committed since.
    pub fn save_to(&mut self, path: &Path) -> Result<crate::saving::Saved, String> {
        crate::import_tx::reconcile(self, path);
        let bytes = self.snapshot_for(path)?;
        crate::import_tx::save_library_file(path, bytes, crate::import_tx::Saved::of(self), &self.base)
    }

    /// `snapshot`, to be written to `path`: the library notes which folder it is in.
    pub fn snapshot_for(&mut self, path: &Path) -> Result<Vec<u8>, String> {
        self.note_library_folder(path);
        self.snapshot()
    }

    /// The library as compact JSON, dropping notes that became empty. Quick next to writing it:
    /// the window does this on the UI thread (a consistent snapshot) and writes on another thread.
    pub fn snapshot(&mut self) -> Result<Vec<u8>, String> {
        self.meta.retain(|_, m| !m.is_empty());
        self.version = FORMAT_VERSION;
        serde_json::to_vec(self).map_err(|e| e.to_string())
    }
}

/// Write to a temporary file, flush it to disk, then rename it over the library (`craft-atomic`:
/// the folder is synced after, and Windows retries while an antivirus holds the file), so that a
/// crash or a full disk never leaves a half-written library behind.
pub fn write_library(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    craft_atomic::atomic_write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

#[derive(Clone, Debug)]
pub struct Photo {
    pub key: String,
    pub name: String,
    pub folder: usize,
    pub modified: i64,
    pub bytes: u64,
}

impl Photo {
    pub fn is_sample(&self) -> bool {
        self.key.starts_with(SAMPLE_PREFIX)
    }
}

#[derive(Clone, Debug)]
pub struct Folder {
    pub path: String,
    pub name: String,
    pub date: i64,
    pub photos: Vec<usize>,
}

/// One scanned folder: its path and (file path, modified, size) for each picture.
pub type ScannedFolder = (String, Vec<(String, i64, u64)>);

/// Most pictures one library scan takes in (keeps memory and start-up time bounded).
pub const SCAN_LIMIT: usize = 200_000;

/// The roots to scan: each once, and none inside another (its pictures would show twice).
pub fn distinct_roots(roots: &[String]) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for r in roots {
        let p = Path::new(r);
        if roots.iter().map(Path::new).any(|outer| outer != p && p.starts_with(outer)) || out.iter().any(|o| Path::new(o) == p) {
            continue;
        }
        out.push(r.clone());
    }
    out
}

impl Store {
    /// Add a folder to the library. A folder inside one already there is refused (it is shown
    /// already); folders inside the new one are replaced by it.
    pub fn add_root(&mut self, path: &str) -> Result<(), String> {
        let p = Path::new(path);
        if let Some(outer) = self.roots.iter().find(|r| p.starts_with(r)) {
            return Err(if Path::new(outer) == p {
                crate::msg!("root-already", "That folder is already in the library.").into()
            } else {
                crate::msg!("root-inside", "That folder is already in the library, as part of {outer}.", outer = outer).into()
            });
        }
        if let Some(e) = self.excluded.iter().find(|e| p.starts_with(e)) {
            return Err(crate::msg!("root-excluded", "That folder is inside {folder}, which is left out of the library.", folder = e).into());
        }
        self.roots.retain(|r| !Path::new(r).starts_with(p));
        self.roots.push(path.to_string());
        Ok(())
    }

    /// Leave a folder out of the library, with everything under it. It must be inside a
    /// library folder (leaving out a library folder itself is removing it).
    pub fn add_excluded(&mut self, path: &str) -> Result<(), String> {
        let p = Path::new(path);
        if self.roots.iter().any(|r| Path::new(r) == p) {
            return Err(crate::msg!("exclude-is-root", "That is a library folder: remove it instead.").into());
        }
        if !self.roots.iter().any(|r| p.starts_with(r)) {
            return Err(crate::msg!("exclude-outside", "That folder is not inside a library folder.").into());
        }
        if self.excluded.iter().any(|e| p.starts_with(e)) {
            return Err(crate::msg!("exclude-already", "That folder is already left out.").into());
        }
        self.excluded.retain(|e| !Path::new(e).starts_with(p));
        self.excluded.push(path.to_string());
        Ok(())
    }

    /// A file or folder was moved (or renamed) on disk from `from` to `to`: everything noted
    /// under that path (the pictures' notes and album places, folder captions and descriptions,
    /// library and left-out folders, `.picasa.ini` already read) follows it.
    pub fn moved(&mut self, from: &str, to: &str) {
        let new_path = |k: &str| -> Option<String> {
            let rest = Path::new(k).strip_prefix(from).ok()?;
            Some(if rest.as_os_str().is_empty() { to.to_string() } else { Path::new(to).join(rest).to_string_lossy().into_owned() })
        };
        self.rename_paths(&new_path);
        crate::video::sync_posters(&self.meta);
    }

    /// Everything noted under a path takes the one `new_path` gives for it (None: it stays).
    pub(crate) fn rename_paths(&mut self, new_path: &dyn Fn(&str) -> Option<String>) {
        fn rekey<V>(m: &mut HashMap<String, V>, f: &dyn Fn(&str) -> Option<String>) {
            let hit: Vec<String> = m.keys().filter(|k| f(k).is_some()).cloned().collect();
            for k in hit {
                if let (Some(n), Some(v)) = (f(&k), m.remove(&k)) {
                    m.insert(n, v);
                }
            }
        }
        fn relist(v: &mut [String], f: &dyn Fn(&str) -> Option<String>) {
            for k in v.iter_mut() {
                if let Some(n) = f(k) {
                    *k = n;
                }
            }
        }
        rekey(&mut self.meta, new_path);
        rekey(&mut self.folder_notes, new_path);
        rekey(&mut self.folder_captions, new_path);
        rekey(&mut self.xmp_seen, new_path);
        rekey(&mut self.xmp_recovered, new_path);
        for a in &mut self.albums {
            relist(&mut a.keys, new_path);
        }
        relist(&mut self.roots, new_path);
        relist(&mut self.excluded, new_path);
        relist(&mut self.faces_excluded, new_path);
        relist(&mut self.imported_ini, new_path);
        relist(&mut self.unstacked, new_path);
        relist(&mut self.stack_covers, new_path);
    }

    /// Files were renamed on disk, (old path, new path) each, all at once: the notes of each
    /// follow it. Unlike calling `moved` for each pair, a swap (a → b, b → a) or a cycle never
    /// gives one picture's notes to another: every old entry is taken out before any new one is
    /// put in. Only whole paths are matched (files, not folders).
    pub fn renamed(&mut self, pairs: &[(String, String)]) {
        let map: HashMap<&str, &str> = pairs.iter().filter(|(a, b)| a != b).map(|(a, b)| (a.as_str(), b.as_str())).collect();
        if map.is_empty() {
            return;
        }
        fn rekey<V>(m: &mut HashMap<String, V>, map: &HashMap<&str, &str>) {
            let taken: Vec<(String, V)> = map.iter().filter_map(|(from, to)| m.remove(*from).map(|v| (to.to_string(), v))).collect();
            m.extend(taken);
        }
        fn relist(v: &mut [String], map: &HashMap<&str, &str>) {
            for k in v.iter_mut() {
                if let Some(n) = map.get(k.as_str()) {
                    *k = n.to_string();
                }
            }
        }
        rekey(&mut self.meta, &map);
        rekey(&mut self.xmp_seen, &map);
        rekey(&mut self.xmp_recovered, &map);
        for a in &mut self.albums {
            relist(&mut a.keys, &map);
        }
        relist(&mut self.faces_excluded, &map);
        relist(&mut self.unstacked, &map);
        relist(&mut self.stack_covers, &map);
        crate::video::sync_posters(&self.meta);
    }

    /// The paths in these folders the library keeps something for (notes, albums, XMP history,
    /// stack choices, face exclusions): a file renamed to one of them would take it over.
    pub fn claims_in(&self, dirs: &HashSet<String>) -> HashSet<String> {
        let inside = |k: &str| crate::rename::dir_and_name(k).is_some_and(|(d, _)| dirs.contains(&d));
        let empty = Meta::default();
        let mut out: HashSet<String> = HashSet::new();
        out.extend(self.meta.iter().filter(|(k, m)| **m != empty && inside(k)).map(|(k, _)| k.clone()));
        out.extend(self.xmp_seen.keys().chain(self.xmp_recovered.keys()).filter(|k| inside(k)).cloned());
        for a in &self.albums {
            out.extend(a.keys.iter().filter(|k| inside(k)).cloned());
        }
        out.extend(self.faces_excluded.iter().chain(&self.unstacked).chain(&self.stack_covers).filter(|k| inside(k)).cloned());
        out
    }

    /// The window's pictures (`photos`, by index) as stacks (`stacks.rs`): those whose names
    /// differ only in the extension, as the user left them. None when that is turned off.
    pub fn stacks_of(&self, photos: &[Photo]) -> crate::stacks::Stacks {
        if self.no_auto_stacks {
            return Default::default();
        }
        let choices = crate::stacks::Choices { unstacked: &self.unstacked, covers: &self.stack_covers };
        crate::stacks::Stacks::new(crate::stacks::by_name(photos.iter().enumerate().map(|(id, p)| (id, p.key.as_str())), choices))
    }

    /// The entry of `faces_excluded` that keeps this picture or folder out of face detection:
    /// itself, or a folder it is in.
    pub fn no_faces(&self, path: &str) -> Option<&str> {
        no_faces_in(&self.faces_excluded, path)
    }

    /// Keep pictures or folders out of face detection (`out`), or look at them again. Taking a
    /// path back in also takes back what is under it; a path inside a folder left out stays out
    /// with its folder. True when something changed.
    pub fn set_no_faces(&mut self, paths: &[String], out: bool) -> bool {
        let before = self.faces_excluded.clone();
        for path in paths.iter().filter(|p| !p.is_empty()) {
            let p = Path::new(path);
            if out {
                if self.no_faces(path).is_none() {
                    self.faces_excluded.retain(|e| !Path::new(e).starts_with(p));
                    self.faces_excluded.push(path.clone());
                }
            } else {
                self.faces_excluded.retain(|e| !Path::new(e).starts_with(p));
            }
        }
        self.faces_excluded != before
    }

    /// The folder is in the library: inside a library folder and not left out.
    pub fn shows_folder(&self, dir: &str) -> bool {
        let p = Path::new(dir);
        self.roots.iter().any(|r| p.starts_with(r)) && !self.excluded.iter().any(|e| p.starts_with(e))
    }
}

/// The entry of `excluded` (pictures and folders) that `path` is, or is in.
pub fn no_faces_in<'a>(excluded: &'a [String], path: &str) -> Option<&'a str> {
    let p = Path::new(path);
    excluded.iter().find(|e| p.starts_with(e)).map(String::as_str)
}

/// Whether `dir` is one of the excluded folders or inside one.
pub fn is_excluded(dir: &Path, excluded: &[String]) -> bool {
    excluded.iter().any(|e| dir.starts_with(e))
}

/// Scan the folders for pictures; the flag is true when the scan stopped at `limit`.
pub fn scan_roots(roots: &[String], limit: usize) -> (Vec<ScannedFolder>, bool) {
    scan_roots_except(roots, &[], limit)
}

/// `scan_roots`, leaving out the `excluded` folders and everything under them.
pub fn scan_roots_except(roots: &[String], excluded: &[String], limit: usize) -> (Vec<ScannedFolder>, bool) {
    let t0 = std::time::Instant::now();
    let mut out = vec![];
    let mut count = 0;
    for r in &distinct_roots(roots) {
        scan_dir(Path::new(r), 0, &mut out, &mut count, limit, excluded);
    }
    trace_since(&format!("scan of {} folder(s): {count} pictures", roots.len()), t0, 0);
    (out, count >= limit)
}

/// Names a scan passes over: hidden files and folders, and system ones (`$RECYCLE.BIN`).
pub(crate) fn is_skipped_name(name: &str) -> bool {
    name.starts_with('.') || name.starts_with('$')
}

/// A file a scan takes in: a picture or video that is not empty.
fn is_picture_file(path: &Path, md: &std::fs::Metadata) -> bool {
    !md.is_dir() && md.len() > 0 && path.extension().and_then(|e| e.to_str()).is_some_and(|e| is_picture_extension(&e.to_ascii_lowercase()))
}

/// lower-case file name -> path of every picture in the folder. Of two names that differ only
/// in case, the path that sorts last.
fn folder_pictures(dir: &Path) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let (path, name) = (entry.path(), entry.file_name().to_string_lossy().into_owned());
        if is_skipped_name(&name) || !entry.metadata().is_ok_and(|md| is_picture_file(&path, &md)) {
            continue;
        }
        let key = path.to_string_lossy().into_owned();
        let kept = out.entry(name.to_lowercase()).or_default();
        if key > *kept {
            *kept = key;
        }
    }
    out
}

fn scan_dir(dir: &Path, depth: usize, out: &mut Vec<ScannedFolder>, count: &mut usize, limit: usize, excluded: &[String]) {
    if depth > 12 || *count >= limit || is_excluded(dir, excluded) {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    // Keep only the files that could fit, regardless of read_dir's order.
    let remaining = limit - *count;
    let mut files = BinaryHeap::new();
    let mut subdirs = vec![];
    for entry in rd.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if is_skipped_name(&name) {
            continue;
        }
        let Ok(md) = entry.metadata() else { continue };
        if md.is_dir() {
            subdirs.push(path);
        } else if is_picture_file(&path, &md) {
            let modified = md
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let key = path.to_string_lossy().into_owned();
            let file = (key.to_lowercase(), (key, modified, md.len()));
            if files.len() < remaining {
                files.push(file);
            } else if let Some(mut last) = files.peek_mut()
                && file < *last
            {
                *last = file;
            }
        }
    }
    if !files.is_empty() {
        *count += files.len();
        let files = files.into_sorted_vec().into_iter().map(|(_, file)| file).collect();
        out.push((dir.to_string_lossy().to_string(), files));
    }
    if *count == limit {
        return;
    }
    subdirs.sort();
    for s in subdirs {
        scan_dir(&s, depth + 1, out, count, limit, excluded);
    }
}

/// Every folder under `roots` that holds pictures, left-out ones included (for the dialog that
/// chooses what is left out), with how many pictures each holds itself. Stops after `limit`
/// folders (the flag is then true); hidden and system folders are passed over, like a scan.
pub fn list_folders(roots: &[String], limit: usize) -> (Vec<(String, usize)>, bool) {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<(String, usize)>, limit: usize) {
        if depth > 12 || out.len() >= limit {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut pictures = 0;
        let mut subdirs = vec![];
        for entry in rd.flatten() {
            let path = entry.path();
            if is_skipped_name(&entry.file_name().to_string_lossy()) {
                continue;
            }
            let Ok(md) = entry.metadata() else { continue };
            if md.is_dir() {
                subdirs.push(path);
            } else if is_picture_file(&path, &md) {
                pictures += 1;
            }
        }
        if pictures > 0 {
            out.push((dir.to_string_lossy().into_owned(), pictures));
        }
        subdirs.sort();
        for s in subdirs {
            walk(&s, depth + 1, out, limit);
        }
    }
    let mut out = vec![];
    for r in &distinct_roots(roots) {
        walk(Path::new(r), 0, &mut out, limit);
    }
    let full = out.len() >= limit;
    (out, full)
}

/// The pictures in `dir` and its folders (four levels down at most, left-out ones passed over):
/// path, size, date modified. For watching a folder: cheaper than a scan, nothing sorted.
pub fn picture_files(dir: &Path, excluded: &[String]) -> std::io::Result<Vec<(String, u64, i64)>> {
    picture_files_with_metadata(dir, excluded, &std::fs::DirEntry::metadata)
}

fn picture_files_with_metadata(dir: &Path, excluded: &[String], metadata: &dyn Fn(&std::fs::DirEntry) -> std::io::Result<std::fs::Metadata>) -> std::io::Result<Vec<(String, u64, i64)>> {
    fn walk(entries: std::fs::ReadDir, depth: usize, excluded: &[String], metadata: &dyn Fn(&std::fs::DirEntry) -> std::io::Result<std::fs::Metadata>, out: &mut Vec<(String, u64, i64)>) {
        for entry in entries.flatten() {
            let path = entry.path();
            if is_skipped_name(&entry.file_name().to_string_lossy()) {
                continue;
            }
            let Ok(md) = metadata(&entry) else { continue };
            if md.is_dir() {
                if depth < 4 && !is_excluded(&path, excluded) && let Ok(entries) = std::fs::read_dir(&path) {
                    walk(entries, depth + 1, excluded, metadata, out);
                }
            } else if is_picture_file(&path, &md) {
                let modified = md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64).unwrap_or(0);
                out.push((path.to_string_lossy().into_owned(), md.len(), modified));
            }
        }
    }
    let mut out = vec![];
    if !is_excluded(dir, excluded) {
        walk(std::fs::read_dir(dir)?, 0, excluded, metadata, &mut out);
    }
    Ok(out)
}

/// What watching a folder found since the last look (`Watch::look`).
#[derive(Default)]
pub struct Watch {
    /// The files seen whole (path → size, date).
    known: HashMap<String, (u64, i64)>,
    /// New files seen once: they count when they are the same at the next look (a camera
    /// program writes a file in several steps).
    growing: HashMap<String, (u64, i64)>,
    started: bool,
}

impl Watch {
    /// Request a refresh for a removal or for files that have stopped changing. The result
    /// lists the new (or changed) files to announce. The first look only seeds the watcher.
    pub fn look(&mut self, files: Vec<(String, u64, i64)>) -> Option<Vec<String>> {
        let mut new = vec![];
        let mut growing = HashMap::new();
        let mut known = HashMap::new();
        for (path, size, date) in files {
            let now = (size, date);
            if !self.started || self.known.get(&path) == Some(&now) {
                known.insert(path, now);
            } else if self.growing.get(&path) == Some(&now) {
                new.push(path.clone());
                known.insert(path, now);
            } else {
                if let Some(previous) = self.known.get(&path) {
                    known.insert(path.clone(), *previous);
                }
                growing.insert(path, now);
            }
        }
        let removed = self.known.keys().any(|path| !known.contains_key(path));
        self.started = true;
        self.known = known;
        self.growing = growing;
        new.sort();
        (removed || !new.is_empty()).then_some(new)
    }

    /// A scan triggered by a removal can overlap new files that are still growing.
    pub fn is_growing_new(&self, path: &str) -> bool {
        self.growing.contains_key(path) && !self.known.contains_key(path)
    }
}

/// Built-in sample folders shown when the library has no pictures of its own.
pub fn sample_folders() -> Vec<ScannedFolder> {
    let groups: [(&str, i64, u32); 4] = [
        ("Summer by the sea", 1_247_580_000, 9),
        ("Mountain walk", 1_224_800_000, 7),
        ("Garden in spring", 1_210_500_000, 8),
        ("Winter lights", 1_197_100_000, 6),
    ];
    let mut seed = 1;
    groups
        .iter()
        .map(|(name, date, n)| {
            let files = (0..*n)
                .map(|i| {
                    let s = seed;
                    seed += 1;
                    (format!("{SAMPLE_PREFIX}{s}"), date + i as i64 * 1800, 180_000 + (s as u64 * 7919) % 90_000)
                })
                .collect();
            (format!("{SAMPLE_PREFIX}folder/{name}"), files)
        })
        .collect()
}

pub fn sample_file_name(key: &str) -> String {
    let n = key.trim_start_matches(SAMPLE_PREFIX);
    format!("IMG_{:04}.JPG", 2000 + n.parse::<u32>().unwrap_or(0) * 7)
}

#[cfg(test)]
mod renamed_tests {
    use super::*;

    /// A swap and a cycle renamed at once: each picture keeps its own notes and album places
    /// (calling `moved` pair by pair would give one picture's notes to another).
    #[test]
    fn swapped_names_keep_each_pictures_notes() {
        let mut s = Store::default();
        let k = |n: &str| format!("/p/{n}.jpg");
        for (i, n) in ["a", "b", "c", "d"].iter().enumerate() {
            s.meta.entry(k(n)).or_default().rating = i as u8 + 1;
        }
        s.albums.push(Album { name: "x".into(), keys: vec![k("a"), k("b"), k("d")], server: false });
        s.faces_excluded.push(k("c"));
        // a ⇄ b, c → d → e
        s.renamed(&[(k("a"), k("b")), (k("b"), k("a")), (k("c"), k("d")), (k("d"), k("e"))]);
        let r = |n: &str| s.meta.get(&k(n)).map(|m| m.rating);
        assert_eq!((r("a"), r("b"), r("c"), r("d"), r("e")), (Some(2), Some(1), None, Some(3), Some(4)));
        assert_eq!(s.albums[0].keys, vec![k("b"), k("a"), k("e")]);
        assert_eq!(s.faces_excluded, vec![k("d")]);
    }
}

#[cfg(test)]
mod server_part_tests {
    use super::*;

    #[test]
    fn the_server_part_comes_out_and_back_in_place() {
        let mut s = Store::default();
        let (local, remote) = ("/p/a.jpg".to_string(), "immich://vega/1/b.jpg".to_string());
        s.roots = vec!["/p".into(), "immich://vega".into()];
        s.meta.insert(local.clone(), Meta { rating: 2, ..Default::default() });
        s.meta.insert(remote.clone(), Meta { rating: 4, ..Default::default() });
        s.albums = vec![Album::new("Here", vec![local.clone()]), Album { name: "There".into(), keys: vec![remote.clone()], server: true }, Album::new("Mixed", vec![local.clone(), remote.clone()])];
        s.folder_captions.insert("immich://vega/2025-03".into(), "March".into());
        s.folder_captions.insert("/p".into(), "Pictures".into());
        s.tag_parents.insert("Kyoto".into(), "Japan".into());

        // what is saved for the server: its pictures, album and folders only
        let part = s.server_part();
        assert_eq!(part.roots, vec!["immich://vega".to_string()]);
        assert_eq!(part.meta.keys().collect::<Vec<_>>(), vec![&remote]);
        assert_eq!(part.albums.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), vec!["There"]);
        assert_eq!(part.folder_captions.len(), 1);

        // what is saved for this computer: the rest (an album of it may hold server pictures)
        let names = s.without_server(|s| {
            assert_eq!(s.roots, vec!["/p".to_string()]);
            assert!(!s.meta.contains_key(&remote));
            assert_eq!(s.folder_captions.len(), 1);
            assert_eq!(s.tag_parents.len(), 1);
            s.albums.iter().map(|a| a.name.clone()).collect::<Vec<_>>()
        });
        assert_eq!(names, vec!["Here", "Mixed"]);
        // and everything back where it was: album numbers stay right
        assert_eq!(s.albums.iter().map(|a| (a.name.as_str(), a.server)).collect::<Vec<_>>(), vec![("Here", false), ("There", true), ("Mixed", false)]);
        assert_eq!(s.meta.len(), 2);
        assert_eq!(s.roots.len(), 2);

        // signing out: the server's part goes, a server read again from its file comes last
        let out = s.take_server();
        s.put_server(ServerPart::of(out.part));
        assert_eq!(s.albums.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), vec!["Here", "Mixed", "There"]);
        assert!(s.albums[2].server);
    }

    #[test]
    fn a_server_album_is_saved_marked_and_a_local_one_without_the_mark() {
        let json = serde_json::to_string(&vec![Album::new("a", vec![]), Album { name: "b".into(), keys: vec![], server: true }]).unwrap();
        assert_eq!(json, r#"[{"name":"a","keys":[]},{"name":"b","keys":[],"server":true}]"#);
    }
}

#[cfg(test)]
mod moved_tests {
    use super::*;

    #[test]
    fn notes_follow_a_moved_folder_or_file() {
        let j = |parts: &[&str]| parts.iter().collect::<PathBuf>().to_string_lossy().to_string();
        let (trip, tripx, other) = (j(&["/p", "trip"]), j(&["/p", "tripx"]), j(&["/p", "2024", "trip"]));
        let a = j(&["/p", "trip", "a.jpg"]);
        let mut s = Store { roots: vec![j(&["/p"])], excluded: vec![j(&["/p", "trip", "raw"])], ..Default::default() };
        s.meta.insert(a.clone(), Meta { caption: "a".into(), ..Default::default() });
        s.meta.insert(j(&["/p", "tripx", "b.jpg"]), Meta { caption: "b".into(), ..Default::default() });
        s.albums.push(Album::new("best", vec![a.clone()]));
        s.folder_notes.insert(trip.clone(), "note".into());
        s.folder_captions.insert(trip.clone(), "cap".into());
        s.imported_ini.push(trip.clone());
        s.moved(&trip, &other);
        let a2 = j(&["/p", "2024", "trip", "a.jpg"]);
        assert_eq!(s.meta[&a2].caption, "a");
        assert!(!s.meta.contains_key(&a));
        // a folder whose name only starts the same stays
        assert_eq!(s.meta[&j(&["/p", "tripx", "b.jpg"])].caption, "b");
        assert_eq!(s.albums[0].keys, vec![a2.clone()]);
        assert_eq!(s.folder_notes[&other], "note");
        assert_eq!(s.folder_captions[&other], "cap");
        assert_eq!(s.imported_ini, vec![other.clone()]);
        assert_eq!(s.excluded, vec![j(&["/p", "2024", "trip", "raw"])]);
        assert_eq!(s.roots, vec![j(&["/p"])]);
        let _ = tripx;
        // one file
        let a3 = j(&["/p", "2024", "trip", "beach.jpg"]);
        s.moved(&a2, &a3);
        assert_eq!(s.meta[&a3].caption, "a");
        assert_eq!(s.albums[0].keys, vec![a3]);
        // a library folder renamed
        s.moved(&j(&["/p"]), &j(&["/q"]));
        assert_eq!(s.roots, vec![j(&["/q"])]);
        assert!(s.shows_folder(&j(&["/q", "2024"])) && !s.shows_folder(&j(&["/q", "2024", "trip", "raw"])) && !s.shows_folder(&j(&["/p"])));
    }

    #[test]
    fn pictures_and_folders_are_kept_out_of_face_detection() {
        let j = |parts: &[&str]| parts.iter().collect::<PathBuf>().to_string_lossy().to_string();
        let (museum, painting, other) = (j(&["/p", "museum"]), j(&["/p", "museum", "a.jpg"]), j(&["/p", "museumx", "b.jpg"]));
        let shot = j(&["/p", "games", "shot.png"]);
        let mut s = Store::default();
        assert!(s.set_no_faces(&[painting.clone(), shot.clone()], true));
        assert_eq!(s.no_faces(&painting), Some(painting.as_str()));
        // the folder replaces the picture inside it; a name that only starts the same is not in it
        assert!(s.set_no_faces(std::slice::from_ref(&museum), true));
        assert_eq!(s.faces_excluded, vec![shot.clone(), museum.clone()]);
        assert_eq!(s.no_faces(&painting), Some(museum.as_str()));
        assert_eq!(s.no_faces(&other), None);
        assert!(!s.set_no_faces(std::slice::from_ref(&painting), true), "already out with its folder");
        // a picture of a folder left out stays out with it
        assert!(!s.set_no_faces(std::slice::from_ref(&painting), false));
        assert!(s.no_faces(&painting).is_some());
        // the list follows the files
        s.moved(&j(&["/p", "games"]), &j(&["/p", "play"]));
        assert_eq!(s.no_faces(&j(&["/p", "play", "shot.png"])), Some(j(&["/p", "play", "shot.png"]).as_str()));
        assert!(s.set_no_faces(std::slice::from_ref(&museum), false));
        assert_eq!(s.no_faces(&painting), None);
        // kept in library.json, and an old one without it reads
        let back: Store = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.faces_excluded, s.faces_excluded);
        assert!(serde_json::from_str::<Store>("{}").unwrap().faces_excluded.is_empty());
    }
}

#[cfg(test)]
mod queue_tests {
    use super::*;

    fn key(j: Option<Job>) -> String {
        match j {
            Some(Job::Thumb { key, .. }) => key,
            _ => String::new(),
        }
    }

    #[test]
    fn urgent_first_then_newest_first() {
        let mut q = Queues::default();
        let job = |k: &str| Job::Thumb { id: 0, key: k.into(), dim: THUMB_DIM };
        q.normal.push_back(job("old thumb"));
        q.normal.push_back(job("new thumb"));
        q.urgent.push_back(job("preview"));
        assert_eq!(key(q.pop()), "preview");
        assert_eq!(key(q.pop()), "new thumb");
        assert_eq!(key(q.pop()), "old thumb");
        assert!(q.pop().is_none());
    }

    #[test]
    fn old_thumbnail_jobs_are_forgotten_others_stay() {
        let mut q = Queues::default();
        q.normal.push_back(Job::Dims(vec![]));
        for i in 0..10 {
            q.normal.push_back(Job::Thumb { id: i, key: format!("t{i}"), dim: THUMB_DIM });
        }
        assert!(q.forget_old_thumbs(10).is_empty());
        q.normal.push_back(Job::Thumb { id: 10, key: "t10".into(), dim: THUMB_DIM });
        // 11 waiting, 8 allowed: down to 7, the oldest first
        let dropped = q.forget_old_thumbs(8);
        assert_eq!(dropped, vec!["t0", "t1", "t2", "t3", "t4"]);
        assert_eq!(q.normal.len(), 7);
        assert!(matches!(q.normal.front(), Some(Job::Dims(_))));
        assert_eq!(key(q.pop()), "t10");
    }
}

#[cfg(test)]
mod root_tests {
    use super::*;

    #[test]
    fn nested_roots_are_scanned_once() {
        let roots: Vec<String> = ["/p/2025", "/p/2025/Trip", "/home/me", "/p/2025"].iter().map(|s| s.to_string()).collect();
        assert_eq!(distinct_roots(&roots), vec!["/p/2025".to_string(), "/home/me".to_string()]);
        // a sibling with a common prefix is not inside
        let roots: Vec<String> = ["/p/2025", "/p/2025-old"].iter().map(|s| s.to_string()).collect();
        assert_eq!(distinct_roots(&roots), roots);
    }

    #[test]
    fn equivalent_roots_keep_the_first_spelling() {
        let roots = ["/p/photos/", "/p/./photos", "/p//photos", "/p/photos/", "/p/photos-old"].map(str::to_string);
        assert_eq!(distinct_roots(&roots), [roots[0].clone(), roots[4].clone()]);
        let roots = ["/p/photos", "/p/photos/"].map(str::to_string);
        assert_eq!(distinct_roots(&roots), [roots[0].clone()]);
    }

    #[test]
    fn equivalent_roots_contain_a_nested_root_in_either_order() {
        let roots = ["/p/photos/", "/p/./photos", "/p/photos/trip"].map(str::to_string);
        assert_eq!(distinct_roots(&roots), [roots[0].clone()]);
        let roots = [roots[2].clone(), roots[0].clone(), roots[1].clone()];
        assert_eq!(distinct_roots(&roots), [roots[1].clone()]);
    }

    #[test]
    fn excluding_folders() {
        let mut s = Store::default();
        s.add_root("/p").unwrap();
        assert!(s.add_excluded("/p").is_err());
        assert!(s.add_excluded("/elsewhere/x").is_err());
        s.add_excluded("/p/Screenshots/old").unwrap();
        s.add_excluded("/p/Screenshots").unwrap();
        assert_eq!(s.excluded, vec!["/p/Screenshots".to_string()]);
        assert!(s.add_excluded("/p/Screenshots/new").is_err());
        assert!(s.add_root("/p/Screenshots/new").is_err());
        assert!(is_excluded(Path::new("/p/Screenshots/a"), &s.excluded));
        assert!(!is_excluded(Path::new("/p/Screenshots2"), &s.excluded));
    }

    #[test]
    fn adding_roots() {
        let mut s = Store::default();
        s.add_root("/p/2025/Trip").unwrap();
        s.add_root("/p/2025/Other").unwrap();
        assert!(s.add_root("/p/2025/Trip").is_err());
        assert!(s.add_root("/p/2025/Trip/day1").is_err());
        // the parent takes the place of both
        s.add_root("/p/2025").unwrap();
        assert_eq!(s.roots, vec!["/p/2025".to_string()]);
    }
}

#[cfg(test)]
mod store_tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("albumcraft-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Only real files are moved; nothing else is touched (the real trash is not used here:
    /// `trash_real_file` does that, by hand).
    #[test]
    fn only_real_files_go_to_the_trash() {
        let report = move_to_trash(&[format!("{SAMPLE_PREFIX}1"), "/no/such/picture.jpg".into()], &|_, _| true);
        assert!(!report.ok);
        assert!(report.text.starts_with("Moved 0 pictures") && report.text.contains("picture.jpg: not found"));
        let stopped = move_to_trash(&["/no/such/a.jpg".into()], &|_, _| false);
        assert!(stopped.text.contains("Stopped"));
    }

    /// `XDG_DATA_HOME=<empty dir> cargo test -p albumcraft-core trash_real_file -- --ignored`
    /// (Linux): a real file goes to that folder's trash.
    #[test]
    #[ignore]
    fn trash_real_file() {
        let dir = temp_dir("trash-real");
        let f = dir.join("reject.jpg");
        std::fs::write(&f, b"not a picture").unwrap();
        let report = move_to_trash(&[f.to_string_lossy().to_string()], &|_, _| true);
        assert!(report.ok, "{}", report.text);
        assert!(!f.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The Flatpak's way into the user's trash: the file moves into `files/`, an info file says
    /// where it was and when; a second file of the same name gets its own name.
    #[cfg(all(unix, not(target_os = "macos")))]
    #[test]
    fn a_file_goes_into_the_home_trash_with_its_info() {
        let dir = temp_dir("home-trash");
        let trash = dir.join("Trash");
        for round in 0..2 {
            let f = dir.join("my picture.jpg");
            std::fs::write(&f, [round as u8]).unwrap();
            into_home_trash(&f, &trash).expect("same disk").unwrap();
            assert!(!f.exists());
        }
        assert_eq!(std::fs::read(trash.join("files/my picture.jpg")).unwrap(), [0]);
        assert_eq!(std::fs::read(trash.join("files/my picture (2).jpg")).unwrap(), [1]);
        let info = std::fs::read_to_string(trash.join("info/my picture.jpg.trashinfo")).unwrap();
        assert!(info.starts_with("[Trash Info]\nPath=/") && info.contains("/my%20picture.jpg\nDeletionDate=20"), "{info}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_is_a_first_start() {
        let dir = temp_dir("store-missing");
        assert!(matches!(Store::load_from(&dir.join("library.json")), Loaded::Fresh));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = temp_dir("store-roundtrip");
        let path = dir.join("library.json");
        let mut store = Store::default();
        store.meta.insert("a.jpg".into(), Meta { flag: Flag::Pick, rating: 4, ..Default::default() });
        store.meta.insert("empty.jpg".into(), Meta::default());
        store.meta.insert(format!("{SAMPLE_PREFIX}3"), Meta { rating: 5, ..Default::default() });
        store.save_to(&path).unwrap();
        assert!(std::fs::read_dir(&dir).unwrap().flatten().all(|e| !e.file_name().to_string_lossy().ends_with(".craft_tmp")), "no temporary file left");
        let Loaded::Store(back) = Store::load_from(&path) else { panic!("not loaded") };
        assert_eq!((back.meta["a.jpg"].flag, back.meta["a.jpg"].rating), (Flag::Pick, 4));
        assert!(!back.meta.contains_key("empty.jpg"));
        // notes on the sample pictures stay in the window, not in the file
        assert!(store.meta.contains_key(&format!("{SAMPLE_PREFIX}3")) && back.meta.len() == 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Bug 14: a library saved by a newer version loaded without complaint, and the next save
    /// dropped every field this version does not know.
    #[test]
    fn a_newer_library_is_never_saved_over() {
        let dir = temp_dir("store-newer");
        let path = dir.join("library.json");
        let text = format!("{{\"version\": {}, \"roots\": [\"/p\"], \"faces\": {{\"x\": 1}}}}", FORMAT_VERSION + 1);
        std::fs::write(&path, &text).unwrap();
        let Loaded::Unreadable { backup: None, error } = Store::load_from(&path) else { panic!("loaded a newer library") };
        assert!(error.contains("newer version"));
        // left where it was, as it was
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
        // even when this version could not parse it at all
        std::fs::write(&path, format!("{{\"version\": {}, \"roots\": {{\"changed\": true}}}}", FORMAT_VERSION + 1)).unwrap();
        assert!(matches!(Store::load_from(&path), Loaded::Unreadable { backup: None, .. }));
        assert!(path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_format_version_is_saved_and_older_libraries_load() {
        let dir = temp_dir("store-version");
        let path = dir.join("library.json");
        std::fs::write(&path, "{\"roots\": [\"/p\"], \"sort\": \"by-colour\"}").unwrap();
        let Loaded::Store(mut store) = Store::load_from(&path) else { panic!("an older library must load") };
        // a setting this version does not know: the default, not an unreadable library
        assert_eq!(store.sort, Sort::Name);
        store.sort = Sort::Taken;
        store.save_to(&path).unwrap();
        let saved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(saved["version"], FORMAT_VERSION);
        assert_eq!(saved["sort"], "taken");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn unreadable_library_is_kept_not_overwritten() {
        let dir = temp_dir("store-broken");
        let path = dir.join("library.json");
        std::fs::write(&path, "{\"meta\": {\"a.jpg\": {\"star\": tr").unwrap();
        let Loaded::Unreadable { backup: Some(backup), .. } = Store::load_from(&path) else { panic!("not detected") };
        assert!(!path.exists());
        assert!(std::fs::read_to_string(&backup).unwrap().contains("a.jpg"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_reports_when_it_stops_at_the_limit() {
        let dir = temp_dir("scan-limit");
        let root = [dir.to_string_lossy().into_owned()];
        assert_eq!(scan_roots(&[], 3), (vec![], false));
        assert_eq!(scan_roots(&root, 3), (vec![], false));
        assert_eq!(scan_roots(&root, 0), (vec![], true));
        for n in ["c.NEF", "B.png", "a.jpg", "notes.txt", ".hidden.jpg", "$hidden.jpg"] {
            std::fs::write(dir.join(n), b"x").unwrap();
        }
        std::fs::write(dir.join("empty.jpg"), b"").unwrap();
        let zero = scan_roots(&root, 0);
        let (all, cut) = scan_roots(&root, 10);
        let exact = scan_roots(&root, 3);
        let (partial, cut_small) = scan_roots(&root, 2);
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(zero, (vec![], true));
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].1.len(), 3);
        assert!(all[0].1[0].0.ends_with("a.jpg"));
        assert!(all[0].1[1].0.ends_with("B.png"));
        assert!(!cut);
        assert_eq!(exact, (all.clone(), true));
        assert!(cut_small);
        assert_eq!(partial, vec![(root[0].clone(), all[0].1[..2].to_vec())]);
    }

    #[test]
    fn scan_limits_files_across_folders_and_overlapping_roots() {
        let dir = temp_dir("scan-limit-folders");
        let a = dir.join("a");
        let b = dir.join("b");
        // Create the folders and the pictures out of order.
        for (folder, count) in [(&b, 50), (&a, 80)] {
            std::fs::create_dir(folder).unwrap();
            for i in (0..count).rev() {
                std::fs::write(folder.join(format!("{i:02}.jpg")), b"x").unwrap();
            }
        }
        let roots = [b.to_string_lossy().into_owned(), dir.to_string_lossy().into_owned(), dir.to_string_lossy().into_owned()];
        let (scanned, at_limit) = scan_roots(&roots, 100);
        let excluded = [a.to_string_lossy().into_owned()];
        let (without_a, at_limit_without_a) = scan_roots_except(&roots, &excluded, 100);
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(scanned.iter().map(|f| f.1.len()).sum::<usize>(), 100);
        assert!(at_limit);
        assert_eq!(scanned.len(), 2);
        assert_eq!(scanned[0].0, a.to_string_lossy());
        assert_eq!(scanned[0].1.len(), 80);
        assert_eq!(scanned[1].0, b.to_string_lossy());
        assert!(!at_limit_without_a);
        assert_eq!(without_a.len(), 1);
        assert_eq!(without_a[0].0, b.to_string_lossy());
        assert_eq!(without_a[0].1.len(), 50);
        assert_eq!(scanned[1].1, without_a[0].1[..20]);
    }

    #[test]
    fn old_stars_become_picks() {
        let dir = temp_dir("store-stars");
        let path = dir.join("library.json");
        std::fs::write(&path, r#"{"meta": {"a.jpg": {"star": true}, "b.jpg": {"star": false, "caption": "x"}, "c.jpg": {"rating": 9}}}"#).unwrap();
        let Loaded::Store(mut s) = Store::load_from(&path) else { panic!("not loaded") };
        assert_eq!(s.meta["a.jpg"].flag, Flag::Pick);
        assert_eq!(s.meta["b.jpg"].flag, Flag::None);
        assert_eq!(s.meta["c.jpg"].rating, 5);
        s.save_to(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!text.contains("\"star\"") && text.contains("\"flag\":\"pick\""));
    }

    #[test]
    fn places_are_saved_and_damaged_ones_dropped() {
        use crate::geo::Place;
        let dir = temp_dir("store-places");
        let path = dir.join("library.json");
        std::fs::write(
            &path,
            r#"{"meta": {"a.jpg": {"place": {"set": {"lat": 44.84, "lon": -0.58, "name": "Bordeaux"}}},
                         "b.jpg": {"place": "removed"},
                         "c.jpg": {"place": {"set": {"lat": 123.0, "lon": 0.0}}, "caption": "kept"},
                         "d.jpg": {"place": {"set": {"lat": 1.0, "lon": 2.0}}}}}"#,
        )
        .unwrap();
        let Loaded::Store(mut s) = Store::load_from(&path) else { panic!("not loaded") };
        assert_eq!(s.meta["a.jpg"].place, Some(Place::Set { lat: 44.84, lon: -0.58, name: "Bordeaux".into() }));
        assert_eq!(s.meta["b.jpg"].place, Some(Place::Removed));
        assert_eq!(s.meta["c.jpg"].place, None);
        assert_eq!(s.meta["c.jpg"].caption, "kept");
        assert_eq!(s.meta["d.jpg"].place, Some(Place::Set { lat: 1.0, lon: 2.0, name: String::new() }));
        assert_eq!(s.online_maps, None);
        assert!(s.export_location);
        s.save_to(&path).unwrap();
        let Loaded::Store(back) = Store::load_from(&path) else { panic!("not loaded") };
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(back.meta["a.jpg"].place, s.meta["a.jpg"].place);
        assert_eq!(back.meta["b.jpg"].place, Some(Place::Removed));
    }

    #[test]
    fn absurd_values_are_clamped() {
        let dir = temp_dir("store-clamp");
        let path = dir.join("library.json");
        std::fs::write(&path, r#"{"thumb_size": 100000.0, "print": {"copies": 4000000000}}"#).unwrap();
        let Loaded::Store(s) = Store::load_from(&path) else { panic!("not loaded") };
        assert_eq!(s.thumb_size, 256.0);
        assert_eq!(s.print.copies, 99);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod ini_tests {
    #[test]
    fn imported_face_box_matches_all_exif_orientations() {
        let marker = image::Rgba([204, 37, 91, 255]);
        let mut stored = image::RgbaImage::new(16, 8);
        for y in 1..3 {
            for x in 2..7 {
                stored.put_pixel(x, y, marker);
            }
        }
        let rect = [2.0 / 16.0, 1.0 / 8.0, 7.0 / 16.0, 3.0 / 8.0];
        let mut wrong = vec![];
        for exif in 1..=8 {
            let mut shown = image::DynamicImage::ImageRgba8(stored.clone());
            shown.apply_orientation(image::metadata::Orientation::from_exif(exif).unwrap());
            let [l, t, r, b] = super::upright_box(rect, exif);
            let x = |v: f32| (v * shown.width() as f32).round() as u32;
            let y = |v: f32| (v * shown.height() as f32).round() as u32;
            let crop = shown.crop_imm(x(l), y(t), x(r) - x(l), y(b) - y(t)).to_rgba8();
            if crop.width() * crop.height() != 10 || crop.pixels().any(|p| *p != marker) {
                wrong.push(exif);
            }
        }
        assert!(wrong.is_empty(), "incorrect EXIF orientations: {wrong:?}");
    }

    use super::*;

    #[test]
    fn reads_picasa_ini() {
        let dir = std::env::temp_dir().join(format!("albumcraft-ini-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".picasa.ini"),
            "[encoding]\r\nutf8=1\r\n[Picasa]\r\nname=Trip\r\ndescription=Beach week\r\n\
             [.album:abc123]\r\nname=Best\r\ntoken=abc123\r\n\
             [IMG_1.JPG]\r\nstar=yes\r\ncaption=Sunset\r\nkeywords=sea,sky\r\nrotate=rotate(1)\r\n\
             filters=crop64=1,1000200030004000;sepia=1;fill=1,0.500000;\r\nalbums=abc123\r\n",
        )
        .unwrap();
        let ini = read_picasa_ini(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(ini.description.as_deref(), Some("Beach week"));
        let m = &ini.photos["img_1.jpg"];
        assert_eq!(m.flag, Flag::Pick);
        assert_eq!(m.caption, "Sunset");
        assert_eq!(m.tags, vec!["sea", "sky"]);
        assert!(matches!(m.edits[0], EditOp::Crop(_)));
        assert!(matches!(m.edits[1], EditOp::Effect(crate::imaging::Effect::Sepia)));
        assert!(matches!(m.edits[2], EditOp::Tune { fill, .. } if (fill - 0.5).abs() < 1e-6));
        assert!(matches!(m.edits[3], EditOp::Rotate(1)));
        assert_eq!(ini.albums, vec![("abc123".to_string(), "Best".to_string())]);
        assert_eq!(ini.memberships, vec![("img_1.jpg".to_string(), "abc123".to_string())]);
    }

    /// A folder the scan only took part of: the notes still find every picture, because the
    /// folder's `.picasa.ini` is not read again.
    #[test]
    fn lists_the_pictures_a_scan_left_out() {
        let dir = std::env::temp_dir().join(format!("albumcraft-ini-limit-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("sub.jpg")).unwrap();
        for n in ["A.JPG", "b.jpg", "notes.txt", ".hidden.jpg"] {
            std::fs::write(dir.join(n), b"x").unwrap();
        }
        std::fs::write(dir.join("empty.jpg"), b"").unwrap();
        std::fs::write(dir.join(".picasa.ini"), "[B.jpg]\r\nstar=yes\r\n").unwrap();
        let root = [dir.to_string_lossy().into_owned()];
        let (all, _) = scan_roots(&root, 10);
        let (part, _) = scan_roots(&root, 1);
        let ini = read_picasa_ini(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(part[0].1.len(), 1);
        assert!(ini.photos.contains_key("b.jpg"));
        assert_eq!(ini.files.get("b.jpg"), Some(&all[0].1[1].0));
        // the same files, named the same way, as a scan with room for all
        let mut listed: Vec<&String> = ini.files.values().collect();
        listed.sort_by_key(|k| k.to_lowercase());
        assert_eq!(listed, all[0].1.iter().map(|f| &f.0).collect::<Vec<_>>());
    }

    #[test]
    fn watch_reports_new_files_once_they_stop_growing() {
        let f = |p: &str, size: u64| (p.to_string(), size, 100);
        let mut w = Watch::default();
        assert!(w.look(vec![f("/hot/a.jpg", 10)]).is_none());
        // b.jpg is being written
        assert!(w.look(vec![f("/hot/a.jpg", 10), f("/hot/b.jpg", 5)]).is_none());
        assert!(w.look(vec![f("/hot/a.jpg", 10), f("/hot/b.jpg", 9)]).is_none());
        assert_eq!(w.look(vec![f("/hot/a.jpg", 10), f("/hot/b.jpg", 9)]), Some(vec!["/hot/b.jpg".into()]));
        assert!(w.look(vec![f("/hot/a.jpg", 10), f("/hot/b.jpg", 9)]).is_none());
        // written again in place
        assert!(w.look(vec![f("/hot/a.jpg", 12), f("/hot/b.jpg", 9)]).is_none());
        assert_eq!(w.look(vec![f("/hot/a.jpg", 12), f("/hot/b.jpg", 9)]), Some(vec!["/hot/a.jpg".into()]));
    }

    #[test]
    fn watch_reports_removals_without_announcing_a_growing_file() {
        let mut watch = Watch::default();
        assert_eq!(watch.look(vec![("old.jpg".into(), 5, 10)]), None);
        assert_eq!(watch.look(vec![("shot.jpg".into(), 8, 11)]), Some(vec![]));
        assert!(watch.is_growing_new("shot.jpg"));
        assert_eq!(watch.look(vec![("shot.jpg".into(), 8, 11)]), Some(vec!["shot.jpg".into()]));
        assert!(!watch.is_growing_new("shot.jpg"));
        assert_eq!(watch.look(vec![]), Some(vec![]));
        assert_eq!(watch.look(vec![]), None);
    }

    #[test]
    #[cfg(unix)]
    fn hot_folder_skips_an_unreadable_subdirectory() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let hidden = dir.path().join("unreadable");
        let old = dir.path().join("old.jpg");
        let new = dir.path().join("new.jpg");
        std::fs::create_dir(&hidden).unwrap();
        std::fs::write(&old, b"old").unwrap();
        std::fs::set_permissions(&hidden, std::fs::Permissions::from_mode(0o000)).unwrap();
        let denied = std::fs::read_dir(&hidden).err().map(|e| e.kind());
        let mut watch = Watch::default();
        let first = picture_files(dir.path(), &[]);
        std::fs::remove_file(old).unwrap();
        std::fs::write(&new, b"new").unwrap();
        let second = picture_files(dir.path(), &[]);
        let third = picture_files(dir.path(), &[]);
        let root_error = picture_files(&hidden, &[]).unwrap_err().kind();
        std::fs::set_permissions(&hidden, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(denied, Some(std::io::ErrorKind::PermissionDenied));
        assert_eq!(root_error, std::io::ErrorKind::PermissionDenied);
        assert_eq!(watch.look(first.unwrap()), None);
        assert_eq!(watch.look(second.unwrap()), Some(vec![]));
        assert_eq!(watch.look(third.unwrap()), Some(vec![new.to_string_lossy().into_owned()]));
    }

    #[test]
    fn hot_folder_skips_a_file_deleted_before_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let gone = dir.path().join("gone.jpg");
        let kept = dir.path().join("kept.jpg");
        std::fs::write(&gone, b"gone").unwrap();
        std::fs::write(&kept, b"kept").unwrap();
        let found = picture_files_with_metadata(dir.path(), &[], &|entry| {
            if entry.path() == gone {
                std::fs::remove_file(&gone)?;
            }
            // on Windows `DirEntry::metadata` answers from the listing, even for a file gone since
            std::fs::metadata(entry.path())
        }).unwrap();
        assert!(!gone.exists());
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0, kept.to_string_lossy());
    }

    #[test]
    fn hot_folder_keeps_its_observation_when_the_root_disappears() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("watched");
        let unplugged = dir.path().join("unplugged");
        std::fs::create_dir(&root).unwrap();
        std::fs::write(root.join("old.jpg"), b"old").unwrap();
        let mut watch = Watch::default();
        assert_eq!(watch.look(picture_files(&root, &[]).unwrap()), None);
        std::fs::rename(&root, &unplugged).unwrap();
        assert_eq!(picture_files(&root, &[]).unwrap_err().kind(), std::io::ErrorKind::NotFound);
        std::fs::rename(&unplugged, &root).unwrap();
        assert_eq!(watch.look(picture_files(&root, &[]).unwrap()), None);
    }

    #[test]
    fn picasa_faces_follow_mirrored_exif() {
        let dir = tempfile::tempdir().unwrap();
        let image = image::RgbImage::new(32, 16);
        let mut jpeg = Vec::new();
        image.write_with_encoder(image::codecs::jpeg::JpegEncoder::new(&mut jpeg)).unwrap();
        let mut ini = String::from("[Contacts]\n123=Anna\n");
        for orientation in [1, 2, 4, 5, 7] {
            let name = format!("IMG_{orientation}.JPG");
            let ifd = craft_tiff::IfdBuilder::new().with(craft_tiff::tags::ORIENTATION, craft_tiff::Value::Short(vec![orientation]));
            let exif = crate::filemeta::write_exif_block(&ifd, None).unwrap();
            std::fs::write(dir.path().join(&name), crate::filemeta::jpeg_with_exif(&jpeg, &exif).unwrap()).unwrap();
            ini.push_str(&format!("[{name}]\nfaces=rect64(2000300060007000),123\n"));
        }
        std::fs::write(dir.path().join(".picasa.ini"), ini).unwrap();
        let imported = read_picasa_ini(dir.path()).unwrap();
        assert_eq!(imported.contacts[&0x123], "Anna");
        assert_eq!(imported.upright_faces.len(), 5);
        let expected = [
            [0x2000, 0x3000, 0x6000, 0x7000],
            [0x9fff, 0x3000, 0xdfff, 0x7000],
            [0x2000, 0x8fff, 0x6000, 0xcfff],
            [0x3000, 0x2000, 0x7000, 0x6000],
            [0x8fff, 0x9fff, 0xcfff, 0xdfff],
        ];
        let mut wrong = vec![];
        for (((key, rect, contact), orientation), expected) in imported.upright_faces.iter().zip([1, 2, 4, 5, 7]).zip(expected) {
            assert_eq!(key, &format!("img_{orientation}.jpg"));
            assert_eq!(*contact, 0x123);
            if rect.iter().zip(expected).any(|(actual, value)| (*actual - value as f32 / 65535.0).abs() > 1e-6) {
                wrong.push(orientation);
            }
        }
        assert!(wrong.is_empty(), "incorrect imported face boxes for orientations {wrong:?}");
    }

    #[test]
    fn reads_marked_faces_and_their_names() {
        let dir = std::env::temp_dir().join(format!("albumcraft-ini-faces-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(".picasa.ini"),
            "[Contacts]\r\nbbbaa90a106b852=Anna;anna@example.org;\r\n0d4e181fb616026e=Marc\r\n\
             [IMG_2.JPG]\r\nfaces=rect64(94713f35b3287032),bbbaa90a106b852;rect64(200030004000),d4e181fb616026e;rect64(1000200030004000),ffffffffffffffff\r\n",
        )
        .unwrap();
        let ini = read_picasa_ini(&dir).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(ini.contacts.len(), 2);
        assert_eq!(ini.contacts[&0xbbbaa90a106b852], "Anna");
        // leading zeros dropped in one place and not the other: the same contact
        assert_eq!(ini.contacts[&0xd4e181fb616026e], "Marc");
        assert_eq!(ini.faces.len(), 2, "a face marked as nobody is left out");
        let (file, r, id) = &ini.faces[0];
        assert_eq!((file.as_str(), *id), ("img_2.jpg", 0xbbbaa90a106b852));
        assert!((r[0] - 0x9471 as f32 / 65535.0).abs() < 1e-6 && (r[3] - 0x7032 as f32 / 65535.0).abs() < 1e-6);
        // a short hex number is the same number with its leading zeros dropped
        assert!(ini.faces[1].1[0] < 0.001);
        assert!(!ini.photos.contains_key("contacts"), "the contacts are not a picture");
    }
}

// ---------------------------------------------------------------------------
// Dates

/// (year, month, day) of a timestamp, without any time zone.
pub fn civil(ts: i64) -> (i32, u32, u32) {
    let z = ts.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

/// The timestamp moved to the local time zone (its offset at that moment, so summer time counts).
fn local(ts: i64) -> i64 {
    use chrono::TimeZone;
    let offset = chrono::Local.timestamp_opt(ts, 0).single().map(|d| i64::from(d.offset().local_minus_utc())).unwrap_or(0);
    ts.saturating_add(offset)
}

/// The year of a timestamp, in local time.
pub fn local_year(ts: i64) -> i32 {
    civil(local(ts)).0
}

/// The year and month (1…12) of a timestamp, in local time.
pub fn local_month(ts: i64) -> (i32, u32) {
    let (y, m, _) = civil(local(ts));
    (y, m)
}

/// "May 12, 2009", in local time.
pub fn fmt_date(ts: i64) -> String {
    fmt_date_utc(local(ts))
}

/// "10:05", in local time.
pub fn fmt_time(ts: i64) -> String {
    fmt_time_utc(local(ts))
}

fn fmt_date_utc(ts: i64) -> String {
    let (y, m, d) = civil(ts);
    crate::locale::date(y, m, d)
}

fn fmt_time_utc(ts: i64) -> String {
    let s = ts.rem_euclid(86_400);
    format!("{:02}:{:02}", s / 3600, (s % 3600) / 60)
}

#[cfg(test)]
mod date_tests {
    use super::*;

    #[test]
    fn dates_and_times() {
        let t = 1_242_122_700; // 2009-05-12 10:05 UTC
        assert_eq!(fmt_date_utc(t), "May 12, 2009");
        assert_eq!(fmt_time_utc(t), "10:05");
        // local time differs from UTC by the zone's offset only
        let shift = local(t) - t;
        assert!(shift.abs() <= 14 * 3600 && shift % 900 == 0);
    }
}

pub fn fmt_bytes(b: u64) -> String {
    use crate::locale::{decimal, unit};
    if b >= 1 << 30 {
        format!("{} {}", decimal(&format!("{:.1}", b as f64 / (1u64 << 30) as f64)), unit(2))
    } else if b >= 1 << 20 {
        format!("{} {}", decimal(&format!("{:.1}", b as f64 / (1u64 << 20) as f64)), unit(1))
    } else {
        format!("{} {}", (b / 1024).max(1), unit(0))
    }
}

// ---------------------------------------------------------------------------
// Background loader

pub enum Job {
    /// A thumbnail at `dim` pixels on its longest side: THUMB_DIM, or SHARP_THUMB_DIM for large
    /// tiles.
    Thumb { id: usize, key: String, dim: u32 },
    Big { id: usize, key: String },
    /// A sharp render for zooming in: the picture at up to ZOOM_DIM pixels with its edits applied.
    Zoom { id: usize, key: String, ops: Vec<EditOp> },
    /// Any picture file, not (yet) in the library, at THUMB_DIM or BIG_DIM: the import view.
    File { key: String, dim: u32 },
    /// The shapes and dates taken of these pictures (from their headers), for the grid's layout
    /// and the order by date.
    Dims(Vec<(usize, String)>),
    /// Faces cut out of one picture (boxes as fractions of the unedited, upright picture), as
    /// squares of FACE_DIM pixels, for the People view.
    FaceCrops { key: String, faces: Vec<(u16, [f32; 4])> },
    /// A step of the background analysis (see `analysis`). These wait in a queue of their own
    /// and run only while nothing else is waiting.
    Background(Box<dyn FnOnce() -> Done + Send>),
}

impl Job {
    fn run(self) -> Done {
        match self {
            Job::Thumb { id, key, dim } => {
                let img = cached_thumbnail(&key, dim);
                Done::Thumb { id, key, dim, img }
            }
            Job::Big { id, key } => {
                let img = imaging::load_source(&key, BIG_DIM);
                Done::Big { id, key, img }
            }
            Job::Zoom { id, key, ops } => {
                let src = imaging::load_source(&key, ZOOM_DIM);
                let unedited_width = src.as_ref().map(|s| s.width()).unwrap_or(0);
                let display = crate::cms::display_generation();
                let mut img = src.map(|s| imaging::apply_all(&s, &ops));
                // up to 25 MP: turned into the monitor's colours here, not on the window's thread
                if let Some(i) = img.as_mut() {
                    crate::cms::display_rgba8(i);
                }
                Done::Zoom { id, key, ops, img, unedited_width, display }
            }
            Job::File { key, dim } => {
                let img = if dim == THUMB_DIM { cached_thumbnail(&key, dim) } else { imaging::load_source(&key, dim) };
                Done::File { key, dim, img }
            }
            Job::Dims(batch) => Done::Dims(batch.into_iter().map(|(id, key)| {
                let d = crate::catalogue::read_details(&key);
                (id, key, d)
            }).collect()),
            Job::FaceCrops { key, faces } => Done::FaceCrops { crops: face_crops(&key, &faces), key },
            Job::Background(work) => work(),
        }
    }

    /// The answer sent when the job failed outright.
    fn failed(&self) -> Done {
        match self {
            Job::Thumb { id, key, dim } => Done::Thumb { id: *id, key: key.clone(), dim: *dim, img: None },
            Job::Big { id, key } => Done::Big { id: *id, key: key.clone(), img: None },
            Job::Zoom { id, key, ops } => Done::Zoom { id: *id, key: key.clone(), ops: ops.clone(), img: None, unedited_width: 0, display: 0 },
            Job::File { key, dim } => Done::File { key: key.clone(), dim: *dim, img: None },
            Job::Dims(batch) => Done::Dims(batch.iter().map(|(id, key)| (*id, key.clone(), Default::default())).collect()),
            // the analysis catches its own failures; should one get through, nothing to tell
            Job::FaceCrops { key, faces } => Done::FaceCrops { key: key.clone(), crops: faces.iter().map(|(i, _)| (*i, None)).collect() },
            Job::Background(_) => Done::Dropped(vec![]),
        }
    }
}

/// The error of work the user stopped (not a failure to report as one).
pub const STOPPED: &str = "stopped";

/// How a piece of background work ended.
#[derive(Debug, Clone)]
pub struct Report {
    /// The task it ends, when it was started as one (shown with progress and Cancel).
    pub task: Option<u64>,
    pub text: String,
    /// False: something went wrong; the message stays until the user closes it.
    pub ok: bool,
    /// A file or folder that was made, to offer "Show in folder".
    pub show: Option<PathBuf>,
}

impl Report {
    pub fn done(text: impl Into<String>) -> Report {
        Report { task: None, text: text.into(), ok: true, show: None }
    }
    pub fn failed(text: impl Into<String>) -> Report {
        Report { task: None, text: text.into(), ok: false, show: None }
    }
    pub fn showing(mut self, path: impl Into<PathBuf>) -> Report {
        self.show = Some(path.into());
        self
    }
}

/// Move these picture files to the system's trash (where the user can get them back until it is
/// emptied), after the user confirmed it: how AlbumCraft removes original files.
/// Sample pictures and files that are not there are left alone. `step(done, total)` says how far
/// it is and answers false when the user stopped it.
pub fn move_to_trash(files: &[String], step: &dyn Fn(usize, usize) -> bool) -> Report {
    trash_files(files, step).report()
}

/// What `trash_files` did.
pub struct Trashed {
    pub moved: usize,
    /// "file name: why" for each file left where it was.
    pub failed: Vec<String>,
    /// The paths of those the trash refused (a disk without one, a network share…): they can
    /// still be deleted for good if the user wants (`delete_permanently`).
    pub refused: Vec<String>,
    pub stopped: bool,
}

/// Move these files to the system's trash (see `move_to_trash`).
pub fn trash_files(files: &[String], step: &dyn Fn(usize, usize) -> bool) -> Trashed {
    let mut t = Trashed { moved: 0, failed: vec![], refused: vec![], stopped: false };
    // a server's pictures go to the server's trash, in one call
    let (remote, files): (Vec<String>, Vec<String>) = files.iter().cloned().partition(|f| crate::remote::is_remote(f));
    if !remote.is_empty() {
        match crate::remote::trash(&remote) {
            Ok(n) => t.moved += n,
            Err(e) => t.failed.extend(remote.iter().map(|f| format!("{}: {e}", crate::files::name_of(f)))),
        }
    }
    for (i, f) in files.iter().enumerate() {
        if !step(i, files.len()) {
            t.stopped = true;
            break;
        }
        let name = crate::files::name_of(f);
        // a picture file or a folder
        if f.starts_with(SAMPLE_PREFIX) || std::fs::symlink_metadata(f).is_err() {
            t.failed.push(format!("{name}: not found"));
            continue;
        }
        match trash_one(Path::new(f)) {
            Ok(()) => t.moved += 1,
            Err(e) => {
                t.failed.push(format!("{name}: {e}"));
                t.refused.push(f.clone());
            }
        }
    }
    t
}

fn trash_one(file: &Path) -> Result<(), String> {
    #[cfg(all(unix, not(target_os = "macos")))]
    if std::env::var_os("FLATPAK_ID").is_some()
        && let Some(trash) = dirs::home_dir().map(|h| h.join(".local/share/Trash"))
        && let Some(done) = into_home_trash(file, &trash)
    {
        return done;
    }
    trash::delete(file).map_err(|e| e.to_string())
}

/// In a Flatpak, `XDG_DATA_HOME` is the app's own folder, so the `trash` crate would move files
/// from the home disk into a trash nobody sees. Those go to the user's own trash instead
/// (`~/.local/share/Trash`, reachable through `--filesystem=home`), as the freedesktop.org
/// trash specification describes: an info file made first (its name taken atomically), then the
/// file renamed into `files/`. None when the file is not on the same disk as that trash (the
/// crate then uses that disk's own `.Trash-<uid>` folder, which does not depend on
/// `XDG_DATA_HOME`).
#[cfg(all(unix, not(target_os = "macos")))]
fn into_home_trash(file: &Path, trash: &Path) -> Option<Result<(), String>> {
    use std::io::Write;
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::MetadataExt;
    let (files, info) = (trash.join("files"), trash.join("info"));
    std::fs::create_dir_all(&files).ok()?;
    std::fs::create_dir_all(&info).ok()?;
    if std::fs::metadata(file).ok()?.dev() != std::fs::metadata(&files).ok()?.dev() {
        return None;
    }
    let absolute = std::path::absolute(file).ok()?;
    let name = file.file_name()?.to_string_lossy().to_string();
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s.to_string(), format!(".{e}")),
        _ => (name.clone(), String::new()),
    };
    // the path, URL-escaped byte by byte
    let mut path = String::new();
    for &b in absolute.as_os_str().as_bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~/".contains(&b) {
            path.push(b as char);
        } else {
            path.push_str(&format!("%{b:02X}"));
        }
    }
    let date = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S");
    for n in 1..1000 {
        let candidate = if n == 1 { name.clone() } else { format!("{stem} ({n}){ext}") };
        let info_path = info.join(format!("{candidate}.trashinfo"));
        if files.join(&candidate).exists() {
            continue;
        }
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&info_path) {
            Ok(mut f) => {
                let written = write!(f, "[Trash Info]\nPath={path}\nDeletionDate={date}\n").and_then(|_| f.sync_all());
                let moved = written.and_then(|_| std::fs::rename(file, files.join(&candidate)));
                return Some(moved.map_err(|e| {
                    let _ = std::fs::remove_file(&info_path);
                    e.to_string()
                }));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Some(Err(e.to_string())),
        }
    }
    Some(Err("no free name in the trash".into()))
}

/// Delete these files or folders for good (no trash: they can't be brought back), after the user
/// confirmed it; for what the trash refused. `step` as for `move_to_trash`.
pub fn delete_permanently(paths: &[String], step: &dyn Fn(usize, usize) -> bool) -> Report {
    let (mut deleted, mut failed, mut stopped) = (0usize, vec![], false);
    for (i, p) in paths.iter().enumerate() {
        if !step(i, paths.len()) {
            stopped = true;
            break;
        }
        let path = Path::new(p);
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| p.clone());
        let Ok(m) = std::fs::symlink_metadata(path).map_err(|_| ()).and_then(|m| if p.starts_with(SAMPLE_PREFIX) { Err(()) } else { Ok(m) }) else {
            failed.push(format!("{name}: not found"));
            continue;
        };
        let done = if m.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) };
        match done {
            Ok(()) => deleted += 1,
            Err(e) => failed.push(format!("{name}: {e}")),
        }
    }
    let mut text: String = crate::msg!("deleted-for-good", "Deleted {n} {n:item|items} for good.", n = deleted).into();
    if stopped {
        text.push('\n');
        text.push_str(&String::from(crate::msg!("deleted-stopped", "Stopped before the end.")));
    }
    for f in failed.iter().take(10) {
        text.push_str("\n• ");
        text.push_str(f);
    }
    if failed.is_empty() { Report::done(text) } else { Report::failed(text) }
}

impl Trashed {
    pub fn report(&self) -> Report {
        let (moved, failed, stopped) = (self.moved, &self.failed, self.stopped);
        let mut text = if moved == 1 { "Moved 1 picture to the trash.".to_string() } else { format!("Moved {moved} pictures to the trash.") };
    if stopped {
        text.push_str("\nStopped before the end.");
    }
    if !failed.is_empty() {
        text.push_str("\n\nNot moved:");
        for f in failed.iter().take(10) {
            text.push_str("\n• ");
            text.push_str(f);
        }
        if failed.len() > 10 {
            text.push_str(&format!("\n… and {} more", failed.len() - 10));
        }
    }
    if failed.is_empty() { Report::done(text) } else { Report::failed(text) }
    }
}

/// A picture's thumbnail: from the disk cache, else made from the file and put in the cache.
pub(crate) fn cached_thumbnail(key: &str, dim: u32) -> Option<RgbaImage> {
    crate::thumbcache::get(key, dim).or_else(|| {
        let img = imaging::load_thumbnail(key, dim)?;
        crate::thumbcache::put(key, dim, &img);
        Some(img)
    })
}

pub enum Done {
    Thumb { id: usize, key: String, dim: u32, img: Option<RgbaImage> },
    Big { id: usize, key: String, img: Option<RgbaImage> },
    /// `unedited_width` is the width of the loaded picture before edits (to know its scale).
    /// `img` is in the monitor's colours (`cms::display_rgba8`) as they were at `display`
    /// (`cms::display_generation`).
    Zoom { id: usize, key: String, ops: Vec<EditOp>, img: Option<RgbaImage>, unedited_width: u32, display: u64 },
    /// Scanned folders, whether the scan stopped at SCAN_LIMIT, and the `.picasa.ini` notes read
    /// in folders not brought in before (by folder path).
    Scan(Vec<ScannedFolder>, bool, Vec<(String, IniFolder)>),
    /// The catalogue cache (see `catalogue`): the folders the last scan found and what was read
    /// from their pictures, shown until the scan's result arrives.
    Cached(Vec<ScannedFolder>, crate::catalogue::KnownDetails),
    /// The server's pictures as folders (by month), shown beside this computer's: after a sync
    /// (`known` None), or from its mirror before the first one (`known` Some, as `Cached`).
    ServerFolders(Vec<ScannedFolder>, Option<crate::catalogue::KnownDetails>),
    /// Server pictures copied into a folder of this computer (`Library::copy_from_server`):
    /// (server key, new file), for the window to give each file the picture's notes. The
    /// task's `Report` follows.
    CopiedFromServer(Vec<(String, PathBuf)>),
    /// How a piece of background work ended, to tell the user.
    Report(Report),
    /// Pictures' XMP read by the background index (`xmp_sync::index`).
    Xmp(Vec<crate::xmp_sync::Read>),
    /// A picture's notes were written into its XMP (`Library::write_xmp`): what is there now.
    XmpWritten(String, Option<crate::xmp_sync::Seen>),
    /// How far a task (see `Report::task`) is: `done` of `total` steps.
    Progress { task: u64, done: usize, total: usize },
    /// Thumbnail jobs forgotten because too many were waiting (by key): not made, not failed.
    Dropped(Vec<String>),
    /// A short progress note for the toast.
    Toast(String),
    /// The server's notes may have changed: the window takes them (`Library::server_changes`).
    ServerChanged,
    /// The server connection's status changed (`Library::remote_status`).
    RemoteStatus,
    /// Files or folders moved to another disk in the background (`Library::move_across`):
    /// (old path, new path) of those moved (the task's report says why others were not).
    Moved(Vec<(String, String)>),
    /// The trash refused these files or folders (`Trashed::refused`): the window asks whether to
    /// delete them for good.
    NotTrashed(Vec<String>),
    /// The cached thumbnails of these pictures were removed (`Library::forget_thumbs`): the
    /// window asks for them again.
    ThumbsForgotten(Vec<String>),
    /// Frame `index` of `count` of a video's filmstrip (`video::filmstrip`, through
    /// `Library::filmstrip`); None when it could not be read.
    Filmstrip { key: String, index: usize, count: usize, img: Option<RgbaImage> },
    File { key: String, dim: u32, img: Option<RgbaImage> },
    /// (photo id, key, shown size and date taken) for each picture of a `Job::Dims`.
    Dims(Vec<FoundDims>),
    /// The pictures found in an import source (see `import::list`).
    ImportList { source: std::path::PathBuf, items: Vec<crate::import::Candidate>, truncated: bool },
    /// `done` of `total` pictures copied so far.
    ImportProgress { done: usize, total: usize },
    /// The import into `dest` finished: what to tell the user, and whether anything was copied.
    ImportDone { dest: std::path::PathBuf, summary: String, copied: usize, problems: bool },
    /// A named import's plan (`import_plan::plan`), for the window's request number `round`
    /// (an older one is dropped).
    ImportPlan { round: u64, plan: Result<Box<crate::import_plan::Plan>, String> },
    /// A named import into `dest` ended (`import_tx::run`): its receipt, or why it did not
    /// start, with the new plan when the old one no longer held.
    ImportNamed { dest: std::path::PathBuf, result: Result<Box<crate::import_tx::Receipt>, String>, plan: Option<Box<crate::import_plan::Plan>> },
    /// Bytes used on disk by the thumbnail cache and the map tile cache.
    CacheSizes { thumbs: u64, tiles: u64 },
    /// Every folder under the library folders, left-out ones included (`list_folders`), and
    /// whether the list stopped at its limit.
    FolderList(Vec<(String, usize)>, bool),
    /// New pictures in the hot folder (`Library::watch_folder`): the folder, its folders as
    /// scanned now, and the new pictures (by key).
    HotFolder { folder: String, found: Vec<ScannedFolder>, new: Vec<String> },
    /// How far the background analysis of the library is.
    Analysis(crate::analysis::Progress),
    /// Faces cut out of a picture (`Job::FaceCrops`): (place among its faces, the face).
    FaceCrops { key: String, crops: Vec<(u16, Option<RgbaImage>)> },
    /// The library's faces and their groups (`faces::group`).
    Faces(std::sync::Arc<crate::faces::FaceIndex>),
    /// The pictures a smart search found, best first (`Library::looks_like`).
    LooksLike(crate::smart_search::Query, Result<Vec<crate::smart_search::Hit>, String>),
    /// The server pictures Immich's smart search found, best first (`Library::server_search`).
    ServerLooksLike(crate::smart_search::Query, Result<Vec<String>, String>),
    /// Tags proposed for some pictures (`Library::propose_tags`; the number it was asked with).
    TagProposals(u64, Result<crate::tag_proposals::Proposals, String>),
    /// The track logs and the pictures' dates read for geotagging (`Library::read_geotag`; the
    /// number it was asked with).
    Geotag(u64, Result<std::sync::Arc<crate::geotag::Read>, String>),
    /// A LUT file brought in (`Library::import_lut`): for the picture of this key only, or (None)
    /// kept as a preset.
    LutImported { apply_to: Option<String>, result: Result<crate::luts::Imported, String> },
    /// These LUTs were looked for and are in memory if found (`Library::load_luts`).
    LutsLoaded,
}

/// (photo id, key, what its header says).
pub type FoundDims = (usize, String, crate::catalogue::Details);

pub const THUMB_DIM: u32 = 256;
/// Thumbnails for tiles larger than THUMB_DIM pixels (large tiles, high-density screens).
pub const SHARP_THUMB_DIM: u32 = 512;
pub const BIG_DIM: u32 = 1400;
/// Longest side of the sharp render used when zooming in (keeps memory and GPU textures in bounds).
pub const ZOOM_DIM: u32 = 5000;

/// The photo's real size in pixels as shown, i.e. after the EXIF orientation (read from the file
/// header, or the sample's size).
pub fn source_dims(key: &str) -> Option<(u32, u32)> {
    if let Some(seed) = key.strip_prefix(imaging::SAMPLE_PREFIX) {
        return seed.parse().ok().map(imaging::sample_size);
    }
    imaging::oriented_dims(key)
}

/// Called after each finished job so the window draws the result (e.g. `ctx.request_repaint`).
pub type Wake = Arc<dyn Fn() + Send + Sync>;

/// Waiting jobs: urgent ones (the picture being looked at) first, then the others; newest first
/// in both, so that what is on screen now comes before what was on screen a moment ago. Last,
/// and only when both are empty, the background analysis, oldest first.
#[derive(Default)]
struct Queues {
    urgent: VecDeque<Job>,
    normal: VecDeque<Job>,
    background: VecDeque<Job>,
    /// Background jobs being run now, and the most allowed at once: the other workers stay free
    /// for what the user is looking at.
    background_running: usize,
    background_max: usize,
}

impl Queues {
    fn pop(&mut self) -> Option<Job> {
        if let Some(job) = self.urgent.pop_back().or_else(|| self.normal.pop_back()) {
            return Some(job);
        }
        if self.background_running >= self.background_max {
            return None;
        }
        let job = self.background.pop_front()?;
        self.background_running += 1;
        Some(job)
    }

    /// Keep at most `max` thumbnail jobs waiting in the normal queue: the oldest go. Returns
    /// their pictures' keys. Other jobs (shapes, import previews) always stay.
    fn forget_old_thumbs(&mut self, max: usize) -> Vec<String> {
        let waiting = self.normal.iter().filter(|j| matches!(j, Job::Thumb { .. })).count();
        if waiting <= max {
            return vec![];
        }
        // down to three quarters, so that this is not done for every job that comes in
        let mut extra = waiting - max / 4 * 3;
        let mut dropped = vec![];
        self.normal.retain(|j| match j {
            Job::Thumb { key, .. } if extra > 0 => {
                extra -= 1;
                dropped.push(key.clone());
                false
            }
            _ => true,
        });
        dropped
    }
}

/// Most thumbnail jobs kept waiting. When the user scrolls quickly through a large library every
/// picture passed is asked for; beyond this, the ones asked for longest ago (long out of sight)
/// are forgotten and reported as `Done::Dropped`, to be asked for again if they come back.
const MAX_WAITING_THUMBS: usize = 1000;

#[derive(Clone)]
pub struct Pool {
    queue: Arc<(Mutex<Queues>, Condvar)>,
    tx: Sender<Done>,
    wake: Wake,
}

impl Pool {
    pub fn new(threads: usize, tx: Sender<Done>, wake: Wake) -> Self {
        // analysis on one or two threads, and always a worker left for the window
        let queues = Queues { background_max: if threads > 2 { 2 } else { threads.saturating_sub(1).max(1) }, ..Default::default() };
        let queue: Arc<(Mutex<Queues>, Condvar)> = Arc::new((Mutex::new(queues), Condvar::new()));
        for _ in 0..threads {
            let q = queue.clone();
            let tx = tx.clone();
            let wake = wake.clone();
            std::thread::spawn(move || loop {
                let job = {
                    let (lock, cv) = &*q;
                    let mut g = lock.lock().unwrap_or_else(PoisonError::into_inner);
                    loop {
                        if let Some(j) = g.pop() {
                            break j;
                        }
                        g = cv.wait(g).unwrap_or_else(PoisonError::into_inner);
                    }
                };
                // A picture that makes a decoder or an edit panic must not take the worker down:
                // answer "no picture" for it and carry on.
                let failed = job.failed();
                let background = matches!(job, Job::Background(_));
                let done = std::panic::catch_unwind(AssertUnwindSafe(|| job.run())).unwrap_or(failed);
                if background {
                    let mut g = q.0.lock().unwrap_or_else(PoisonError::into_inner);
                    g.background_running = g.background_running.saturating_sub(1);
                }
                if tx.send(done).is_err() {
                    return;
                }
                wake();
            });
        }
        Self { queue, tx, wake }
    }

    pub fn push(&self, job: Job, urgent: bool) {
        let (lock, cv) = &*self.queue;
        let mut g = lock.lock().unwrap_or_else(PoisonError::into_inner);
        if matches!(job, Job::Background(_)) {
            g.background.push_back(job);
        } else if urgent {
            g.urgent.push_back(job);
        } else {
            g.normal.push_back(job);
        }
        let dropped = g.forget_old_thumbs(MAX_WAITING_THUMBS);
        cv.notify_one();
        drop(g);
        if !dropped.is_empty() {
            let _ = self.tx.send(Done::Dropped(dropped));
            (self.wake)();
        }
    }
}

#[cfg(test)]
mod background_queue_tests {
    use super::*;

    fn name(job: Option<Job>) -> &'static str {
        match job {
            Some(Job::Big { .. }) => "urgent",
            Some(Job::Thumb { .. }) => "normal",
            Some(Job::Background(_)) => "background",
            _ => "none",
        }
    }

    /// Analysis jobs are handed out only when nothing else waits, oldest first, and at most
    /// `background_max` at a time.
    #[test]
    fn background_jobs_come_last_and_few_at_a_time() {
        let mut q = Queues { background_max: 2, ..Default::default() };
        let background = || Job::Background(Box::new(|| Done::Toast(String::new())));
        for _ in 0..3 {
            q.background.push_back(background());
        }
        q.normal.push_back(Job::Thumb { id: 0, key: "a".into(), dim: THUMB_DIM });
        q.urgent.push_back(Job::Big { id: 0, key: "a".into() });
        assert_eq!([name(q.pop()), name(q.pop()), name(q.pop()), name(q.pop())], ["urgent", "normal", "background", "background"]);
        // two are running: the third waits, but the window's jobs still go out
        assert_eq!(name(q.pop()), "none");
        q.normal.push_back(Job::Thumb { id: 1, key: "b".into(), dim: THUMB_DIM });
        assert_eq!([name(q.pop()), name(q.pop())], ["normal", "none"]);
        q.background_running -= 1;
        assert_eq!([name(q.pop()), name(q.pop())], ["background", "none"]);
        // too many thumbnails waiting never drops analysis jobs
        q.background.push_back(background());
        for id in 0..40 {
            q.normal.push_back(Job::Thumb { id, key: "c".into(), dim: THUMB_DIM });
        }
        assert_eq!(q.forget_old_thumbs(10).len(), 34);
        assert_eq!(q.background.len(), 1);
    }
}

#[cfg(test)]
mod location_tests {
    use super::*;

    /// What another AlbumCraft saved before the library moved goes with it, and one still
    /// using the old place does not start a library there again.
    #[test]
    fn a_move_takes_along_what_others_saved() {
        let dir = std::env::temp_dir().join(format!("albumcraft-relocate-others-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let b = dir.join("b");
        std::fs::create_dir_all(&b).unwrap();
        let old = dir.join("library.json");
        Store::default().save_to(&old).unwrap();
        let Loaded::Store(mut window) = Store::load_from(&old) else { panic!() };
        let mut agent = crate::commands::Headless::open(old.clone()).unwrap();
        agent.store.albums.push(Album::new("Agent", vec![]));
        agent.save().unwrap();
        window.albums.push(Album::new("Window", vec![]));
        let new = b.join(LIBRARY_FILE);
        let bytes = window.snapshot_for(&new).unwrap();
        assert_eq!(relocate_between(&bytes, &window.base, &old, &new, Some(&b), |_| Ok(())), Ok(Relocated::Moved(new.clone())));
        // the agent's session, late
        agent.store.albums.push(Album::new("Late", vec![]));
        assert!(agent.save().is_err());
        assert!(!old.exists());
        // the window's next save, at the new place
        window.theme = "dark".into();
        window.save_to(&new).unwrap();
        let Loaded::Store(s) = Store::load_from(&new) else { panic!() };
        let mut names: Vec<&str> = s.albums.iter().map(|a| a.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!((names, s.theme.as_str()), (vec!["Agent", "Window"], "dark"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_library_moves_but_never_over_another() {
        let dir = std::env::temp_dir().join(format!("albumcraft-relocate-{}", std::process::id()));
        let (a, b) = (dir.join("a"), dir.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let loc = dir.join("location.json");
        let old = a.join("library.json");
        std::fs::write(&old, b"{}").unwrap();
        let new = b.join(LIBRARY_FILE);
        let remember = |f: Option<&Path>| write_location(&loc, f);
        assert_eq!(relocate_between(br#"{"x":1}"#, &Default::default(), &old, &new, Some(&b), remember), Ok(Relocated::Moved(new.clone())));
        assert!(!old.exists(), "the old file is removed");
        assert_eq!(std::fs::read(&new).unwrap(), br#"{"x":1}"#);
        // read back, not searched in the text: JSON doubles Windows' backslashes
        assert_eq!(read_location(&loc), Some(b.clone()));
        // a library there already is left alone
        std::fs::write(&old, b"{}").unwrap();
        let remember = |f: Option<&Path>| write_location(&loc, f);
        assert_eq!(relocate_between(b"{}", &Default::default(), &old, &new, Some(&b), remember), Ok(Relocated::Exists(new.clone())));
        assert_eq!(std::fs::read(&new).unwrap(), br#"{"x":1}"#);
        assert!(old.exists());
        // back to the default: the location file goes
        write_location(&loc, None).unwrap();
        assert!(!loc.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
