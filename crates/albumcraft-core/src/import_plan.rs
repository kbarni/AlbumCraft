//! Naming pictures while they are imported (issue #12, phase 3): the plan.
//!
//! An ordinary import (`import::copy_into`) keeps the camera's names and gives a taken name
//! " (2)". A **named import** gives every copy its name before anything is copied, shows it, and
//! copies exactly that: original names, a saved rename preset, a camera's numbering or a find and
//! replace, with the extension options of batch renaming. It is planned here, read-only, and
//! carried out by `import_tx`, which never picks another name: a name that turns out to be
//! taken stops the import.
//!
//! - **Captures, not files.** Each picture chosen brings its group from its folder on the card,
//!   as batch renaming finds it (`rename::group_rows`: the other pictures of the same name as
//!   stacks compare them, a raw file and its JPEG, a photo and its Live Photo clip, and both
//!   sidecar forms `photo.xmp` / `photo.jpg.xmp`). A group is copied whole or not at all. A
//!   Live Photo clip this build can't show holds its group back (`Reason::Unsupported`); other
//!   files of the same name (`.THM`, `.AAE`) are listed as left on the card.
//! - **Camera numbering** uses phase 2 as it is (`camera_numbers::captures`, `number`, `only`):
//!   each capture's camera is the profile given for it, else the one profile its EXIF points to
//!   (`suggest`, from every file of the group), else it is held back. The captures of one profile
//!   are numbered together across all the card's folders, in the order they were taken; the
//!   doubts of each profile must be confirmed (or a starting cycle given) before copying.
//! - **The destination** is reserved as a whole (`reserve`): every name a copy takes, compared
//!   as on a disk that ignores case, must be free in the destination folder (a file, a folder or
//!   anything else there), not given twice, not the name of a stack there (`photo.NEF` beside a
//!   new `photo.jpg`), without another picture's `photo.jpg.xmp`, and not a path the library
//!   keeps notes for. Nothing on the card ever frees a name. A conflict holds the group back.
//! - **Duplicates** follow the import's sampled check (`import::list`: same size, then the first
//!   and last 64 KB; never the whole library read): a capture the library has is left out
//!   unless asked, as is one an earlier import already copied (`import_tx::imported_sources`,
//!   whatever cycle it was given). A capture with only some of its files known is held back
//!   unless the user asks to copy it whole.
//! - **The fingerprint** (`Plan::fingerprint`, versioned) is a hash of the whole plan as JSON in a
//!   fixed order: the library, the folders and their identity, every file with its size, date,
//!   identity and camera facts, the rule, the profiles' settings and counters, the cycles, the
//!   duplicate policy, each group's outcome and each destination name. An approval names it; the
//!   import plans again just before copying (under the import lock) and refuses when it differs.
//!
//! Nothing here writes anything, makes the destination folder, or moves a counter.

use crate::camera_numbers::{self, Counter, Doubt, Facts, Profile};
use crate::rename::{self, Entry, Problem, Role, Rule, Snapshot, Status};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Changes when the plan's JSON (and so its fingerprint) changes meaning.
pub const PLAN_VERSION: u32 = 2;

/// How the copies are named.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// The names on the card (with the extension options).
    #[default]
    Keep,
    /// A saved rename preset (`Store.rename_presets`), find and replace or a camera.
    Preset,
    /// A camera profile's numbering: one profile for all, or each capture's own.
    Camera,
    /// Literal find and replace in the name without its extension.
    Replace,
}

/// What the user chose for the names.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(default)]
pub struct Naming {
    pub mode: Mode,
    /// `Mode::Preset`: the preset's name.
    pub preset: String,
    /// `Mode::Camera`: this profile for every capture; None: each capture's suggested one.
    pub profile: Option<u32>,
    pub find: String,
    pub replace: String,
    pub ignore_case: bool,
    pub lowercase_extension: bool,
    pub jpeg_to_jpg: bool,
}

/// Which camera numbers the captures, once the naming is resolved.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case", tag = "kind", content = "profile")]
pub enum Cameras {
    None,
    /// One profile for all.
    Fixed(u32),
    /// Each capture's own (`suggest`, or `Request::profile_of`).
    PerCapture,
}

/// The naming with its preset looked up: the rule and the camera.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct Resolved {
    pub rule: Rule,
    pub cameras: Cameras,
    /// The preset it came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub preset: Option<String>,
}

impl Naming {
    /// Look up the preset and check the profiles named exist. A preset or camera that is not
    /// there is an error the user can act on.
    pub fn resolve(&self, presets: &[rename::Preset], profiles: &[Profile]) -> Result<Resolved, String> {
        let ext = |mut r: Rule| {
            r.lowercase_extension |= self.lowercase_extension;
            r.jpeg_to_jpg |= self.jpeg_to_jpg;
            r
        };
        let profile_there = |id: u32| {
            if profiles.iter().any(|p| p.id == id) {
                Ok(())
            } else {
                Err(crate::msg!("import-name-no-camera", "The camera profile chosen for the names is not there any more: choose another one.").to_string())
            }
        };
        match self.mode {
            Mode::Keep => Ok(Resolved { rule: ext(Rule::default()), cameras: Cameras::None, preset: None }),
            Mode::Replace => Ok(Resolved {
                rule: ext(Rule { find: self.find.clone(), replace: self.replace.clone(), ignore_case: self.ignore_case, ..Default::default() }),
                cameras: Cameras::None,
                preset: None,
            }),
            Mode::Camera => match self.profile {
                Some(id) => {
                    profile_there(id)?;
                    Ok(Resolved { rule: ext(Rule { camera: Some(id), ..Default::default() }), cameras: Cameras::Fixed(id), preset: None })
                }
                None if profiles.is_empty() => Err(crate::msg!("import-name-no-cameras", "There is no camera profile yet: make one in Rename pictures… first.").into()),
                None => Ok(Resolved { rule: ext(Rule::default()), cameras: Cameras::PerCapture, preset: None }),
            },
            Mode::Preset => {
                let Some(p) = rename::find_preset(presets, &self.preset) else {
                    return Err(crate::msg!("import-name-no-preset", "There is no rename preset named {name}.", name = self.preset.clone()).into());
                };
                let cameras = match p.rule.camera {
                    Some(id) => {
                        profiles.iter().any(|q| q.id == id).then_some(()).ok_or_else(|| {
                            crate::msg!("import-name-preset-camera", "The preset {name} names a camera profile that is not there any more: change the preset.", name = p.name.clone()).to_string()
                        })?;
                        Cameras::Fixed(id)
                    }
                    None => Cameras::None,
                };
                Ok(Resolved { rule: ext(p.rule.clone()), cameras, preset: Some(p.name.clone()) })
            }
        }
    }
}

/// A named import asked for: what to copy, where, and how to name it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Request {
    /// The folder imported from (a card's DCIM, any folder); its subfolders too.
    pub source: String,
    /// The folder copied into: an existing one, or a new one in an existing folder.
    pub destination: String,
    /// Only these pictures (paths as the source lists them); None: all of them.
    pub files: Option<Vec<String>>,
    pub naming: Naming,
    /// Leave out captures the library already has, or an earlier import copied (default).
    pub skip_duplicates: bool,
    /// Copy whole a capture only some of whose files the library already has.
    pub import_partial: bool,
    /// Camera numbering: the profile of a capture (`Group::key`), over the suggested one.
    pub profile_of: BTreeMap<String, u32>,
    /// Camera numbering: the cycle a profile's captures start in, set by the user.
    pub start_cycles: BTreeMap<u32, u32>,
}

impl Default for Request {
    fn default() -> Self {
        Request {
            source: String::new(),
            destination: String::new(),
            files: None,
            naming: Naming::default(),
            skip_duplicates: true,
            import_partial: false,
            profile_of: BTreeMap::new(),
            start_cycles: BTreeMap::new(),
        }
    }
}

/// Why a capture is not copied.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case", tag = "reason", content = "detail")]
pub enum Reason {
    /// Within its group (an invalid name, a stack that would split, a shared sidecar, the camera's
    /// rules: no number, another camera, no date, files that disagree).
    Name(Problem),
    /// A file or folder of that name is in the destination (whatever the letter case).
    Taken,
    /// Two copies would get the same name.
    Twice,
    /// A stack of that name is in the destination (`photo.NEF` beside a new `photo.jpg`), or
    /// another capture gets it too, or a sidecar of that name is there.
    NameInUse,
    /// The library keeps notes for a picture of that name in the destination.
    NotesThere,
    /// No camera profile fits the capture without doubt (none, or two alike): choose one.
    NoProfile,
    /// The capture's profile is not there (any more).
    UnknownProfile,
    /// A file of the capture can't be read as this build reads files (a video without video
    /// support, a name that isn't text): the capture is not split.
    Unsupported(String),
    /// A file of the capture can't be read on the card.
    Unreadable(String),
    /// The library has the same pictures (same size and the same first and last 64 KB).
    InLibrary,
    /// An earlier import copied these pictures (`transaction`).
    Imported { transaction: String },
    /// The library has some of the capture's pictures, not all.
    PartlyInLibrary,
}

impl Reason {
    pub fn text(&self) -> String {
        match self {
            Reason::Name(p) => p.text(),
            Reason::Taken => crate::msg!("import-reason-taken", "A file of that name is in the folder already.").into(),
            Reason::Twice => crate::msg!("import-reason-twice", "Another picture would get the same name.").into(),
            Reason::NameInUse => crate::msg!("import-reason-in-use", "Pictures of that name are in the folder already, or another picture gets it too.").into(),
            Reason::NotesThere => crate::msg!("import-reason-notes", "The library keeps notes for a picture of that name there.").into(),
            Reason::NoProfile => crate::msg!("import-reason-no-profile", "No camera profile fits without doubt: choose one.").into(),
            Reason::UnknownProfile => crate::msg!("import-reason-unknown-profile", "Its camera profile is not there any more.").into(),
            Reason::Unsupported(name) => crate::msg!("import-reason-unsupported", "{name} can't be imported by this version, and the picture is not split from it.", name = name.clone()).into(),
            Reason::Unreadable(name) => crate::msg!("import-reason-unreadable", "{name} can't be read on the card.", name = name.clone()).into(),
            Reason::InLibrary => crate::msg!("import-reason-in-library", "The library has these pictures already.").into(),
            Reason::Imported { .. } => crate::msg!("import-reason-imported", "An earlier import copied these pictures.").into(),
            Reason::PartlyInLibrary => crate::msg!("import-reason-partly", "The library has some of these files, not all: copy the whole picture, or leave it.").into(),
        }
    }

    /// A conflict the user can't resolve by confirming (only by changing the plan, or skipping).
    pub fn is_conflict(&self) -> bool {
        !matches!(self, Reason::InLibrary | Reason::Imported { .. })
    }
}

/// One file of a capture.
#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub from: String,
    /// The copy's path; the same folder for every file of the plan.
    pub to: String,
    pub role: Role,
    pub len: u64,
    /// Last change on the card, nanoseconds since 1970.
    pub modified: i128,
    /// Which file it is (`rename::file_id`), as hex.
    #[serde(with = "hex_id")]
    pub id: u128,
    /// Its content as previewed: SHA-1 of its size and its first and last 64 KiB
    /// (`rename_tx::fingerprint`; a file up to 128 KiB, a sidecar, whole), as hex. Part of the
    /// plan's fingerprint, so a file replaced in place since the preview (same size, date and
    /// file number) makes the approval stale; the copy is checked against it again.
    #[serde(with = "hex_id")]
    pub sample: u128,
    /// When anything about it last changed, nanoseconds since 1970 (`import_tx::change_time`;
    /// 0: not known, on Windows). The sample leaves out the middle of a large file; a program that
    /// rewrites it there and puts its date back can't put this back.
    pub changed: i128,
    /// The camera facts read from it (camera numbering).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts: Option<Facts>,
}

mod hex_id {
    pub fn serialize<S: serde::Serializer>(n: &u128, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&format!("{n:x}"))
    }
}

/// How a capture compares with the library and earlier imports.
#[derive(Serialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Known {
    #[default]
    New,
    InLibrary,
    Partly,
    Imported,
}

/// One capture: the files of one name in one folder of the card.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Group {
    /// Its place in the plan.
    pub id: usize,
    /// The folder and the name as stacks compare it (`<folder>/<name>`): how a capture is named
    /// in a request (`Request::profile_of`).
    pub key: String,
    #[serde(skip)]
    pub folder: String,
    #[serde(skip)]
    pub stem: String,
    pub files: Vec<File>,
    /// Files of the same name that are not imported (`.THM`, `.AAE`…), left on the card.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub left: Vec<String>,
    /// Camera numbering: its profile, the suggested one, and its place in the count.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suggested: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<Counter>,
    pub known: Known,
    /// Why it is not copied; None: copied.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip: Option<Reason>,
}

impl Group {
    pub fn copied(&self) -> bool {
        self.skip.is_none()
    }
    /// The (folder, name) pair camera numbering keys its captures by.
    pub fn capture(&self) -> (String, String) {
        (self.folder.clone(), self.stem.clone())
    }
}

/// What a plan does to one camera profile's counter.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct ProfilePlan {
    pub id: u32,
    pub name: String,
    /// Its settings as planned (an approval is for these; its history is left out).
    pub prefix: String,
    pub make: String,
    pub model: String,
    pub serial: String,
    pub patterns: Vec<String>,
    pub cycle_digits: u32,
    pub first_cycle: u32,
    /// The counter now, and after the captures copied.
    pub before: Option<Counter>,
    pub after: Option<Counter>,
    pub start_cycle: u32,
    /// Set by the user (`Request::start_cycles`).
    pub start_given: bool,
    pub span: Option<((u32, u32), (u32, u32))>,
    pub doubts: Vec<Doubt>,
    /// Captures copied with it.
    pub captures: usize,
}

impl ProfilePlan {
    /// The doubts must be confirmed before copying (no cycle typed by the user).
    pub fn needs_confirmation(&self) -> bool {
        !self.doubts.is_empty() && !self.start_given && self.captures > 0
    }
}

/// How many captures and files a plan copies and leaves.
#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub captures: usize,
    pub files: usize,
    pub bytes: u64,
    pub skipped: usize,
    pub duplicates: usize,
    pub conflicts: usize,
}

/// A named import worked out, before anything is copied.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Plan {
    pub version: u32,
    /// The library file the import is recorded with.
    pub library: String,
    /// The source as asked and as resolved (links followed).
    pub source: String,
    pub source_real: String,
    /// The folder copied into: its parent resolved, and its name.
    pub destination: String,
    pub destination_exists: bool,
    /// The identity of the destination folder (or of its parent when it is to be made).
    #[serde(with = "hex_id")]
    pub destination_id: u128,
    pub naming: Resolved,
    pub skip_duplicates: bool,
    pub import_partial: bool,
    /// The source has more pictures than an import lists (`import::LIST_LIMIT`): nothing
    /// is copied by name until a smaller folder is chosen.
    pub truncated: bool,
    pub groups: Vec<Group>,
    pub profiles: Vec<ProfilePlan>,
    pub totals: Totals,
}

impl Plan {
    /// What an approval stands for: SHA-1 of the whole plan as JSON, in its fixed order, with the
    /// plan's version first.
    pub fn fingerprint(&self) -> String {
        use sha1::{Digest, Sha1};
        let bytes = serde_json::to_vec(self).unwrap_or_default();
        let mut h = Sha1::new();
        h.update(b"albumcraft-import-plan\0");
        h.update(PLAN_VERSION.to_le_bytes());
        h.update(&bytes);
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        format!("import-v{PLAN_VERSION}-{hex}")
    }

    /// The captures copied.
    pub fn copied(&self) -> impl Iterator<Item = &Group> {
        self.groups.iter().filter(|g| g.copied())
    }

    /// The profiles whose doubts must be confirmed.
    pub fn to_confirm(&self) -> Vec<u32> {
        self.profiles.iter().filter(|p| p.needs_confirmation()).map(|p| p.id).collect()
    }

    /// Captures held back for a conflict (not only left out as duplicates).
    pub fn conflicts(&self) -> usize {
        self.groups.iter().filter(|g| g.skip.as_ref().is_some_and(Reason::is_conflict)).count()
    }
}

/// What the plan reads from the library (taken on the window's thread, or by a command).
#[derive(Clone, Debug, Default)]
pub struct Library {
    /// The library file; None: nothing is saved, so nothing can be imported by name.
    pub file: Option<PathBuf>,
    pub presets: Vec<rename::Preset>,
    /// The profiles with the counters as committed imports left them (`import_tx::reconcile`).
    pub profiles: Vec<Profile>,
    /// Paths the library keeps notes for in the destination (`Store::claims_in`).
    pub claims: HashSet<String>,
    /// Every picture of the library, (path, size), for the duplicate check.
    pub pictures: std::sync::Arc<Vec<(String, u64)>>,
    /// The profiles as this process last read or wrote the library file, taken together with
    /// `profiles` (which may hold changes not saved yet): what an import compares the file with.
    pub saved: Option<crate::import_tx::Saved>,
}

impl Library {
    /// What `plan` needs from `store`, for an import into `destination`.
    pub fn of(store: &crate::library::Store, file: Option<PathBuf>, pictures: std::sync::Arc<Vec<(String, u64)>>, destination: &str) -> Library {
        let mut dirs = HashSet::new();
        dirs.insert(destination.to_string());
        if let Ok((_, dest)) = destination_of(destination) {
            dirs.insert(dest.to_string_lossy().into_owned());
        }
        let saved = file.as_deref().and_then(crate::import_tx::last_seen);
        // the counters as the imports committed so far leave them, saved or not
        let profiles = match &file {
            Some(f) => crate::import_tx::profiles_now(&store.camera_profiles, &store.imports, f),
            None => store.camera_profiles.clone(),
        };
        Library { file, presets: store.rename_presets.clone(), profiles, claims: store.claims_in(&dirs), pictures, saved }
    }
}

/// The reading a plan needs, apart so tests and the window can give their own.
pub struct Reader<'a> {
    /// The camera facts of these files (`camera_numbers::facts`).
    pub facts: &'a (dyn Fn(&[String]) -> HashMap<String, Facts> + Sync),
    /// Called as the plan goes: (what, done, total).
    pub progress: &'a (dyn Fn(Phase, usize, usize) + Sync),
    pub stop: &'a std::sync::atomic::AtomicBool,
}

/// What a plan (or an import) is doing.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Listing,
    Reading,
    Planning,
    Checking,
    Copying,
    Committing,
}

/// The camera facts of files, read on all cores (`camera_numbers::facts`).
pub fn read_facts(keys: &[String]) -> HashMap<String, Facts> {
    use rayon::prelude::*;
    keys.par_iter().map(|k| (k.clone(), camera_numbers::facts(k))).collect()
}

/// The destination asked for, with its parent resolved: (parent, destination). The parent
/// must be an existing folder; the destination an existing folder (not a link) or free.
pub fn destination_of(dest: &str) -> Result<(PathBuf, PathBuf), String> {
    let d = Path::new(dest);
    let bad = || crate::msg!("import-dest-bad", "The destination must be a full folder path in an existing folder.").to_string();
    if !d.is_absolute() {
        return Err(bad());
    }
    let name = d.file_name().ok_or_else(bad)?;
    if name.to_str().is_none() {
        return Err(crate::msg!("import-dest-name", "The destination folder's name can't be read as text: choose another one.").into());
    }
    let parent = d.parent().filter(|p| !p.as_os_str().is_empty()).ok_or_else(bad)?;
    let parent = std::fs::canonicalize(parent).map_err(|e| crate::msg!("import-dest-parent", "{folder} can't be used: {error}", folder = parent.display().to_string(), error = e.to_string()).to_string())?;
    if !parent.is_dir() {
        return Err(bad());
    }
    Ok((parent.clone(), parent.join(name)))
}

/// The destination's listing: (exists, entries, identity). A folder that is not there yet is
/// empty, with its parent's identity; any other error stops the plan (never taken for empty).
pub fn destination_listing(dest: &Path, parent: &Path) -> Result<(bool, Vec<Entry>, u128), String> {
    let cant = |e: std::io::Error| crate::msg!("import-dest-unreadable", "The folder {folder} can't be read: {error}", folder = dest.display().to_string(), error = e.to_string()).to_string();
    match std::fs::symlink_metadata(dest) {
        Ok(m) if m.is_dir() => {
            let mut list = vec![];
            for e in std::fs::read_dir(dest).map_err(cant)? {
                let e = e.map_err(cant)?;
                let m = e.metadata().map_err(cant)?;
                list.push(Entry { name: e.file_name().to_string_lossy().into_owned(), is_file: m.is_file(), len: m.len(), modified: rename::nanos(m.modified()), id: rename::file_id(&m) });
            }
            list.sort_by(|a, b| a.name.cmp(&b.name));
            Ok((true, list, rename::file_id(&m)))
        }
        Ok(_) => Err(crate::msg!("import-dest-not-folder", "{folder} is not a folder.", folder = dest.display().to_string()).into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let m = std::fs::metadata(parent).map_err(cant)?;
            Ok((false, vec![], rename::file_id(&m)))
        }
        Err(e) => Err(cant(e)),
    }
}

/// The source must not hold the destination, nor the destination the source: nothing is ever
/// written into the card's folders, and a copy is never listed again as a picture to import.
fn check_overlap(source: &Path, dest: &Path) -> Result<(), String> {
    if dest.starts_with(source) || source.starts_with(dest) {
        return Err(crate::msg!("import-dest-overlap", "The destination can't be inside the folder imported from, or hold it.").into());
    }
    Ok(())
}

fn stopped(r: &Reader) -> Result<(), String> {
    if r.stop.load(std::sync::atomic::Ordering::Relaxed) { Err(crate::library::STOPPED.into()) } else { Ok(()) }
}

/// Plan a named import. Reads the source (names, sizes, the sampled duplicate check, camera
/// facts) and the destination's listing; writes nothing.
pub fn plan(req: &Request, lib: &Library, read: &Reader) -> Result<Plan, String> {
    plan_reading(req, lib, read, Samples::Cached)
}

/// How a plan reads the content samples of the card's files.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Samples {
    /// A preview: a sample read before for a file of the same path, size, date and number is
    /// used again (the plan is made again at each change of the choices).
    Cached,
    /// The plan an import checks its approval against: every sample read now (a file replaced
    /// in place keeps its size, date and number).
    Fresh,
}

/// A file as a sample is read for it: (path, size, date, number).
type SampleKey = (String, u64, i128, u128);

/// A content sample and the file's change time just before it was read (`File::changed`).
type Sampled = (u128, i128);

/// Samples read for previews, by file.
fn sample_cache() -> &'static std::sync::Mutex<HashMap<SampleKey, Sampled>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<HashMap<SampleKey, Sampled>>> = std::sync::OnceLock::new();
    CACHE.get_or_init(Default::default)
}

/// The content samples of these files (path, size, date, number) and their change times; a
/// sample of 0 for a file that can't be read (its capture is then held back).
fn read_samples(files: &[SampleKey], how: Samples) -> HashMap<String, Sampled> {
    use rayon::prelude::*;
    let cache = sample_cache();
    let known: HashMap<&str, Sampled> = if how == Samples::Cached {
        let c = cache.lock().unwrap_or_else(|e| e.into_inner());
        files.iter().filter_map(|f| c.get(f).map(|s| (f.0.as_str(), *s))).collect()
    } else {
        HashMap::new()
    };
    let read: Vec<(&SampleKey, Sampled)> = files
        .par_iter()
        .map(|f| {
            let changed = std::fs::symlink_metadata(&f.0).map_or(0, |m| crate::import_tx::change_time(&m));
            match known.get(f.0.as_str()) {
                Some(s) if s.1 == changed => (f, *s),
                _ => (f, (crate::rename_tx::fingerprint(Path::new(&f.0), f.1).unwrap_or(0), changed)),
            }
        })
        .collect();
    let mut c = cache.lock().unwrap_or_else(|e| e.into_inner());
    if c.len() > 400_000 {
        c.clear();
    }
    let mut out = HashMap::with_capacity(read.len());
    for (f, s) in read {
        if s.0 != 0 && known.get(f.0.as_str()) != Some(&s) {
            c.insert(f.clone(), s);
        }
        out.insert(f.0.clone(), s);
    }
    out
}

pub(crate) fn plan_reading(req: &Request, lib: &Library, read: &Reader, how: Samples) -> Result<Plan, String> {
    let library = lib.file.as_ref().ok_or_else(|| crate::msg!("import-name-no-library", "Naming while importing needs a library that is saved.").to_string())?;
    let naming = req.naming.resolve(&lib.presets, &lib.profiles)?;
    let source = Path::new(&req.source);
    if !source.is_absolute() {
        return Err(crate::msg!("import-source-bad", "The source must be a full folder path.").into());
    }
    let source_real = std::fs::canonicalize(source).map_err(|e| crate::msg!("import-source-unreadable", "{folder} can't be read: {error}", folder = req.source.clone(), error = e.to_string()).to_string())?;
    if !source_real.is_dir() {
        return Err(crate::msg!("import-source-not-folder", "{folder} is not a folder.", folder = req.source.clone()).into());
    }
    let (parent, dest) = destination_of(&req.destination)?;
    check_overlap(&source_real, &dest)?;
    // a destination given through a link into the card: resolved, it must not overlap either
    if let Ok(real) = std::fs::canonicalize(&dest) {
        check_overlap(&source_real, &real)?;
    }
    let (dest_exists, dest_list, dest_id) = destination_listing(&dest, &parent)?;

    // the pictures of the source, with the sampled duplicate check against the library
    (read.progress)(Phase::Listing, 0, 0);
    let (found, truncated) = crate::import::list(source, lib.pictures.as_slice());
    stopped(read)?;
    let in_library: HashMap<&str, bool> = found.iter().map(|c| (c.path.as_str(), c.duplicate)).collect();
    let chosen: Vec<String> = match &req.files {
        None => found.iter().map(|c| c.path.clone()).collect(),
        Some(list) => {
            let unknown: Vec<&String> = list.iter().filter(|f| !in_library.contains_key(f.as_str())).take(5).collect();
            if !unknown.is_empty() {
                let names: Vec<String> = unknown.iter().map(|f| f.to_string()).collect();
                return Err(crate::msg!("import-files-unknown", "Not pictures of the source: {files}", files = names.join(", ")).into());
            }
            let mut seen = HashSet::new();
            list.iter().filter(|f| seen.insert(f.as_str())).cloned().collect()
        }
    };

    // the card's folders as they are now: every group whole
    let snap = rename::snapshot(&rename::dirs_of(&chosen));
    let groups0 = rename::group_rows(&chosen, &Rule::default(), &snap, &mut |_, stem| Ok(stem.to_string()));
    // the groups by their number in `group_rows`, in a fixed order: by folder, then name
    let mut keys: Vec<(String, String, usize)> = vec![];
    let mut seen_group: HashSet<usize> = HashSet::new();
    for r in &groups0 {
        if seen_group.insert(r.group)
            && let Some((d, n)) = rename::dir_and_name(&r.from)
        {
            keys.push((d, crate::stacks::name_key(rename::split_name(&n).0), r.group));
        }
    }
    keys.sort();
    // each capture's pictures, and each file's size, indexed once (not looked for per capture)
    let mut pictures: HashMap<usize, Vec<String>> = HashMap::new();
    let mut size_of: HashMap<&str, u64> = HashMap::new();
    for r in &groups0 {
        size_of.insert(r.from.as_str(), r.len);
        if r.role != Role::Sidecar {
            pictures.entry(r.group).or_default().push(r.from.clone());
        }
    }
    let pictures_of = |g: usize| -> Vec<String> { pictures.get(&g).cloned().unwrap_or_default() };

    // duplicates, by capture: all its pictures known, some, none; and earlier imports
    let earlier = crate::import_tx::imported_sources(library);
    let earlier_sizes: HashSet<u64> = earlier.keys().map(|k| k.0).collect();
    let mut known: HashMap<usize, (Known, Option<String>)> = HashMap::new();
    for (_, _, g) in &keys {
        let pics = pictures_of(*g);
        let dup = pics.iter().filter(|p| in_library.get(p.as_str()).copied().unwrap_or(false)).count();
        let imported = earlier_import(&pics, &size_of, &earlier, &earlier_sizes);
        let k = match (imported, dup) {
            (Some(tx), _) => (Known::Imported, Some(tx)),
            (None, 0) => (Known::New, None),
            (None, d) if d == pics.len() => (Known::InLibrary, None),
            _ => (Known::Partly, None),
        };
        known.insert(*g, k);
    }
    let left_out = |g: usize| -> Option<Reason> {
        match known.get(&g) {
            Some((Known::Imported, tx)) if req.skip_duplicates => Some(Reason::Imported { transaction: tx.clone().unwrap_or_default() }),
            Some((Known::InLibrary, _)) if req.skip_duplicates => Some(Reason::InLibrary),
            Some((Known::Partly, _)) if !req.import_partial => Some(Reason::PartlyInLibrary),
            _ => None,
        }
    };

    // camera numbering: each capture's profile, then each profile's captures numbered together
    let mut facts: HashMap<String, Facts> = HashMap::new();
    let mut profile_of_group: HashMap<usize, Result<u32, Reason>> = HashMap::new();
    let mut suggested: HashMap<usize, Option<u32>> = HashMap::new();
    let mut numbering: HashMap<(String, String), Result<String, Problem>> = HashMap::new();
    let mut places: HashMap<(String, String), Counter> = HashMap::new();
    let mut numbered_by: BTreeMap<u32, camera_numbers::Numbered> = BTreeMap::new();
    if naming.cameras != Cameras::None {
        let all: Vec<String> = keys.iter().filter(|(_, _, g)| left_out(*g).is_none()).flat_map(|(_, _, g)| pictures_of(*g)).collect();
        (read.progress)(Phase::Reading, 0, all.len());
        facts = (read.facts)(&all);
        stopped(read)?;
        let mut by_profile: BTreeMap<u32, Vec<String>> = BTreeMap::new();
        for (d, s, g) in &keys {
            if left_out(*g).is_some() {
                continue;
            }
            let pics = pictures_of(*g);
            let f: Vec<Facts> = pics.iter().filter_map(|p| facts.get(p).cloned()).collect();
            let sug = camera_numbers::suggest(&lib.profiles, &f);
            suggested.insert(*g, sug);
            let chosen = match (&naming.cameras, req.profile_of.get(&format!("{d}/{s}"))) {
                (_, Some(&id)) => Some(id),
                (Cameras::Fixed(id), None) => Some(*id),
                (_, None) => sug,
            };
            let r = match chosen {
                Some(id) if lib.profiles.iter().any(|p| p.id == id) => Ok(id),
                Some(_) => Err(Reason::UnknownProfile),
                None => Err(Reason::NoProfile),
            };
            if let Ok(id) = r {
                by_profile.entry(id).or_default().extend(pics);
            }
            profile_of_group.insert(*g, r);
        }
        for (id, members) in &by_profile {
            let Some(profile) = lib.profiles.iter().find(|p| p.id == *id) else { continue };
            let (caps, refused) = camera_numbers::captures(profile, members, &facts);
            let numbered = camera_numbers::number(profile, &caps, req.start_cycles.get(id).copied());
            for (g, p) in refused {
                numbering.insert(g, Err(p));
            }
            for c in &caps {
                let r = match (numbered.cycles.get(&c.group), numbered.places.get(&c.group)) {
                    (Some(&cycle), Some(place)) => {
                        places.insert(c.group.clone(), *place);
                        profile.name_of(cycle, c.frame).map_err(Problem::Invalid)
                    }
                    _ => Err(Problem::NoDate),
                };
                numbering.insert(c.group.clone(), r);
            }
            numbered_by.insert(*id, numbered);
        }
    }
    (read.progress)(Phase::Planning, 0, keys.len());

    // the names: the rule (find and replace, extensions) or the camera's, per capture
    let rows = rename::group_rows(&chosen, &naming.rule, &snap, &mut |dir, stem| {
        let group = (dir.to_string(), crate::stacks::name_key(stem));
        match &naming.cameras {
            Cameras::None => Ok(rename::replace_all(stem, &naming.rule.find, &naming.rule.replace, naming.rule.ignore_case)),
            // a capture without a camera keeps its rows; held back below with the reason
            _ => numbering.get(&group).cloned().unwrap_or(Ok(stem.to_string())),
        }
    });
    // what each file to copy holds now (see `File::sample`)
    let to_sample: Vec<SampleKey> = rows.iter().filter(|r| left_out(r.group).is_none() && !r.from.is_empty()).map(|r| (r.from.clone(), r.len, r.modified, r.id)).collect();
    (read.progress)(Phase::Checking, 0, to_sample.len());
    let samples = read_samples(&to_sample, how);
    stopped(read)?;
    let stems = stems_of(&snap);
    let unsupported = unsupported_companions(&stems, &keys);
    let mut groups: Vec<Group> = vec![];
    let by_group: HashMap<usize, Vec<&rename::Row>> = rows.iter().fold(HashMap::new(), |mut m, r| {
        m.entry(r.group).or_default().push(r);
        m
    });
    for (dir, stem, g0) in &keys {
        // group_rows numbers groups the same way both times: by the first chosen key of each
        let Some(rs) = by_group.get(g0) else { continue };
        let mut files: Vec<File> = rs
            .iter()
            .map(|r| {
                let to_name = if matches!(r.status, Status::Skipped(_)) { r.from_name() } else { r.to_name() };
                let (sample, changed) = samples.get(&r.from).copied().unwrap_or((0, 0));
                File {
                    from: r.from.clone(),
                    to: dest.join(&to_name).to_string_lossy().into_owned(),
                    role: r.role,
                    len: r.len,
                    modified: r.modified,
                    id: r.id,
                    sample,
                    changed,
                    facts: facts.get(&r.from).cloned(),
                }
            })
            .collect();
        files.sort_by(|a, b| (a.role as u8, &a.from).cmp(&(b.role as u8, &b.from)));
        let key = format!("{dir}/{stem}");
        let capture = (dir.clone(), stem.clone());
        let problem = rs.iter().find_map(|r| match &r.status {
            Status::Skipped(p) if *p != Problem::Group => Some(p.clone()),
            _ => None,
        });
        let profile = profile_of_group.get(g0).and_then(|r| r.as_ref().ok().copied());
        let skip = left_out(*g0)
            .or_else(|| unsupported.get(&capture).map(|n| Reason::Unsupported(n.clone())))
            .or_else(|| files.iter().find(|f| f.from.contains('\u{FFFD}')).map(|f| Reason::Unsupported(crate::files::name_of(&f.from))))
            .or_else(|| files.iter().find(|f| f.sample == 0).map(|f| Reason::Unreadable(crate::files::name_of(&f.from))))
            .or_else(|| profile_of_group.get(g0).and_then(|r| r.as_ref().err().cloned()))
            .or_else(|| problem.map(Reason::Name));
        groups.push(Group {
            id: groups.len(),
            key,
            folder: dir.clone(),
            stem: stem.clone(),
            files,
            left: left_on_card(&stems, dir, stem),
            profile,
            suggested: suggested.get(g0).copied().flatten(),
            place: places.get(&capture).copied().filter(|_| profile.is_some()),
            known: known.get(g0).map(|k| k.0.clone()).unwrap_or_default(),
            skip,
        });
    }
    stopped(read)?;
    (read.progress)(Phase::Checking, 0, groups.len());
    reserve(&mut groups, &dest_list, &lib.claims);

    // each profile's counter as the captures copied would leave it (`Numbered::only`)
    let mut profiles = vec![];
    for (id, numbered) in &numbered_by {
        let Some(p) = lib.profiles.iter().find(|p| p.id == *id) else { continue };
        let copied: HashSet<(String, String)> = groups.iter().filter(|g| g.copied() && g.profile == Some(*id)).map(Group::capture).collect();
        let only = numbered.only(&copied);
        profiles.push(ProfilePlan {
            id: p.id,
            name: p.name.clone(),
            prefix: p.prefix.clone(),
            make: p.make.clone(),
            model: p.model.clone(),
            serial: p.serial.clone(),
            patterns: p.patterns.clone(),
            cycle_digits: p.cycle_digits,
            first_cycle: p.first_cycle,
            before: p.counter,
            after: only.after,
            start_cycle: numbered.start_cycle,
            start_given: req.start_cycles.contains_key(id),
            span: only.span,
            doubts: numbered.doubts.clone(),
            captures: copied.len(),
        });
    }
    let mut totals = Totals::default();
    for g in &groups {
        match &g.skip {
            None => {
                totals.captures += 1;
                totals.files += g.files.len();
                totals.bytes += g.files.iter().map(|f| f.len).sum::<u64>();
            }
            Some(r) => {
                totals.skipped += 1;
                if r.is_conflict() {
                    totals.conflicts += 1;
                } else {
                    totals.duplicates += 1;
                }
            }
        }
    }
    Ok(Plan {
        version: PLAN_VERSION,
        library: library.to_string_lossy().into_owned(),
        source: req.source.clone(),
        source_real: source_real.to_string_lossy().into_owned(),
        destination: dest.to_string_lossy().into_owned(),
        destination_exists: dest_exists,
        destination_id: dest_id,
        naming,
        skip_duplicates: req.skip_duplicates,
        import_partial: req.import_partial,
        truncated,
        groups,
        profiles,
        totals,
    })
}

/// The transaction that already imported all of these pictures (same size and the same first
/// and last 64 KB as a source it recorded), if any. Only files of a size an earlier import
/// copied are read.
fn earlier_import(pics: &[String], size_of: &HashMap<&str, u64>, earlier: &HashMap<(u64, u128), String>, sizes: &HashSet<u64>) -> Option<String> {
    if pics.is_empty() || earlier.is_empty() {
        return None;
    }
    let mut tx = None;
    for p in pics {
        let len = *size_of.get(p.as_str())?;
        if !sizes.contains(&len) {
            return None;
        }
        let sum = crate::rename_tx::fingerprint(Path::new(p), len)?;
        let t = earlier.get(&(len, sum))?;
        tx.get_or_insert_with(|| t.clone());
    }
    tx
}

/// The card's files by folder and name as stacks compare it, made once: looking at a capture's
/// neighbours then costs its own files, not its folder's (a card folder holds thousands).
type Stems<'a> = HashMap<(&'a str, String), Vec<&'a Entry>>;

fn stems_of(snap: &Snapshot) -> Stems<'_> {
    let mut out: Stems = HashMap::new();
    for (dir, list) in &snap.dirs {
        for e in list {
            out.entry((dir.as_str(), crate::stacks::name_key(rename::split_name(&e.name).0))).or_default().push(e);
        }
    }
    out
}

fn neighbours<'a>(stems: &'a Stems<'a>, dir: &'a str, stem: &str) -> &'a [&'a Entry] {
    stems.get(&(dir, stem.to_string())).map(Vec::as_slice).unwrap_or_default()
}

/// Captures with a file of the same name this build can't import: a video when it can't show
/// videos. Holding them back keeps a Live Photo whole.
fn unsupported_companions(stems: &Stems, keys: &[(String, String, usize)]) -> HashMap<(String, String), String> {
    let mut out = HashMap::new();
    for (dir, stem, _) in keys {
        for e in neighbours(stems, dir, stem) {
            let ext = rename::split_name(&e.name).1.map(str::to_ascii_lowercase).unwrap_or_default();
            if e.is_file && crate::video::VIDEO_EXTENSIONS.contains(&ext.as_str()) && !crate::video::is_video_extension(&ext) {
                out.entry((dir.clone(), stem.clone())).or_insert_with(|| e.name.clone());
            }
        }
    }
    out
}

/// Files of the capture's name that are neither pictures nor sidecars: they stay on the card.
fn left_on_card(stems: &Stems, dir: &str, stem: &str) -> Vec<String> {
    let mut out: Vec<String> = neighbours(stems, dir, stem)
        .iter()
        .filter(|e| {
            let ext = rename::split_name(&e.name).1;
            !rename::is_picture(ext) && !rename::is_xmp(ext) && !(e.is_file && ext.is_some_and(|x| crate::video::VIDEO_EXTENSIONS.contains(&x.to_ascii_lowercase().as_str())))
        })
        .map(|e| e.name.clone())
        .collect();
    out.sort();
    out
}

/// The names one capture's copies take in the destination, to find a file there that stands in
/// their way: `reserve`'s rules, for one capture and names that appeared since the plan.
pub(crate) struct Taken {
    /// The copies' names and their pictures' `<name>.xmp`, folded.
    names: HashSet<String>,
    /// The pictures' names without the extension, as stacks compare them.
    stems: HashSet<String>,
    /// The same as written, and the pictures' names.
    written: std::collections::BTreeSet<String>,
    pictures: Vec<String>,
}

impl Taken {
    /// Of the copies' names, each with whether it is a sidecar.
    pub fn of(files: impl Iterator<Item = (String, bool)>) -> Taken {
        let mut t = Taken { names: HashSet::new(), stems: HashSet::new(), written: Default::default(), pictures: vec![] };
        for (name, sidecar) in files {
            t.names.insert(rename::fold(&name));
            if !sidecar {
                let stem = rename::split_name(&name).0;
                t.stems.insert(crate::stacks::name_key(stem));
                t.written.insert(stem.to_string());
                t.names.insert(rename::fold(&format!("{name}.xmp")));
                t.pictures.push(name);
            }
        }
        t
    }

    /// A file called `name` is one of the names, would be in the capture's stack, or would be
    /// read as its sidecar.
    pub fn by(&self, name: &str) -> bool {
        self.names.contains(&rename::fold(name)) || self.stems.contains(&crate::stacks::name_key(rename::split_name(name).0))
    }

    /// The likely names of such a file, to ask for one by one: every ending the library knows
    /// and `.xmp`, the names as written, in lower and in upper case.
    pub fn likely(&self) -> std::collections::BTreeSet<String> {
        let spellings = |s: &str| [s.to_string(), s.to_lowercase(), s.to_uppercase()];
        let endings = || crate::library::EXTENSIONS.iter().chain(&crate::raw::RAW_EXTENSIONS).chain(&crate::video::VIDEO_EXTENSIONS).chain(&crate::heif::HEIC_EXTENSIONS).chain(&crate::heif::AVIF_EXTENSIONS).chain(&["xmp"]);
        let mut out = std::collections::BTreeSet::new();
        for stem in self.written.iter().flat_map(|s| spellings(s)) {
            for e in endings() {
                out.insert(format!("{stem}.{e}"));
                out.insert(format!("{stem}.{}", e.to_uppercase()));
            }
        }
        for name in self.pictures.iter().flat_map(|n| spellings(n)) {
            out.insert(format!("{name}.xmp"));
            out.insert(format!("{name}.XMP"));
        }
        out
    }
}

/// Check every name the copies take against the destination and each other, holding back
/// the captures that conflict (all their files: a capture is copied whole).
pub fn reserve(groups: &mut [Group], dest: &[Entry], claims: &HashSet<String>) {
    let fold = rename::fold;
    let names: HashSet<String> = dest.iter().map(|e| fold(&e.name)).collect();
    let stems: HashSet<String> = dest.iter().map(|e| crate::stacks::name_key(rename::split_name(&e.name).0)).collect();
    let name_of = |p: &str| crate::files::name_of(p);
    // the paths in the destination the library keeps notes for, by name: the folder's path may
    // be spelled another way there (a link in it, `/var` and `/private/var` on macOS)
    let claims: HashSet<String> = claims.iter().map(|c| fold(&name_of(c))).collect();
    // every name given, and every capture's new name (as stacks compare it), counted over all
    let mut given: HashMap<String, usize> = HashMap::new();
    let mut stems_given: HashMap<String, HashSet<usize>> = HashMap::new();
    for g in groups.iter().filter(|g| g.copied()) {
        for f in &g.files {
            *given.entry(fold(&name_of(&f.to))).or_default() += 1;
            if f.role != Role::Sidecar {
                stems_given.entry(crate::stacks::name_key(rename::split_name(&name_of(&f.to)).0)).or_default().insert(g.id);
            }
        }
    }
    for g in groups.iter_mut().filter(|g| g.copied()) {
        let mut why = None;
        for f in &g.files {
            let name = name_of(&f.to);
            if let Err(e) = rename::check_new_name(&name) {
                why = Some(Reason::Name(Problem::Invalid(e)));
            } else if names.contains(&fold(&name)) {
                why = Some(Reason::Taken);
            } else if given.get(&fold(&name)).copied().unwrap_or(0) > 1 {
                why = Some(Reason::Twice);
            } else if f.role != Role::Sidecar {
                let stem = crate::stacks::name_key(rename::split_name(&name).0);
                if stems.contains(&stem) || stems_given.get(&stem).is_some_and(|s| s.len() > 1) || names.contains(&fold(&format!("{name}.xmp"))) {
                    why = Some(Reason::NameInUse);
                } else if claims.contains(&fold(&name)) {
                    why = Some(Reason::NotesThere);
                }
            }
            if why.is_some() {
                break;
            }
        }
        if why.is_some() {
            g.skip = why;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    pub(crate) fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("albumcraft-import-plan-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn reader_plan(req: &Request, lib: &Library) -> Result<Plan, String> {
        let stop = AtomicBool::new(false);
        plan(req, lib, &Reader { facts: &read_facts, progress: &|_, _, _| {}, stop: &stop })
    }

    fn library(dir: &Path, profiles: Vec<Profile>) -> Library {
        Library { file: Some(dir.join("library.json")), profiles, ..Default::default() }
    }

    fn dzz(counter: Option<Counter>) -> Profile {
        Profile {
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

    fn names(p: &Plan) -> Vec<(String, String)> {
        p.groups.iter().flat_map(|g| g.files.iter().map(move |f| (crate::files::name_of(&f.from), if g.copied() { crate::files::name_of(&f.to) } else { "-".into() }))).collect()
    }

    /// The brief's example: DZZ30, cycle 1 at frame 9997, three pictures in capture order give
    /// DZZ3019998.jpg, DZZ3019999.jpg and DZZ3020001.jpg (the counter going round), whatever
    /// the order of the folders on the card.
    #[test]
    fn camera_numbering_goes_round_across_folders() {
        let d = temp("rollover");
        let card = d.join("card");
        std::fs::create_dir_all(card.join("101ND850")).unwrap();
        std::fs::create_dir_all(card.join("100ND850")).unwrap();
        camera_numbers::write_test_jpeg(&card.join("101ND850/DSC_0001.JPG"), "Z 8", "", "2024:05:01 10:00:02");
        camera_numbers::write_test_jpeg(&card.join("100ND850/DSC_9999.JPG"), "Z 8", "", "2024:05:01 10:00:01");
        camera_numbers::write_test_jpeg(&card.join("100ND850/DSC_9998.JPG"), "Z 8", "", "2024:05:01 10:00:00");
        let lib = library(&d, vec![dzz(Some(Counter { cycle: 1, frame: 9997, taken: Some(0) }))]);
        let req = Request {
            source: card.to_string_lossy().into(),
            destination: d.join("out").to_string_lossy().into(),
            naming: Naming { mode: Mode::Camera, profile: Some(7), lowercase_extension: true, ..Default::default() },
            ..Default::default()
        };
        let p = reader_plan(&req, &lib).unwrap();
        let mut got = names(&p);
        got.sort();
        assert_eq!(
            got,
            vec![("DSC_0001.JPG".into(), "DZZ3020001.jpg".into()), ("DSC_9998.JPG".into(), "DZZ3019998.jpg".into()), ("DSC_9999.JPG".into(), "DZZ3019999.jpg".into())]
        );
        let pp = &p.profiles[0];
        assert_eq!(pp.after.map(|c| (c.cycle, c.frame)), Some((2, 1)));
        assert!(pp.doubts.is_empty(), "{:?}", pp.doubts);
        assert!(!p.destination_exists && !d.join("out").exists(), "planning makes nothing");
        // the same plan twice: the same fingerprint; anything changed: another one
        assert_eq!(p.fingerprint(), reader_plan(&req, &lib).unwrap().fingerprint());
        let other = library(&d, vec![dzz(Some(Counter { cycle: 1, frame: 9996, taken: Some(0) }))]);
        assert_ne!(p.fingerprint(), reader_plan(&req, &other).unwrap().fingerprint());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Choosing one file brings its whole capture: the raw file, both sidecar forms in any
    /// case; the stem changes for all of them, the extension per the rule.
    #[test]
    fn a_capture_is_copied_whole() {
        let d = temp("whole");
        let card = d.join("card");
        std::fs::create_dir_all(&card).unwrap();
        for (n, b) in [("IMG_1.JPG", "jpeg"), ("IMG_1.CR2", "raw"), ("IMG_1.XMP", "x"), ("IMG_1.JPG.xmp", "y"), ("IMG_2.jpg", "other")] {
            std::fs::write(card.join(n), b).unwrap();
        }
        let lib = library(&d, vec![]);
        let req = Request {
            source: card.to_string_lossy().into(),
            destination: d.join("out").to_string_lossy().into(),
            files: Some(vec![card.join("IMG_1.JPG").to_string_lossy().into()]),
            naming: Naming { mode: Mode::Replace, find: "IMG".into(), replace: "Trip".into(), lowercase_extension: true, ..Default::default() },
            ..Default::default()
        };
        let p = reader_plan(&req, &lib).unwrap();
        assert_eq!(p.groups.len(), 1);
        let mut got = names(&p);
        got.sort();
        assert_eq!(
            got,
            vec![
                ("IMG_1.CR2".into(), "Trip_1.cr2".into()),
                ("IMG_1.JPG".into(), "Trip_1.jpg".into()),
                ("IMG_1.JPG.xmp".into(), "Trip_1.jpg.xmp".into()),
                // a sidecar keeps its own extension, as batch renaming leaves it
                ("IMG_1.XMP".into(), "Trip_1.XMP".into()),
            ],
            "{:?}",
            p.groups[0].skip
        );
        assert!(p.groups[0].left.is_empty());
        // a file of the name that is not imported (`.THM`) is left on the card, and its
        // `IMG_1.XMP` may be its own: the capture is held back, not guessed at
        std::fs::write(card.join("IMG_1.THM"), "t").unwrap();
        let p = reader_plan(&req, &lib).unwrap();
        assert_eq!(p.groups[0].left, vec!["IMG_1.THM".to_string()]);
        assert_eq!(p.groups[0].skip, Some(Reason::Name(Problem::SharedSidecar)));
        assert_eq!(p.totals.captures, 0);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Conflicts in the destination hold the whole capture back: a file of the name (other
    /// case), a stack of the name, a name given twice, a path the library keeps notes for.
    #[test]
    fn destination_names_are_reserved() {
        let d = temp("reserve");
        let card = d.join("card");
        std::fs::create_dir_all(card.join("a")).unwrap();
        std::fs::create_dir_all(card.join("b")).unwrap();
        let out = d.join("out");
        std::fs::create_dir_all(&out).unwrap();
        for n in ["a/P1.jpg", "b/P1.jpg", "a/P2.jpg", "a/P3.jpg", "a/P4.jpg", "a/P5.jpg"] {
            std::fs::write(card.join(n), n).unwrap();
        }
        std::fs::write(out.join("p2.JPG"), "there").unwrap();
        std::fs::write(out.join("P3.NEF"), "stack").unwrap();
        std::fs::create_dir_all(out.join("P5.jpg")).unwrap();
        let mut lib = library(&d, vec![]);
        lib.claims.insert(out.join("P4.jpg").to_string_lossy().into());
        let req = Request { source: card.to_string_lossy().into(), destination: out.to_string_lossy().into(), ..Default::default() };
        let p = reader_plan(&req, &lib).unwrap();
        // "name<folder" of each capture's key, whatever the separator
        let short = |k: &str| {
            let p = Path::new(k);
            let name = |p: Option<&Path>| p.and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            format!("{}<{}", name(Some(p)), name(p.parent()))
        };
        let why: BTreeMap<String, Option<Reason>> = p.groups.iter().map(|g| (short(&g.key), g.skip.clone())).collect();
        assert_eq!(why.get("p1<a"), Some(&Some(Reason::Twice)));
        assert_eq!(why.get("p1<b"), Some(&Some(Reason::Twice)));
        assert_eq!(why.get("p2<a"), Some(&Some(Reason::Taken)));
        assert_eq!(why.get("p3<a"), Some(&Some(Reason::NameInUse)));
        assert_eq!(why.get("p4<a"), Some(&Some(Reason::NotesThere)));
        assert_eq!(why.get("p5<a"), Some(&Some(Reason::Taken)));
        assert_eq!(p.totals.captures, 0);
        // the destination inside the source is refused
        let inside = Request { destination: card.join("x").to_string_lossy().into(), ..req.clone() };
        assert!(reader_plan(&inside, &lib).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Mixed cameras: each capture gets the one profile its EXIF names; an unknown camera and
    /// two profiles alike are held back with the reason; a choice per capture wins.
    #[test]
    fn each_capture_gets_its_camera() {
        let d = temp("mixed");
        let card = d.join("card");
        std::fs::create_dir_all(&card).unwrap();
        camera_numbers::write_test_jpeg(&card.join("DSC_0010.JPG"), "Z 8", "", "2024:05:01 10:00:00");
        camera_numbers::write_test_jpeg(&card.join("DSC_0020.JPG"), "Z 6", "", "2024:05:01 10:00:01");
        camera_numbers::write_test_jpeg(&card.join("DSC_0030.JPG"), "X 1", "", "2024:05:01 10:00:02");
        let z8 = dzz(Some(Counter { cycle: 1, frame: 5, taken: Some(0) }));
        let z6 = Profile { id: 9, name: "Six".into(), model: "Z 6".into(), prefix: "SIX".into(), counter: Some(Counter { cycle: 3, frame: 1, taken: Some(0) }), ..dzz(None) };
        let lib = library(&d, vec![z8, z6]);
        let mut req = Request {
            source: card.to_string_lossy().into(),
            destination: d.join("out").to_string_lossy().into(),
            naming: Naming { mode: Mode::Camera, ..Default::default() },
            ..Default::default()
        };
        let p = reader_plan(&req, &lib).unwrap();
        let mut got = names(&p);
        got.sort();
        assert_eq!(got, vec![("DSC_0010.JPG".into(), "DZZ3010010.JPG".into()), ("DSC_0020.JPG".into(), "SIX30020.JPG".into()), ("DSC_0030.JPG".into(), "-".into())]);
        assert_eq!(p.groups.iter().find(|g| g.key.ends_with("dsc_0030")).and_then(|g| g.skip.clone()), Some(Reason::NoProfile));
        assert_eq!(p.profiles.len(), 2);
        // the X 1 picture given to the Z 8 profile by hand: refused by the profile's own check
        req.profile_of.insert(format!("{}/dsc_0030", card.to_string_lossy()), 7);
        let p = reader_plan(&req, &lib).unwrap();
        assert_eq!(p.groups.iter().find(|g| g.key.ends_with("dsc_0030")).and_then(|g| g.skip.clone()), Some(Reason::Name(Problem::OtherCamera)));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A missing preset or profile is an error the user can act on; a preset with a camera
    /// numbers by it.
    #[test]
    fn presets_and_missing_profiles() {
        let presets = vec![rename::Preset { name: "Cam".into(), rule: Rule { camera: Some(7), lowercase_extension: true, ..Default::default() } }];
        let n = Naming { mode: Mode::Preset, preset: "cam".into(), ..Default::default() };
        let r = n.resolve(&presets, &[dzz(None)]).unwrap();
        assert_eq!(r.cameras, Cameras::Fixed(7));
        assert!(r.rule.lowercase_extension);
        assert!(n.resolve(&presets, &[]).is_err());
        assert!(Naming { mode: Mode::Preset, preset: "nope".into(), ..Default::default() }.resolve(&presets, &[]).is_err());
        assert!(Naming { mode: Mode::Camera, profile: Some(3), ..Default::default() }.resolve(&[], &[dzz(None)]).is_err());
        // case kept as typed; matching case-sensitive unless asked
        let n = Naming { mode: Mode::Replace, find: "img".into(), replace: "Trip".into(), ..Default::default() };
        let r = n.resolve(&[], &[]).unwrap();
        assert_eq!(rename::new_name("IMG_1.JPG", &r.rule), "IMG_1.JPG");
        let n = Naming { ignore_case: true, ..n };
        assert_eq!(rename::new_name("IMG_1.JPG", &n.resolve(&[], &[]).unwrap().rule), "Trip_1.JPG");
    }

    /// Duplicates of the library are left out (by default) whatever their names; a capture
    /// only partly in the library is held back unless the user asks to copy it whole.
    #[test]
    fn duplicates_and_partial_captures() {
        let d = temp("dups");
        let card = d.join("card");
        std::fs::create_dir_all(&card).unwrap();
        std::fs::write(card.join("A.JPG"), "picture A").unwrap();
        std::fs::write(card.join("B.JPG"), "picture B").unwrap();
        std::fs::write(card.join("B.NEF"), "raw of B").unwrap();
        let held = d.join("held");
        std::fs::create_dir_all(&held).unwrap();
        std::fs::write(held.join("x.jpg"), "picture A").unwrap();
        std::fs::write(held.join("y.jpg"), "picture B").unwrap();
        let mut lib = library(&d, vec![]);
        lib.pictures = std::sync::Arc::new(vec![(held.join("x.jpg").to_string_lossy().into(), 9), (held.join("y.jpg").to_string_lossy().into(), 9)]);
        let mut req = Request { source: card.to_string_lossy().into(), destination: d.join("out").to_string_lossy().into(), ..Default::default() };
        let p = reader_plan(&req, &lib).unwrap();
        let why: Vec<Option<Reason>> = p.groups.iter().map(|g| g.skip.clone()).collect();
        assert_eq!(why, vec![Some(Reason::InLibrary), Some(Reason::PartlyInLibrary)]);
        req.import_partial = true;
        req.skip_duplicates = false;
        let p = reader_plan(&req, &lib).unwrap();
        assert!(p.groups.iter().all(Group::copied));
        let _ = std::fs::remove_dir_all(&d);
    }
}
