//! An Immich server as AlbumCraft's library.
//!
//! `Engine` keeps a mirror of the account's library (`albumcraft_immich::sync::Mirror`, read
//! from the sync stream and saved in `<data dir>/AlbumCraft/immich/<connection>/`), answers for
//! its pictures through `remote::Source` (thumbnails, previews and originals fetched from the
//! server and cached in `<cache dir>/AlbumCraft/immich/<connection>/`), and turns the
//! server's notes into the window's: folders by month, ratings, favourites (picks), captions,
//! tags, people and albums.
//!
//! What the server says reaches the window as changes (`Changes`): only the fields that
//! changed on the server since they were last sent. The window takes them on its own thread
//! (`take_changes`, after `Done::ServerChanged`), and its notes are compared with the same
//! record when it saves (`write.rs`): what differs is queued and sent to the server.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::{Duration, Instant};

use image::RgbaImage;
use serde::{Deserialize, Serialize};

pub use albumcraft_immich as api;
use api::sync::{Asset, Mirror};
use api::{Address, Auth, Client, Size};

use crate::library::{Album, Done, Flag, LibraryPart, Meta, ScannedFolder, Store};

pub mod copy;
pub mod edits;
pub mod people;
mod stream;
pub mod send;
mod journal;
mod write;
pub use write::{local_text, path_of as tag_path, Op};

/// The tag that stands for AlbumCraft's reject mark (Immich has none that keeps the picture).
pub const REJECT_TAG: &str = "albumcraft/rejected";

/// Seconds between two readings of the sync stream while the window is open.
const SYNC_EVERY: u64 = 30;
/// Seconds between two readings of the tags (one request per tag: slow, so seldom).
const TAGS_EVERY: u64 = 24 * 3600;
/// New pictures in one sync whose tags are asked for one by one (more: all tags are read).
const NEW_TAGS_MAX: usize = 500;
/// Pause between two tag requests, to stay gentle with the server.
const TAG_PAUSE: Duration = Duration::from_millis(200);
/// Size the cache of downloaded originals is kept under.
const ORIGINALS_MAX: u64 = 2 << 30;
/// Size the cache of previews is kept under.
const PREVIEWS_MAX: u64 = 1 << 30;
/// Lines applied to the mirror at a time (the lock is held only that long).
const BATCH: usize = 2000;
/// The sync stream's type for faces.
/// Sync positions are reset by the type of line (`SyncEntityType`), not of request.
const FACES_TYPE: &str = "AssetFaceV3";
const ASSETS_TYPE: &str = "AssetV2";

/// The server account the user signed in to, kept in the library's settings (no secret here).
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Account {
    /// As shown and typed, e.g. `https://demo.immich.app`.
    pub address: String,
    pub user_id: String,
    pub user_name: String,
    pub user_email: String,
}

impl Account {
    /// The short name of the connection, used in picture keys and folder names:
    /// `demo.immich.app`, `192.168.1.10_2283`.
    pub fn connection(&self) -> String {
        connection_of(&self.address)
    }
}

pub fn connection_of(address: &str) -> String {
    let rest = address.split_once("://").map(|(_, r)| r).unwrap_or(address);
    let mut s: String = rest.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '-') { c.to_ascii_lowercase() } else { '_' }).collect();
    while s.ends_with('_') {
        s.pop();
    }
    if s.is_empty() { "server".into() } else { s }
}

/// The folder of one account's notes and mirror: `<data dir>/AlbumCraft/immich/<connection>/<user>`
/// (another user of the same server has a library of their own).
fn data_dir(a: &Account) -> Option<PathBuf> {
    Some(dirs::data_dir()?.join("AlbumCraft").join("immich").join(a.connection()).join(user_folder(a)))
}

fn cache_dir(a: &Account) -> Option<PathBuf> {
    Some(dirs::cache_dir()?.join("AlbumCraft").join("immich").join(a.connection()))
}

fn user_folder(a: &Account) -> String {
    let s: String = a.user_id.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(64).collect();
    if s.is_empty() { "user".into() } else { s }
}

// ------------------------------------------------------------------ secrets

#[derive(Serialize, Deserialize)]
struct Secret {
    kind: String,
    value: String,
}

/// Keep the session token or API key, readable only by the user (on Unix: mode 0600).
pub fn save_secret(account: &Account, auth: &Auth) -> Result<(), String> {
    save_secret_in(&data_dir(account).ok_or("no data folder")?, auth)
}

fn save_secret_in(dir: &Path, auth: &Auth) -> Result<(), String> {
    let s = match auth {
        Auth::ApiKey(k) => Secret { kind: "key".into(), value: k.clone() },
        Auth::Session(t) => Secret { kind: "session".into(), value: t.clone() },
    };
    let bytes = serde_json::to_vec(&s).map_err(|e| e.to_string())?;
    write_private(&dir.join("secret.json"), &bytes)
}

pub fn load_secret(account: &Account) -> Option<Auth> {
    load_secret_in(&data_dir(account)?)
}

fn load_secret_in(dir: &Path) -> Option<Auth> {
    let bytes = std::fs::read(dir.join("secret.json")).ok()?;
    let s: Secret = serde_json::from_slice(&bytes).ok()?;
    match s.kind.as_str() {
        "key" => Some(Auth::ApiKey(s.value)),
        "session" => Some(Auth::Session(s.value)),
        _ => None,
    }
}

pub fn forget_secret(account: &Account) {
    if let Some(d) = data_dir(account) {
        let _ = std::fs::remove_file(d.join("secret.json"));
    }
}

/// Write atomically, and on Unix readable by the user only.
fn write_private(path: &Path, bytes: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let dir = path.parent().ok_or("no folder")?;
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let tmp = path.with_extension("tmp");
    let write = || -> std::io::Result<()> {
        let mut opts = std::fs::OpenOptions::new();
        opts.write(true).create(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts.open(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        std::fs::rename(&tmp, path)
    };
    write().map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("{}: {e}", path.display())
    })
}

// ------------------------------------------------------------------ signing in

/// Check the server and sign in with a password (blocking: call off the window's thread).
/// The password is used for this one call only.
pub fn sign_in(typed_address: &str, email: &str, password: &str) -> Result<(Account, Auth), api::Error> {
    let address = Address::parse(typed_address)?;
    let client = Client::new(address.clone(), None);
    let info = client.server_info()?;
    if !info.features.password_login {
        return Err(api::Error::NoPasswordLogin);
    }
    let signed = client.login(email.trim(), password)?;
    let account = Account { address: address.web, user_id: signed.user.id, user_name: signed.user.name, user_email: signed.user.email };
    Ok((account, signed.auth))
}

/// End the session on the server. (Immich's sync stream refuses API keys, so signing in is
/// always with a password: the session token is what is kept.)
pub fn sign_out(account: &Account) {
    if let (Ok(address), Some(auth @ Auth::Session(_))) = (Address::parse(&account.address), load_secret(account)) {
        let _ = Client::new(address, Some(auth)).logout();
    }
    forget_secret(account);
}

// ------------------------------------------------------------------ notes sent to the window

/// The notes the server holds for a picture, as AlbumCraft names them.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct ServerNote {
    pub flag: Flag,
    pub rating: u8,
    pub caption: String,
    pub tags: Vec<String>,
    pub people: Vec<String>,
    /// The edit recipe (`edits.rs`), with Immich's own edits taken in.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub edits: Vec<crate::imaging::EditOp>,
    /// The recipe is of a newer AlbumCraft: neither shown nor written.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub edits_newer: bool,
}

/// What changed on the server for one picture: only the fields given.
#[derive(Default, Clone, Debug, PartialEq)]
pub struct NoteChange {
    pub flag: Option<Flag>,
    pub rating: Option<u8>,
    pub caption: Option<String>,
    pub tags: Option<Vec<String>>,
    pub people: Option<Vec<String>>,
    pub edits: Option<Vec<crate::imaging::EditOp>>,
    /// The new edits come from a crop or turn made in an Immich app.
    pub edits_from_immich: bool,
}

impl NoteChange {
    /// Keep a newer local edit made while the legacy catalogue waited for resynchronization.
    fn keep_local_edits(&mut self, baseline: Option<&ServerNote>, current: Option<&Meta>) {
        let empty_note = ServerNote::default();
        let empty_meta = Meta::default();
        let baseline = baseline.unwrap_or(&empty_note);
        let current = current.unwrap_or(&empty_meta);
        if current.flag != baseline.flag { self.flag = None; }
        if current.rating != baseline.rating { self.rating = None; }
        if current.caption != baseline.caption { self.caption = None; }
        if current.tags != baseline.tags { self.tags = None; }
        if current.people != baseline.people { self.people = None; }
        if current.edits != baseline.edits { self.edits = None; }
    }

    fn between(old: Option<&ServerNote>, new: &ServerNote) -> Option<NoteChange> {
        let d = ServerNote::default();
        let old = old.unwrap_or(&d);
        let c = NoteChange {
            flag: (old.flag != new.flag).then_some(new.flag),
            rating: (old.rating != new.rating).then_some(new.rating),
            caption: (old.caption != new.caption).then(|| new.caption.clone()),
            tags: (old.tags != new.tags).then(|| new.tags.clone()),
            people: (old.people != new.people).then(|| new.people.clone()),
            edits: (!new.edits_newer && old.edits != new.edits).then(|| new.edits.clone()),
            edits_from_immich: false,
        };
        (c != NoteChange::default()).then_some(c)
    }

    /// Put the changed fields into the window's notes of the picture.
    pub fn apply(&self, m: &mut crate::library::Meta) {
        if let Some(f) = self.flag {
            m.flag = f;
        }
        if let Some(r) = self.rating {
            m.rating = r.min(crate::library::MAX_RATING);
        }
        if let Some(c) = &self.caption {
            m.caption = c.clone();
        }
        if let Some(t) = &self.tags {
            m.tags = t.clone();
        }
        if let Some(p) = &self.people {
            m.people = p.clone();
        }
        if let Some(e) = &self.edits {
            m.edits = e.clone();
        }
    }
}

/// An album as the server has it now; `was` is the name it had when last sent (to find it in
/// the window when it was renamed).
#[derive(Clone, Debug)]
pub struct AlbumChange {
    pub was: Option<String>,
    pub album: Album,
}

/// The server's changes since they were last sent to the window.
#[derive(Default, Debug)]
pub struct Changes {
    pub replace_server_albums: bool,
    /// The window can save its edits against a current baseline again.
    pub reconciled: bool,
    pub notes: Vec<(String, NoteChange)>,
    pub albums: Vec<AlbumChange>,
    /// Names of albums removed on the server.
    pub removed_albums: Vec<String>,
    /// The tag hierarchy (tag, the tag it is under) as the server's tag paths give it.
    pub tag_parents: Vec<(String, String)>,
}

impl Changes {
    pub fn is_empty(&self) -> bool {
        !self.reconciled && !self.replace_server_albums && self.notes.is_empty() && self.albums.is_empty() && self.removed_albums.is_empty() && self.tag_parents.is_empty()
    }

    /// Apply changes in the same order to the live catalogue and its durable checkpoint.
    /// The window uses the removed indices to keep its current album selection in step.
    pub fn apply_to(&self, meta: &mut HashMap<String, Meta>, albums: &mut Vec<Album>, tag_parents: &mut BTreeMap<String, String>) -> Vec<usize> {
        for (key, change) in &self.notes {
            change.apply(meta.entry(key.clone()).or_default());
        }
        let find_album = |albums: &[Album], name: &str| albums.iter().position(|a| a.server && a.name == name);
        let mut removed = vec![];
        if self.replace_server_albums {
            let mut index = 0;
            albums.retain(|album| {
                if album.server {
                    removed.push(index);
                    false
                } else {
                    index += 1;
                    true
                }
            });
            albums.extend(self.albums.iter().map(|change| change.album.clone()));
        }
        for name in &self.removed_albums {
            if let Some(i) = find_album(albums, name) {
                albums.remove(i);
                removed.push(i);
            }
        }
        for change in self.albums.iter().filter(|_| !self.replace_server_albums) {
            let at = change.was.as_ref().and_then(|name| find_album(albums, name))
                .or_else(|| find_album(albums, &change.album.name));
            match at {
                Some(i) => albums[i] = change.album.clone(),
                None => albums.push(change.album.clone()),
            }
        }
        for (child, parent) in &self.tag_parents {
            tag_parents.entry(child.clone()).or_insert_with(|| parent.clone());
        }
        removed
    }

}

/// What was sent to the window last (saved, so a restart sends only what changed since).
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct Sent {
    notes: BTreeMap<String, ServerNote>,
    /// album id → (name, keys)
    albums: BTreeMap<String, (String, Vec<String>)>,
    tag_parents: BTreeMap<String, String>,
    /// Unix seconds of the last complete reading of the tags.
    tags_read: i64,
    /// The date taken and place last written, by picture key (the server has no field that
    /// says these were set in AlbumCraft).
    written: BTreeMap<String, write::Written>,
    /// Counts the changes given to the window (`take_changes`); the window saves the count it
    /// has applied with its notes (`LibraryPart::server_generation`), so a window that closed
    /// before saving them is known at the next start (`check_given`).
    generation: u64,
    /// The window's notes are older than this record: nothing is compared with them until the
    /// server's notes were given to it again (the record was emptied for that).
    unsynced: bool,
}

/// The queue and the notes used to produce it are one checkpoint (`writes.json`); what
/// happens to the queue between two checkpoints is in the journal (`journal.rs`).
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
struct WriteState {
    sent: Sent,
    queue: write::Queue,
    /// A request that is not safe to send twice may have reached Immich: it is looked up on
    /// the server before being sent again (`Engine::recover`).
    in_flight: Vec<u64>,
    /// When each of those was sent, and what had its name on the server before.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    begun: BTreeMap<u64, journal::Begun>,
    notes: Option<LibraryPart>,
    awaiting_readback: bool,
    /// The ID-keyed album checkpoint was already restored before opening the window.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    recovered_albums: bool,
    /// Save album edits against their recovered baseline before applying newer server albums.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    save_recovered_album_edits: bool,
    /// The separate legacy files may describe different saves even at the same generation.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    legacy_queue: bool,
    /// Counts the checkpoints written: the journal names the one it follows.
    epoch: u64,
}

impl WriteState {
    fn interrupted_detail(&self) -> Option<String> {
        let seq = self.in_flight.first()?;
        let index = self.queue.ops.binary_search_by_key(seq, |(seq, _)| *seq).ok()?;
        self.queue.ops.get(index)?.1.recovery_detail()
    }
}

// ------------------------------------------------------------------ status

/// How the connection is doing, for the status bar.
#[derive(Clone, Debug, Default)]
pub struct Status {
    pub syncing: bool,
    /// The last sync worked (false also before the first one).
    pub online: bool,
    pub error: Option<String>,
    pub write_error: Option<String>,
    pub interrupted_write: bool,
    pub interrupted_detail: Option<String>,
    /// The sign-in is no longer valid: the user must sign in again.
    pub signed_out: bool,
    pub pictures: usize,
    /// Tags read so far / to read, while they are being read.
    pub tags: Option<(usize, usize)>,
    /// Changes waiting to be sent.
    pub waiting: usize,
}

// ------------------------------------------------------------------ the engine

pub struct Engine {
    pub account: Account,
    conn: String,
    client: Client,
    mirror: RwLock<Mirror>,
    mirror_dirty: AtomicBool,
    writes: Mutex<WriteState>,
    sending: Mutex<()>,
    write_lock: Mutex<Option<std::fs::File>>,
    /// The journal of the checkpoint last written (None: the next change writes a checkpoint).
    journal: Mutex<Option<journal::Journal>>,
    /// Unix seconds at which the last complete sync started (`Engine::recover`).
    synced_at: std::sync::atomic::AtomicI64,
    status: Mutex<Status>,
    /// Sync now rather than at the next tick (the window asked for a rescan).
    poke: AtomicBool,
    /// The server refused to send the text it read in pictures (a version before OCR).
    no_ocr: AtomicBool,
    /// Parts of server videos read lately (shared by every reader of them).
    chunks: Arc<stream::Chunks>,
    /// Pictures of external libraries whose file was asked for this run (not asked again).
    paths_asked: Mutex<BTreeSet<String>>,
    data: Option<PathBuf>,
    cache: Option<PathBuf>,
    /// One original downloaded at a time per picture.
    downloading: Mutex<BTreeSet<String>>,
    /// Send the queue now rather than at the next try.
    send_now: AtomicBool,
    /// Pictures written to lately, and when (`write.rs`: left alone a moment).
    recent: Mutex<HashMap<String, Instant>>,
}

impl Engine {
    /// The engine for a signed-in account: the mirror as last saved (works offline).
    pub fn open(account: Account) -> Result<Arc<Engine>, String> {
        let data = data_dir(&account).ok_or("no data folder for Immich synchronization")?;
        let cache = cache_dir(&account);
        Self::open_in(account, Some(data), cache)
    }

    /// `open` with its folders given (None: nothing saved or cached; the tests).
    fn open_in(account: Account, data: Option<PathBuf>, cache: Option<PathBuf>) -> Result<Arc<Engine>, String> {
        let auth = data.as_deref().and_then(load_secret_in);
        Self::open_with(account, auth, data, cache)
    }

    /// An engine that keeps nothing on disk (an empty mirror, a queue in memory), signed in
    /// as the account is: for sending this computer's pictures (`send.rs`) while the server's
    /// own engine, if any, keeps its files to itself.
    pub fn detached(account: &Account) -> Result<Arc<Engine>, String> {
        let auth = load_secret(account).ok_or_else(|| crate::msg!("immich-not-signed-in", "Sign in to the Immich server first.").to_string())?;
        Self::open_with(account.clone(), Some(auth), None, None)
    }

    fn open_with(account: Account, auth: Option<Auth>, data: Option<PathBuf>, cache: Option<PathBuf>) -> Result<Arc<Engine>, String> {
        let conn = account.connection();
        let address = Address::parse(&account.address).map_err(|e| e.to_string())?;
        let write_lock = data.as_deref().map(lock_write_state).transpose()?;
        let mut journal = None;
        let (mut mirror, mut writes) = if let Some(dir) = &data {
            let mirror = read_state(&dir.join("mirror.json"))?.unwrap_or_default();
            let journal_path = dir.join("writes.journal");
            let writes = match read_state::<WriteState>(&dir.join("writes.json"))? {
                Some(mut writes) => {
                    match journal::read(&journal_path, writes.epoch)? {
                        Some(replay) if replay.current => {
                            for record in &replay.records {
                                writes.apply(record);
                            }
                            journal = Some(replay.end);
                        }
                        _ => journal = Some(0),
                    }
                    writes
                }
                None => {
                    if journal::read(&journal_path, 0)?.is_some_and(|r| !r.records.is_empty()) {
                        return Err(write_state_error("writes.journal has changes but writes.json is missing"));
                    }
                    let queue = read_state::<write::Queue>(&dir.join("queue.json"))?.unwrap_or_default();
                    let sent = read_state::<Sent>(&dir.join("sent.json"))?;
                    if sent.is_none() && !queue.ops.is_empty() {
                        return Err(write_state_error("queue.json has changes but sent.json is missing"));
                    }
                    let legacy_queue = !queue.ops.is_empty();
                    // an older version made albums and people without a mark before sending:
                    // each is looked up on the server before it is made (`Engine::recover`)
                    let in_flight = queue.ops.iter().filter_map(|(seq, op)| op.uncertain().then_some(*seq)).collect();
                    WriteState { sent: sent.unwrap_or_default(), queue, legacy_queue, in_flight, ..WriteState::default() }
                }
            };
            if !writes.queue.valid() {
                return Err(write_state_error("invalid sequence numbers in the Immich queue"));
            }
            let mut active = BTreeSet::new();
            if writes.in_flight.iter().any(|seq| !active.insert(*seq) || !writes.queue.contains(*seq)) {
                return Err(write_state_error("invalid in-flight sequence numbers in the Immich queue"));
            }
            (mirror, writes)
        } else {
            (Mirror::default(), WriteState::default())
        };
        // the journal to append to: as read (a cut last line removed), or a new one when it
        // belonged to an older checkpoint; None (before any checkpoint): the first change writes one
        let journal = match (&data, journal) {
            (Some(dir), Some(end)) if end > 0 => journal::Journal::open(&dir.join("writes.journal"), end).ok(),
            (Some(dir), Some(_)) => journal::Journal::create(&dir.join("writes.journal"), writes.epoch).ok(),
            _ => None,
        };
        mirror.me = account.user_id.clone();
        writes.in_flight.retain(|seq| writes.queue.ops.iter().any(|(id, op)| id == seq && op.uncertain()));
        let in_flight = writes.in_flight.clone();
        writes.begun.retain(|seq, _| in_flight.contains(seq));
        writes.queue.protected.clone_from(&writes.in_flight);
        let status = Status { signed_out: auth.is_none(), pictures: mirror.assets.values().filter(|a| shown(&mirror, a)).count(), waiting: writes.queue.ops.len(), interrupted_write: !writes.in_flight.is_empty(), interrupted_detail: writes.interrupted_detail(), write_error: (!writes.in_flight.is_empty()).then(|| write::uncertain_write().to_string()), ..Status::default() };
        Ok(Arc::new(Engine {
            account,
            client: Client::new(address, auth),
            cache,
            conn,
            mirror: RwLock::new(mirror),
            mirror_dirty: AtomicBool::new(false),
            writes: Mutex::new(writes),
            sending: Mutex::new(()),
            write_lock: Mutex::new(write_lock),
            journal: Mutex::new(journal),
            synced_at: std::sync::atomic::AtomicI64::new(i64::MIN),
            status: Mutex::new(status),
            poke: AtomicBool::new(true),
            no_ocr: AtomicBool::new(false),
            paths_asked: Mutex::new(BTreeSet::new()),
            chunks: Arc::new(stream::Chunks::default()),
            data,
            downloading: Mutex::new(BTreeSet::new()),
            send_now: AtomicBool::new(true),
            recent: Mutex::new(HashMap::new()),
        }))
    }

    pub fn connection(&self) -> &str {
        &self.conn
    }

    /// The window's notes come from the same checkpoint as the write queue.
    /// Older installations keep their notes in a separate library.json.
    pub fn load_notes(&self) -> Result<LibraryPart, String> {
        if let Some(notes) = &self.writes.lock().unwrap_or_else(PoisonError::into_inner).notes {
            return Ok(notes.clone());
        }
        let dir = self.data.as_ref().ok_or("no data folder for Immich synchronization")?;
        let notes: Option<LibraryPart> = read_state(&dir.join("library.json"))?;
        let mut notes = notes.unwrap_or_default();
        for meta in notes.meta.values_mut() {
            meta.upgrade();
        }
        Ok(notes)
    }

    /// The folder that stands for the whole server (the library's one root).
    pub fn root(&self) -> String {
        format!("{}{}", crate::remote::PREFIX, self.conn)
    }

    pub fn status(&self) -> Status {
        self.status.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    fn set_status(&self, f: impl FnOnce(&mut Status)) {
        f(&mut self.status.lock().unwrap_or_else(PoisonError::into_inner));
    }

    /// Sync as soon as possible.
    pub fn poke(&self) {
        self.poke.store(true, Ordering::Relaxed);
    }

    /// The key of a picture: `immich://<connection>/<asset id>/<file name>`.
    pub fn key_of(&self, a: &Asset) -> String {
        let name: String = a.original_file_name.chars().map(|c| if matches!(c, '/' | '\\') || c.is_control() { '_' } else { c }).collect();
        let name = if name.is_empty() { "picture".to_string() } else { name };
        format!("{}{}/{}/{name}", crate::remote::PREFIX, self.conn, a.id)
    }

    /// The asset id in one of this server's keys.
    pub fn asset_of<'k>(&self, key: &'k str) -> Option<&'k str> {
        let rest = key.strip_prefix(crate::remote::PREFIX)?.strip_prefix(self.conn.as_str())?.strip_prefix('/')?;
        let id = rest.split('/').next()?;
        api::client::check_id(id).ok()?;
        Some(id)
    }

    /// The pictures as folders by month (newest first is the window's business), and what is
    /// known about each (shape, date taken), so the grid is laid out at once.
    pub fn folders(&self) -> (Vec<ScannedFolder>, crate::catalogue::KnownDetails) {
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let mut months: BTreeMap<String, Vec<(String, i64, u64)>> = BTreeMap::new();
        let mut known = vec![];
        let tops = library_tops(&m);
        for a in m.assets.values().filter(|a| shown(&m, a)) {
            let exif = m.exif.get(&a.id);
            let taken = taken_of(a);
            let month = a.local_date_time.as_deref().or(a.file_created_at.as_deref()).and_then(|t| t.get(..7)).filter(|t| t.len() == 7).unwrap_or("0000-00");
            let key = self.key_of(a);
            let bytes = exif.and_then(|e| e.file_size_in_byte).unwrap_or(0);
            known.push((key.clone(), crate::catalogue::Details { dims: dims_of(a, exif, m.plain_dims.get(&a.id).copied()), taken, secs: None }));
            // the account's pictures and its partners' shown in its timeline: by month; others'
            // (an album shared with it, a partner kept out of the timeline): one folder each
            let file_folder = a.library_id.as_ref().zip(m.paths.get(&a.id)).and_then(|(lib, path)| external_folder(tops.get(lib.as_str())?, path));
            let folder = if let Some(f) = file_folder.filter(|_| m.mine(a)) {
                // a file of an external library: its folder on the server
                format!("{}/{f}", self.root())
            } else if m.mine(a) || m.partner(&a.owner_id) == Some(true) {
                format!("{}/{month}", self.root())
            } else {
                format!("{}/{SHARED_FOLDER}{}", self.root(), folder_safe(&m.user_name(&a.owner_id).unwrap_or_else(|| a.owner_id.chars().take(8).collect())))
            };
            months.entry(folder).or_default().push((key, taken.unwrap_or(0), bytes));
        }
        (months.into_iter().collect(), known)
    }

    /// The server's notes of every shown picture, as AlbumCraft names them.
    fn server_notes(&self, m: &Mirror) -> BTreeMap<String, ServerNote> {
        // tags by picture, leaving out a tag when a tag under it is there too (a search by a
        // tag may also find the pictures of the tags under it)
        let mut by_asset: HashMap<&str, Vec<&str>> = HashMap::new();
        for (tag, ids) in &m.tagged {
            let Some(t) = m.tags.get(tag) else { continue };
            for id in ids {
                by_asset.entry(id.as_str()).or_default().push(t.value.as_str());
            }
        }
        // the named people on each picture, from its visible faces (one pass over the faces)
        let mut people: HashMap<&str, Vec<String>> = HashMap::new();
        for f in m.faces.values().filter(|f| f.deleted_at.is_none() && f.is_visible) {
            if let Some(p) = f.person_id.as_ref().and_then(|p| m.people.get(p)).filter(|p| !p.name.is_empty() && !p.is_hidden) {
                people.entry(f.asset_id.as_str()).or_default().push(p.name.clone());
            }
        }
        for names in people.values_mut() {
            names.sort();
            names.dedup();
        }
        // pictures with a recipe or Immich's own edits
        let edited: BTreeSet<&str> = m.edits.values().map(|e| e.asset_id.as_str()).chain(m.metadata.iter().filter(|(_, md)| md.contains_key(edits::KEY)).map(|(a, _)| a.as_str())).collect();
        m.assets
            .values()
            .filter(|a| shown(m, a))
            .map(|a| {
                let exif = m.exif.get(&a.id);
                let paths = by_asset.get(a.id.as_str()).cloned().unwrap_or_default();
                let rejected = paths.iter().any(|p| p.eq_ignore_ascii_case(REJECT_TAG));
                let mut tags: Vec<String> = paths
                    .iter()
                    .filter(|p| !p.eq_ignore_ascii_case(REJECT_TAG))
                    .filter(|p| !paths.iter().any(|q| q.len() > p.len() && q.starts_with(*p) && q.as_bytes().get(p.len()) == Some(&b'/')))
                    .map(|p| leaf(p).to_string())
                    .filter(|t| !t.is_empty())
                    .collect();
                tags.sort();
                tags.dedup();
                let note = ServerNote {
                    flag: if rejected { Flag::Reject } else if a.is_favorite { Flag::Pick } else { Flag::None },
                    rating: exif.and_then(|e| e.rating).map(|r| r.clamp(0, 5) as u8).unwrap_or(0),
                    caption: exif.and_then(|e| e.description.clone()).unwrap_or_default(),
                    tags,
                    people: people.get(a.id.as_str()).cloned().unwrap_or_default(),
                    ..Default::default()
                };
                let mut note = note;
                if edited.contains(a.id.as_str()) {
                    let e = edits::server_edits(m, &a.id, dims_of(a, exif, m.plain_dims.get(&a.id).copied()));
                    (note.edits, note.edits_newer) = (e.ops, e.newer);
                }
                (self.key_of(a), note)
            })
            .collect()
    }

    fn server_albums(&self, m: &Mirror) -> BTreeMap<String, (String, Vec<String>)> {
        let mut keys: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        for (album, asset) in &m.album_assets {
            if let Some(a) = m.assets.get(asset).filter(|a| shown(m, a)) {
                keys.entry(album.as_str()).or_default().push(self.key_of(a));
            }
        }
        // sorted: the order of an album's pictures is not the server's to say
        m.albums
            .values()
            .map(|al| {
                let mut k = keys.remove(al.id.as_str()).unwrap_or_default();
                k.sort();
                (al.id.clone(), (al.name.clone(), k))
            })
            .collect()
    }

    fn server_tag_parents(m: &Mirror) -> BTreeMap<String, String> {
        let mut out = BTreeMap::new();
        for t in m.tags.values() {
            let parts: Vec<&str> = t.value.split('/').filter(|p| !p.is_empty()).collect();
            if t.value.eq_ignore_ascii_case(REJECT_TAG) || parts.first().is_some_and(|p| p.eq_ignore_ascii_case("albumcraft")) {
                continue;
            }
            for w in parts.windows(2) {
                if let [parent, child] = w {
                    out.insert(child.to_string(), parent.to_string());
                }
            }
        }
        out
    }

    /// How many times the window was given changes (`take_changes`): saved with its notes.
    pub fn given(&self) -> u64 {
        self.writes.lock().unwrap_or_else(PoisonError::into_inner).sent.generation
    }

    /// The window's notes as last saved were given changes `window` times. Fewer than this
    /// record says (the window closed before saving what it was given): what was given is
    /// given again, and nothing is compared with the window's notes until then, or the notes
    /// it never saved would be taken for notes it removed, and removed on the server.
    pub fn check_given(&self, window: &mut LibraryPart) -> Result<(), String> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        if writes.sent.unsynced || (!writes.legacy_queue && writes.sent.generation == window.server_generation) {
            return Ok(());
        }
        let mut next = writes.clone();
        let pending = {
            let mirror = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            write::Pending::of(&next.queue, &mirror)
        };
        let mut recovered = window.clone();
        for (key, previous) in &mut next.sent.notes {
            let loaded = window.meta.get(key).map(|note| ServerNote {
                flag: note.flag,
                rating: note.rating,
                caption: note.caption.clone(),
                tags: note.tags.clone(),
                people: note.people.clone(),
                edits: note.edits.clone(),
                edits_newer: previous.edits_newer,
            }).unwrap_or_default();
            if let Some(asset) = self.asset_of(key) {
                if next.legacy_queue {
                    *previous = loaded;
                } else {
                    let held = pending.hold(asset, &loaded, Some(previous));
                    if let Some(change) = NoteChange::between(Some(&loaded), &held) {
                        change.apply(recovered.meta.entry(key.clone()).or_default());
                    }
                    *previous = held;
                }
            }
        }
        // Restore the exact ID-keyed album snapshot before anyone can edit it. A later
        // reconciliation of picture notes must not replace newly created albums.
        recovered.albums = next.sent.albums.values().map(|(name, keys)| Album {
            name: name.clone(), keys: keys.clone(), server: true,
        }).collect();
        next.notes = Some(recovered.clone());
        next.recovered_albums = true;
        next.sent.tag_parents.clear();
        next.sent.unsynced = true;
        self.commit_writes(&mut writes, next)?;
        *window = recovered;
        self.poke();
        Ok(())
    }

    /// What changed on the server since the last call (everything, the first time). Saved as
    /// sent once taken. Fields with a change of AlbumCraft's waiting to be sent are left as
    /// they were sent (the server's value is older). Call it on the thread that applies the
    /// changes to the notes and saves them (the window's): what it returns becomes the
    /// record the notes are compared with.
    pub fn take_changes(&self, store: Option<&Store>) -> Result<Changes, String> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        if writes.awaiting_readback || (writes.legacy_queue && !writes.queue.ops.is_empty()) {
            return Ok(Changes::default());
        }
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        if writes.sent.unsynced && self.data.is_some() && !m.complete {
            return Ok(Changes::default());
        }
        let mut notes = self.server_notes(&m);
        let mut albums = self.server_albums(&m);
        let parents = Self::server_tag_parents(&m);
        let pending = write::Pending::of(&writes.queue, &m);
        drop(m);
        let mut next = writes.clone();
        if next.sent.unsynced && next.recovered_albums && let Some(store) = store {
            let mut local: Vec<_> = store.albums.iter().filter(|album| album.server).map(|album| {
                let mut keys = album.keys.clone();
                keys.sort_unstable();
                keys.dedup();
                (album.name.clone(), keys)
            }).collect();
            let mut baseline: Vec<_> = next.sent.albums.values().cloned().collect();
            local.sort_unstable();
            baseline.sort_unstable();
            next.save_recovered_album_edits = local != baseline;
        }
        let sent = &mut next.sent;
        for (key, n) in notes.iter_mut() {
            if let Some(id) = self.asset_of(key) {
                *n = pending.hold(id, n, sent.notes.get(key));
            }
        }
        for id in &pending.albums {
            match sent.albums.get(id) {
                Some(v) => {
                    albums.insert(id.clone(), v.clone());
                }
                None => {
                    albums.remove(id);
                }
            }
        }
        if next.save_recovered_album_edits {
            albums.clone_from(&sent.albums);
        }
        let mut ch = Changes {
            replace_server_albums: sent.unsynced && !next.recovered_albums,
            reconciled: sent.unsynced,
            ..Changes::default()
        };
        let from_immich: BTreeSet<String> = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            ch_edited_by_immich(&m, &notes, &sent.notes, self)
        };
        for (key, n) in &notes {
            let baseline = sent.notes.get(key);
            if let Some(mut c) = NoteChange::between(baseline, n) {
                if sent.unsynced && let Some(store) = store {
                    c.keep_local_edits(baseline, store.meta.get(key));
                }
                if c != NoteChange::default() {
                    c.edits_from_immich = c.edits.is_some() && from_immich.contains(key);
                    ch.notes.push((key.clone(), c));
                }
            }
        }
        for (id, (name, keys)) in &albums {
            let old = sent.albums.get(id);
            if ch.replace_server_albums || old != Some(&(name.clone(), keys.clone())) {
                ch.albums.push(AlbumChange { was: old.map(|o| o.0.clone()), album: Album { name: name.clone(), keys: keys.clone(), server: true } });
            }
        }
        for (id, (name, _)) in &sent.albums {
            if !ch.replace_server_albums && !albums.contains_key(id) {
                ch.removed_albums.push(name.clone());
            }
        }
        for (child, parent) in &parents {
            if sent.tag_parents.get(child) != Some(parent) {
                ch.tag_parents.push((child.clone(), parent.clone()));
            }
        }
        // every picture is recorded, also those with no notes (the window's first note on
        // one is then found by `queue_from`)
        let changed = !ch.is_empty() || sent.notes.len() != notes.len() || sent.albums.len() != albums.len();
        let verified = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            self.verify(&m, sent, &mut next.queue)
        };
        sent.notes = notes;
        sent.albums = albums;
        sent.tag_parents = parents;
        let recover = sent.unsynced;
        if !ch.is_empty() || recover {
            sent.generation = sent.generation.checked_add(1).ok_or_else(|| write_state_error("generation exhausted"))?;
            sent.unsynced = false;
            next.recovered_albums = false;
            next.legacy_queue = false;
        }
        if changed || verified || recover {
            if let Some(store) = store {
                let mut part = store.server_part();
                part.server_generation = next.sent.generation;
                ch.apply_to(&mut part.meta, &mut part.albums, &mut part.tag_parents);
                next.notes = Some(part);
            }
            self.commit_writes(&mut writes, next)?;
        }
        if verified {
            self.send_soon();
        }
        Ok(ch)
    }

    /// Replace the write state with `next`, saved whole as a new checkpoint (with an empty
    /// journal after it). On failure nothing changes.
    fn commit_writes(&self, current: &mut WriteState, mut next: WriteState) -> Result<(), String> {
        next.queue.protected.clone_from(&next.in_flight);
        if let Some(dir) = &self.data {
            next.epoch = current.epoch.checked_add(1).ok_or_else(|| write_state_error("checkpoint count exhausted"))?;
            let bytes = serde_json::to_vec(&next).map_err(write_state_error)?;
            self.persist(&dir.join("writes.json"), &bytes)?;
            // the old journal names the old checkpoint: never read again with this one. Without
            // a new one, the next change writes a checkpoint again.
            let fresh = journal::Journal::create(&dir.join("writes.journal"), next.epoch).ok();
            *self.journal.lock().unwrap_or_else(PoisonError::into_inner) = fresh;
        }
        self.write_status(&next);
        *current = next;
        Ok(())
    }

    /// Apply one change to the write state, recorded in the journal first (flushed to the disk
    /// when it must not be lost: `Record::durable`). Without a journal, a checkpoint is written;
    /// a journal grown large is folded into one. On failure nothing changes.
    fn record(&self, writes: &mut WriteState, record: journal::Record) -> Result<(), String> {
        if self.data.is_none() {
            writes.apply(&record);
            self.write_status(writes);
            return Ok(());
        }
        let appended = {
            let lock = self.write_lock.lock().unwrap_or_else(PoisonError::into_inner);
            if lock.is_none() {
                return Err(write_state_error("this Immich connection has closed"));
            }
            let mut journal = self.journal.lock().unwrap_or_else(PoisonError::into_inner);
            match journal.as_mut().map(|j| j.append(&record)) {
                Some(Ok(true)) => Some(journal.as_ref().map_or(0, journal::Journal::len)),
                Some(Ok(false)) | None => None,
                Some(Err((e, broken))) => {
                    if broken {
                        *journal = None;
                    }
                    return Err(e);
                }
            }
        };
        match appended {
            Some(len) => {
                writes.apply(&record);
                self.write_status(writes);
                if len > journal::COMPACT_AFTER {
                    // the records are safe in the journal: a failure here only delays folding
                    let _ = self.commit_writes(writes, writes.clone());
                }
                Ok(())
            }
            None => {
                let mut next = writes.clone();
                next.apply(&record);
                self.commit_writes(writes, next)
            }
        }
    }

    /// Flush the records appended without flushing (`Record::durable`).
    fn flush_journal(&self) -> Result<(), String> {
        match self.journal.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            Some(j) => j.flush(),
            None => Ok(()),
        }
    }

    fn write_status(&self, writes: &WriteState) {
        self.set_status(|s| {
            s.waiting = writes.queue.ops.len();
            s.interrupted_write = !writes.in_flight.is_empty();
            s.interrupted_detail = writes.interrupted_detail();
        });
    }

    fn persist(&self, path: &Path, bytes: &[u8]) -> Result<(), String> {
        let lock = self.write_lock.lock().unwrap_or_else(PoisonError::into_inner);
        if lock.is_none() {
            return Err(write_state_error("this Immich connection has closed"));
        }
        crate::library::write_library(path, bytes).map_err(write_state_error)
    }

    /// Retire the writer before releasing its account lock. Never block the window on a
    /// network request that is still in flight.
    pub fn retire_after<T>(&self, action: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        self.with_sender(|| {
            let result = action()?;
            let mut lock = self.write_lock.lock().unwrap_or_else(PoisonError::into_inner);
            self.journal.lock().unwrap_or_else(PoisonError::into_inner).take();
            lock.take();
            Ok(result)
        })
    }

    fn with_sender<T>(&self, action: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        let _sending = match self.sending.try_lock() {
            Ok(guard) => guard,
            Err(std::sync::TryLockError::Poisoned(err)) => err.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) => return Err(crate::msg!("immich-write-busy", "Immich is still syncing. Try again when it finishes.").into()),
        };
        action()
    }

    fn save_mirror(&self) -> Result<(), String> {
        let d = self.data.as_ref().ok_or("no data folder")?;
        let bytes = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            serde_json::to_vec(&*m).map_err(|e| e.to_string())?
        };
        self.persist(&d.join("mirror.json"), &bytes)
    }

    /// Read the sync stream to its end, save the mirror, then acknowledge. Returns whether
    /// anything changed.
    pub fn sync(&self, stop: &AtomicBool) -> Result<bool, api::Error> {
        let _sending = self.sending.lock().unwrap_or_else(PoisonError::into_inner);
        if self.client.auth().is_none() {
            return Err(api::Error::Unauthorized);
        }
        let started = now_secs();
        let mut changed = false;
        // pictures new since a complete reading: their tags are asked for below (the stream
        // has no tags)
        let mut new_ids: Vec<String> = vec![];
        let complete_before = self.mirror.read().unwrap_or_else(PoisonError::into_inner).complete;
        // a mirror saved before faces had boxes: the faces are read again (once)
        let (boxed, any) = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            (m.faces_boxed, m.complete || !m.faces.is_empty())
        };
        if !boxed {
            if any {
                self.client.reset_sync(&[FACES_TYPE])?;
                let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
                m.faces.clear();
                m.acks.retain(|k, _| !k.starts_with("AssetFace"));
            }
            self.mirror.write().unwrap_or_else(PoisonError::into_inner).faces_boxed = true;
            changed = true;
        }
        // a mirror saved before videos were read: the assets are read again (once)
        let (videos, any) = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            (m.videos_read, m.complete || !m.assets.is_empty())
        };
        if !videos {
            if any {
                self.client.reset_sync(&[ASSETS_TYPE])?;
                self.mirror.write().unwrap_or_else(PoisonError::into_inner).acks.retain(|k, _| !k.starts_with("AssetV"));
            }
            self.mirror.write().unwrap_or_else(PoisonError::into_inner).videos_read = true;
            changed = true;
        }
        for _ in 0..2 {
            let reset = self.mirror.read().unwrap_or_else(PoisonError::into_inner).reset_asked;
            if reset {
                self.mirror.write().unwrap_or_else(PoisonError::into_inner).clear();
                self.mirror_dirty.store(true, Ordering::Relaxed);
                changed = true;
            }
            let mut batch = Vec::with_capacity(BATCH);
            let mut apply = |batch: &mut Vec<api::sync::Line>| {
                if batch.is_empty() {
                    return;
                }
                self.mirror_dirty.store(true, Ordering::Relaxed);
                let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
                for line in batch.drain(..) {
                    if line.kind != "SyncCompleteV1" {
                        changed = true;
                    }
                    if complete_before
                        && line.kind.starts_with("AssetV")
                        && let Some(id) = line.data.get("id").and_then(|v| v.as_str())
                        && !m.assets.contains_key(id)
                    {
                        new_ids.push(id.to_string());
                    }
                    m.apply(line);
                }
            };
            self.client.sync_stream(api::sync::TYPES, reset, &mut |line| {
                batch.push(line);
                if batch.len() >= BATCH {
                    apply(&mut batch);
                }
                !stop.load(Ordering::Relaxed)
            })?;
            apply(&mut batch);
            if !self.mirror.read().unwrap_or_else(PoisonError::into_inner).reset_asked {
                break;
            }
        }
        // the text Immich read in pictures, asked for apart: a server without OCR refuses it
        if !self.no_ocr.load(Ordering::Relaxed) && !stop.load(Ordering::Relaxed) {
            let mut batch = Vec::with_capacity(BATCH);
            let mut apply = |batch: &mut Vec<api::sync::Line>| {
                let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
                for line in batch.drain(..) {
                    if line.kind != "SyncCompleteV1" {
                        changed = true;
                    }
                    m.apply(line);
                }
            };
            let r = self.client.sync_stream(api::sync::OCR_TYPES, false, &mut |line| {
                batch.push(line);
                if batch.len() >= BATCH {
                    apply(&mut batch);
                }
                !stop.load(Ordering::Relaxed)
            });
            apply(&mut batch);
            match r {
                Ok(()) => {}
                Err(api::Error::Http { status: 400, .. }) => self.no_ocr.store(true, Ordering::Relaxed),
                Err(e) => return Err(e),
            }
        }
        if !new_ids.is_empty() {
            self.read_new_tags(&new_ids, stop);
        }
        if stop.load(Ordering::Relaxed) {
            return Err(api::Error::Stopped);
        }
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        if changed || self.mirror_dirty.load(Ordering::Relaxed) || writes.awaiting_readback {
            self.save_mirror().map_err(api::Error::Local)?;
            self.mirror_dirty.store(false, Ordering::Relaxed);
        }
        let acks = self.mirror.read().unwrap_or_else(PoisonError::into_inner).pending_acks();
        drop(writes);
        self.client.sync_ack(&acks)?;
        writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        if writes.awaiting_readback {
            self.record(&mut writes, journal::Record::ReadBack).map_err(api::Error::Local)?;
            changed = true;
        }
        drop(writes);
        // what the server has now includes everything sent before this sync started
        if self.mirror.read().unwrap_or_else(PoisonError::into_inner).complete {
            self.synced_at.store(started, Ordering::Relaxed);
        }
        Ok(changed)
    }

    /// Where the files of external libraries are (`Mirror.paths`): asked for the pictures of
    /// the account's that have none yet, by library, only those added since the oldest of them
    /// (all of a library when one has no date). Returns whether any was found.
    pub fn read_paths(&self, stop: &AtomicBool) -> Result<bool, api::Error> {
        let wanted: BTreeMap<String, Option<String>> = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            let asked = self.paths_asked.lock().unwrap_or_else(PoisonError::into_inner);
            let mut w: BTreeMap<String, Option<String>> = BTreeMap::new();
            for a in m.assets.values().filter(|a| m.mine(a) && shown(&m, a) && !m.paths.contains_key(&a.id) && !asked.contains(&a.id)) {
                let Some(lib) = &a.library_id else { continue };
                let since = a.created_at.as_deref().and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok()).map(|t| (t - chrono::Duration::seconds(1)).to_rfc3339_opts(chrono::SecondsFormat::Millis, true));
                match w.get_mut(lib) {
                    Some(s) => {
                        *s = match (s.take(), since) {
                            (Some(a), Some(b)) => Some(a.min(b)),
                            _ => None,
                        }
                    }
                    None => {
                        w.insert(lib.clone(), since);
                    }
                }
            }
            w
        };
        if wanted.is_empty() {
            return Ok(false);
        }
        let mut found = vec![];
        for (lib, since) in &wanted {
            for archived in [false, true] {
                let mut page = 1;
                loop {
                    if stop.load(Ordering::Relaxed) {
                        return Err(api::Error::Stopped);
                    }
                    let (files, more) = self.client.library_files(lib, since.as_deref(), archived, page)?;
                    found.extend(files);
                    if !more || page >= 1000 {
                        break;
                    }
                    page += 1;
                    std::thread::sleep(TAG_PAUSE);
                }
            }
        }
        let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
        let mut changed = false;
        for (id, path) in found {
            if m.assets.contains_key(&id) && m.paths.get(&id) != Some(&path) {
                m.paths.insert(id, path);
                changed = true;
            }
        }
        // what the server didn't say is not asked for again before the next start
        let mut asked = self.paths_asked.lock().unwrap_or_else(PoisonError::into_inner);
        asked.extend(m.assets.values().filter(|a| a.library_id.as_ref().is_some_and(|l| wanted.contains_key(l)) && !m.paths.contains_key(&a.id)).map(|a| a.id.clone()));
        drop(asked);
        drop(m);
        if changed {
            self.save_mirror().map_err(api::Error::Invalid)?;
        }
        Ok(changed)
    }

    /// The tags of pictures that just arrived (sent from this computer, uploaded by a phone):
    /// one request each; past `NEW_TAGS_MAX` the whole reading of the tags is made due instead.
    fn read_new_tags(&self, ids: &[String], stop: &AtomicBool) {
        if ids.len() > NEW_TAGS_MAX {
            self.writes.lock().unwrap_or_else(PoisonError::into_inner).sent.tags_read = 0;
            return;
        }
        for id in ids {
            if stop.load(Ordering::Relaxed) {
                return;
            }
            let Ok(tags) = self.client.asset_tags(id) else { continue };
            let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
            for t in tags {
                m.tagged.entry(t.id.clone()).or_default().insert(id.clone());
                m.tags.insert(t.id.clone(), t);
            }
        }
    }

    /// Read the tags and their pictures again (one request per tag and page). Returns whether
    /// anything changed.
    pub fn read_tags(&self, stop: &AtomicBool) -> Result<bool, api::Error> {
        let tags = self.client.tags()?;
        let total = tags.len();
        let mut tagged: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (i, t) in tags.iter().enumerate() {
            self.set_status(|s| s.tags = Some((i, total)));
            let mut page = 1;
            loop {
                if stop.load(Ordering::Relaxed) {
                    self.set_status(|s| s.tags = None);
                    return Err(api::Error::Stopped);
                }
                let (ids, more) = self.client.tagged(&t.id, page)?;
                if !ids.is_empty() {
                    tagged.entry(t.id.clone()).or_default().extend(ids);
                }
                std::thread::sleep(TAG_PAUSE);
                if !more || page >= 1000 {
                    break;
                }
                page += 1;
            }
        }
        self.set_status(|s| s.tags = None);
        let changed = {
            let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
            let new_tags: BTreeMap<String, api::sync::Tag> = tags.iter().map(|t| (t.id.clone(), t.clone())).collect();
            let changed = m.tagged != tagged || m.tags != new_tags;
            m.set_tags(tags, tagged);
            changed
        };
        self.save_mirror().map_err(api::Error::Local)?;
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = writes.clone();
        next.sent.tags_read = now_secs();
        self.commit_writes(&mut writes, next).map_err(api::Error::Local)?;
        Ok(changed)
    }

    fn tags_due(&self) -> bool {
        let read = self.writes.lock().unwrap_or_else(PoisonError::into_inner).sent.tags_read;
        now_secs().saturating_sub(read) >= TAGS_EVERY as i64
    }

    /// Send the queue soon (the window queued changes).
    pub fn send_soon(&self) {
        self.send_now.store(true, Ordering::Relaxed);
    }

    /// The background loop: send the waiting changes, sync now and every `SYNC_EVERY` seconds
    /// (or when poked, or after changes were sent), read the tags when due, and tell the
    /// window what changed. Ends when `stop` is set.
    pub fn run(self: Arc<Self>, send: Arc<dyn Fn(Done) + Send + Sync>, stop: Arc<AtomicBool>) {
        std::thread::spawn(move || {
            let mut last = Instant::now() - Duration::from_secs(SYNC_EVERY);
            // after a failure to send, wait before trying again (longer each time)
            let mut retry = Instant::now();
            let mut backoff = Duration::from_secs(5);
            // Refresh shared-album roles and partner visibility before replaying offline work.
            let mut permissions_loaded = false;
            while !stop.load(Ordering::Relaxed) {
                let now_asked = self.send_now.swap(false, Ordering::Relaxed);
                if permissions_loaded && (now_asked || Instant::now() >= retry) && self.waiting() > 0 && self.client.auth().is_some() {
                    let report = |text: String| (send)(Done::Report(crate::library::Report::failed(text)));
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.send_queue(&report))).unwrap_or_else(|_| Err(api::Error::Invalid("sending stopped unexpectedly".into())));
                    match r {
                        Ok(n) => {
                            backoff = Duration::from_secs(5);
                            retry = Instant::now();
                            self.set_status(|s| s.write_error = None);
                            if n > 0 {
                                // read back what the server made of it
                                self.poke();
                            }
                        }
                        Err(e) => {
                            if matches!(e, api::Error::Network(_) | api::Error::Unauthorized) {
                                permissions_loaded = false;
                                self.poke();
                            }
                            retry = Instant::now() + backoff;
                            backoff = (backoff * 2).min(Duration::from_secs(300));
                            self.set_status(|s| {
                                if matches!(e, api::Error::Local(_)) {
                                    s.write_error = Some(e.to_string());
                                } else {
                                    s.signed_out = e == api::Error::Unauthorized;
                                    s.online = false;
                                    s.error = Some(e.to_string());
                                }
                            });
                        }
                    }
                    let waiting = self.waiting();
                    self.set_status(|s| s.waiting = waiting);
                    (send)(Done::RemoteStatus);
                }
                let poked = self.poke.swap(false, Ordering::Relaxed);
                if poked || last.elapsed() >= Duration::from_secs(SYNC_EVERY) {
                    last = Instant::now();
                    self.set_status(|s| s.syncing = true);
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.sync(&stop))).unwrap_or_else(|_| Err(api::Error::Invalid("the sync stopped unexpectedly".into())));
                    let ok = r.is_ok();
                    permissions_loaded = ok;
                    let changed = matches!(r, Ok(true));
                    self.set_status(|s| {
                        s.syncing = false;
                        s.online = ok;
                        s.signed_out = matches!(r, Err(api::Error::Unauthorized));
                        s.error = r.as_ref().err().filter(|e| **e != api::Error::Stopped).map(|e| e.to_string());
                    });
                    if changed || poked {
                        self.send_state(&*send);
                    }
                    let waiting = self.waiting();
                    self.set_status(|s| s.waiting = waiting);
                    if ok {
                        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.read_paths(&stop))).unwrap_or(Ok(false));
                        if matches!(r, Ok(true)) {
                            self.send_state(&*send);
                        }
                    }
                    if ok && self.tags_due() {
                        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.read_tags(&stop))).unwrap_or(Ok(false));
                        if matches!(r, Ok(true)) {
                            self.send_state(&*send);
                        }
                    }
                    (send)(Done::RemoteStatus);
                }
                std::thread::sleep(Duration::from_millis(500));
            }
        });
    }

    /// Send the window the pictures and what changed in their notes.
    fn send_state(&self, send: &(dyn Fn(Done) + Send + Sync)) {
        let (folders, _) = self.folders();
        let pictures = folders.iter().map(|(_, f)| f.len()).sum();
        self.set_status(|s| s.pictures = pictures);
        send(Done::Scan(folders, false, vec![]));
        // the window takes the changes itself (`take_changes`), on its own thread
        send(Done::ServerChanged);
    }

    fn asset(&self, key: &str) -> Option<(Asset, Option<api::sync::Exif>)> {
        let id = self.asset_of(key)?;
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let a = m.assets.get(id)?.clone();
        let e = m.exif.get(id).cloned();
        Some((a, e))
    }

    /// The size of a picture as shown, before any edit (Immich's or AlbumCraft's).
    pub fn plain_dims(&self, id: &str) -> Option<(u32, u32)> {
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        dims_of(m.assets.get(id)?, m.exif.get(id), m.plain_dims.get(id).copied())
    }

    /// The original file, downloaded into the cache once.
    pub fn original(&self, key: &str) -> Option<PathBuf> {
        let (a, _) = self.asset(key)?;
        let dir = self.cache.as_ref()?.join("originals").join(&a.id);
        let name = key.rsplit('/').next().filter(|n| !n.is_empty() && *n != "." && *n != "..")?;
        let path = dir.join(name);
        if path.is_file() {
            touch(&path);
            return Some(path);
        }
        // one download per picture: others wait for it
        loop {
            let mut d = self.downloading.lock().unwrap_or_else(PoisonError::into_inner);
            if !d.contains(&a.id) {
                d.insert(a.id.clone());
                break;
            }
            drop(d);
            std::thread::sleep(Duration::from_millis(100));
            if path.is_file() {
                return Some(path);
            }
        }
        let r = (|| {
            std::fs::create_dir_all(&dir).ok()?;
            let part = dir.join(format!("{name}.part"));
            let mut f = std::fs::File::create(&part).ok()?;
            let ok = self.client.original(&a.id, &mut f, &mut |_, _| true).is_ok() && f.sync_all().is_ok();
            drop(f);
            if ok && std::fs::rename(&part, &path).is_ok() {
                Some(path.clone())
            } else {
                let _ = std::fs::remove_file(&part);
                None
            }
        })();
        self.downloading.lock().unwrap_or_else(PoisonError::into_inner).remove(&a.id);
        if r.is_some()
            && let Some(c) = &self.cache
        {
            prune(&c.join("originals"), ORIGINALS_MAX);
        }
        r
    }

    fn preview_bytes(&self, a: &Asset) -> Option<Vec<u8>> {
        let path = self.cache.as_ref().map(|c| c.join("previews").join(format!("{}-{}.jpg", a.id, short_hash(&a.checksum))));
        if let Some(p) = &path
            && let Ok(b) = std::fs::read(p)
        {
            touch(p);
            return Some(b);
        }
        let bytes = self.client.picture(&a.id, Size::Preview).ok()?;
        if let Some(p) = &path
            && let Some(dir) = p.parent()
            && std::fs::create_dir_all(dir).is_ok()
        {
            let _ = crate::library::write_library(p, &bytes);
            if let Some(c) = &self.cache {
                prune(&c.join("previews"), PREVIEWS_MAX);
            }
        }
        Some(bytes)
    }
}

/// Immich's preview's longest side (its default setting): asked for anything up to this size.
const PREVIEW_DIM: u32 = 1440;

impl crate::remote::Source for Engine {
    fn picture(&self, key: &str, max_dim: u32) -> Option<RgbaImage> {
        let (a, _) = self.asset(key)?;
        // a video with a frame chosen here: that frame, read from the video itself
        if a.is_video()
            && crate::video::poster_of(key).is_some()
        {
            return crate::video::poster(key, max_dim);
        }
        let decoded = if max_dim > 0 && max_dim <= crate::library::THUMB_DIM {
            self.client.picture(&a.id, Size::Thumbnail).ok().and_then(|b| image::load_from_memory(&b).ok())
        } else {
            None
        };
        let decoded = match decoded {
            Some(d) => Some(d),
            None if max_dim > 0 && max_dim <= PREVIEW_DIM => self.preview_bytes(&a).and_then(|b| image::load_from_memory(&b).ok()),
            None => {
                // full size or a zoom: the original (any format AlbumCraft reads, raw included)
                if let Some(path) = self.original(key)
                    && let Some(img) = crate::imaging::load_source(&path.to_string_lossy(), max_dim)
                {
                    return Some(img);
                }
                self.preview_bytes(&a).and_then(|b| image::load_from_memory(&b).ok())
            }
        }?;
        let img = if max_dim > 0 && (decoded.width() > max_dim || decoded.height() > max_dim) { decoded.thumbnail(max_dim, max_dim) } else { decoded };
        Some(img.to_rgba8())
    }

    fn stamp(&self, key: &str) -> Option<String> {
        let (a, _) = self.asset(key)?;
        Some(a.checksum)
    }

    fn dims(&self, key: &str) -> Option<(u32, u32)> {
        self.plain_dims(self.asset_of(key)?)
    }

    fn details(&self, key: &str) -> Option<crate::catalogue::Details> {
        let (a, _) = self.asset(key)?;
        let secs = a.is_video().then_some(a.duration).flatten().map(|ms| ms as f32 / 1000.0);
        Some(crate::catalogue::Details { dims: self.plain_dims(&a.id), taken: taken_of(&a), secs })
    }

    fn stream(&self, key: &str) -> Option<Box<dyn crate::remote::ReadSeek>> {
        let (a, _) = self.asset(key)?;
        // already downloaded: the file here
        if let Some(path) = self.cache.as_ref().map(|c| c.join("originals").join(&a.id).join(key.rsplit('/').next().unwrap_or_default()))
            && path.is_file()
        {
            return std::fs::File::open(path).ok().map(|f| Box::new(f) as Box<dyn crate::remote::ReadSeek>);
        }
        let first = self.chunks.get(&self.client, &a.id, 0).ok()?;
        Some(Box::new(stream::RemoteFile::new(self.client.clone(), a.id.clone(), first.1, self.chunks.clone())))
    }

    fn camera(&self, key: &str) -> Option<crate::exifinfo::CameraInfo> {
        let (a, e) = self.asset(key)?;
        let e = e?;
        let date = e.date_time_original.as_deref().or(a.local_date_time.as_deref()).and_then(exif_style_date);
        let mut all = vec![];
        let mut add = |name: &str, v: Option<String>| {
            if let Some(v) = v.filter(|v| !v.is_empty()) {
                all.push((name.to_string(), v));
            }
        };
        add("Make", e.make.clone());
        add("Model", e.model.clone());
        add("LensModel", e.lens_model.clone());
        add("DateTimeOriginal", date.clone());
        add("TimeZone", e.time_zone.clone());
        add("City", e.city.clone());
        add("State", e.state.clone());
        add("Country", e.country.clone());
        Some(crate::exifinfo::CameraInfo {
            make: e.make.clone(),
            model: e.model.clone(),
            lens: e.lens_model.clone(),
            date_taken: date,
            focal_mm: e.focal_length.filter(|f| f.is_finite() && *f > 0.0),
            exposure_s: e.exposure_time.as_deref().and_then(parse_exposure),
            fnumber: e.f_number.filter(|f| f.is_finite() && *f > 0.0),
            iso: e.iso.filter(|i| i.is_finite() && *i > 0.0 && *i < 1e7).map(|i| i as u32),
            orientation: e.orientation.as_deref().and_then(|o| o.parse().ok()),
            all,
            ..Default::default()
        })
    }

    fn gps(&self, key: &str) -> Option<crate::geo::LatLon> {
        let (_, e) = self.asset(key)?;
        let e = e?;
        crate::geo::LatLon::new(e.latitude?, e.longitude?)
    }

    fn trash(&self, keys: &[String]) -> Result<usize, String> {
        // only its owner can put a picture in the trash
        let others = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            keys.iter().filter(|k| self.asset_of(k).and_then(|id| m.assets.get(id)).is_some_and(|a| !m.mine(a))).count()
        };
        if others > 0 {
            return Err(crate::msg!("immich-trash-not-yours", "{n} of these pictures are shared by someone else: only their owner can delete them.", n = others).into());
        }
        Engine::trash(self, keys).map_err(|e| e.to_string())
    }
}

/// The metadata key of an edited version AlbumCraft published (`Engine::publish`): its value
/// names the picture it was made from.
pub const RENDERED_FROM: &str = "albumcraft.rendered-from";

/// Shown in AlbumCraft: what `Asset::shown` says, except the edited versions AlbumCraft
/// published (the picture they come from is shown, with its edits).
fn shown(m: &Mirror, a: &Asset) -> bool {
    a.shown()
        && m.visible(a)
        // what a partner archived is theirs alone, unless it is in an album shared with us
        && (m.mine(a) || a.visibility == "timeline" || m.in_an_album(&a.id))
        && (!a.is_video() || crate::video::is_video(&a.original_file_name))
        && !m.metadata.get(&a.id).is_some_and(|md| md.contains_key(RENDERED_FROM))
}

/// The folder of pictures someone shares with the account starts with this, then their name
/// (`immich://<connection>/@Ann`).
pub const SHARED_FOLDER: &str = "@";

/// The folder of an external library's files starts with this, then the library's top
/// folder's name (`immich://<connection>/#Photos/2019/Trip`).
pub const FILES_FOLDER: &str = "#";

/// Each external library's top folder: the folder all its known files are under.
fn library_tops(m: &Mirror) -> HashMap<&str, String> {
    let mut tops: HashMap<&str, String> = HashMap::new();
    for (id, path) in &m.paths {
        let Some(lib) = m.assets.get(id).and_then(|a| a.library_id.as_deref()) else { continue };
        let dir = path.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
        match tops.get_mut(lib) {
            Some(top) => {
                // the longest common folder
                while !(dir == top.as_str() || dir.starts_with(&format!("{top}/"))) && !top.is_empty() {
                    let up = top.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_default();
                    *top = up;
                }
            }
            None => {
                tops.insert(lib, dir.to_string());
            }
        }
    }
    tops
}

/// A file's folder as AlbumCraft names it: the top folder's name, then the folders under it.
fn external_folder(top: &str, path: &str) -> Option<String> {
    let dir = path.rsplit_once('/')?.0;
    let below = dir.strip_prefix(top)?.trim_start_matches('/');
    let name = top.rsplit('/').find(|p| !p.is_empty()).unwrap_or("files");
    let mut out = format!("{FILES_FOLDER}{}", folder_safe(name));
    for part in below.split('/').filter(|p| !p.is_empty()) {
        out.push('/');
        out.push_str(&folder_safe(part));
    }
    Some(out)
}

/// A name as one part of a folder path.
fn folder_safe(name: &str) -> String {
    name.chars().map(|c| if matches!(c, '/' | '\\') || c.is_control() { '_' } else { c }).collect()
}

/// An album someone else owns, shared with the account.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedAlbum {
    /// Its owner's name.
    pub owner: String,
    /// The account may add pictures to it and take them out (an editor, not a viewer).
    pub can_edit: bool,
}

/// What others share with the account, as the window shows it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shared {
    /// Pictures of someone else: key → their owner's name.
    pub pictures: HashMap<String, String>,
    /// Albums of someone else: name → who and what the account may do.
    pub albums: HashMap<String, SharedAlbum>,
}

impl Engine {
    /// The pictures and albums others share with the account.
    pub fn shared(&self) -> Shared {
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let name = |id: &str| m.user_name(id).unwrap_or_else(|| id.chars().take(8).collect());
        let pictures = m.assets.values().filter(|a| !m.mine(a) && shown(&m, a)).map(|a| (self.key_of(a), name(&a.owner_id))).collect();
        let albums = m
            .albums
            .values()
            .filter(|al| m.album_role(&al.id) != "owner")
            .map(|al| (al.name.clone(), SharedAlbum { owner: m.album_owner(&al.id).map(name).unwrap_or_default(), can_edit: m.album_role(&al.id) == "editor" }))
            .collect();
        Shared { pictures, albums }
    }
}

/// The last part of a tag path: `Places/France/Paris` → `Paris`.
fn leaf(path: &str) -> &str {
    path.rsplit('/').find(|p| !p.is_empty()).unwrap_or(path)
}

/// The size as shown: the file's size with its EXIF orientation (Immich's own `width` /
/// `height` are the edited size when it cropped the picture), else the size Immich gave before
/// it was edited (`plain`).
fn dims_of(a: &Asset, e: Option<&api::sync::Exif>, plain: Option<(u32, u32)>) -> Option<(u32, u32)> {
    let from_exif = e.and_then(|e| {
        let (w, h) = (e.exif_image_width?, e.exif_image_height?);
        let turned = e.orientation.as_deref().and_then(|o| o.parse::<u32>().ok()).is_some_and(|o| (5..=8).contains(&o));
        Some(if turned { (h, w) } else { (w, h) })
    });
    let d = if a.is_edited { from_exif.or(plain) } else { from_exif.or(a.width.zip(a.height)).or(plain) };
    d.filter(|(w, h)| *w > 0 && *h > 0)
}

/// The pictures whose edits as the server has them now come from Immich's own edits changed
/// since AlbumCraft wrote them (for the window's notice).
fn ch_edited_by_immich(m: &Mirror, notes: &BTreeMap<String, ServerNote>, sent: &BTreeMap<String, ServerNote>, e: &Engine) -> BTreeSet<String> {
    notes
        .iter()
        .filter(|(k, n)| sent.get(*k).is_none_or(|s| s.edits != n.edits))
        .filter_map(|(k, _)| {
            let id = e.asset_of(k)?;
            edits::server_edits(m, id, dims_of(m.assets.get(id)?, m.exif.get(id), m.plain_dims.get(id).copied())).from_immich.then(|| k.clone())
        })
        .collect()
}

/// When it was taken, as the library counts it (the place's local time read as this
/// computer's local time, like EXIF dates).
fn taken_of(a: &Asset) -> Option<i64> {
    let t = a.local_date_time.as_deref().or(a.file_created_at.as_deref())?;
    let naive = naive_of(t)?;
    use chrono::TimeZone;
    chrono::Local.from_local_datetime(&naive).earliest().map(|d| d.timestamp())
}

fn naive_of(t: &str) -> Option<chrono::NaiveDateTime> {
    let head = t.get(..19)?;
    chrono::NaiveDateTime::parse_from_str(head, "%Y-%m-%dT%H:%M:%S").ok()
}

/// `2024-10-16T12:04:35.976Z` → `2024:10:16 12:04:35`, as EXIF writes dates.
fn exif_style_date(t: &str) -> Option<String> {
    Some(naive_of(t)?.format("%Y:%m:%d %H:%M:%S").to_string())
}

/// `1/100` or `0.5` → seconds.
fn parse_exposure(t: &str) -> Option<f64> {
    let v = match t.split_once('/') {
        Some((a, b)) => a.trim().parse::<f64>().ok()? / b.trim().parse::<f64>().ok().filter(|b| *b != 0.0)?,
        None => t.trim().parse().ok()?,
    };
    (v.is_finite() && v > 0.0).then_some(v)
}

fn short_hash(s: &str) -> String {
    format!("{:08x}", s.bytes().fold(0x811c9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x01000193)))
}

fn now_secs() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn write_state_error(error: impl std::fmt::Display) -> String {
    crate::msg!("immich-write-state-error", "Could not read or save Immich sync state: {error}", error = error.to_string()).into()
}

fn lock_write_state(dir: &Path) -> Result<std::fs::File, String> {
    let path = dir.join("writes.lock");
    let lock = (|| {
        std::fs::create_dir_all(dir)?;
        std::fs::OpenOptions::new().write(true).create(true).truncate(false).open(&path)
    })().map_err(|e| write_state_error(format!("{}: {e}", path.display())))?;
    lock.try_lock().map_err(|e| write_state_error(format!("{}: {e}", path.display())))?;
    Ok(lock)
}

fn read_state<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    let error = |e: &dyn std::fmt::Display| write_state_error(format!("{}: {e}", path.display()));
    match std::fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return Err(error(&"expected a regular file")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(error(&e)),
    }
    let file = std::fs::File::open(path).map_err(|e| error(&e))?;
    serde_json::from_reader(std::io::BufReader::new(file)).map(Some)
        .map_err(|e| error(&e))
}

/// Mark a cached file as just used (for pruning, least recently used first).
fn touch(path: &Path) {
    if let Ok(f) = std::fs::File::options().append(true).open(path) {
        let _ = f.set_modified(std::time::SystemTime::now());
    }
}

/// Remove the least recently used files under `dir` until it is under 80 % of `max`.
fn prune(dir: &Path, max: u64) {
    let mut files = vec![];
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let Ok(md) = e.metadata() else { continue };
            if md.is_dir() {
                stack.push(e.path());
            } else {
                files.push((md.modified().ok(), md.len(), e.path()));
            }
        }
    }
    let total: u64 = files.iter().map(|f| f.1).sum();
    if total <= max {
        return;
    }
    files.sort_by_key(|f| f.0);
    let mut left = total;
    for (_, len, path) in files {
        if left <= max / 10 * 8 {
            break;
        }
        if std::fs::remove_file(&path).is_ok() {
            left = left.saturating_sub(len);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine() -> Arc<Engine> {
        let account = Account { address: "https://photos.example.com".into(), ..Default::default() };
        Engine::open_in(account, None, None).unwrap_or_else(|e| panic!("{e}"))
    }

    fn line(kind: &str, data: serde_json::Value) -> api::sync::Line {
        api::sync::Line { kind: kind.into(), data, ack: format!("{kind}|1") }
    }

    const ID: &str = "1c27e4ea-29d7-451e-b777-3191930cda3b";
    const ID2: &str = "2c27e4ea-29d7-451e-b777-3191930cda3b";

    fn filled() -> Arc<Engine> {
        let e = engine();
        {
            let mut m = e.mirror.write().unwrap_or_else(PoisonError::into_inner);
            m.clear();
            m.apply(line("AssetV2", serde_json::json!({"id": ID, "type":"IMAGE","visibility":"timeline","originalFileName":"IMG/1.jpg","localDateTime":"2025-03-23T12:20:05.000Z","isFavorite":true,"width":4000,"height":3000,"checksum":"abc"})));
            m.apply(line("AssetExifV1", serde_json::json!({"assetId": ID, "description":"Beach","rating":4,"exifImageWidth":4000,"exifImageHeight":3000,"orientation":"6","latitude":45.0,"longitude":7.5,"exposureTime":"1/100","make":"Google"})));
            m.apply(line("AssetV2", serde_json::json!({"id": ID2, "type":"IMAGE","visibility":"timeline","originalFileName":"b.jpg","localDateTime":"2024-01-02T00:00:00.000Z","checksum":"def"})));
            m.apply(line("AlbumV2", serde_json::json!({"id":"al","name":"March"})));
            m.apply(line("AlbumToAssetV1", serde_json::json!({"albumId":"al","assetId": ID})));
            let tags = vec![
                api::sync::Tag { id: "t1".into(), name: "Places".into(), value: "Places".into(), parent_id: None },
                api::sync::Tag { id: "t2".into(), name: "Paris".into(), value: "Places/Paris".into(), parent_id: Some("t1".into()) },
                api::sync::Tag { id: "t3".into(), name: "rejected".into(), value: REJECT_TAG.into(), parent_id: None },
            ];
            m.set_tags(tags, [("t1".to_string(), [ID.to_string()].into()), ("t2".to_string(), [ID.to_string()].into()), ("t3".to_string(), [ID2.to_string()].into())].into());
        }
        e.writes.lock().unwrap_or_else(PoisonError::into_inner).sent = Sent::default();
        e
    }

    #[test]
    fn keys() {
        let e = engine();
        assert_eq!(e.connection(), "photos.example.com");
        assert_eq!(connection_of("http://192.168.1.10:2283"), "192.168.1.10_2283");
        let a = Asset { id: ID.into(), original_file_name: "a/b\\c.jpg".into(), ..Default::default() };
        let key = e.key_of(&a);
        assert_eq!(key, format!("immich://photos.example.com/{ID}/a_b_c.jpg"));
        assert_eq!(e.asset_of(&key), Some(ID));
        assert_eq!(e.asset_of("immich://other.example.com/x/y.jpg"), None);
        assert_eq!(e.asset_of("immich://photos.example.com/../../etc/passwd"), None);
        assert_eq!(e.asset_of("/home/a.jpg"), None);
    }

    #[test]
    fn folders_and_details() {
        let e = filled();
        let (folders, known) = e.folders();
        let paths: Vec<&str> = folders.iter().map(|f| f.0.as_str()).collect();
        assert_eq!(paths, vec!["immich://photos.example.com/2024-01", "immich://photos.example.com/2025-03"]);
        let key = &folders[1].1[0].0;
        let d = known.iter().find(|(k, _)| k == key).map(|(_, d)| *d).unwrap_or_default();
        assert_eq!(d.dims, Some((3000, 4000)), "turned by the EXIF orientation");
        assert!(d.taken.is_some());
        use crate::remote::Source;
        assert_eq!(e.gps(key).map(|g| g.lat), Some(45.0));
        let cam = e.camera(key).unwrap_or_default();
        assert_eq!(cam.exposure_s, Some(0.01));
        assert_eq!(cam.date_taken.as_deref(), Some("2025:03:23 12:20:05"));
        assert_eq!(cam.make.as_deref(), Some("Google"));
    }

    #[test]
    fn changes_are_sent_once() {
        let e = filled();
        let ch = e.take_changes(None).unwrap();
        let key1 = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        let key2 = format!("immich://photos.example.com/{ID2}/b.jpg");
        let n1 = ch.notes.iter().find(|(k, _)| *k == key1).map(|(_, c)| c.clone()).unwrap_or_default();
        assert_eq!(n1.flag, Some(Flag::Pick));
        assert_eq!(n1.rating, Some(4));
        assert_eq!(n1.caption.as_deref(), Some("Beach"));
        assert_eq!(n1.tags, Some(vec!["Paris".to_string()]), "a tag under another leaves the upper one out");
        let n2 = ch.notes.iter().find(|(k, _)| *k == key2).map(|(_, c)| c.clone()).unwrap_or_default();
        assert_eq!(n2.flag, Some(Flag::Reject), "the reject tag is the reject mark");
        assert_eq!(n2.tags, None, "and not a tag");
        assert_eq!(ch.albums.len(), 1);
        assert_eq!(ch.albums[0].album.keys, vec![key1.clone()]);
        assert_eq!(ch.tag_parents, vec![("Paris".to_string(), "Places".to_string())]);
        // nothing new: nothing sent
        assert!(e.take_changes(None).unwrap().is_empty());
        // only the field that changed on the server
        e.mirror.write().unwrap_or_else(PoisonError::into_inner).apply(line("AssetExifV1", serde_json::json!({"assetId": ID, "description":"Beach","rating":2,"exifImageWidth":4000,"exifImageHeight":3000})));
        let ch = e.take_changes(None).unwrap();
        assert_eq!(ch.notes, vec![(key1.clone(), NoteChange { rating: Some(2), ..Default::default() })]);
        let mut m = crate::library::Meta { rating: 5, caption: "mine".into(), ..Default::default() };
        ch.notes[0].1.apply(&mut m);
        assert_eq!((m.rating, m.caption.as_str()), (2, "mine"), "local caption kept");
        // album removed on the server
        e.mirror.write().unwrap_or_else(PoisonError::into_inner).apply(line("AlbumDeleteV1", serde_json::json!({"albumId":"al"})));
        assert_eq!(e.take_changes(None).unwrap().removed_albums, vec!["March".to_string()]);
    }

    /// The window's notes after taking the server's changes, as `on_server_notes` makes them.
    fn store_of(ch: &Changes) -> crate::library::Store {
        let mut store = crate::library::Store::default();
        for (key, c) in &ch.notes {
            c.apply(store.meta.entry(key.clone()).or_default());
        }
        for a in &ch.albums {
            store.albums.push(a.album.clone());
        }
        for (c, p) in &ch.tag_parents {
            store.tag_parents.insert(c.clone(), p.clone());
        }
        store
    }

    fn ops(e: &Engine) -> Vec<Op> {
        e.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.iter().map(|(_, o)| o.clone()).collect()
    }

    #[test]
    fn what_changed_in_the_window_is_queued() {
        let e = filled();
        let mut store = store_of(&e.take_changes(None).unwrap());
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 0, "the notes as the server has them: nothing to send");
        let key1 = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        let key2 = format!("immich://photos.example.com/{ID2}/b.jpg");
        {
            let m = store.meta.entry(key1.clone()).or_default();
            m.rating = 0;
            m.flag = Flag::Reject;
            m.caption = "Beach at noon".into();
            m.tags = vec!["Paris".into(), "Sea".into()];
            m.taken = crate::taken::parse("2020-05-01T08:00:00").ok();
            m.place = Some(crate::geo::Place::Set { lat: 1.0, lon: 2.0, name: String::new() });
        }
        store.tag_parents.insert("Sea".into(), "Nature".into());
        store.meta.entry(key2.clone()).or_default().flag = Flag::None;
        store.albums[0].name = "March 2025".into();
        store.albums[0].keys.push(key2.clone());
        store.albums.push(Album { name: "New".into(), keys: vec![key2.clone()], server: true });
        assert!(e.queue_from(store.server_part()).unwrap() > 0);
        let q = ops(&e);
        let has = |op: &Op| q.contains(op);
        assert!(has(&Op::Favorite { asset: ID.into(), on: false }), "{q:?}");
        assert!(has(&Op::Tag { asset: ID.into(), path: REJECT_TAG.into(), on: true }));
        assert!(has(&Op::Tag { asset: ID2.into(), path: REJECT_TAG.into(), on: false }));
        assert!(has(&Op::Rating { asset: ID.into(), rating: None }), "no rating is null on the server");
        assert!(has(&Op::Caption { asset: ID.into(), text: "Beach at noon".into() }));
        assert!(has(&Op::Tag { asset: ID.into(), path: "Nature/Sea".into(), on: true }), "a new tag with its parents");
        assert!(has(&Op::Place { asset: ID.into(), lat: 1.0, lon: 2.0 }));
        assert!(q.iter().any(|o| matches!(o, Op::Date { asset, when } if asset == ID && when.starts_with("2020-05-01T08:00:00"))));
        assert!(has(&Op::AlbumRename { album: "al".into(), name: "March 2025".into() }), "one album gone, one new: renamed");
        assert!(has(&Op::AlbumAdd { album: "al".into(), assets: vec![ID2.into()] }));
        assert!(q.iter().any(|o| matches!(o, Op::AlbumCreate { name, assets, .. } if name == "New" && *assets == vec![ID2.to_string()])));
        // saving again sends nothing more
        let n = q.len();
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 0);
        assert_eq!(ops(&e).len(), n);
        // while they wait, the server's older values are not sent to the window
        let ch = e.take_changes(None).unwrap();
        assert!(ch.notes.iter().all(|(k, c)| *k != key1 || (c.rating.is_none() && c.caption.is_none() && c.flag.is_none() && c.tags.is_none())), "{:?}", ch.notes);
        assert!(ch.removed_albums.is_empty() && ch.albums.is_empty(), "{ch:?}");
    }

    #[test]
    fn notes_the_window_never_saved_are_given_again_not_removed() {
        let e = filled();
        let ch = e.take_changes(None).unwrap();
        assert!(!ch.is_empty() && e.given() == 1);
        // the window closed before saving them: its notes (as last saved) are empty
        let empty = crate::library::Store::default();
        let mut recovered = empty.server_part();
        e.check_given(&mut recovered).unwrap();
        assert_eq!(e.queue_from(recovered.clone()).unwrap(), 0, "nothing compared with notes that are behind");
        assert!(ops(&e).is_empty());
        // the server's notes come again, in full
        let again = e.take_changes(None).unwrap();
        assert_eq!(again.notes, ch.notes);
        assert!(again.albums.is_empty());
        assert_eq!(recovered.albums.len(), ch.albums.len());
        let mut store = store_of(&again);
        store.put_server(crate::library::ServerPart::of(recovered));
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 0, "now compared again: nothing to send");
        // a window that saved what it was given changes nothing
        let given = e.given();
        e.check_given(&mut LibraryPart { server_generation: given, ..LibraryPart::default() }).unwrap();
        assert!(e.take_changes(None).unwrap().is_empty());
    }

    #[test]
    fn legacy_queue_can_be_ahead_of_notes_at_the_same_generation() {
        let dir = tempfile::tempdir().unwrap();
        let sample = filled();
        let key = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        let mut library = LibraryPart { server_generation: 3, ..LibraryPart::default() };
        library.meta.insert(key.clone(), Meta { caption: "Saved caption".into(), ..Meta::default() });
        std::fs::write(dir.path().join("library.json"), serde_json::to_vec(&library).unwrap()).unwrap();

        let mut queue = write::Queue::default();
        queue.push(Op::Caption { asset: ID.into(), text: "New queued caption".into() });
        let temp = queue.temp_album();
        queue.push(Op::AlbumCreate { album: temp.clone(), name: "Queued album".into(), assets: vec![] });
        let mut sent = Sent { generation: 3, ..Sent::default() };
        sent.notes.insert(key, ServerNote { caption: "New queued caption".into(), ..ServerNote::default() });
        sent.albums.insert(temp, ("Queued album".into(), vec![]));
        std::fs::write(dir.path().join("sent.json"), serde_json::to_vec(&sent).unwrap()).unwrap();
        std::fs::write(dir.path().join("queue.json"), serde_json::to_vec(&queue).unwrap()).unwrap();

        let engine = Engine::open_in(sample.account.clone(), Some(dir.path().into()), None).unwrap();
        *engine.mirror.write().unwrap() = sample.mirror.read().unwrap().clone();
        let mut recovered = engine.load_notes().unwrap();
        engine.check_given(&mut recovered).unwrap();
        assert!(engine.take_changes(None).unwrap().is_empty());
        assert_eq!(engine.queue_from(recovered).unwrap(), 0);
        assert_eq!(ops(&engine), queue.ops.iter().map(|(_, op)| op.clone()).collect::<Vec<_>>());
        drop(engine);

        let reopened = Engine::open_in(sample.account.clone(), Some(dir.path().into()), None).unwrap();
        let writes = reopened.writes.lock().unwrap();
        assert_eq!(writes.queue.ops, queue.ops);
        assert_eq!(writes.in_flight, vec![queue.ops[1].0], "the creation is looked up before it is sent");
    }

    #[test]
    fn older_generation_preserves_a_caption_edited_while_waiting() {
        let engine = filled();
        let before = engine.take_changes(None).unwrap();
        let mut store = Store::default();
        let key = before.notes.iter().find(|(_, note)| note.caption.as_deref() == Some("Beach")).unwrap().0.clone();
        let mut part = store.server_part();
        engine.check_given(&mut part).unwrap();
        store.put_server(crate::library::ServerPart::of(part));

        store.meta.entry(key.clone()).or_default().caption = "New caption saved offline".into();
        engine.check_given(&mut store.server_part()).unwrap();
        let changes = engine.take_changes(Some(&store)).unwrap();
        changes.apply_to(&mut store.meta, &mut store.albums, &mut store.tag_parents);
        assert_eq!(store.meta[&key].caption, "New caption saved offline");
        assert_eq!(store.meta[&key].rating, 4);
        engine.queue_from(store.server_part()).unwrap();
        assert_eq!(ops(&engine), vec![Op::Caption { asset: ID.into(), text: "New caption saved offline".into() }]);
    }

    #[test]
    fn older_generation_does_not_replace_albums_created_during_reconciliation() {
        let engine = filled();
        engine.take_changes(None).unwrap();
        let mut part = LibraryPart::default();
        engine.check_given(&mut part).unwrap();
        assert_eq!(part.albums.len(), 1);
        assert_eq!(part.albums[0].name, "March");

        let mut store = Store::default();
        store.put_server(crate::library::ServerPart::of(part));
        store.albums.push(Album { name: "New client album".into(), server: true, ..Album::default() });
        let changes = engine.take_changes(Some(&store)).unwrap();
        changes.apply_to(&mut store.meta, &mut store.albums, &mut store.tag_parents);
        assert_eq!(store.albums.len(), 2);
        engine.queue_from(store.server_part()).unwrap();
        assert!(matches!(ops(&engine).as_slice(), [Op::AlbumCreate { name, .. }] if name == "New client album"));
    }

    #[test]
    fn older_generation_queues_local_album_edits_before_applying_remote_changes() {
        let engine = filled();
        engine.take_changes(None).unwrap();
        let mut part = LibraryPart::default();
        engine.check_given(&mut part).unwrap();
        engine.mirror.write().unwrap().album_assets.insert(("al".into(), ID2.into()));

        let local_id = "3c27e4ea-29d7-451e-b777-3191930cda3b";
        let local_key = format!("immich://photos.example.com/{local_id}/new.jpg");
        let mut store = Store::default();
        store.put_server(crate::library::ServerPart::of(part));
        store.albums[0].keys.push(local_key.clone());
        let changes = engine.take_changes(Some(&store)).unwrap();
        changes.apply_to(&mut store.meta, &mut store.albums, &mut store.tag_parents);
        assert!(store.albums[0].keys.contains(&local_key));
        assert!(engine.take_changes(Some(&store)).unwrap().albums.is_empty());
        engine.queue_from(store.server_part()).unwrap();
        assert_eq!(ops(&engine), vec![Op::AlbumAdd { album: "al".into(), assets: vec![local_id.into()] }]);
    }

    #[test]
    fn the_servers_people_are_listed_named_and_merged() {
        const P1: &str = "aaaaaaaa-0000-4000-8000-000000000001";
        const P2: &str = "aaaaaaaa-0000-4000-8000-000000000002";
        const P3: &str = "aaaaaaaa-0000-4000-8000-000000000003";
        let e = filled();
        {
            let mut m = e.mirror.write().unwrap_or_else(PoisonError::into_inner);
            m.apply(line("PersonV1", serde_json::json!({"id": P1, "name": "", "isHidden": false, "faceAssetId": ID2})));
            m.apply(line("PersonV1", serde_json::json!({"id": P2, "name": "Ann", "isHidden": false})));
            m.apply(line("PersonV1", serde_json::json!({"id": P3, "name": "", "isHidden": true})));
            let face = |id: &str, asset: &str, person: &str, x1: i64| serde_json::json!({"id": id, "assetId": asset, "personId": person, "isVisible": true, "imageWidth": 100, "imageHeight": 100, "boundingBoxX1": x1, "boundingBoxY1": 10, "boundingBoxX2": x1 + 20, "boundingBoxY2": 30});
            m.apply(line("AssetFaceV3", face("f1", ID, P1, 0)));
            m.apply(line("AssetFaceV3", face("f2", ID, P2, 50)));
            m.apply(line("AssetFaceV3", face("f3", ID2, P1, 10)));
            m.apply(line("AssetFaceV3", face("f4", ID2, P3, 60)));
        }
        let mut store = store_of(&e.take_changes(None).unwrap());
        let key1 = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        let key2 = format!("immich://photos.example.com/{ID2}/b.jpg");
        let people = e.people(false);
        assert_eq!(people.iter().map(|p| (p.name.as_str(), p.faces.len())).collect::<Vec<_>>(), vec![("Ann", 1), ("", 2)], "named first, hidden left out");
        let unnamed = &people[1];
        assert_eq!(unnamed.pictures, vec![key1.clone(), key2.clone()]);
        assert_eq!(unnamed.cover.as_ref().map(|f| (f.key.as_str(), f.index)), Some((key2.as_str(), 0)), "the face Immich chose");
        assert_eq!(people[0].faces[0].index, 1, "the second face of its picture");
        assert_eq!(e.people(true).len(), 1);
        // a name: queued, shown at once, and not taken for a name typed on the pictures
        assert_eq!(e.name_person(P1, " Bob ", &unnamed.pictures), Ok(people::Named::Named));
        assert_eq!(ops(&e), vec![Op::PersonName { person: P1.into(), name: "Bob".into() }]);
        assert_eq!(e.people(false).iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), vec!["Ann", "Bob"]);
        for k in [&key1, &key2] {
            store.meta.entry(k.clone()).or_default().people.push("Bob".into());
        }
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 0);
        // another person's name: the two are merged
        e.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.clear();
        assert_eq!(e.name_person(P1, "ann", &[]), Ok(people::Named::Merged(P2.into())));
        assert_eq!(ops(&e), vec![Op::PersonMerge { into: P2.into(), from: P1.into() }]);
        let now = e.people(false);
        assert_eq!(now.len(), 1);
        assert_eq!((now[0].name.as_str(), now[0].faces.len(), now[0].pictures.len()), ("Ann", 3, 2));
        // the server took it: the mirror says the same
        e.person_done(&Op::PersonMerge { into: P2.into(), from: P1.into() });
        e.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.clear();
        assert_eq!(e.people(false), now);
        assert!(e.name_person(P2, "  ", &[]).is_err());
        assert!(e.name_person("p1", "Cy", &[]).is_err(), "not an id");
        // hiding
        e.hide_person(P2, true).unwrap_or_else(|x| panic!("{x}"));
        assert!(e.people(false).is_empty());
        assert_eq!(e.people(true).len(), 2);
    }

    #[test]
    fn one_face_is_named_moved_or_made_a_person() {
        const P1: &str = "aaaaaaaa-0000-4000-8000-000000000001";
        const P2: &str = "aaaaaaaa-0000-4000-8000-000000000002";
        const F1: &str = "bbbbbbbb-0000-4000-8000-000000000001";
        const F2: &str = "bbbbbbbb-0000-4000-8000-000000000002";
        const F3: &str = "bbbbbbbb-0000-4000-8000-000000000003";
        const F4: &str = "bbbbbbbb-0000-4000-8000-000000000004";
        let e = filled();
        {
            let mut m = e.mirror.write().unwrap_or_else(PoisonError::into_inner);
            m.apply(line("PersonV1", serde_json::json!({"id": P1, "name": "Ann", "isHidden": false})));
            m.apply(line("PersonV1", serde_json::json!({"id": P2, "name": "", "isHidden": false})));
            let face = |id: &str, asset: &str, person: Option<&str>| serde_json::json!({"id": id, "assetId": asset, "personId": person, "isVisible": true, "imageWidth": 100, "imageHeight": 100, "boundingBoxX1": 10, "boundingBoxY1": 10, "boundingBoxX2": 30, "boundingBoxY2": 30});
            m.apply(line("AssetFaceV3", face(F1, ID, Some(P1))));
            m.apply(line("AssetFaceV3", face(F2, ID, Some(P2))));
            m.apply(line("AssetFaceV3", face(F3, ID2, Some(P1))));
            m.apply(line("AssetFaceV3", face(F4, ID2, None)));
        }
        let _ = e.take_changes(None).unwrap();
        let key1 = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        let key2 = format!("immich://photos.example.com/{ID2}/b.jpg");
        let faces = e.picture_faces(&key2);
        assert_eq!(faces.iter().map(|f| (f.face.index, f.name.as_str(), f.person.is_some())).collect::<Vec<_>>(), vec![(0, "Ann", true), (1, "", false)]);
        // a face nobody has, given a name nobody has: a new person
        assert_eq!(e.name_face(&key2, F4, "Cy"), Ok(people::FaceNamed { removed: None, name: "Cy".into() }));
        assert_eq!(ops(&e), vec![Op::FaceNewPerson { face: F4.into(), name: "Cy".into() }]);
        assert_eq!(e.picture_faces(&key2)[1].name, "Cy", "shown at once");
        e.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.clear();
        // the name it has: nothing to do
        assert_eq!(e.name_face(&key2, F3, "ann"), Ok(people::FaceNamed { removed: None, name: "Ann".into() }));
        assert!(ops(&e).is_empty());
        // the only face of a person: the person is named
        assert_eq!(e.name_face(&key1, F2, "Dee"), Ok(people::FaceNamed { removed: None, name: "Dee".into() }));
        assert_eq!(ops(&e), vec![Op::PersonName { person: P2.into(), name: "Dee".into() }]);
        // one of Ann's faces is Dee's: moved, and Ann leaves that picture
        assert_eq!(e.name_face(&key1, F1, "Dee"), Ok(people::FaceNamed { removed: Some("Ann".into()), name: "Dee".into() }));
        assert_eq!(ops(&e)[1], Op::FaceMove { face: F1.into(), person: P2.into() });
        assert_eq!(e.picture_faces(&key1).iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), vec!["Dee", "Dee"]);
        let sent = e.writes.lock().unwrap_or_else(PoisonError::into_inner).sent.notes.get(&key1).map(|n| n.people.clone());
        assert_eq!(sent, Some(vec!["Dee".to_string()]), "the record has the picture's names as they will be");
        assert!(e.name_face(&key1, F1, " ").is_err());
    }

    #[test]
    fn what_others_share_is_shown_and_kept_here() {
        const P: &str = "3c27e4ea-29d7-451e-b777-3191930cda3b";
        const F: &str = "4c27e4ea-29d7-451e-b777-3191930cda3b";
        const Z: &str = "5c27e4ea-29d7-451e-b777-3191930cda3b";
        let e = filled();
        {
            let mut m = e.mirror.write().unwrap_or_else(PoisonError::into_inner);
            m.me = "me".into();
            for id in [ID, ID2] {
                if let Some(a) = m.assets.get_mut(id) {
                    a.owner_id = "me".into();
                }
            }
            m.apply(line("UserV1", serde_json::json!({"id": "pat", "name": "Pat"})));
            m.apply(line("UserV1", serde_json::json!({"id": "fay", "name": "", "email": "fay@x.org"})));
            m.apply(line("PartnerV1", serde_json::json!({"sharedById": "pat", "sharedWithId": "me", "inTimeline": true})));
            m.apply(line("PartnerAssetV2", serde_json::json!({"id": P, "ownerId": "pat", "type": "IMAGE", "visibility": "timeline", "originalFileName": "p.jpg", "localDateTime": "2004-11-18T12:00:00.000Z"})));
            m.apply(line("PartnerAssetExifV1", serde_json::json!({"assetId": P, "description": "Pat's"})));
            m.apply(line("AlbumAssetCreateV2", serde_json::json!({"id": F, "ownerId": "fay", "type": "IMAGE", "visibility": "timeline", "originalFileName": "f.jpg", "localDateTime": "2005-01-29T12:00:00.000Z"})));
            m.apply(line("AlbumV2", serde_json::json!({"id": "fal", "name": "Fay's trip"})));
            m.apply(line("AlbumUserV1", serde_json::json!({"albumId": "fal", "userId": "fay", "role": "owner"})));
            m.apply(line("AlbumUserV1", serde_json::json!({"albumId": "fal", "userId": "me", "role": "viewer"})));
            m.apply(line("AlbumToAssetV1", serde_json::json!({"albumId": "fal", "assetId": F})));
            // a stranger's picture the stream may still hold: not shown
            m.apply(line("AssetV2", serde_json::json!({"id": Z, "ownerId": "zed", "type": "IMAGE", "visibility": "timeline", "originalFileName": "z.jpg"})));
        }
        let (folders, _) = e.folders();
        let folder_of = |id: &str| folders.iter().find(|(_, list)| list.iter().any(|(k, _, _)| k.contains(id))).map(|(p, _)| p.rsplit('/').next().unwrap_or_default().to_string());
        assert_eq!(folder_of(P).as_deref(), Some("2004-11"), "a partner in the timeline: by month");
        assert_eq!(folder_of(F).as_deref(), Some("@fay@x.org"), "an album's: its owner's folder");
        assert_eq!(folder_of(Z), None);
        let shared = e.shared();
        assert_eq!(shared.pictures.len(), 2);
        assert!(shared.pictures.iter().any(|(k, n)| k.contains(P) && n == "Pat"));
        assert_eq!(shared.albums.get("Fay's trip"), Some(&SharedAlbum { owner: "fay@x.org".into(), can_edit: false }));
        assert!(!shared.albums.contains_key("March"), "ours");
        // notes on others' pictures and changes to an album we may only look at stay here
        let mut store = store_of(&e.take_changes(None).unwrap());
        let key = |id: &str| store.meta.keys().find(|k| k.contains(id)).cloned().unwrap_or_default();
        let (kp, k1) = (key(P), key(ID));
        assert_eq!(store.meta[&kp].caption, "Pat's");
        if let Some(m) = store.meta.get_mut(&kp) {
            m.caption = "Mine now".into();
        }
        if let Some(m) = store.meta.get_mut(&k1) {
            m.caption = "Sea".into();
        }
        if let Some(a) = store.albums.iter_mut().find(|a| a.name == "Fay's trip") {
            a.keys.push(k1.clone());
        }
        e.queue_from(store.server_part()).unwrap();
        assert_eq!(ops(&e), vec![Op::Caption { asset: ID.into(), text: "Sea".into() }]);
        assert!(e.take_changes(None).unwrap().notes.is_empty(), "the server's caption is not given back over ours");
        // someone else's album gone from the window: not deleted on the server
        store.albums.retain(|a| a.name != "Fay's trip");
        e.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.clear();
        e.queue_from(store.server_part()).unwrap();
        assert!(ops(&e).is_empty(), "{:?}", ops(&e));
        // only the owner can delete a picture
        assert!(crate::remote::Source::trash(&*e, std::slice::from_ref(&kp)).is_err());
        // the partner stops sharing
        e.mirror.write().unwrap_or_else(PoisonError::into_inner).apply(line("PartnerDeleteV1", serde_json::json!({"sharedById": "pat", "sharedWithId": "me"})));
        assert_eq!(e.shared().pictures.len(), 1);
    }

    #[test]
    fn external_library_files_are_in_their_folders() {
        const LIB: &str = "aaaaaaaa-0000-4000-8000-00000000000a";
        const E1: &str = "6c27e4ea-29d7-451e-b777-3191930cda3b";
        const E2: &str = "7c27e4ea-29d7-451e-b777-3191930cda3b";
        const E3: &str = "8c27e4ea-29d7-451e-b777-3191930cda3b";
        let e = filled();
        {
            let mut m = e.mirror.write().unwrap_or_else(PoisonError::into_inner);
            for (id, name) in [(E1, "a.jpg"), (E2, "b.jpg"), (E3, "c.jpg")] {
                m.apply(line("AssetV2", serde_json::json!({"id": id, "type": "IMAGE", "visibility": "timeline", "originalFileName": name, "libraryId": LIB, "localDateTime": "2019-07-01T10:00:00.000Z"})));
            }
            m.paths.insert(E1.into(), "/mnt/photos/2019/Trip/a.jpg".into());
            m.paths.insert(E2.into(), "/mnt/photos/2019-07/b.jpg".into());
        }
        let (folders, _) = e.folders();
        let folder_of = |id: &str| folders.iter().find(|(_, list)| list.iter().any(|(k, _, _)| k.contains(id))).map(|(p, _)| p.strip_prefix(&format!("{}/", e.root())).unwrap_or_default().to_string());
        assert_eq!(folder_of(E1).as_deref(), Some("#photos/2019/Trip"));
        assert_eq!(folder_of(E2).as_deref(), Some("#photos/2019-07"));
        assert_eq!(folder_of(E3).as_deref(), Some("2019-07"), "no path known yet: by month");
        assert_eq!(folder_of(ID).as_deref(), Some("2025-03"), "uploaded pictures stay by month");
        assert_eq!(external_folder("/mnt/photos", "/mnt/photos/x.jpg").as_deref(), Some("#photos"));
        assert_eq!(external_folder("", "/x.jpg").as_deref(), Some("#files"));
        assert_eq!(external_folder("/mnt/photos", "/elsewhere/x.jpg"), None);
    }

    #[test]
    fn a_person_renamed_everywhere_is_sent() {
        let e = filled();
        {
            let mut m = e.mirror.write().unwrap_or_else(PoisonError::into_inner);
            m.apply(line("PersonV1", serde_json::json!({"id": "p1", "name": "Ann", "isHidden": false})));
            m.apply(line("AssetFaceV3", serde_json::json!({"id": "f1", "assetId": ID, "personId": "p1", "isVisible": true})));
        }
        let mut store = store_of(&e.take_changes(None).unwrap());
        let key1 = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        store.meta.entry(key1.clone()).or_default().people = vec!["Anna".into()];
        e.queue_from(store.server_part()).unwrap();
        assert_eq!(ops(&e), vec![Op::PersonName { person: "p1".into(), name: "Anna".into() }]);
        // a name typed on one more picture is not a person of the server's: it stays here
        let e = filled();
        let mut store = store_of(&e.take_changes(None).unwrap());
        store.meta.entry(key1).or_default().people = vec!["Bob".into()];
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 0);
        assert!(e.take_changes(None).unwrap().is_empty(), "and the server's people don't undo it");
    }

    #[test]
    fn damaged_write_state_is_preserved_and_refused() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("queue.json");
        let damaged = b"{\"ops\":[";
        std::fs::write(&file, damaged).unwrap();
        let account = Account { address: "https://photos.example.com".into(), ..Default::default() };
        assert!(Engine::open_in(account, Some(dir.path().into()), None).is_err());
        assert_eq!(std::fs::read(file).unwrap(), damaged);
    }

    #[test]
    fn failed_queue_save_never_marks_a_change_ready() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("state");
        std::fs::create_dir(&data).unwrap();
        let sample = filled();
        let e = Engine::open_in(sample.account.clone(), Some(data.clone()), None).unwrap();
        *e.mirror.write().unwrap() = sample.mirror.read().unwrap().clone();
        let mut store = store_of(&e.take_changes(None).unwrap());
        let key = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        store.meta.get_mut(&key).unwrap().rating = 5;

        let checkpoint = data.join("writes.json");
        let backup = data.join("saved.json");
        let original = std::fs::read(&checkpoint).unwrap();
        std::fs::rename(&checkpoint, &backup).unwrap();
        std::fs::create_dir(&checkpoint).unwrap();
        assert!(e.queue_from(store.server_part()).is_err());
        assert_eq!(e.waiting(), 0, "an unsaved operation must not be sent");
        assert_eq!(std::fs::read(&backup).unwrap(), original);

        std::fs::remove_dir(&checkpoint).unwrap();
        std::fs::rename(backup, checkpoint).unwrap();
        e.queue_from(store.server_part()).unwrap();
        assert_eq!(e.waiting(), 1, "the failed edit is still eligible for a durable save");
        let account = e.account.clone();
        drop(e);
        let reopened = Engine::open_in(account, Some(data), None).unwrap();
        assert_eq!(ops(&reopened), vec![Op::Rating { asset: ID.into(), rating: Some(5) }]);
    }

    #[test]
    fn restart_uses_notes_from_the_same_checkpoint_as_the_queue() {
        let dir = tempfile::tempdir().unwrap();
        let sample = filled();
        let e = Engine::open_in(sample.account.clone(), Some(dir.path().into()), None).unwrap();
        *e.mirror.write().unwrap() = sample.mirror.read().unwrap().clone();
        let mut store = Store::default();
        let received = e.take_changes(Some(&store)).unwrap();
        drop(e);
        let opened = Engine::open_in(sample.account.clone(), Some(dir.path().into()), None).unwrap();
        let key = format!("immich://photos.example.com/{ID}/IMG_1.jpg");
        assert_eq!(opened.load_notes().unwrap().meta[&key].rating, 4, "incoming notes were saved before returning them");
        *opened.mirror.write().unwrap() = sample.mirror.read().unwrap().clone();
        let e = opened;

        received.apply_to(&mut store.meta, &mut store.albums, &mut store.tag_parents);
        store.meta.get_mut(&key).unwrap().rating = 5;
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 1);
        drop(e);

        let opened = Engine::open_in(Account { address: "https://photos.example.com".into(), ..Default::default() }, Some(dir.path().into()), None).unwrap();
        let mut restored = Store::default();
        restored.put_server(crate::library::ServerPart::of(opened.load_notes().unwrap()));
        assert_eq!(restored.meta[&key].rating, 5);
        assert_eq!(opened.queue_from(restored.server_part()).unwrap(), 0, "a restart must not queue a reversal");
        assert_eq!(ops(&opened), vec![Op::Rating { asset: ID.into(), rating: Some(5) }]);
    }

    #[test]
    fn queued_changes_survive_a_restart() {
        let tmp = std::env::temp_dir().join(format!("albumcraft-immich-queue-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let account = Account { address: "https://photos.example.com".into(), ..Default::default() };
        let e = Engine::open_in(account.clone(), Some(tmp.clone()), None).unwrap_or_else(|e| panic!("{e}"));
        e.mirror.write().unwrap_or_else(PoisonError::into_inner).apply(line("AssetV2", serde_json::json!({"id": ID, "type":"IMAGE","visibility":"timeline","originalFileName":"a.jpg","checksum":"x"})));
        let mut store = store_of(&e.take_changes(None).unwrap());
        let key = format!("immich://photos.example.com/{ID}/a.jpg");
        store.meta.entry(key).or_default().rating = 4;
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 1);
        drop(e);
        // the app stopped before sending: the change is there at the next start
        let again = Engine::open_in(account, Some(tmp.clone()), None).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(ops(&again), vec![Op::Rating { asset: ID.into(), rating: Some(4) }]);
        assert_eq!(again.status().waiting, 1);
        assert_eq!(again.queue_from(store.server_part()).unwrap(), 0, "and it is not queued twice");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Writes to a test Immich server and reads it back: every kind of change, then puts the
    /// pictures back as they were. Never against the public demo. `ALBUMCRAFT_IMMICH_TEST=
    /// http://host:2283 ALBUMCRAFT_IMMICH_EMAIL=… ALBUMCRAFT_IMMICH_PASSWORD=… cargo test -p
    /// albumcraft-core immich_writes -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn immich_writes() {
        let var = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("{n} is not set"));
        let address = var("ALBUMCRAFT_IMMICH_TEST");
        assert!(!address.contains("demo.immich.app"), "never against the public demo");
        let (account, auth) = sign_in(&address, &var("ALBUMCRAFT_IMMICH_EMAIL"), &var("ALBUMCRAFT_IMMICH_PASSWORD")).unwrap_or_else(|e| panic!("sign in: {e}"));
        let tmp = std::env::temp_dir().join(format!("albumcraft-immich-writes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        save_secret_in(&tmp, &auth).unwrap_or_else(|e| panic!("secret: {e}"));
        let e = Engine::open_in(account, Some(tmp.clone()), None).unwrap_or_else(|e| panic!("open: {e}"));
        let stop = AtomicBool::new(false);
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        e.read_tags(&stop).unwrap_or_else(|e| panic!("tags: {e}"));
        let ch = e.take_changes(None).unwrap();
        let mut store = store_of(&ch);
        let (folders, _) = e.folders();
        let keys: Vec<String> = folders.iter().flat_map(|f| f.1.iter().map(|x| x.0.clone())).take(2).collect();
        assert_eq!(keys.len(), 2, "the test server needs two pictures");
        let before: Vec<crate::library::Meta> = keys.iter().map(|k| store.meta.get(k).cloned().unwrap_or_default()).collect();
        let album = format!("AlbumCraft test {}", std::process::id());
        // the changes, as the window would make them
        {
            let m = store.meta.entry(keys[0].clone()).or_default();
            m.rating = 4;
            m.flag = Flag::Pick;
            m.caption = "Written by AlbumCraft".into();
            m.tags.push("Test sea".into());
            m.taken = crate::taken::parse("2011-06-05T14:15:16").ok();
            m.place = Some(crate::geo::Place::Set { lat: 44.8378, lon: -0.5792, name: String::new() });
        }
        store.tag_parents.insert("Test sea".into(), "AlbumCraft tests".into());
        store.meta.entry(keys[1].clone()).or_default().flag = Flag::Reject;
        store.albums.push(Album { name: album.clone(), keys: keys.clone(), server: true });
        let queued = e.queue_from(store.server_part()).unwrap();
        println!("{queued} changes queued: {:?}", ops(&e));
        // until all is sent (a picture just written to waits a moment)
        let send_all = |e: &Engine| {
            let refused = Mutex::new(vec![]);
            let t0 = Instant::now();
            let mut sent = 0;
            while e.waiting() > 0 && t0.elapsed() < Duration::from_secs(60) {
                sent += e.send_queue(&|m| refused.lock().unwrap_or_else(PoisonError::into_inner).push(m)).unwrap_or_else(|e| panic!("send: {e}"));
                std::thread::sleep(Duration::from_millis(500));
            }
            let refused = refused.into_inner().unwrap_or_else(PoisonError::into_inner);
            println!("{sent} sent in {:?}, refused: {refused:?}", t0.elapsed());
            assert!(refused.is_empty());
            assert_eq!(e.waiting(), 0);
        };
        send_all(&e);
        // the server has them (Immich reads the date into the local time a moment later)
        std::thread::sleep(Duration::from_secs(6));
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        e.read_tags(&stop).unwrap_or_else(|e| panic!("tags: {e}"));
        let ch = e.take_changes(None).unwrap();
        println!("after the round trip: {} notes, {} albums changed", ch.notes.len(), ch.albums.len());
        assert!(ch.notes.iter().all(|(_, c)| c.rating.is_none() && c.caption.is_none() && c.flag.is_none() && c.tags.is_none()), "the server says the same as the window: {:?}", ch.notes);
        let m = e.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let id0 = e.asset_of(&keys[0]).unwrap_or_default().to_string();
        let id1 = e.asset_of(&keys[1]).unwrap_or_default().to_string();
        let ex = m.exif.get(&id0).cloned().unwrap_or_default();
        assert_eq!(ex.rating, Some(4));
        assert_eq!(ex.description.as_deref(), Some("Written by AlbumCraft"));
        assert!((ex.latitude.unwrap_or(0.0) - 44.8378).abs() < 1e-3);
        let a0 = m.assets.get(&id0).cloned().unwrap_or_default();
        assert!(a0.is_favorite);
        drop(m);
        // a date written with a new place may show in the place's time zone: checked a while
        // after and sent again with that zone's offset
        let shown = |e: &Engine| e.mirror.read().unwrap_or_else(PoisonError::into_inner).assets.get(&id0).and_then(|a| a.local_date_time.clone()).unwrap_or_default();
        println!("local time on the server: {}", shown(&e));
        for _ in 0..3 {
            if shown(&e).starts_with("2011-06-05T14:15:16") {
                break;
            }
            std::thread::sleep(Duration::from_secs(write::VERIFY_AFTER as u64 + 1));
            let _ = e.take_changes(None).unwrap();
            send_all(&e);
            std::thread::sleep(Duration::from_secs(6));
            e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
            println!("local time on the server: {}", shown(&e));
        }
        assert!(shown(&e).starts_with("2011-06-05T14:15:16"), "the same local time on the server");
        let m = e.mirror.read().unwrap_or_else(PoisonError::into_inner);
        assert!(m.tags_of(&id0).iter().any(|t| t == "AlbumCraft tests/Test sea"));
        assert!(m.tags_of(&id1).iter().any(|t| t == REJECT_TAG));
        let al = m.albums.values().find(|a| a.name == album).cloned().unwrap_or_else(|| panic!("album made"));
        assert!(m.album_assets.contains(&(al.id.clone(), id1.clone())));
        drop(m);
        // a change made on the server (as the Immich app would) comes back as a change
        e.client.update_assets(std::slice::from_ref(&id0), serde_json::json!({ "rating": 2 })).unwrap_or_else(|e| panic!("{e}"));
        // the stream may give it a moment later
        let mut ch = Changes::default();
        for _ in 0..15 {
            e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
            ch = e.take_changes(None).unwrap();
            if !ch.notes.is_empty() {
                break;
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        assert!(ch.notes.iter().any(|(k, c)| *k == keys[0] && c.rating == Some(2)), "{:?}", ch.notes);
        for (k, c) in &ch.notes {
            c.apply(store.meta.entry(k.clone()).or_default());
        }
        // and back as it was
        for (k, b) in keys.iter().zip(&before) {
            let m = store.meta.entry(k.clone()).or_default();
            m.rating = b.rating;
            m.flag = b.flag;
            m.caption = b.caption.clone();
            m.tags = b.tags.clone();
        }
        store.albums.retain(|a| a.name != album);
        e.queue_from(store.server_part()).unwrap();
        println!("to put back: {:?}", ops(&e));
        send_all(&e);
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        let m = e.mirror.read().unwrap_or_else(PoisonError::into_inner);
        assert!(!m.albums.values().any(|a| a.name == album), "album removed");
        assert!(!m.tags_of(&id1).iter().any(|t| t == REJECT_TAG));
        assert_eq!(m.exif.get(&id0).and_then(|x| x.rating).unwrap_or(0).max(0) as u8, before[0].rating);
        drop(m);
        let _ = e.client.logout();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// Edits on a test Immich server, both ways: AlbumCraft's recipe and its framing as
    /// Immich's edits, and a crop made in Immich taken back. Needs a picture named
    /// `orient6.jpg` there (800 × 1200 as shown). Same variables as `immich_writes`.
    #[test]
    #[ignore]
    fn immich_edits() {
        use crate::imaging::EditOp;
        let var = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("{n} is not set"));
        let address = var("ALBUMCRAFT_IMMICH_TEST");
        assert!(!address.contains("demo.immich.app"), "never against the public demo");
        let (account, auth) = sign_in(&address, &var("ALBUMCRAFT_IMMICH_EMAIL"), &var("ALBUMCRAFT_IMMICH_PASSWORD")).unwrap_or_else(|e| panic!("sign in: {e}"));
        let tmp = std::env::temp_dir().join(format!("albumcraft-immich-edits-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        save_secret_in(&tmp, &auth).unwrap_or_else(|e| panic!("secret: {e}"));
        let e = Engine::open_in(account, Some(tmp.clone()), None).unwrap_or_else(|e| panic!("open: {e}"));
        let stop = AtomicBool::new(false);
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        let id = e.mirror.read().unwrap_or_else(PoisonError::into_inner).assets.values().find(|a| a.original_file_name == "orient6.jpg").map(|a| a.id.clone()).unwrap_or_else(|| panic!("orient6.jpg on the server"));
        let key = e.key_of(&e.mirror.read().unwrap_or_else(PoisonError::into_inner).assets[&id].clone());
        assert_eq!(e.plain_dims(&id), Some((800, 1200)), "the size as shown, before edits");
        let send_all = |e: &Engine| {
            let t0 = Instant::now();
            while e.waiting() > 0 && t0.elapsed() < Duration::from_secs(60) {
                e.send_queue(&|m| panic!("refused: {m}")).unwrap_or_else(|e| panic!("send: {e}"));
                std::thread::sleep(Duration::from_millis(500));
            }
            assert_eq!(e.waiting(), 0);
        };
        let server_list = |e: &Engine| edits::immich_of(&e.mirror.read().unwrap_or_else(PoisonError::into_inner), &id);
        // start from nothing
        let mut store = store_of(&e.take_changes(None).unwrap());
        store.meta.entry(key.clone()).or_default().edits.clear();
        e.queue_from(store.server_part()).unwrap();
        send_all(&e);
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        assert!(server_list(&e).is_empty(), "{:?}", server_list(&e));
        // AlbumCraft's edits: turned right, the top half of the turned picture, a colour fix
        let mine = vec![EditOp::Rotate(1), EditOp::Crop([0.0, 0.0, 1.0, 0.5]), EditOp::Lucky];
        store.meta.entry(key.clone()).or_default().edits = mine.clone();
        assert_eq!(e.queue_from(store.server_part()).unwrap(), 1);
        send_all(&e);
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        // turned right, the top half of the turned picture is the left half of the upright one
        assert_eq!(server_list(&e), vec![edits::Action::Crop([0, 0, 400, 1200]), edits::Action::Rotate(90)]);
        assert_eq!(edits::recipe_of(&e.mirror.read().unwrap_or_else(PoisonError::into_inner), &id), edits::Recipe::Ops { ops: mine.clone(), immich: edits::hash(&server_list(&e)) });
        let ch = e.take_changes(None).unwrap();
        assert!(ch.notes.iter().all(|(k, c)| *k != key || c.edits.is_none()), "read back the same: {:?}", ch.notes);
        let a = e.mirror.read().unwrap_or_else(PoisonError::into_inner).assets[&id].clone();
        println!("Immich's size of the edited picture: {:?} x {:?}", a.width, a.height);
        assert_eq!((a.width, a.height), (Some(1200), Some(400)), "Immich shows it framed as in AlbumCraft");
        // cropped in an Immich app: taken in, the colour fix kept
        e.client.set_edits(&id, &[edits::Action::Crop([0, 600, 800, 600]).edit()]).unwrap_or_else(|e| panic!("{e}"));
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        let ch = e.take_changes(None).unwrap();
        let c = ch.notes.iter().find(|(k, _)| *k == key).map(|(_, c)| c.clone()).unwrap_or_else(|| panic!("a change: {:?}", ch.notes));
        assert!(c.edits_from_immich);
        let got = c.edits.clone().unwrap_or_default();
        assert!(matches!(got.as_slice(), [EditOp::Crop(r), EditOp::Lucky] if (r[1] - 0.5).abs() < 1e-3 && (r[3] - 1.0).abs() < 1e-3), "{got:?}");
        c.apply(store.meta.entry(key.clone()).or_default());
        // and back to nothing
        store.meta.entry(key.clone()).or_default().edits.clear();
        e.queue_from(store.server_part()).unwrap();
        send_all(&e);
        e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        assert!(server_list(&e).is_empty());
        assert!(e.take_changes(None).unwrap().notes.iter().all(|(k, c)| *k != key || c.edits.is_none()));
        let _ = e.client.logout();
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// The engine against the public demo server, in a temporary folder (read only on the
    /// server). `cargo test -p albumcraft-core immich_engine_demo -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn immich_engine_demo() {
        use crate::remote::Source;
        let (account, auth) = sign_in("https://demo.immich.app", "demo@immich.app", "demo").unwrap_or_else(|e| panic!("sign in: {e}"));
        let tmp = std::env::temp_dir().join(format!("albumcraft-immich-test-{}", std::process::id()));
        let data = tmp.join("data");
        save_secret_in(&data, &auth).unwrap_or_else(|e| panic!("secret: {e}"));
        let e = Engine::open_in(account, Some(data.clone()), Some(tmp.join("cache"))).unwrap_or_else(|e| panic!("open: {e}"));
        let stop = AtomicBool::new(false);
        let t0 = Instant::now();
        let changed = e.sync(&stop).unwrap_or_else(|e| panic!("sync: {e}"));
        println!("sync: {:?}, changed {changed}", t0.elapsed());
        assert!(changed);
        let (folders, known) = e.folders();
        let pictures: usize = folders.iter().map(|f| f.1.len()).sum();
        println!("{} months, {pictures} pictures, {} with a shape", folders.len(), known.iter().filter(|k| k.1.dims.is_some()).count());
        assert!(pictures > 1000);
        let ch = e.take_changes(None).unwrap();
        println!("{} notes, {} albums", ch.notes.len(), ch.albums.len());
        assert!(e.take_changes(None).unwrap().is_empty());
        // again: nothing new (the acks were taken)
        let t0 = Instant::now();
        let again = e.sync(&stop).unwrap_or_else(|e| panic!("sync again: {e}"));
        println!("second sync: {:?}, changed {again}", t0.elapsed());
        // the mirror is saved and read back
        let e2 = Engine::open_in(e.account.clone(), Some(data.clone()), None).unwrap_or_else(|e| panic!("reopen: {e}"));
        assert_eq!(e2.folders().1.len(), known.len());
        // pictures: thumbnail, preview, original, through the remote source
        let key = folders.last().and_then(|f| f.1.first()).map(|f| f.0.clone()).unwrap_or_default();
        let t0 = Instant::now();
        let thumb = e.picture(&key, crate::library::THUMB_DIM).unwrap_or_else(|| panic!("thumbnail of {key}"));
        println!("thumbnail {}x{} in {:?}", thumb.width(), thumb.height(), t0.elapsed());
        let t0 = Instant::now();
        let big = e.picture(&key, crate::library::BIG_DIM).unwrap_or_else(|| panic!("preview"));
        println!("preview {}x{} in {:?}", big.width(), big.height(), t0.elapsed());
        assert!(big.width().max(big.height()) <= crate::library::BIG_DIM);
        let t0 = Instant::now();
        let full = e.picture(&key, 0).unwrap_or_else(|| panic!("original"));
        println!("original {}x{} in {:?}, dims {:?}", full.width(), full.height(), t0.elapsed(), e.dims(&key));
        let d = e.dims(&key).unwrap_or_default();
        assert_eq!((full.width(), full.height()), d, "the size as shown matches the original, upright");
        println!("camera: {:?}", e.camera(&key).map(|c| (c.make, c.model, c.date_taken)));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn helpers() {
        assert_eq!(parse_exposure("1/0"), None);
        assert_eq!(parse_exposure("0.5"), Some(0.5));
        assert_eq!(parse_exposure("x"), None);
        assert_eq!(exif_style_date("bad"), None);
        assert_eq!(leaf("a/b/c"), "c");
        assert_eq!(leaf("a/"), "a");
    }
}
