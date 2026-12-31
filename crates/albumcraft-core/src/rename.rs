//! Batch renaming of picture files, only when the user asks for it.
//!
//! Three parts, kept apart so each can be tested on its own:
//!
//! - **Rules** (`Rule`, `new_name`): literal find and replace in the name without its extension,
//!   case-sensitive unless asked otherwise, the replacement written exactly as typed; optionally
//!   lower-case extensions and `.jpeg` written `.jpg` (the file's content never changes).
//! - **The plan** (`plan`): pure, it reads nothing and changes nothing. From the pictures chosen,
//!   the rule and a listing of their folders (`Snapshot`) it finds what goes with each picture
//!   (the other pictures of the same name, such as a raw file and its JPEG, and the XMP sidecars
//!   `photo.jpg.xmp` / `photo.xmp`), the new names, and every reason a file can't be renamed:
//!   an invalid name, a name already taken, two files given one name, a file missing. Names that
//!   differ only by letter case count as one name, as they do on Windows and macOS. A file that
//!   can't be renamed keeps the files of its group where they are, so a raw file and its JPEG
//!   never end up with different names.
//! - **Doing it** (`execute`): files whose new name is free move there with a rename that never
//!   replaces a file (`rename_no_replace`: the system's no-replace rename, else a hard link,
//!   else refused). Case-only changes, swaps (a → b, b → a) and cycles first move each file to
//!   a hidden temporary name in its folder, then to its new name. The transaction's journal
//!   (`rename_tx`) lists every step and each file's identity before the first rename. Anything
//!   that goes wrong puts every file back; what can't be put back is reported
//!   (`Executed::stranded`), the journal is kept and the next start puts it back.
//!
//! `apply` (shared by the window and the commands) is one transaction: the renames, then the
//! notes moved with `Store::renamed` (all at once, so a swap never gives one picture's notes to
//! another) and a `rename_tx::Record` added to `Store.rename_log`, the library saved, and only
//! then the journal removed. `undo` puts a recorded transaction back after checking each file
//! (`rename_tx::undo_check`).

use crate::rename_tx::{Done, Ident, Record, Refused, Step, Tx};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

// ---------------------------------------------------------------------------------------------
// rules

/// What a batch rename does to each name.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(default)]
pub struct Rule {
    /// Literal text to look for in the name (without its extension); empty: names are kept.
    pub find: String,
    /// What takes its place, written exactly as typed.
    pub replace: String,
    /// Match `find` whatever the letter case (off: only as typed).
    pub ignore_case: bool,
    /// Write the extension in lower case (`.JPG` → `.jpg`).
    pub lowercase_extension: bool,
    /// Write `.jpeg` as `.jpg` (the file is not converted).
    pub jpeg_to_jpg: bool,
    /// Name by this camera profile's numbering (`camera_numbers`) instead of find and replace.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub camera: Option<u32>,
}

impl Rule {
    /// The rule changes nothing.
    pub fn is_empty(&self) -> bool {
        self.find.is_empty() && self.camera.is_none() && !self.lowercase_extension && !self.jpeg_to_jpg
    }
}

/// A rule saved under a name (`Store.rename_presets`).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub rule: Rule,
}

/// Save `rule` as `name` (replacing a preset of the same name, ignoring case); an empty name is
/// refused.
pub fn save_preset(presets: &mut Vec<Preset>, name: &str, rule: &Rule) -> Result<(), String> {
    let name = name.trim();
    if name.is_empty() {
        return Err(crate::msg!("rename-preset-no-name", "Type a name for the preset.").into());
    }
    match presets.iter_mut().find(|p| p.name.to_lowercase() == name.to_lowercase()) {
        Some(p) => {
            p.name = name.to_string();
            p.rule = rule.clone();
        }
        None => presets.push(Preset { name: name.to_string(), rule: rule.clone() }),
    }
    Ok(())
}

/// The preset named `name` (ignoring case).
pub fn find_preset<'a>(presets: &'a [Preset], name: &str) -> Option<&'a Preset> {
    let name = name.trim().to_lowercase();
    presets.iter().find(|p| p.name.to_lowercase() == name)
}

/// A file name split at its last dot: ("DSC_1", Some("JPG")). A name starting with its only dot
/// (".hidden") has no extension.
pub fn split_name(name: &str) -> (&str, Option<&str>) {
    match name.rfind('.') {
        Some(i) if i > 0 => (&name[..i], Some(&name[i + 1..])),
        _ => (name, None),
    }
}

/// Two characters are the same letter whatever their case.
fn same_letter(a: char, b: char) -> bool {
    a == b || a.to_lowercase().eq(b.to_lowercase())
}

/// Where `needle` is in `hay` from byte `from` on: (start, end) in bytes.
fn find_from(hay: &str, needle: &str, from: usize, ignore_case: bool) -> Option<(usize, usize)> {
    let rest = hay.get(from..)?;
    if !ignore_case {
        return rest.find(needle).map(|i| (from + i, from + i + needle.len()));
    }
    for (i, _) in rest.char_indices() {
        let mut h = rest[i..].char_indices();
        let mut end = i;
        let mut ok = true;
        for n in needle.chars() {
            match h.next() {
                Some((j, c)) if same_letter(c, n) => end = i + j + c.len_utf8(),
                _ => {
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            return Some((from + i, from + end));
        }
    }
    None
}

/// Every `find` in `text` replaced by `replace` (literal text, left to right, not overlapping).
pub fn replace_all(text: &str, find: &str, replace: &str, ignore_case: bool) -> String {
    if find.is_empty() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some((a, b)) = find_from(text, find, at, ignore_case) {
        out.push_str(&text[at..a]);
        out.push_str(replace);
        at = b;
    }
    out.push_str(&text[at..]);
    out
}

/// The extension as the rule writes it.
pub fn new_extension(ext: &str, rule: &Rule) -> String {
    let mut e = ext.to_string();
    if rule.jpeg_to_jpg && ext.eq_ignore_ascii_case("jpeg") {
        e = if ext.chars().all(|c| c.is_ascii_uppercase()) { "JPG".into() } else { "jpg".into() };
    }
    if rule.lowercase_extension {
        e = e.to_lowercase();
    }
    e
}

/// A file name as the rule writes it (find and replace in the stem, then the extension).
pub fn new_name(name: &str, rule: &Rule) -> String {
    let (stem, ext) = split_name(name);
    let stem = replace_all(stem, &rule.find, &rule.replace, rule.ignore_case);
    match ext {
        Some(e) => format!("{stem}.{}", new_extension(e, rule)),
        None => stem,
    }
}

/// The key names are compared by: one name whatever the letter case.
pub fn fold(name: &str) -> String {
    name.to_lowercase()
}

// ---------------------------------------------------------------------------------------------
// what is on disk

/// One entry of a folder listing.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub name: String,
    /// A regular file (not a folder or a link).
    pub is_file: bool,
    pub len: u64,
    /// Last change, nanoseconds since 1970 (0 when unknown).
    pub modified: i128,
    /// Which file it is, beyond its size and date (`file_id`; 0 when unknown): a file put in its
    /// place with the same size and date is not the one previewed.
    #[serde(default)]
    pub id: u128,
}

/// The folders' listings the plan is made from, by folder path.
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub dirs: HashMap<String, Vec<Entry>>,
    /// Paths in these folders the library has notes for (`with_claims`): a picture renamed to
    /// one of them would take them over (a picture deleted outside AlbumCraft, whose notes are
    /// still kept).
    pub claimed: HashSet<String>,
}

/// `snap` with the paths of its folders that the library has notes for (`Snapshot::claimed`).
pub fn with_claims(mut snap: Snapshot, store: &crate::library::Store) -> Snapshot {
    snap.claimed = store.claims_in(&snap.dirs.keys().cloned().collect());
    snap
}

/// `snap` with the files `keys` may rename told apart by their content where the system gives
/// no file numbers (`file_id_at`; on Unix it is `snap` as it was). Windows gives a file made
/// under a name soon after another left it the old one's creation time ("tunnelling"), so a
/// replaced file of the same size and date would pass for the one previewed. Reads the first
/// and last 64 KB of the files named like the keys' pictures only.
pub fn identified(mut snap: Snapshot, keys: &[String]) -> Snapshot {
    if file_numbers() {
        return snap;
    }
    let mut stems: HashMap<String, Vec<String>> = HashMap::new();
    for (dir, name) in keys.iter().filter_map(|k| dir_and_name(k)) {
        stems.entry(dir).or_default().push(fold(split_name(&name).0));
    }
    for (dir, list) in &mut snap.dirs {
        let Some(stems) = stems.get(dir) else { continue };
        for e in list.iter_mut().filter(|e| e.is_file) {
            let name = fold(&e.name);
            if stems.iter().any(|s| name.starts_with(s.as_str())) {
                let path = join(dir, &e.name);
                e.id = std::fs::symlink_metadata(&path).map_or(0, |m| file_id_at(Path::new(&path), &m));
            }
        }
    }
    snap
}

/// Whether the system numbers files (Unix: disk and file number); else a file is told apart by
/// when it was made and its content (`file_id_at`). Tests act as on Windows with
/// `rename_tx`'s `NO_FILE_NUMBERS`.
fn file_numbers() -> bool {
    #[cfg(test)]
    if crate::rename_tx::no_file_numbers() {
        return false;
    }
    cfg!(unix)
}

/// A file's identity for `check` and `identified`: `file_id`, and where there are no file
/// numbers (`file_numbers`) when it was made with a fingerprint of its content.
pub(crate) fn file_id_at(path: &Path, m: &std::fs::Metadata) -> u128 {
    if file_numbers() {
        return file_id(m);
    }
    let made = if cfg!(windows) { file_id(m) } else { 0 };
    match crate::rename_tx::fingerprint(path, m.len()).filter(|_| m.is_file()) {
        Some(content) => (content ^ made).max(1),
        None => made,
    }
}

/// What tells a file apart from another of the same size and date at the same path: on Unix its
/// disk and number, on Windows when it was made (0: unknown).
pub(crate) fn file_id(m: &std::fs::Metadata) -> u128 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        ((m.dev() as u128) << 64) | m.ino() as u128
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        m.creation_time() as u128
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = m;
        0
    }
}

pub(crate) fn nanos(t: std::io::Result<std::time::SystemTime>) -> i128 {
    match t {
        Ok(t) => match t.duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as i128,
            Err(e) => -(e.duration().as_nanos() as i128),
        },
        Err(_) => 0,
    }
}

/// An entry for a file as it is now (None: not there).
pub fn entry_of(path: &Path) -> Option<Entry> {
    let m = std::fs::symlink_metadata(path).ok()?;
    let name = path.file_name()?.to_string_lossy().into_owned();
    Some(Entry { name, is_file: m.is_file(), len: m.len(), modified: nanos(m.modified()), id: file_id_at(path, &m) })
}

/// Read the listings of these folders (one that can't be read is left out: its pictures are
/// reported missing). Names that aren't valid Unicode are listed in their lossy form, so they
/// still count as taken.
pub fn snapshot(dirs: &[String]) -> Snapshot {
    let mut snap = Snapshot::default();
    for dir in dirs {
        if snap.dirs.contains_key(dir) {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { continue };
        let mut list = vec![];
        for e in rd.flatten() {
            let Ok(m) = e.metadata() else { continue };
            list.push(Entry { name: e.file_name().to_string_lossy().into_owned(), is_file: m.is_file(), len: m.len(), modified: nanos(m.modified()), id: if file_numbers() { file_id(&m) } else { 0 } });
        }
        snap.dirs.insert(dir.clone(), list);
    }
    snap
}

/// The folder and name of a picture key.
pub fn dir_and_name(key: &str) -> Option<(String, String)> {
    let p = Path::new(key);
    Some((p.parent()?.to_string_lossy().into_owned(), p.file_name()?.to_string_lossy().into_owned()))
}

/// The folders of these pictures, each once.
pub fn dirs_of(keys: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    keys.iter().filter_map(|k| dir_and_name(k)).map(|(d, _)| d).filter(|d| seen.insert(d.clone())).collect()
}

// ---------------------------------------------------------------------------------------------
// the plan

/// Why a file goes into the plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// One of the pictures chosen.
    Picture,
    /// Another picture of the same name in the folder (a raw file and its JPEG, a photo and its
    /// short video): renamed with it.
    Companion,
    /// An XMP sidecar of one of them.
    Sidecar,
}

/// Why a file is not renamed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Problem {
    /// The new name can't be a file name.
    Invalid(String),
    /// Another file has that name (or the same name in other letter case).
    Taken,
    /// Two files would get the same name.
    Duplicate,
    /// The file is not there (any more), or is not a regular file.
    Missing,
    /// Not a file on this computer (a sample picture, a server's picture).
    NotLocal,
    /// Another file of its group can't be renamed, so it stays too.
    Group,
    /// `photo.xmp` also belongs to a file that is not renamed (e.g. `photo.psd`): it can't be
    /// told whose notes it holds, so the group stays (renamed without it, the picture would lose
    /// the notes it read from it at the next scan).
    SharedSidecar,
    /// Camera numbering: the name doesn't follow the camera's own pattern (`DSC_####`).
    NoNumber,
    /// Camera numbering: the picture's EXIF names another camera than the profile's.
    OtherCamera,
    /// Camera numbering: no date taken, so its place in the camera's count is not known.
    NoDate,
    /// Camera numbering: the pictures of the group (a raw file and its JPEG) disagree on the
    /// date taken, the model or the serial number.
    Disagree,
    /// The files of one name (a stack: a raw file and its JPEG, a photo and its Live Photo
    /// video), written in different letter case, would get names that differ by more than the
    /// case: they would no longer be one stack, nor share `photo.xmp`.
    Split,
    /// Other files that stay (or another group renamed at the same time) already have the new
    /// name with another extension: the picture would join their stack and take their
    /// `photo.xmp`'s notes.
    NameInUse,
    /// The library keeps notes for a file of the new name (a picture deleted outside AlbumCraft):
    /// the renamed picture would take them over, or lose its own.
    NotesThere,
}

impl Problem {
    /// The text shown for it (English; `msg!` writes it in the window's language).
    pub fn text(&self) -> String {
        match self {
            Problem::Invalid(e) => e.clone(),
            Problem::Taken => crate::msg!("rename-problem-taken", "That name is already taken.").into(),
            Problem::Duplicate => crate::msg!("rename-problem-duplicate", "Another file would get the same name.").into(),
            Problem::Missing => crate::msg!("rename-problem-missing", "The file is not there any more.").into(),
            Problem::NotLocal => crate::msg!("rename-problem-not-local", "Not a file on this computer.").into(),
            Problem::Group => crate::msg!("rename-problem-group", "Stays with a file of the same name that can't be renamed.").into(),
            Problem::SharedSidecar => crate::msg!("rename-problem-shared-sidecar", "Stays: its XMP sidecar also belongs to a file that is not renamed.").into(),
            Problem::NoNumber => crate::msg!("rename-problem-no-number", "The name doesn't follow the camera's pattern.").into(),
            Problem::OtherCamera => crate::msg!("rename-problem-other-camera", "Taken with another camera.").into(),
            Problem::NoDate => crate::msg!("rename-problem-no-date", "No date taken: its place in the camera's count is not known.").into(),
            Problem::Disagree => crate::msg!("rename-problem-disagree", "The raw file and its JPEG don't agree on the date, the camera or its serial number.").into(),
            Problem::Split => crate::msg!("rename-problem-split", "Stays: the files of this name would get different names.").into(),
            Problem::NameInUse => crate::msg!("rename-problem-name-in-use", "Other files already have that name with another extension.").into(),
            Problem::NotesThere => crate::msg!("rename-problem-notes-there", "The library keeps notes for a picture of that name.").into(),
        }
    }
}

/// What happens to one file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "status", content = "problem")]
pub enum Status {
    Rename,
    /// Only the letter case changes (renamed through a temporary name).
    CaseOnly,
    /// The rule gives the same name.
    Unchanged,
    /// Not renamed, and why.
    Skipped(Problem),
}

impl Status {
    pub fn moves(&self) -> bool {
        matches!(self, Status::Rename | Status::CaseOnly)
    }
}

/// One file of the plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Row {
    /// Its path now.
    pub from: String,
    /// Its path after (the same as `from` when it stays).
    pub to: String,
    pub role: Role,
    /// The files that are renamed together (a picture, its companions and sidecars).
    pub group: usize,
    #[serde(flatten)]
    pub status: Status,
    #[serde(skip)]
    pub len: u64,
    #[serde(skip)]
    pub modified: i128,
    #[serde(skip)]
    pub id: u128,
}

impl Row {
    pub fn from_name(&self) -> String {
        crate::files::name_of(&self.from)
    }
    pub fn to_name(&self) -> String {
        crate::files::name_of(&self.to)
    }
}

/// A batch rename worked out, before anything changes.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    pub rows: Vec<Row>,
}

/// How many files a plan renames and leaves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Counts {
    pub renamed: usize,
    pub unchanged: usize,
    pub skipped: usize,
}

impl Plan {
    pub fn counts(&self) -> Counts {
        let mut c = Counts::default();
        for r in &self.rows {
            match r.status {
                Status::Rename | Status::CaseOnly => c.renamed += 1,
                Status::Unchanged => c.unchanged += 1,
                Status::Skipped(_) => c.skipped += 1,
            }
        }
        c
    }

    /// The renames to do.
    pub fn moves(&self) -> Vec<Move> {
        self.rows.iter().filter(|r| r.status.moves()).map(|r| Move { from: r.from.clone(), to: r.to.clone(), len: r.len, modified: r.modified, id: r.id, sidecar: r.role == Role::Sidecar }).collect()
    }

    /// A short text that changes when anything the plan would do changes: which files, their
    /// new names, their sizes, dates and identities. An agent previews, then applies with this, and a plan
    /// that came out different in between (a file changed or appeared) is refused.
    pub fn fingerprint(&self) -> String {
        use sha1::{Digest, Sha1};
        let mut h = Sha1::new();
        for r in &self.rows {
            let st = match &r.status {
                Status::Skipped(p) => format!("skip:{p:?}"),
                s => format!("{s:?}"),
            };
            h.update(format!("{}\0{}\0{}\0{}\0{:x}\0{st}\n", r.from, r.to, r.len, r.modified, r.id).as_bytes());
        }
        h.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
    }
}

/// The extension marks an XMP sidecar.
pub(crate) fn is_xmp(ext: Option<&str>) -> bool {
    ext.is_some_and(|e| e.eq_ignore_ascii_case("xmp"))
}

/// The extension marks a picture or video the library shows.
pub(crate) fn is_picture(ext: Option<&str>) -> bool {
    ext.is_some_and(|e| crate::library::is_picture_extension(&e.to_ascii_lowercase()))
}

fn join(dir: &str, name: &str) -> String {
    Path::new(dir).join(name).to_string_lossy().into_owned()
}

/// Check a new name: one a file can have, not starting or ending with spaces, not only an
/// extension.
pub(crate) fn check_new_name(name: &str) -> Result<(), String> {
    let checked = crate::files::check_name(name)?;
    if checked != name {
        return Err(crate::msg!("rename-problem-spaces", "A name can't start or end with a space.").into());
    }
    if split_name(name).0.is_empty() {
        return Err(crate::msg!("rename-problem-no-stem", "The name would be empty.").into());
    }
    // a name the scan passes over: the picture would vanish from the library
    if crate::library::is_skipped_name(name) {
        return Err(crate::msg!("rename-problem-hidden", "A name starting with . or $ would hide the picture from the library.").into());
    }
    Ok(())
}

/// The status a new name starts with: to rename, or refused when it can't be a file name (checked
/// before it is joined to its folder: a `/` typed in it must not make a path).
fn start_status(new: &str) -> Status {
    match check_new_name(new) {
        Ok(()) => Status::Rename,
        Err(e) => Status::Skipped(Problem::Invalid(e)),
    }
}

/// Work out a batch rename: the pictures `keys` (paths), renamed by `rule`, from the listings in
/// `snap`. Reads and changes nothing.
pub fn plan(keys: &[String], rule: &Rule, snap: &Snapshot) -> Plan {
    plan_by(keys, rule, snap, &mut |_, stem| Ok(replace_all(stem, &rule.find, &rule.replace, rule.ignore_case)))
}

/// A name with its extension written as the rule writes it.
pub fn with_extension(stem: &str, ext: Option<&str>, rule: &Rule) -> String {
    match ext {
        Some(e) => format!("{stem}.{}", new_extension(e, rule)),
        None => stem.to_string(),
    }
}

/// `plan` with the new name of each picture (its folder, its name without extension) given by
/// `new_stem`: find and replace, or a camera's numbering (`camera_numbers`, one name for each
/// group: the files of one name as stacks compare it, `stacks::name_key`). A group with a picture
/// it refuses stays, with that reason; one whose pictures would get names that are no longer one
/// name stays too (`Problem::Split`). The extensions follow `rule`.
pub fn plan_by(keys: &[String], rule: &Rule, snap: &Snapshot, new_stem: &mut dyn FnMut(&str, &str) -> Result<String, Problem>) -> Plan {
    let mut rows = group_rows(keys, rule, snap, new_stem);
    resolve(&mut rows, snap);
    rows.sort_by_key(|r| (r.group, r.role as u8, r.from.clone()));
    Plan { rows }
}

/// `plan_by` before the names are checked against the folders (`resolve`): each chosen picture's
/// group (its companions and sidecars, as stacks compare names) with the new names the rule and
/// `new_stem` give, and the problems found within a group (an invalid name, a split stack, a
/// shared sidecar, what `new_stem` refuses). Importing gives the rows other folders
/// (`import_plan`), so it checks the names there itself.
pub(crate) fn group_rows(keys: &[String], rule: &Rule, snap: &Snapshot, new_stem: &mut dyn FnMut(&str, &str) -> Result<String, Problem>) -> Vec<Row> {
    let mut rows: Vec<Row> = vec![];
    // each folder's listing indexed once: by name, and by name without its extension compared as
    // stacks compare it (`stacks::name_key`: `DSC_1.NEF` and `dsc_1.jpg` are one stack). A sidecar
    // written in another case than its picture (found by `xmp::sidecar_of` on Windows and macOS,
    // whose disks compare names ignoring case) goes with the group too, renamed to match it
    // exactly, as `photo.jpg.xmp` always was
    struct Index<'a> {
        by_name: HashMap<&'a str, &'a Entry>,
        by_stem: HashMap<String, Vec<&'a Entry>>,
    }
    let mut index: HashMap<&str, Index> = HashMap::new();
    for (d, list) in &snap.dirs {
        let mut ix = Index { by_name: HashMap::with_capacity(list.len()), by_stem: HashMap::with_capacity(list.len()) };
        for e in list {
            ix.by_name.insert(e.name.as_str(), e);
            ix.by_stem.entry(crate::stacks::name_key(split_name(&e.name).0)).or_default().push(e);
        }
        index.insert(d.as_str(), ix);
    }
    // the groups chosen: (folder, name without extension as stacks compare it)
    let mut groups: Vec<(String, String)> = vec![];
    let mut chosen: HashSet<String> = HashSet::new();
    let mut group_of: HashMap<(String, String), usize> = HashMap::new();
    for key in keys {
        let local = !key.starts_with(crate::imaging::SAMPLE_PREFIX) && !crate::remote::is_remote(key);
        let dn = dir_and_name(key);
        let found = dn.as_ref().and_then(|(d, n)| index.get(d.as_str()).and_then(|ix| ix.by_name.get(n.as_str()).copied()));
        match (local, dn, found) {
            (true, Some((d, n)), Some(e)) if e.is_file => {
                let stem = crate::stacks::name_key(split_name(&n).0);
                chosen.insert(join(&d, &n));
                group_of.entry((d.clone(), stem.clone())).or_insert_with(|| {
                    groups.push((d, stem));
                    groups.len() - 1
                });
            }
            (local, _, _) => {
                // stays where it is: tell why
                let problem = if local { Problem::Missing } else { Problem::NotLocal };
                let g = usize::MAX - rows.len();
                rows.push(Row { from: key.clone(), to: key.clone(), role: Role::Picture, group: g, status: Status::Skipped(problem), len: 0, modified: 0, id: 0 });
            }
        }
    }
    // each group: its pictures, their sidecars
    for (g, (dir, key)) in groups.iter().enumerate() {
        let Some(ix) = index.get(dir.as_str()) else { continue };
        let near = |base: &str| ix.by_stem.get(&crate::stacks::name_key(base)).map(Vec::as_slice).unwrap_or_default();
        let same_stem = near(key);
        let of_group = |e: &Entry| crate::stacks::name_key(split_name(&e.name).0) == *key;
        let mut members: Vec<&Entry> = same_stem.iter().copied().filter(|e| e.is_file && of_group(e) && is_picture(split_name(&e.name).1)).collect();
        members.sort_by(|a, b| a.name.cmp(&b.name));
        // each picture's new name; the files of one name stay one stack: their new names must
        // still be one name, and a picture refused holds back the group
        let mut new_stems: Vec<String> = vec![];
        let mut renamed: Result<(), Problem> = Ok(());
        for e in &members {
            match new_stem(dir, split_name(&e.name).0) {
                Ok(n) => new_stems.push(n),
                Err(p) => {
                    renamed = Err(p);
                    break;
                }
            }
        }
        if renamed.is_ok() && new_stems.iter().map(|n| crate::stacks::name_key(n)).collect::<HashSet<_>>().len() > 1 {
            renamed = Err(Problem::Split);
        }
        let mut new_of: HashMap<&str, String> = HashMap::new();
        for (i, e) in members.iter().enumerate() {
            let from = join(dir, &e.name);
            let role = if chosen.contains(&from) { Role::Picture } else { Role::Companion };
            let (to, status) = match &renamed {
                Ok(_) => {
                    let to = with_extension(&new_stems[i], split_name(&e.name).1, rule);
                    new_of.insert(e.name.as_str(), to.clone());
                    (join(dir, &to), start_status(&to))
                }
                Err(p) => (from.clone(), Status::Skipped(p.clone())),
            };
            rows.push(Row { status, to, from, role, group: g, len: e.len, modified: e.modified, id: e.id });
        }
        // `photo.xmp`'s new name: that of the picture written exactly like it, else of the stack's
        // cover (the case may differ between them; the letters can't, see `Problem::Split`)
        let new_stem_of = |base: &str| {
            let i = members.iter().position(|m| split_name(&m.name).0 == base).or_else(|| (0..members.len()).min_by_key(|&i| (crate::stacks::cover_rank(&members[i].name), members[i].name.as_str())));
            i.and_then(|i| new_stems.get(i)).cloned().unwrap_or_else(|| base.to_string())
        };
        // files of the same name that are not pictures: they share `photo.xmp`
        let others = same_stem.iter().any(|e| of_group(e) && !is_picture(split_name(&e.name).1) && !is_xmp(split_name(&e.name).1));
        // the sidecars that can be this group's: photo.xmp, and photo.jpg.xmp for each picture
        let mut candidates: Vec<&Entry> = same_stem.iter().copied().chain(members.iter().flat_map(|m| near(&m.name).iter().copied())).filter(|e| e.is_file && is_xmp(split_name(&e.name).1)).collect();
        candidates.sort_by(|a, b| a.name.cmp(&b.name));
        candidates.dedup_by(|a, b| a.name == b.name);
        for e in candidates {
            let (base, xmp_ext) = split_name(&e.name);
            let xmp_ext = xmp_ext.unwrap_or("xmp");
            let from = join(dir, &e.name);
            // photo.jpg.xmp: the sidecar of that one file (its name exactly, else in other case)
            let owner = members.iter().find(|m| m.name == base).or_else(|| members.iter().find(|m| fold(&m.name) == fold(base)));
            if owner.is_none() && crate::stacks::name_key(base) != *key {
                continue;
            }
            let (to, status) = if renamed.is_err() {
                // its pictures stay: so does it
                (e.name.clone(), Status::Skipped(Problem::Group))
            } else if let Some(m) = owner {
                let new = new_of.get(m.name.as_str()).cloned().unwrap_or_else(|| m.name.clone());
                (format!("{new}.{xmp_ext}"), Status::Rename)
            } else if crate::stacks::name_key(base) == *key {
                // photo.xmp: the sidecar of every file named photo. Shared with a file that stays,
                // it stays, and so does the group, unless the name it pairs with is kept anyway
                if others && new_stem_of(base) != base {
                    (e.name.clone(), Status::Skipped(Problem::SharedSidecar))
                } else if others {
                    (e.name.clone(), Status::Rename)
                } else {
                    (format!("{}.{xmp_ext}", new_stem_of(base)), Status::Rename)
                }
            } else {
                continue;
            };
            let status = if status == Status::Rename { start_status(&to) } else { status };
            rows.push(Row { to: join(dir, &to), from, role: Role::Sidecar, group: g, status, len: e.len, modified: e.modified, id: e.id });
        }
    }
    // the same name: nothing to do; only the case: through a temporary name; else check it
    for r in &mut rows {
        if r.status != Status::Rename {
            continue;
        }
        let (from, to) = (r.from_name(), r.to_name());
        if from == to {
            r.status = Status::Unchanged;
        } else if let Err(e) = check_new_name(&to) {
            r.status = Status::Skipped(Problem::Invalid(e));
        } else if fold(&from) == fold(&to) {
            r.status = Status::CaseOnly;
        }
    }
    rows
}

/// Mark the names that are taken or given twice, and keep the groups together, until nothing
/// changes (a file that stays keeps its name taken).
fn resolve(rows: &mut [Row], snap: &Snapshot) {
    loop {
        let mut changed = false;
        // by folder: the names leaving (exactly) and the new names given (by folded name)
        let mut leaving: HashSet<String> = HashSet::new();
        let mut given: HashMap<(String, String), usize> = HashMap::new();
        for r in rows.iter().filter(|r| r.status.moves()) {
            leaving.insert(r.from.clone());
            if let Some((d, n)) = dir_and_name(&r.to) {
                *given.entry((d, fold(&n))).or_default() += 1;
            }
        }
        // the folders' names, folded
        let mut on_disk: HashMap<(String, String), Vec<String>> = HashMap::new();
        let mut listed: HashSet<String> = HashSet::new();
        for r in rows.iter().filter(|r| r.status.moves()) {
            let Some((d, _)) = dir_and_name(&r.to) else { continue };
            if !listed.insert(d.clone()) {
                continue;
            }
            for e in snap.dirs.get(&d).map(Vec::as_slice).unwrap_or_default() {
                on_disk.entry((d.clone(), fold(&e.name))).or_default().push(join(&d, &e.name));
            }
        }
        for r in rows.iter_mut().filter(|r| r.status.moves()) {
            let Some((d, n)) = dir_and_name(&r.to) else { continue };
            let k = (d, fold(&n));
            if given.get(&k).copied().unwrap_or(0) > 1 {
                r.status = Status::Skipped(Problem::Duplicate);
                changed = true;
            } else if on_disk.get(&k).is_some_and(|names| names.iter().any(|p| !leaving.contains(p))) {
                r.status = Status::Skipped(Problem::Taken);
                changed = true;
            }
        }
        // a picture given a new name without its extension (as stacks compare it) must not get
        // one that files staying there, or another group, already have: it would join their
        // stack and take their `photo.xmp` (`a.jpg` → `b.jpg` beside `b.NEF` and `b.xmp`)
        let stem_of = |path: &str| dir_and_name(path).map(|(d, n)| (d, crate::stacks::name_key(split_name(&n).0)));
        let changes_stem = |r: &Row| r.role != Role::Sidecar && r.status.moves() && stem_of(&r.from) != stem_of(&r.to);
        let mut groups_to: HashMap<(String, String), HashSet<usize>> = HashMap::new();
        for r in rows.iter().filter(|r| changes_stem(r)) {
            if let Some(k) = stem_of(&r.to) {
                groups_to.entry(k).or_default().insert(r.group);
            }
        }
        let mut stems_on_disk: HashMap<(String, String), Vec<String>> = HashMap::new();
        for d in groups_to.keys().map(|(d, _)| d.clone()).collect::<HashSet<_>>() {
            for e in snap.dirs.get(&d).map(Vec::as_slice).unwrap_or_default() {
                stems_on_disk.entry((d.clone(), crate::stacks::name_key(split_name(&e.name).0))).or_default().push(join(&d, &e.name));
            }
        }
        for r in rows.iter_mut().filter(|r| changes_stem(r)) {
            let Some(k) = stem_of(&r.to) else { continue };
            let twice = groups_to.get(&k).is_some_and(|g| g.len() > 1);
            let staying = stems_on_disk.get(&k).is_some_and(|names| names.iter().any(|p| !leaving.contains(p)));
            if twice || staying {
                r.status = Status::Skipped(Problem::NameInUse);
                changed = true;
            }
        }
        // a renamed picture must not find another file's sidecar under its new name
        // (`photo.jpg.xmp` read as its own), nor a name the library keeps notes for
        let mut by_folded: HashMap<(String, String), Vec<String>> = HashMap::new();
        for d in rows.iter().filter(|r| r.role != Role::Sidecar && r.status.moves()).filter_map(|r| dir_and_name(&r.to).map(|(d, _)| d)).collect::<HashSet<_>>() {
            for e in snap.dirs.get(&d).map(Vec::as_slice).unwrap_or_default() {
                by_folded.entry((d.clone(), fold(&e.name))).or_default().push(join(&d, &e.name));
            }
        }
        for r in rows.iter_mut().filter(|r| r.role != Role::Sidecar && r.status.moves()) {
            let Some((d, n)) = dir_and_name(&r.to) else { continue };
            let sidecar = (d, fold(&format!("{n}.xmp")));
            if by_folded.get(&sidecar).is_some_and(|names| names.iter().any(|p| !leaving.contains(p))) {
                r.status = Status::Skipped(Problem::NameInUse);
                changed = true;
            } else if snap.claimed.contains(&r.to) && !leaving.contains(&r.to) {
                r.status = Status::Skipped(Problem::NotesThere);
                changed = true;
            }
        }
        // a group with a file that stays stays whole
        let held: HashSet<usize> = rows.iter().filter(|r| matches!(r.status, Status::Skipped(_))).map(|r| r.group).collect();
        for r in rows.iter_mut().filter(|r| held.contains(&r.group) && (r.status.moves() || r.status == Status::Unchanged)) {
            r.status = Status::Skipped(Problem::Group);
            r.to = r.from.clone();
            changed = true;
        }
        for r in rows.iter_mut().filter(|r| matches!(r.status, Status::Skipped(_))) {
            r.to = r.from.clone();
        }
        if !changed {
            return;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// doing it

/// One rename to do: the file at `from`, as it was when planned (`len`, `modified`), to `to`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Move {
    pub from: String,
    pub to: String,
    pub len: u64,
    pub modified: i128,
    /// The file's identity when planned (`file_id`; 0: not known, then only the size and date
    /// are compared).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub id: u128,
    /// An XMP sidecar: other programs may change it, so Undo puts one changed since back only
    /// when asked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sidecar: bool,
}

impl Move {
    /// The rename that puts it back.
    pub fn back(&self) -> Move {
        Move { from: self.to.clone(), to: self.from.clone(), len: self.len, modified: self.modified, id: self.id, sidecar: self.sidecar }
    }
}

/// What `execute` (and `apply`) did.
#[derive(Clone, Debug, Default)]
pub struct Executed {
    /// The files renamed.
    pub done: Vec<Move>,
    /// Each renamed file's identity as it was renamed (same order as `done`).
    pub idents: Vec<Ident>,
    /// Why it stopped (everything else was put back), when it did.
    pub error: Option<String>,
    /// Files not restored during rollback, (where it is now, its name before). The journal that
    /// lists them is kept, and the next start puts them back.
    pub stranded: Vec<(String, String)>,
    /// The journal kept, when something is stranded or the library could not be saved.
    pub journal: Option<String>,
    /// The transaction, saved with the library: Undo names it (`apply` only).
    pub transaction: Option<String>,
    /// How the rename moved a camera's counter (`apply_numbered`).
    pub counter: Option<crate::camera_numbers::CounterChange>,
    /// Undo: whether the camera's counter went back (None: the rename moved none).
    pub counter_restored: Option<bool>,
}

/// Rename `from` to `to`, never over a file already there: the system's own rename that refuses
/// a name taken (Linux `RENAME_NOREPLACE`, macOS `RENAME_EXCL`), else a hard link to the new name
/// (which fails if the name is taken, at that very moment) then the old name removed. A disk
/// with neither (FAT and exFAT on Windows, some network shares) is refused: a check before an
/// ordinary rename could still replace a file made in between.
pub fn rename_no_replace(from: &Path, to: &Path) -> std::io::Result<()> {
    #[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
    if let Some(r) = native_no_replace(from, to) {
        return r;
    }
    link_then_unlink(from, to, &|a, b| std::fs::hard_link(a, b))
}

/// The system's rename that never replaces; None when this system or disk has none.
#[cfg(any(target_os = "linux", target_os = "android", target_vendor = "apple"))]
fn native_no_replace(from: &Path, to: &Path) -> Option<std::io::Result<()>> {
    use rustix::fs::{renameat_with, RenameFlags, CWD};
    use rustix::io::Errno;
    match renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE) {
        Ok(()) => Some(Ok(())),
        Err(Errno::INVAL | Errno::NOSYS | Errno::NOTSUP) => None,
        #[cfg(target_vendor = "apple")]
        Err(Errno::OPNOTSUPP) => None,
        Err(e) => Some(Err(e.into())),
    }
}

/// A hard link to the new name, then the old name removed. Without hard links: refused.
fn link_then_unlink(from: &Path, to: &Path, link: &dyn Fn(&Path, &Path) -> std::io::Result<()>) -> std::io::Result<()> {
    use std::io::ErrorKind;
    match link(from, to) {
        Ok(()) => match std::fs::remove_file(from) {
            Ok(()) => Ok(()),
            Err(e) => {
                // take the new name away again, only when it is still this file
                let same = Ident::of(to).zip(Ident::of(from)).is_some_and(|(t, f)| t.unchanged(&f));
                if same {
                    let _ = std::fs::remove_file(to);
                }
                Err(e)
            }
        },
        Err(e) if matches!(e.kind(), ErrorKind::AlreadyExists | ErrorKind::NotFound) => Err(e),
        Err(e) => Err(std::io::Error::new(
            ErrorKind::Unsupported,
            crate::msg!("rename-unsafe-disk", "this disk can't rename a file without the risk of replacing another one ({error})", error = e.to_string()).to_string(),
        )),
    }
}

fn is_zero(n: &u128) -> bool {
    *n == 0
}

fn fail(e: impl std::fmt::Display, path: &str) -> String {
    crate::msg!("rename-failed", "Could not rename {path}: {error}", path = crate::files::name_of(path), error = e.to_string()).into()
}

/// What `check` found: each file's identity, and which ones need a temporary name.
pub struct Checked {
    pub idents: Vec<Ident>,
    pub needs_temporary: Vec<bool>,
}

/// Check that the moves can be done now: full paths, each file a regular file there as planned,
/// no file listed twice (under two spellings of its folder or two names of one file either),
/// each new name valid, in the same folder, free or one of the names leaving, and given once.
pub fn check(moves: &[Move]) -> Result<Checked, String> {
    use std::path::Component;
    let mut canon: HashMap<String, std::path::PathBuf> = HashMap::new();
    let mut place = |path: &str| -> Result<(std::path::PathBuf, String, String), String> {
        let p = Path::new(path);
        // a full path in its plain form: no `.`, `..`, doubled or trailing separators
        let plain: std::path::PathBuf = p.components().collect();
        if !p.is_absolute() || p.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir)) || plain.as_os_str() != p.as_os_str() {
            return Err(fail("not a full path", path));
        }
        let (d, n) = dir_and_name(path).ok_or_else(|| fail("no name", path))?;
        let dir = match canon.get(&d) {
            Some(c) => c.clone(),
            None => {
                let c = std::fs::canonicalize(&d).map_err(|e| fail(e, path))?;
                canon.insert(d, c.clone());
                c
            }
        };
        let k = fold(&n);
        Ok((dir, k, n))
    };
    let mut froms = vec![];
    let mut leaving = HashSet::new();
    let mut files = HashSet::new();
    let mut idents = vec![];
    for m in moves {
        if m.from.starts_with(crate::imaging::SAMPLE_PREFIX) || crate::remote::is_remote(&m.from) {
            return Err(crate::msg!("move-sample", "Sample pictures can't be moved or renamed.").into());
        }
        let (dir, k, _) = place(&m.from)?;
        let same_file = m.id == 0 || std::fs::symlink_metadata(&m.from).is_ok_and(|md| file_id_at(Path::new(&m.from), &md) == m.id);
        let id = match Ident::of(Path::new(&m.from)) {
            Some(id) if id.len == m.len && id.modified == m.modified && same_file => id,
            Some(_) => return Err(crate::msg!("rename-changed", "{name} changed since the preview: look again.", name = crate::files::name_of(&m.from)).into()),
            None => return Err(crate::msg!("move-missing", "{path} is not there any more.", path = m.from.as_str()).into()),
        };
        let twice = || crate::msg!("rename-twice", "{name} is listed twice.", name = crate::files::name_of(&m.from)).to_string();
        if !leaving.insert((dir.clone(), k)) || (id.ino != 0 && !files.insert((id.dev, id.ino))) {
            return Err(twice());
        }
        froms.push(dir);
        idents.push(id);
    }
    let mut given = HashSet::new();
    let mut needs_temporary = vec![];
    for (m, from_dir) in moves.iter().zip(&froms) {
        let (dir, k, n) = place(&m.to)?;
        if dir != *from_dir {
            return Err(fail("not in the same folder", &m.from));
        }
        check_new_name(&n).map_err(|e| fail(e, &m.to))?;
        let key = (dir, k);
        if !given.insert(key.clone()) {
            return Err(crate::msg!("rename-problem-duplicate", "Another file would get the same name.").into());
        }
        let goes = leaving.contains(&key);
        if std::fs::symlink_metadata(&m.to).is_ok() && !goes {
            return Err(crate::msg!("move-taken", "{name} already exists there.", name = n).into());
        }
        needs_temporary.push(goes);
    }
    Ok(Checked { idents, needs_temporary })
}

/// In tests: stop the process at the `n`-th step of a rename transaction (journal written, each
/// rename, notes moved, library saved, journal removed), as a crash or a power cut would.
#[cfg(test)]
pub(crate) mod crash {
    use std::sync::atomic::{AtomicUsize, Ordering};
    pub static AT: AtomicUsize = AtomicUsize::new(0);
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    pub fn point() {
        let at = AT.load(Ordering::SeqCst);
        if at != 0 && SEEN.fetch_add(1, Ordering::SeqCst) + 1 == at {
            std::process::exit(86);
        }
    }
}

#[inline]
fn crash_point() {
    #[cfg(test)]
    crash::point();
}

/// Do these renames: all of them, or none (everything done is put back when one fails). See the
/// module's documentation. The journal of `tx` lists every step first.
pub fn execute(moves: &[Move], tx: &Tx) -> Executed {
    execute_with(moves, tx, &|_, _| {}, &|a, b| rename_no_replace(a, b))
}

/// `execute` with a progress callback `step(done, total)` and the rename to use (tests make it
/// fail on purpose).
pub fn execute_with(moves: &[Move], tx: &Tx, step: &dyn Fn(usize, usize), rename: &dyn Fn(&Path, &Path) -> std::io::Result<()>) -> Executed {
    let mut out = Executed::default();
    if moves.is_empty() {
        return out;
    }
    let checked = match check(moves) {
        Ok(c) => c,
        Err(e) => {
            out.error = Some(e);
            return out;
        }
    };
    let temps: Vec<Option<String>> = moves
        .iter()
        .zip(&checked.needs_temporary)
        .enumerate()
        .map(|(i, (m, t))| if *t { dir_and_name(&m.to).map(|(d, _)| join(&d, &format!(".albumcraft-rename-{}-{i}.part", tx.id))) } else { None })
        .collect();
    let steps: Vec<Step> = moves
        .iter()
        .zip(&temps)
        .zip(&checked.idents)
        .map(|((m, t), id)| Step { from: m.from.clone(), temporary: t.clone(), to: m.to.clone(), ident: *id })
        .collect();
    if let Err(e) = tx.write(&steps) {
        out.error = Some(e);
        return out;
    }
    crash_point();
    // where each file is: 0 at `from`, 1 at its temporary name, 2 at `to`
    let mut at = vec![0u8; moves.len()];
    let total = moves.len() + temps.iter().filter(|t| t.is_some()).count();
    let mut applied = Vec::with_capacity(total);
    let mut error = None;
    // first out of the way, then the moves that need no temporary name, then the others home
    'work: for pass in 0..3 {
        for (i, m) in moves.iter().enumerate() {
            let (a, b, next) = match (pass, &temps[i]) {
                (0, Some(t)) => (m.from.as_str(), t.as_str(), 1),
                (1, None) => (m.from.as_str(), m.to.as_str(), 2),
                (2, Some(t)) => (t.as_str(), m.to.as_str(), 2),
                _ => continue,
            };
            if let Err(e) = rename(Path::new(a), Path::new(b)) {
                error = Some(fail(e, &m.from));
                break 'work;
            }
            applied.push((i, a, b, at[i], next));
            at[i] = next;
            crash_point();
            step(applied.len(), total);
        }
    }
    if let Some(e) = error {
        for (i, from, to, previous, next) in applied.into_iter().rev() {
            // If a later step for this file could not be reversed, it is still at that
            // later location. Leave the journal to recover it by identity.
            if at[i] == next && rename(Path::new(to), Path::new(from)).is_ok() {
                at[i] = previous;
            }
        }
        out.error = Some(e);
        for (i, m) in moves.iter().enumerate() {
            let residual = match at[i] {
                1 => temps[i].as_ref(),
                2 => Some(&m.to),
                _ => None,
            };
            if let Some(now) = residual {
                out.stranded.push((now.clone(), m.from.clone()));
            }
        }
        if !out.stranded.is_empty() {
            out.journal = tx.journal_path().map(|j| j.to_string_lossy().into_owned());
        }
        return out;
    }
    out.done = moves.to_vec();
    out.idents = checked.idents;
    out
}

/// The files that could not be put back, for the user.
pub fn stranded_text(ex: &Executed) -> Option<String> {
    if ex.stranded.is_empty() {
        return None;
    }
    let list: Vec<String> = ex.stranded.iter().take(10).map(|(now, name)| format!("{} → {}", crate::files::name_of(now), crate::files::name_of(name))).collect();
    Some(
        crate::msg!(
            "rename-stranded",
            "Some files could not be put back: {list}. The list is in {journal}.",
            list = list.join(", "),
            journal = ex.journal.clone().unwrap_or_default()
        )
        .into(),
    )
}

/// Rename files as one transaction and move their notes with them; the window and the commands
/// both use this. The journal is written before the first rename; the notes, the record of the
/// renames (`Store.rename_log`) and anything `with_store` adds are saved with the library
/// (`Host::commit`), and only then is the journal removed. `undoes` names the transaction this
/// one puts back (an Undo). The library is scanned again when anything moved.
pub fn apply(host: &mut dyn crate::commands::Host, moves: &[Move], undoes: Option<&str>, with_store: &mut dyn FnMut(&mut crate::library::Store, &Executed)) -> Executed {
    let refuse = |e: String| Executed { error: Some(e), ..Default::default() };
    // a rename is recorded with the library: without one saved, nothing could finish or undo it
    let Some(library) = host.library_file() else {
        return refuse(crate::msg!("rename-no-library", "Renaming needs a library that is saved: nothing was renamed.").into());
    };
    if let Err(e) = notes_free(host.store(), moves) {
        return refuse(e);
    }
    let dir = crate::rename_tx::journal_dir(&library);
    let tx = match Tx::begin(Some(dir), &library.to_string_lossy()) {
        Ok(tx) => tx,
        Err(e) => return Executed { error: Some(e), ..Default::default() },
    };
    let mut ex = host.rename_files(moves, &tx);
    if ex.done.is_empty() {
        if ex.stranded.is_empty() { tx.finish() } else { tx.keep() }
        return ex;
    }
    let pairs: Vec<(String, String)> = ex.done.iter().map(|m| (m.from.clone(), m.to.clone())).collect();
    let all = ex.done.len() == moves.len();
    {
        let store = host.store_mut();
        store.renamed(&pairs);
        let moves: Vec<Done> = ex.done.iter().zip(&ex.idents).map(|(m, id)| Done { from: m.from.clone(), to: m.to.clone(), ident: *id, sidecar: m.sidecar }).collect();
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        if let Some(of) = undoes
            && all
            && let Some(r) = store.rename_log.iter_mut().find(|r| r.id == of)
        {
            r.undone_by = Some(tx.id.clone());
        }
        let live = crate::rename_tx::journals(&library);
        crate::rename_tx::log_keeping(&mut store.rename_log, Record { id: tx.id.clone(), at, moves, undoes: undoes.map(str::to_string), ..Default::default() }, &|id| live.contains(id));
        with_store(store, &ex);
    }
    host.moved(&pairs);
    crash_point();
    let committed = host.commit();
    crash_point();
    host.rescan();
    match committed {
        Ok(()) if ex.stranded.is_empty() => {
            ex.transaction = Some(tx.id.clone());
            tx.finish();
            crash_point();
        }
        Ok(()) => {
            ex.transaction = Some(tx.id.clone());
            tx.keep();
        }
        Err(e) => {
            ex.journal = tx.journal_path().map(|j| j.to_string_lossy().into_owned());
            ex.error.get_or_insert(crate::msg!("rename-not-saved", "The files were renamed but the library could not be saved ({error}): AlbumCraft finishes it when it starts again.", error = e).into());
            tx.keep();
        }
    }
    ex
}

/// No picture is renamed to a name the library keeps notes for (`Store::claims_in`), unless that
/// name leaves in the same batch: they would be taken over, or overwritten.
fn notes_free(store: &crate::library::Store, moves: &[Move]) -> Result<(), String> {
    let leaving: HashSet<&str> = moves.iter().map(|m| m.from.as_str()).collect();
    let dirs: HashSet<String> = moves.iter().filter_map(|m| dir_and_name(&m.to).map(|(d, _)| d)).collect();
    let claimed = store.claims_in(&dirs);
    match moves.iter().find(|m| !m.sidecar && claimed.contains(&m.to) && !leaving.contains(m.to.as_str())) {
        Some(m) => Err(crate::msg!("rename-notes-there", "The library keeps notes for {name} (a picture once there): nothing was renamed.", name = crate::files::name_of(&m.to)).into()),
        None => Ok(()),
    }
}

/// Put back the transaction `id` (Undo), checked by `rename_tx::undo_check`: only a rename the
/// library recorded, each file still the one renamed, a changed sidecar only when
/// `accept_sidecars`.
pub fn undo(host: &mut dyn crate::commands::Host, id: &str, accept_sidecars: bool, with_store: &mut dyn FnMut(&mut crate::library::Store, &Executed)) -> Result<Executed, Refused> {
    let moves = {
        let in_library = |k: &str| host.find(k).is_some();
        crate::rename_tx::undo_check(&host.store().rename_log, id, accept_sidecars, &in_library)?
    };
    // the camera's counter goes back with the files, in the same save, as the record says
    let counter = host.store().rename_log.iter().find(|r| r.id == id).and_then(|r| r.counter.clone());
    let total = moves.len();
    let mut restored = None;
    let mut ex = apply(host, &moves, Some(id), &mut |store, ex| {
        if let Some(c) = &counter
            && ex.done.len() == total
        {
            restored = Some(crate::camera_numbers::put_back(&mut store.camera_profiles, c));
        }
        with_store(store, ex);
    });
    ex.counter_restored = if counter.is_some() { Some(restored.unwrap_or(false)) } else { None };
    Ok(ex)
}

/// The chosen pictures and the other pictures of their groups, as `plan` finds them (a stack's raw
/// file, JPEG and Live Photo video; not sidecars): camera numbering reads the camera information
/// of each, so a stack whose files disagree is held back even when only its cover was chosen.
pub fn with_companions(keys: &[String], snap: &Snapshot) -> Vec<String> {
    let wanted: HashSet<(String, String)> = keys.iter().filter_map(|k| dir_and_name(k)).map(|(d, n)| (d, crate::stacks::name_key(split_name(&n).0))).collect();
    let mut out = keys.to_vec();
    let mut seen: HashSet<String> = keys.iter().cloned().collect();
    for d in dirs_of(keys) {
        for e in snap.dirs.get(&d).map(Vec::as_slice).unwrap_or_default() {
            if e.is_file && is_picture(split_name(&e.name).1) && wanted.contains(&(d.clone(), crate::stacks::name_key(split_name(&e.name).0))) {
                let p = join(&d, &e.name);
                if seen.insert(p.clone()) {
                    out.push(p);
                }
            }
        }
    }
    out
}

/// The groups (folder, name without its extension as stacks compare it, `stacks::name_key`) of
/// the pictures a plan renames: a raw file and its JPEG are one group, counted once.
pub fn renamed_groups(plan: &Plan) -> HashSet<(String, String)> {
    plan.rows
        .iter()
        .filter(|r| r.status.moves() && r.role != Role::Sidecar)
        .filter_map(|r| dir_and_name(&r.from).map(|(d, n)| (d, crate::stacks::name_key(split_name(&n).0))))
        .collect()
}

/// `apply` for a plan, with camera numbering when `numbering` (the profile and how the plan
/// numbered the pictures) is given: the camera's counter moves forward only when every file
/// was renamed, only by the pictures renamed, in the same save as the renames, and the change
/// is kept in the transaction's record for its Undo. Shared by the window and the commands.
pub fn apply_numbered(host: &mut dyn crate::commands::Host, plan: &Plan, numbering: Option<(u32, &crate::camera_numbers::Numbered)>) -> Executed {
    apply_counting(host, &plan.moves(), &renamed_groups(plan), numbering)
}

/// `apply_numbered` for moves and the groups (folder, stem) they rename.
pub(crate) fn apply_counting(host: &mut dyn crate::commands::Host, moves: &[Move], groups: &HashSet<(String, String)>, numbering: Option<(u32, &crate::camera_numbers::Numbered)>) -> Executed {
    let total = moves.len();
    let mut change = None;
    let mut ex = apply(host, moves, None, &mut |store, ex| {
        if let Some((id, n)) = numbering
            && ex.error.is_none()
            && ex.done.len() == total
        {
            change = crate::camera_numbers::advance(&mut store.camera_profiles, id, &n.only(groups), groups.len(), "rename");
            if let Some(r) = store.rename_log.last_mut() {
                r.counter = change.clone();
            }
        }
    });
    ex.counter = change;
    ex
}

/// The moves that put renamed files back, for tests that call `execute` directly.
#[cfg(test)]
fn undo_moves(done: &[Move]) -> Vec<Move> {
    done.iter().rev().map(Move::back).collect()
}

/// The folders' paths under which `PathBuf` would differ from the key (`dir_and_name` round
/// trip), for tests.
#[cfg(test)]
fn p(dir: &Path, name: &str) -> String {
    dir.join(name).to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::Host;

    /// `execute` as one transaction without a journal (only the renames are looked at).
    fn run(moves: &[Move]) -> Executed {
        execute(moves, &Tx::begin(None, "").unwrap())
    }

    fn rule(find: &str, replace: &str) -> Rule {
        Rule { find: find.into(), replace: replace.into(), ..Default::default() }
    }

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("albumcraft-rename-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn files(dir: &Path, names: &[&str]) -> Vec<String> {
        names
            .iter()
            .map(|n| {
                std::fs::write(dir.join(n), n.as_bytes()).unwrap();
                p(dir, n)
            })
            .collect()
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    fn snap_of(dir: &Path) -> Snapshot {
        snapshot(&[dir.to_string_lossy().into_owned()])
    }

    /// The listing a plan sees, without disk: names in one folder.
    fn fake(dir: &str, list: &[&str]) -> Snapshot {
        let mut s = Snapshot::default();
        s.dirs.insert(dir.into(), list.iter().map(|n| Entry { name: n.to_string(), is_file: true, len: 1, modified: 1, id: 0 }).collect());
        s
    }

    fn fk(dir: &str, name: &str) -> String {
        Path::new(dir).join(name).to_string_lossy().into_owned()
    }

    fn row<'a>(plan: &'a Plan, name: &str) -> &'a Row {
        plan.rows.iter().find(|r| r.from_name() == name).unwrap_or_else(|| panic!("no row {name}: {plan:#?}"))
    }

    #[test]
    fn replacing_is_literal_and_case_sensitive_by_default() {
        assert_eq!(replace_all("DSC_8333", "DSC_", "DZZ301", false), "DZZ3018333");
        assert_eq!(replace_all("dsc_8333", "DSC_", "DZZ301", false), "dsc_8333");
        assert_eq!(replace_all("dsc_8333", "DSC_", "DZZ301", true), "DZZ3018333");
        // the replacement exactly as typed
        assert_eq!(replace_all("DZZ3018333", "DZZ", "dzZ", false), "dzZ3018333");
        // literal: no patterns
        assert_eq!(replace_all("a.b*c", ".b*", "_", false), "a_c");
        assert_eq!(replace_all("aaaa", "aa", "b", false), "bb");
        assert_eq!(replace_all("abc", "", "x", false), "abc");
    }

    #[test]
    fn unicode_names_keep_their_letters() {
        assert_eq!(replace_all("Été à Ölberg", "été", "Hiver", true), "Hiver à Ölberg");
        assert_eq!(replace_all("Été à Ölberg", "été", "Hiver", false), "Été à Ölberg");
        assert_eq!(replace_all("ÖLBERG-Ölberg", "ölberg", "Œ", true), "Œ-Œ");
        assert_eq!(replace_all("写真_001", "写真", "旅行", false), "旅行_001");
        // a match never cuts a character
        assert_eq!(replace_all("ééé", "É", "e", true), "eee");
    }

    #[test]
    fn extensions_are_normalized_only_when_asked() {
        let r = Rule { lowercase_extension: true, ..Default::default() };
        assert_eq!(new_name("DSC_1.JPG", &r), "DSC_1.jpg");
        assert_eq!(new_name("DSC_1.JPG", &Rule::default()), "DSC_1.JPG");
        let j = Rule { jpeg_to_jpg: true, ..Default::default() };
        assert_eq!(new_name("a.JPEG", &j), "a.JPG");
        assert_eq!(new_name("a.jpeg", &j), "a.jpg");
        assert_eq!(new_name("a.Jpeg", &j), "a.jpg");
        assert_eq!(new_name("a.NEF", &j), "a.NEF");
        assert_eq!(new_name("a.JPEG", &Rule { jpeg_to_jpg: true, lowercase_extension: true, ..Default::default() }), "a.jpg");
        // only the stem is searched
        assert_eq!(new_name("jpg.jpg", &rule("jpg", "x")), "x.jpg");
        assert_eq!(new_name("noext", &rule("no", "with")), "withext");
        assert_eq!(split_name(".hidden"), (".hidden", None));
    }

    #[test]
    fn presets_are_saved_by_name() {
        let mut v = vec![];
        assert!(save_preset(&mut v, "  ", &rule("a", "b")).is_err());
        save_preset(&mut v, "Nikon", &rule("DSC_", "DZZ301")).unwrap();
        save_preset(&mut v, "nikon", &rule("DSC_", "DZZ302")).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(find_preset(&v, "NIKON").unwrap().rule.replace, "DZZ302");
    }

    #[test]
    fn the_plan_finds_companions_and_both_kinds_of_sidecar() {
        let d = "/p";
        let s = fake(d, &["DSC_1.JPG", "DSC_1.NEF", "DSC_1.NEF.xmp", "DSC_1.xmp", "DSC_2.JPG", "other.txt"]);
        let plan = plan(&[fk(d, "DSC_1.JPG")], &Rule { lowercase_extension: true, ..rule("DSC_", "DZZ301") }, &s);
        assert_eq!(row(&plan, "DSC_1.JPG").to_name(), "DZZ3011.jpg");
        assert_eq!(row(&plan, "DSC_1.JPG").role, Role::Picture);
        assert_eq!(row(&plan, "DSC_1.NEF").to_name(), "DZZ3011.nef");
        assert_eq!(row(&plan, "DSC_1.NEF").role, Role::Companion);
        assert_eq!(row(&plan, "DSC_1.NEF.xmp").to_name(), "DZZ3011.nef.xmp");
        assert_eq!(row(&plan, "DSC_1.xmp").to_name(), "DZZ3011.xmp");
        assert!(plan.rows.iter().all(|r| r.from_name() != "DSC_2.JPG"));
        assert_eq!(plan.counts(), Counts { renamed: 4, unchanged: 0, skipped: 0 });
        // one group: the same number for both
        assert!(plan.rows.iter().all(|r| r.group == plan.rows[0].group));
    }

    /// A folder's files are grouped as stacks group them (`stacks::name_key`): a raw file whose
    /// name is written in another case is the JPEG's companion, and both kinds of sidecar follow.
    #[test]
    fn stacks_are_grouped_as_stacks_find_them() {
        let d = "/p";
        let s = fake(d, &["DSC_1.JPG", "dsc_1.NEF", "dsc_1.NEF.xmp", "Dsc_1.xmp", "IMG_2.JPG", "IMG_2.MOV", "IMG_2.JPG.xmp"]);
        // both pictures chosen, in either case: one group, each file once
        let plan = plan(&[fk(d, "DSC_1.JPG"), fk(d, "dsc_1.NEF")], &Rule { ignore_case: true, ..rule("dsc_", "Trip-") }, &s);
        assert_eq!(plan.rows.len(), 4, "{plan:#?}");
        assert!(plan.rows.iter().all(|r| r.group == plan.rows[0].group && r.status == Status::Rename), "{plan:#?}");
        assert_eq!(row(&plan, "DSC_1.JPG").to_name(), "Trip-1.JPG");
        assert_eq!(row(&plan, "dsc_1.NEF").to_name(), "Trip-1.NEF");
        assert_eq!(row(&plan, "dsc_1.NEF.xmp").to_name(), "Trip-1.NEF.xmp");
        assert_eq!(row(&plan, "Dsc_1.xmp").to_name(), "Trip-1.xmp");
        // the JPEG alone: its raw file is still its companion
        let plan = super::plan(&[fk(d, "DSC_1.JPG")], &Rule { ignore_case: true, ..rule("dsc_", "Trip-") }, &s);
        assert_eq!(row(&plan, "dsc_1.NEF").role, Role::Companion);
        // a replacement that keeps the case of what it doesn't match: photo.xmp takes the name
        // of the stack's cover (the JPEG) when no picture is written exactly like it
        let plan = super::plan(&[fk(d, "DSC_1.JPG")], &rule("_1", "_7"), &s);
        assert_eq!(row(&plan, "DSC_1.JPG").to_name(), "DSC_7.JPG");
        assert_eq!(row(&plan, "dsc_1.NEF").to_name(), "dsc_7.NEF");
        assert_eq!(row(&plan, "Dsc_1.xmp").to_name(), "DSC_7.xmp");
        // a photo and its Live Photo video (a picture of the library in builds with videos)
        let plan = super::plan(&[fk(d, "IMG_2.JPG")], &rule("IMG", "Phone"), &s);
        assert_eq!(row(&plan, "IMG_2.JPG.xmp").to_name(), "Phone_2.JPG.xmp");
        if crate::video::is_video_extension("mov") {
            assert_eq!(row(&plan, "IMG_2.MOV").to_name(), "Phone_2.MOV");
            assert_eq!(row(&plan, "IMG_2.MOV").role, Role::Companion);
        } else {
            assert!(plan.rows.iter().all(|r| r.from_name() != "IMG_2.MOV"));
        }
    }

    /// A rule that would give a stack's files names that are no longer one name holds the stack
    /// back whole, sidecars included: it would otherwise be two stacks sharing one `photo.xmp`.
    #[test]
    fn a_rule_that_would_split_a_stack_holds_it_back() {
        let d = "/p";
        let s = fake(d, &["DSC_1.JPG", "dsc_1.NEF", "DSC_1.xmp", "DSC_2.JPG"]);
        let plan = plan(&[fk(d, "DSC_1.JPG"), fk(d, "DSC_2.JPG")], &rule("DSC", "Trip"), &s);
        assert_eq!(row(&plan, "DSC_1.JPG").status, Status::Skipped(Problem::Split));
        assert_eq!(row(&plan, "dsc_1.NEF").status, Status::Skipped(Problem::Split));
        assert_eq!(row(&plan, "DSC_1.xmp").status, Status::Skipped(Problem::Group));
        assert!(plan.rows.iter().filter(|r| r.from_name().starts_with("DSC_1") || r.from_name().starts_with("dsc_1")).all(|r| r.to == r.from));
        assert_eq!(row(&plan, "DSC_2.JPG").to_name(), "Trip_2.JPG");
        assert_eq!(plan.moves().len(), 1);
    }

    /// A new name that other files already have with another extension would put the picture in
    /// their stack and give it their `photo.xmp`: refused, as is one name given to two groups.
    /// A rename that keeps the name (the extension only) is not affected.
    #[test]
    fn a_rename_never_joins_another_stack() {
        let d = "/p";
        let s = fake(d, &["a.jpg", "a.jpg.xmp", "b.NEF", "b.xmp", "IMG.JPG", "IMG.psd", "IMG.xmp"]);
        let plan = plan(&[fk(d, "a.jpg")], &rule("a", "b"), &s);
        assert_eq!(row(&plan, "a.jpg").status, Status::Skipped(Problem::NameInUse));
        assert_eq!(row(&plan, "a.jpg.xmp").status, Status::Skipped(Problem::Group));
        assert!(plan.moves().is_empty());
        // two groups given one name: q1.jpg and qq1.nef would both be 1.*
        let s2 = fake(d, &["q1.jpg", "qq1.nef", "q2.jpg"]);
        let plan = super::plan(&[fk(d, "q1.jpg"), fk(d, "qq1.nef"), fk(d, "q2.jpg")], &Rule { find: "q".into(), ..Default::default() }, &s2);
        assert_eq!(row(&plan, "q1.jpg").status, Status::Skipped(Problem::NameInUse));
        assert_eq!(row(&plan, "qq1.nef").status, Status::Skipped(Problem::NameInUse));
        assert_eq!(row(&plan, "q2.jpg").to_name(), "2.jpg");
        // the name kept, only the extension written in lower case: its own psd and photo.xmp stay
        let plan = super::plan(&[fk(d, "IMG.JPG")], &Rule { lowercase_extension: true, ..Default::default() }, &s);
        assert_eq!(row(&plan, "IMG.JPG").status, Status::CaseOnly);
        assert_eq!(row(&plan, "IMG.JPG").to_name(), "IMG.jpg");
    }

    #[test]
    fn a_sidecar_shared_with_another_file_holds_the_group() {
        // whose notes IMG.xmp holds can't be told: renamed without it, the picture would read
        // its notes as removed at the next scan (Astra-6.3 audit)
        let d = "/p";
        let s = fake(d, &["IMG.jpg", "IMG.psd", "IMG.xmp", "IMG.jpg.xmp"]);
        let plan = plan(&[fk(d, "IMG.jpg")], &rule("IMG", "Trip"), &s);
        assert_eq!(row(&plan, "IMG.xmp").status, Status::Skipped(Problem::SharedSidecar));
        assert_eq!(row(&plan, "IMG.jpg").status, Status::Skipped(Problem::Group));
        assert_eq!(row(&plan, "IMG.jpg.xmp").status, Status::Skipped(Problem::Group));
        assert!(plan.moves().is_empty());
        assert!(plan.rows.iter().all(|r| r.from_name() != "IMG.psd"));
        // without the other file the group goes, its photo.xmp with it
        let s = fake(d, &["IMG.jpg", "IMG.xmp"]);
        let alone = super::plan(&[fk(d, "IMG.jpg")], &rule("IMG", "Trip"), &s);
        assert_eq!(row(&alone, "IMG.xmp").to_name(), "Trip.xmp");
    }

    #[test]
    fn taken_names_hold_back_the_whole_group() {
        let d = "/p";
        let s = fake(d, &["A_1.jpg", "A_1.nef", "B_1.NEF", "A_2.jpg"]);
        let plan = plan(&[fk(d, "A_1.jpg"), fk(d, "A_2.jpg")], &rule("A_", "B_"), &s);
        // B_1.nef is taken (B_1.NEF, other case), and B_1.jpg would join B_1.NEF's stack: the
        // JPEG stays with its raw file
        assert_eq!(row(&plan, "A_1.nef").status, Status::Skipped(Problem::Taken));
        assert_eq!(row(&plan, "A_1.jpg").status, Status::Skipped(Problem::NameInUse));
        assert_eq!(row(&plan, "A_1.jpg").to, row(&plan, "A_1.jpg").from);
        assert_eq!(row(&plan, "A_2.jpg").status, Status::Rename);
    }

    #[test]
    fn names_given_twice_and_invalid_names_are_refused() {
        let d = "/p";
        let s = fake(d, &["a1.jpg", "A1.jpg", "x.jpg", "y.jpg", "z.jpg"]);
        let keys: Vec<String> = ["a1.jpg", "A1.jpg"].iter().map(|n| fk(d, n)).collect();
        let plan1 = plan(&keys, &Rule { find: "a".into(), replace: "b".into(), ignore_case: true, ..Default::default() }, &s);
        assert!(plan1.rows.iter().all(|r| r.status == Status::Skipped(Problem::Duplicate)), "{plan1:#?}");
        for bad in ["a/b", "a\\b", "", " x", "x:", "x?"] {
            let p = plan(&[fk(d, "x.jpg")], &rule("x", bad), &s);
            assert!(matches!(p.rows[0].status, Status::Skipped(Problem::Invalid(_))), "{bad:?}: {p:#?}");
        }
        // a file that stays keeps its name taken, step by step: y → z is taken only once z stays
        let p = plan(&[fk(d, "y.jpg"), fk(d, "z.jpg")], &Rule { find: "y".into(), replace: "z".into(), ..Default::default() }, &s);
        assert_eq!(row(&p, "y.jpg").status, Status::Skipped(Problem::Taken));
        assert_eq!(row(&p, "z.jpg").status, Status::Unchanged);
    }

    #[test]
    fn missing_sample_and_unchanged_pictures_are_reported() {
        let d = "/p";
        let s = fake(d, &["a.jpg"]);
        let keys = vec![fk(d, "gone.jpg"), format!("{}3", crate::imaging::SAMPLE_PREFIX), fk(d, "a.jpg")];
        let plan = plan(&keys, &rule("zzz", "y"), &s);
        assert_eq!(row(&plan, "gone.jpg").status, Status::Skipped(Problem::Missing));
        assert_eq!(row(&plan, "a.jpg").status, Status::Unchanged);
        assert!(plan.rows.iter().any(|r| r.status == Status::Skipped(Problem::NotLocal)));
        assert!(plan.moves().is_empty());
    }

    #[test]
    fn swaps_cycles_and_case_only_changes_are_planned() {
        let d = "/p";
        let s = fake(d, &["a.jpg", "b.jpg", "DZZ1.jpg"]);
        let swap = Rule { find: "a".into(), replace: "b".into(), ..Default::default() };
        // a → b while b stays: taken
        assert_eq!(row(&plan(&[fk(d, "a.jpg")], &swap, &s), "a.jpg").status, Status::Skipped(Problem::Taken));
        let case = plan(&[fk(d, "DZZ1.jpg")], &rule("DZZ", "dzZ"), &s);
        assert_eq!(case.rows[0].status, Status::CaseOnly);
    }

    #[test]
    fn renames_never_replace_a_file() {
        let d = temp("noreplace");
        let k = files(&d, &["a.jpg", "b.jpg"]);
        assert!(rename_no_replace(Path::new(&k[0]), Path::new(&k[1])).is_err());
        assert_eq!(std::fs::read(&k[1]).unwrap(), b"b.jpg");
        rename_no_replace(Path::new(&k[0]), &d.join("c.jpg")).unwrap();
        assert_eq!(names(&d), ["b.jpg", "c.jpg"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// A disk with neither a no-replace rename nor hard links (FAT and exFAT on Windows) is
    /// refused rather than checked then renamed: something made between the two would be lost.
    #[test]
    fn disks_without_a_safe_rename_are_refused() {
        let d = temp("nolinks");
        let k = files(&d, &["a.jpg", "b.jpg"]);
        let no_links = |_: &Path, _: &Path| Err(std::io::Error::from(std::io::ErrorKind::Unsupported));
        let e = link_then_unlink(Path::new(&k[0]), &d.join("c.jpg"), &no_links).unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::Unsupported);
        assert_eq!(names(&d), ["a.jpg", "b.jpg"], "nothing moved");
        // a name taken at that very moment: the hard link says so, nothing is replaced
        let taken = |_: &Path, _: &Path| Err(std::io::Error::from(std::io::ErrorKind::AlreadyExists));
        assert_eq!(link_then_unlink(Path::new(&k[0]), Path::new(&k[1]), &taken).unwrap_err().kind(), std::io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&k[1]).unwrap(), b"b.jpg");
        // the hard-link way on a disk that has them
        link_then_unlink(Path::new(&k[0]), &d.join("c.jpg"), &|a, b| std::fs::hard_link(a, b)).unwrap();
        assert_eq!(names(&d), ["b.jpg", "c.jpg"]);
        assert!(link_then_unlink(&d.join("c.jpg"), Path::new(&k[1]), &|a, b| std::fs::hard_link(a, b)).is_err());
        assert_eq!(std::fs::read(&k[1]).unwrap(), b"b.jpg");
        let _ = std::fs::remove_dir_all(&d);
    }

    /// The same file twice in a list (twice by name, by two spellings of its folder, or by two
    /// hard links) and names that aren't full paths are refused before anything moves.
    #[test]
    fn aliases_and_duplicates_are_refused() {
        let d = temp("alias");
        let k = files(&d, &["a.jpg", "b.jpg"]);
        let mv = |from: &str, to: &str| {
            let e = entry_of(Path::new(from)).unwrap_or_default();
            Move { from: from.into(), to: to.into(), len: e.len, modified: e.modified, id: 0, sidecar: false }
        };
        let twice = [mv(&k[0], &p(&d, "x.jpg")), mv(&k[0], &p(&d, "y.jpg"))];
        assert!(run(&twice).error.is_some());
        // the same folder spelled another way
        let other = format!("{}/./a.jpg", d.display());
        assert!(run(&[mv(&other, &p(&d, "x.jpg"))]).error.is_some(), "not a plain full path");
        #[cfg(unix)]
        {
            let link = d.join("sub");
            std::os::unix::fs::symlink(&d, &link).unwrap();
            let via = link.join("a.jpg").to_string_lossy().into_owned();
            assert!(run(&[mv(&k[0], &p(&d, "x.jpg")), mv(&via, &p(&d, "y.jpg"))]).error.is_some(), "one folder under two names");
            std::fs::remove_file(&link).unwrap();
            // two names of one file
            std::fs::hard_link(&k[0], d.join("c.jpg")).unwrap();
            assert!(run(&[mv(&k[0], &p(&d, "x.jpg")), mv(&p(&d, "c.jpg"), &p(&d, "y.jpg"))]).error.is_some(), "one file under two names");
            std::fs::remove_file(d.join("c.jpg")).unwrap();
            // a link is not renamed
            std::os::unix::fs::symlink(&k[1], d.join("l.jpg")).unwrap();
            let l = p(&d, "l.jpg");
            let m = Move { from: l.clone(), to: p(&d, "z.jpg"), len: 0, modified: 0, id: 0, sidecar: false };
            assert!(run(&[m]).error.is_some());
            std::fs::remove_file(d.join("l.jpg")).unwrap();
        }
        assert!(run(&[mv("a.jpg", "x.jpg")]).error.is_some(), "a relative path");
        assert_eq!(names(&d), ["a.jpg", "b.jpg"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn files_and_sidecars_are_renamed_together() {
        let d = temp("together");
        let k = files(&d, &["DSC_8333.JPG", "DSC_8333.NEF", "DSC_8333.NEF.xmp", "DSC_8333.xmp", "DSC_8334.JPG"]);
        let r = Rule { lowercase_extension: true, ..rule("DSC_", "DZZ301") };
        let plan = plan(&k[..1], &r, &snap_of(&d));
        let ex = run(&plan.moves());
        assert!(ex.error.is_none() && ex.stranded.is_empty(), "{ex:?}");
        assert_eq!(names(&d), ["DSC_8334.JPG", "DZZ3018333.jpg", "DZZ3018333.nef", "DZZ3018333.nef.xmp", "DZZ3018333.xmp"]);
        assert_eq!(std::fs::read(d.join("DZZ3018333.jpg")).unwrap(), b"DSC_8333.JPG", "the content is the same file");
        // a case-only rename afterwards
        let k2 = vec![p(&d, "DZZ3018333.jpg")];
        let plan2 = plan_of(&k2, &rule("DZZ", "dzZ"), &d);
        assert!(plan2.rows.iter().filter(|r| r.role != Role::Sidecar).all(|r| r.status == Status::CaseOnly), "{plan2:#?}");
        let ex = run(&plan2.moves());
        assert!(ex.error.is_none(), "{ex:?}");
        assert_eq!(names(&d), ["DSC_8334.JPG", "dzZ3018333.jpg", "dzZ3018333.nef", "dzZ3018333.nef.xmp", "dzZ3018333.xmp"]);
        // and back (Undo)
        let ex2 = run(&undo_moves(&ex.done));
        assert!(ex2.error.is_none(), "{ex2:?}");
        assert_eq!(names(&d), ["DSC_8334.JPG", "DZZ3018333.jpg", "DZZ3018333.nef", "DZZ3018333.nef.xmp", "DZZ3018333.xmp"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    fn plan_of(keys: &[String], r: &Rule, d: &Path) -> Plan {
        plan(keys, r, &snap_of(d))
    }

    #[test]
    fn swaps_and_cycles_go_through_temporary_names() {
        let d = temp("cycle");
        let k = files(&d, &["a.jpg", "b.jpg", "c.jpg"]);
        let m = |a: usize, b: usize| {
            let e = entry_of(Path::new(&k[a])).unwrap();
            Move { from: k[a].clone(), to: k[b].clone(), len: e.len, modified: e.modified, id: 0, sidecar: false }
        };
        // a → b → c → a
        let ex = run(&[m(0, 1), m(1, 2), m(2, 0)]);
        assert!(ex.error.is_none(), "{ex:?}");
        assert_eq!(std::fs::read(&k[1]).unwrap(), b"a.jpg");
        assert_eq!(std::fs::read(&k[2]).unwrap(), b"b.jpg");
        assert_eq!(std::fs::read(&k[0]).unwrap(), b"c.jpg");
        assert_eq!(names(&d), ["a.jpg", "b.jpg", "c.jpg"], "nothing temporary left");
        // Undo turns it back
        let ex2 = run(&undo_moves(&ex.done));
        assert!(ex2.error.is_none(), "{ex2:?}");
        for (i, n) in ["a.jpg", "b.jpg", "c.jpg"].iter().enumerate() {
            assert_eq!(std::fs::read(&k[i]).unwrap(), n.as_bytes());
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn stale_plans_and_new_files_are_refused_before_anything_moves() {
        let d = temp("stale");
        let k = files(&d, &["a.jpg", "b.jpg"]);
        let plan = plan_of(&k[..1], &rule("a", "c"), &d);
        // the file changed since the preview
        std::fs::write(&k[0], b"changed, longer").unwrap();
        let ex = run(&plan.moves());
        assert!(ex.error.is_some() && ex.done.is_empty());
        // the new name taken since
        let plan = plan_of(&k[..1], &rule("a", "c"), &d);
        std::fs::write(d.join("c.jpg"), b"new").unwrap();
        let ex = run(&plan.moves());
        assert!(ex.error.is_some() && ex.done.is_empty());
        assert_eq!(std::fs::read(d.join("c.jpg")).unwrap(), b"new");
        assert_eq!(names(&d), ["a.jpg", "b.jpg", "c.jpg"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn rollback_of_a_chain_puts_everything_back() {
        let d = std::env::temp_dir().join(format!("albumcraft-review-chain-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let k: Vec<String> = ["a.jpg", "b.jpg", "e.jpg", "f.jpg"].iter().map(|n| { std::fs::write(d.join(n), n.as_bytes()).unwrap(); p(&d, n) }).collect();
        let mv = |a: usize, to: &str| { let e = entry_of(Path::new(&k[a])).unwrap(); Move { from: k[a].clone(), to: p(&d, to), len: e.len, modified: e.modified, id: 0, sidecar: false } };
        // chains a→b→x and e→f→y; the 6th rename (the last one home) fails
        let moves = [mv(0, "b.jpg"), mv(1, "x.jpg"), mv(2, "f.jpg"), mv(3, "y.jpg")];
        let tx = Tx::begin(None, "").unwrap();
        let count = std::cell::Cell::new(0);
        let ex = execute_with(&moves, &tx, &|_, _| {}, &|a, b| {
            count.set(count.get() + 1);
            if count.get() == 6 { Err(std::io::Error::other("disk full")) } else { rename_no_replace(a, b) }
        });
        assert!(ex.done.is_empty(), "partial rename after a failure");
    }

    struct FailingRename {
        host: crate::commands::Headless,
        fail_at: usize,
        block_rollback_at: Option<usize>,
    }

    impl Host for FailingRename {
        fn store(&self) -> &crate::library::Store { &self.host.store }
        fn store_mut(&mut self) -> &mut crate::library::Store { &mut self.host.store }
        fn photos(&self) -> &[crate::library::Photo] { &self.host.photos }
        fn folders(&self) -> &[crate::library::Folder] { &self.host.folders }
        fn find(&self, key: &str) -> Option<usize> { self.host.find(key) }
        fn smart_pictures(&mut self, id: u32) -> Vec<usize> { self.host.smart_pictures(id) }
        fn rescan(&mut self) { self.host.rescan(); }
        fn file_gps(&mut self) -> &HashMap<String, Option<crate::geo::LatLon>> { self.host.file_gps() }
        fn library_file(&self) -> Option<PathBuf> { Some(self.host.path.clone()) }
        fn commit(&mut self) -> Result<(), String> { self.host.save() }

        fn rename_files(&mut self, moves: &[Move], tx: &Tx) -> Executed {
            let count = std::cell::Cell::new(0);
            execute_with(moves, tx, &|_, _| {}, &|from, to| {
                count.set(count.get() + 1);
                if count.get() == self.fail_at || Some(count.get()) == self.block_rollback_at {
                    return Err(std::io::Error::other("injected failure"));
                }
                rename_no_replace(from, to)
            })
        }
    }

    fn rollback_fixture(dir: &Path, names: &[(&str, &str)], fail_at: usize) -> (FailingRename, Vec<Move>) {
        let pics = dir.join("photos");
        std::fs::create_dir(&pics).unwrap();
        let mut host = crate::commands::Headless::open(dir.join("library.json")).unwrap();
        host.store.roots.push(p(dir, "photos"));
        let moves = names.iter().map(|(from, to)| {
            let key = p(&pics, from);
            std::fs::write(&key, from.as_bytes()).unwrap();
            host.store.meta.entry(key.clone()).or_default().caption = from.to_string();
            let e = entry_of(Path::new(&key)).unwrap();
            Move { from: key, to: p(&pics, to), len: e.len, modified: e.modified, id: 0, sidecar: from.ends_with(".xmp") }
        }).collect();
        host.save().unwrap();
        (FailingRename { host, fail_at, block_rollback_at: None }, moves)
    }

    #[test]
    fn rollback_at_every_step_restores_files_and_catalogue() {
        for (pairs, steps) in [
            (&[("a.jpg", "b.jpg"), ("b.jpg", "x.jpg"), ("e.jpg", "f.jpg"), ("f.jpg", "y.jpg")][..], 6),
            (&[("a.jpg", "b.jpg"), ("b.jpg", "a.jpg")][..], 4),
            (&[("a.jpg", "b.jpg"), ("b.jpg", "c.jpg"), ("c.jpg", "a.jpg")][..], 6),
            (&[("Case.jpg", "case.jpg"), ("Case.jpg.xmp", "case.jpg.xmp")][..], 4),
            // a raw + JPEG stack with both kinds of sidecar, and a Live Photo pair
            (&[("DSC_1.JPG", "Trip-1.JPG"), ("dsc_1.NEF", "Trip-1.NEF"), ("dsc_1.NEF.xmp", "Trip-1.NEF.xmp"), ("DSC_1.xmp", "Trip-1.xmp"), ("IMG_2.JPG", "Phone-2.JPG"), ("IMG_2.MOV", "Phone-2.MOV"), ("IMG_2.JPG.xmp", "Phone-2.JPG.xmp")][..], 7),
            // a stack renamed in case only (through temporary names)
            (&[("DSC_1.JPG", "dsc_1.JPG"), ("DSC_1.NEF", "dsc_1.NEF"), ("DSC_1.xmp", "dsc_1.xmp")][..], 6),
        ] {
            for step in 1..=steps {
                let dir = tempfile::tempdir().unwrap();
                let (mut h, moves) = rollback_fixture(dir.path(), pairs, step);
                let library = std::fs::read(&h.host.path).unwrap();
                let ex = apply(&mut h, &moves, None, &mut |_, _| panic!("must not commit"));
                assert!(ex.error.is_some() && ex.done.is_empty() && ex.stranded.is_empty() && ex.transaction.is_none(), "step {step}: {ex:?}");
                assert_eq!(names(&dir.path().join("photos")).len(), pairs.len());
                for (from, _) in pairs {
                    let key = p(&dir.path().join("photos"), from);
                    assert_eq!(std::fs::read(&key).unwrap(), from.as_bytes());
                    assert_eq!(h.host.store.meta[&key].caption, *from);
                }
                assert_eq!(std::fs::read(&h.host.path).unwrap(), library);
                assert!(h.host.store.rename_log.is_empty());
                assert!(names(&crate::rename_tx::journal_dir(&h.host.path)).is_empty());
            }
        }
    }

    #[test]
    fn rolling_back_numbered_files_keeps_the_saved_camera_counter() {
        use crate::camera_numbers::{Counter, Numbered, Profile};

        let pairs = [("a.jpg", "b.jpg"), ("b.jpg", "x.jpg"), ("e.jpg", "f.jpg"), ("f.jpg", "y.jpg")];
        let dir = tempfile::tempdir().unwrap();
        let (mut h, moves) = rollback_fixture(dir.path(), &pairs, 6);
        let before = Counter { cycle: 1, frame: 9999, taken: Some(100) };
        let after = Counter { cycle: 2, frame: 4, taken: Some(200) };
        h.host.store.camera_profiles.push(Profile { id: 1, counter: Some(before), ..Profile::default() });
        h.host.save().unwrap();
        let library = std::fs::read(&h.host.path).unwrap();
        let group = (p(dir.path(), "photos"), "a".to_string());
        let numbered = Numbered { before: Some(before), after: Some(after), places: [(group.clone(), after)].into(), ..Numbered::default() };
        let groups = [group].into();
        let ex = apply_counting(&mut h, &moves, &groups, Some((1, &numbered)));
        assert!(ex.error.is_some() && ex.stranded.is_empty() && ex.done.is_empty() && ex.counter.is_none(), "{ex:?}");
        for m in &moves {
            assert_eq!(std::fs::read(&m.from).unwrap(), crate::files::name_of(&m.from).as_bytes());
        }
        assert_eq!(std::fs::read(&h.host.path).unwrap(), library);
        let reopened = crate::commands::Headless::open(h.host.path.clone()).unwrap();
        assert_eq!(reopened.store.camera_profiles[0].counter, Some(before));
        assert!(reopened.store.camera_profiles[0].history.is_empty());
        assert!(reopened.store.rename_log.is_empty());

        h.fail_at = usize::MAX;
        let retry = apply_counting(&mut h, &moves, &groups, Some((1, &numbered)));
        assert!(retry.error.is_none(), "{retry:?}");
        let reopened = crate::commands::Headless::open(h.host.path.clone()).unwrap();
        assert_eq!(reopened.store.camera_profiles[0].counter, Some(after));
        assert_eq!(reopened.store.rename_log.len(), 1);
    }

    #[test]
    fn rollback_failure_at_final_name_keeps_uncommitted_journal() {
        let dir = tempfile::tempdir().unwrap();
        let (mut h, moves) = rollback_fixture(dir.path(), &[("a.jpg", "b.jpg"), ("b.jpg", "x.jpg"), ("e.jpg", "f.jpg"), ("f.jpg", "y.jpg")], 6);
        h.block_rollback_at = Some(7);
        let path = h.host.path.clone();
        let before = std::fs::read(&path).unwrap();
        let ex = apply(&mut h, &moves, None, &mut |_, _| panic!("must not commit a partial rollback"));
        assert!(ex.error.is_some() && ex.done.is_empty() && ex.transaction.is_none(), "{ex:?}");
        assert_eq!(ex.stranded.len(), 2, "{ex:?}");
        assert!(ex.stranded.contains(&(moves[0].to.clone(), moves[0].from.clone())));
        assert!(ex.stranded.contains(&(moves[1].to.clone(), moves[1].from.clone())));
        assert!(Path::new(ex.journal.as_ref().unwrap()).is_file());
        assert_eq!(std::fs::read(&path).unwrap(), before);
        let restored = crate::commands::Headless::open(path.clone()).unwrap();
        for m in moves {
            assert_eq!(std::fs::read(&m.from).unwrap(), crate::files::name_of(&m.from).as_bytes());
            assert_eq!(restored.store.meta[&m.from].caption, crate::files::name_of(&m.from));
        }
        assert!(restored.store.rename_log.is_empty());
        assert!(names(&crate::rename_tx::journal_dir(&path)).is_empty());
    }

    /// A stack's rename fails half way and putting it back fails too: nothing is committed, the
    /// journal stays, and the next start (`Headless::open` recovers) gives every file of the
    /// stack its name, bytes and notes back, and the stack its chosen cover.
    #[test]
    fn a_stack_left_half_renamed_is_put_back_at_the_next_start() {
        let dir = tempfile::tempdir().unwrap();
        let pairs = [("DSC_1.JPG", "Trip-1.JPG"), ("dsc_1.NEF", "Trip-1.NEF"), ("dsc_1.NEF.xmp", "Trip-1.NEF.xmp"), ("DSC_1.xmp", "Trip-1.xmp")];
        let (mut h, moves) = rollback_fixture(dir.path(), &pairs, 4);
        let cover = moves[1].from.clone();
        h.host.store.stack_covers = vec![cover.clone()];
        h.host.save().unwrap();
        // the 4th rename fails; putting back the 3rd (call 5) fails too
        h.block_rollback_at = Some(5);
        let path = h.host.path.clone();
        let before = std::fs::read(&path).unwrap();
        let ex = apply(&mut h, &moves, None, &mut |_, _| panic!("must not commit a partial rollback"));
        assert!(ex.error.is_some() && ex.done.is_empty() && ex.transaction.is_none(), "{ex:?}");
        assert!(!ex.stranded.is_empty(), "{ex:?}");
        assert!(Path::new(ex.journal.as_ref().unwrap()).is_file());
        // nothing was committed: the library file is as it was, chosen cover included
        assert_eq!(std::fs::read(&path).unwrap(), before, "the library is not saved");
        let restored = crate::commands::Headless::open(path.clone()).unwrap();
        for m in &moves {
            assert_eq!(std::fs::read(&m.from).unwrap(), crate::files::name_of(&m.from).as_bytes());
            assert!(!Path::new(&m.to).exists());
            assert_eq!(restored.store.meta[&m.from].caption, crate::files::name_of(&m.from));
        }
        // the cover still names the raw file, which recovery put back under that name
        assert_eq!(restored.store.stack_covers, vec![cover.clone()]);
        assert!(Path::new(&cover).is_file());
        assert!(restored.store.rename_log.is_empty());
        assert!(names(&crate::rename_tx::journal_dir(&path)).is_empty());
    }

    #[test]
    fn a_failure_half_way_puts_everything_back() {
        let d = temp("fail");
        let k = files(&d, &["a.jpg", "b.jpg", "c.jpg"]);
        let mv = |a: usize, to: &str| {
            let e = entry_of(Path::new(&k[a])).unwrap();
            Move { from: k[a].clone(), to: p(&d, to), len: e.len, modified: e.modified, id: 0, sidecar: false }
        };
        // swap a and b, c → d; the fourth rename fails
        let moves = [mv(0, "b.jpg"), mv(1, "a.jpg"), mv(2, "d.jpg")];
        let jd = temp("fail-journal");
        let tx = Tx::begin(Some(jd.clone()), "lib").unwrap();
        let count = std::cell::Cell::new(0);
        let ex = execute_with(&moves, &tx, &|_, _| {}, &|a, b| {
            count.set(count.get() + 1);
            if count.get() == 4 { Err(std::io::Error::other("disk full")) } else { rename_no_replace(a, b) }
        });
        assert!(ex.error.as_deref().is_some_and(|e| e.contains("disk full")), "{ex:?}");
        assert!(ex.done.is_empty() && ex.stranded.is_empty(), "{ex:?}");
        assert_eq!(names(&d), ["a.jpg", "b.jpg", "c.jpg"]);
        for (i, n) in ["a.jpg", "b.jpg", "c.jpg"].iter().enumerate() {
            assert_eq!(std::fs::read(&k[i]).unwrap(), n.as_bytes());
        }
        // when even putting back fails, the files left under temporary names are listed, with
        // the journal
        tx.finish();
        let tx = Tx::begin(Some(jd.clone()), "lib").unwrap();
        let count = std::cell::Cell::new(0);
        let ex = execute_with(&moves, &tx, &|_, _| {}, &|a, b| {
            count.set(count.get() + 1);
            if count.get() >= 3 { Err(std::io::Error::other("unplugged")) } else { rename_no_replace(a, b) }
        });
        assert_eq!(ex.stranded.len(), 2, "{ex:?}");
        let journal = ex.journal.clone().unwrap();
        assert!(std::fs::read_to_string(&journal).unwrap().contains("a.jpg"));
        assert!(stranded_text(&ex).unwrap().contains(&journal));
        // the next start puts them back from the journal (nothing was saved with the library)
        let id = tx.id.clone();
        tx.keep();
        let r = crate::rename_tx::recover(&jd, "lib", &[], &[]);
        assert_eq!(r.finished, 1, "{:?}", r.kept);
        assert_eq!(names(&d), ["a.jpg", "b.jpg", "c.jpg"]);
        for (i, n) in ["a.jpg", "b.jpg", "c.jpg"].iter().enumerate() {
            assert_eq!(std::fs::read(&k[i]).unwrap(), n.as_bytes());
        }
        assert!(names(&jd).is_empty(), "journal and lock removed");
        let _ = (id, std::fs::remove_dir_all(&jd));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn undo_refuses_to_replace_a_file_made_since() {
        let d = temp("undo");
        let k = files(&d, &["a.jpg"]);
        let ex = run(&plan_of(&k, &rule("a", "b"), &d).moves());
        assert_eq!(ex.done.len(), 1);
        std::fs::write(&k[0], b"a newer a.jpg").unwrap();
        let back = run(&undo_moves(&ex.done));
        assert!(back.error.is_some() && back.done.is_empty());
        assert_eq!(std::fs::read(&k[0]).unwrap(), b"a newer a.jpg");
        assert!(d.join("b.jpg").is_file());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// How fast planning is (`cargo test --release -p albumcraft-core rename_speed -- --ignored --nocapture`).
    #[test]
    #[ignore]
    fn rename_speed() {
        for n in [1_000usize, 10_000] {
            let d = "/p";
            let mut list: Vec<String> = vec![];
            for i in 0..n {
                list.push(format!("DSC_{i:05}.JPG"));
                if i % 2 == 0 {
                    list.push(format!("DSC_{i:05}.NEF"));
                    list.push(format!("DSC_{i:05}.NEF.xmp"));
                }
            }
            let refs: Vec<&str> = list.iter().map(String::as_str).collect();
            let s = fake(d, &refs);
            let keys: Vec<String> = (0..n).map(|i| fk(d, &format!("DSC_{i:05}.JPG"))).collect();
            let r = Rule { lowercase_extension: true, ..rule("DSC_", "DZZ301") };
            let t = std::time::Instant::now();
            let p = plan(&keys, &r, &s);
            let planned = t.elapsed();
            let t = std::time::Instant::now();
            let fp = p.fingerprint();
            println!("{n} pictures, {} files: plan {:?}, fingerprint {:?} ({fp}), {:?}", list.len(), planned, t.elapsed(), p.counts());
        }
    }
}
