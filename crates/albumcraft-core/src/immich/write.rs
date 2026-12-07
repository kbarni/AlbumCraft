//! Sending AlbumCraft's notes to the server (phase 2 of `immich-integration.md`).
//!
//! The window's notes are compared with what was last agreed with the server (`Sent`) each
//! time the library is saved (`Engine::queue_from`); each difference becomes an `Op` in the
//! write queue, which is saved with the notes checkpoint before anything is sent. The engine's thread
//! sends the queue (`Engine::send_queue`), grouping what it can into one call, and removes
//! each op once the server took it. An op the server refuses (a 4xx answer) is dropped with a
//! message naming the pictures; one that could not reach the server stays for the next try.
//!
//! While an op waits, what the sync stream says about that field is not sent to the window
//! (`Pending`): the server's older value would otherwise undo the change before it is sent.
//!
//! What maps to what: pick = favourite, reject = the tag `albumcraft/rejected`, rating 1–5
//! (none = null), caption = description, date taken = `dateTimeOriginal` (with this
//! computer's offset at that date, so Immich shows the same local time), a place set =
//! latitude / longitude, tags by their full path (made when missing), albums by name
//! (made, renamed, emptied, removed), and a person renamed on all of their pictures = the
//! Immich person's name. Other changes (a hidden location, a name typed on a picture) stay
//! on this computer.

use super::*;
use crate::library::Meta;
use std::collections::HashSet;
use std::path::Path;

/// One change to send.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Op {
    Favorite { asset: String, on: bool },
    Rating { asset: String, rating: Option<u8> },
    Caption { asset: String, text: String },
    /// The local time as shown (`2011-06-05T14:15:16`); the offset is added when sent
    /// (`offset_of`).
    Date { asset: String, when: String },
    Place { asset: String, lat: f64, lon: f64 },
    /// A tag (full path) put on or taken off a picture.
    Tag { asset: String, path: String, on: bool },
    /// `album` is a temporary id (`new-…`) until the server made it.
    AlbumCreate { album: String, name: String, assets: Vec<String> },
    AlbumAdd { album: String, assets: Vec<String> },
    AlbumRemove { album: String, assets: Vec<String> },
    AlbumRename { album: String, name: String },
    AlbumDelete { album: String },
    PersonName { person: String, name: String },
    /// Two people are one: `from`'s faces become `into`'s and `from` goes.
    PersonMerge { into: String, from: String },
    PersonHide { person: String, hidden: bool },
    /// One face given to another person.
    FaceMove { face: String, person: String },
    /// One face given to a new person of this name (made when sent).
    FaceNewPerson { face: String, name: String },
    /// The whole edit recipe (`edits.rs`): kept in the picture's metadata, its turns and crop
    /// also as Immich's own edits.
    Edits { asset: String, ops: Vec<crate::imaging::EditOp> },
}

impl Op {
    pub(super) fn uncertain(&self) -> bool {
        matches!(self, Self::AlbumCreate { .. } | Self::FaceNewPerson { .. } | Self::PersonMerge { .. })
    }

    pub(super) fn recovery_detail(&self) -> Option<String> {
        match self {
            Self::AlbumCreate { name, .. } => Some(crate::msg!("immich-recover-album", "Create album “{name}”", name = name.clone()).into()),
            Self::FaceNewPerson { name, .. } => Some(crate::msg!("immich-recover-person", "Create person “{name}”", name = name.clone()).into()),
            Self::PersonMerge { into, from } => Some(crate::msg!("immich-recover-merge", "Merge person {from} into {into}", from = from.clone(), into = into.clone()).into()),
            _ => None,
        }
    }

    /// About the server's people (`people.rs`).
    pub(super) fn about_people(&self) -> bool {
        matches!(self, Op::PersonName { .. } | Op::PersonMerge { .. } | Op::PersonHide { .. } | Op::FaceMove { .. } | Op::FaceNewPerson { .. })
    }

    fn asset(&self) -> Option<&str> {
        match self {
            Op::Favorite { asset, .. } | Op::Rating { asset, .. } | Op::Caption { asset, .. } | Op::Date { asset, .. } | Op::Place { asset, .. } | Op::Tag { asset, .. } | Op::Edits { asset, .. } => Some(asset),
            _ => None,
        }
    }

    fn album(&self) -> Option<&str> {
        match self {
            Op::AlbumCreate { album, .. } | Op::AlbumAdd { album, .. } | Op::AlbumRemove { album, .. } | Op::AlbumRename { album, .. } | Op::AlbumDelete { album } => Some(album),
            _ => None,
        }
    }

    /// A later op that replaces this one (the same field of the same picture).
    fn same_field(&self, other: &Op) -> bool {
        use Op::*;
        match (self, other) {
            (Favorite { asset: a, .. }, Favorite { asset: b, .. }) | (Rating { asset: a, .. }, Rating { asset: b, .. }) | (Caption { asset: a, .. }, Caption { asset: b, .. }) | (Date { asset: a, .. }, Date { asset: b, .. }) | (Place { asset: a, .. }, Place { asset: b, .. }) => a == b,
            (Tag { asset: a, path: p, .. }, Tag { asset: b, path: q, .. }) => a == b && p.eq_ignore_ascii_case(q),
            (PersonName { person: a, .. }, PersonName { person: b, .. }) | (PersonHide { person: a, .. }, PersonHide { person: b, .. }) => a == b,
            (FaceMove { face: a, .. } | FaceNewPerson { face: a, .. }, FaceMove { face: b, .. } | FaceNewPerson { face: b, .. }) => a == b,
            (Edits { asset: a, .. }, Edits { asset: b, .. }) => a == b,
            _ => false,
        }
    }
}

/// The write queue, saved whole after each change.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default)]
pub struct Queue {
    next: u64,
    pub ops: Vec<(u64, Op)>,
    #[serde(skip)]
    pub(super) protected: Vec<u64>,
}

impl Queue {
    pub(super) fn valid(&self) -> bool {
        // Leave headroom for allocating new sequence and temporary album ids.
        self.next <= u64::MAX / 2
            && self.ops.first().is_none_or(|(seq, _)| *seq > 0)
            && self.ops.last().is_none_or(|(seq, _)| *seq <= self.next)
            && self.ops.windows(2).all(|pair| pair[0].0 < pair[1].0)
    }

    pub(super) fn push(&mut self, op: Op) {
        // a newer value of a field replaces the waiting one
        self.ops.retain(|(seq, old)| self.protected.contains(seq) || !old.same_field(&op));
        self.next += 1;
        self.ops.push((self.next, op));
    }

    pub(super) fn temp_album(&mut self) -> String {
        self.next += 1;
        format!("new-{}", self.next)
    }
}

/// The fields of the server's notes that have a change waiting.
#[derive(Default)]
pub(super) struct Pending {
    /// asset id → fields
    notes: HashMap<String, Fields>,
    pub albums: HashSet<String>,
    /// Pictures whose people have a pending change.
    people: HashSet<String>,
}

#[derive(Default, Clone, Copy)]
struct Fields {
    flag: bool,
    rating: bool,
    caption: bool,
    tags: bool,
    edits: bool,
}

impl Pending {
    pub(super) fn of(q: &Queue, mirror: &Mirror) -> Pending {
        let mut p = Pending::default();
        let mut people = HashSet::new();
        let mut faces = HashSet::new();
        for (_, op) in &q.ops {
            if let Some(a) = op.album() {
                p.albums.insert(a.to_string());
            }
            match op {
                Op::PersonName { person, .. } => { people.insert(person.as_str()); }
                Op::PersonMerge { into, from } => { people.extend([into.as_str(), from.as_str()]); }
                Op::FaceMove { face, .. } | Op::FaceNewPerson { face, .. } => { faces.insert(face.as_str()); }
                _ => {}
            }
            let Some(asset) = op.asset() else { continue };
            let f = p.notes.entry(asset.to_string()).or_default();
            match op {
                Op::Favorite { .. } => f.flag = true,
                Op::Tag { path, .. } if path.eq_ignore_ascii_case(REJECT_TAG) => f.flag = true,
                Op::Tag { .. } => f.tags = true,
                Op::Rating { .. } => f.rating = true,
                Op::Caption { .. } => f.caption = true,
                Op::Edits { .. } => f.edits = true,
                _ => {}
            }
        }
        if !people.is_empty() || !faces.is_empty() {
            p.people.extend(mirror.faces.values().filter(|face| {
                faces.contains(face.id.as_str())
                    || face.person_id.as_deref().is_some_and(|id| people.contains(id))
            }).map(|face| face.asset_id.clone()));
        }
        p
    }

    /// The server's note with the fields that wait for a change kept as last sent.
    pub(super) fn hold(&self, asset: &str, server: &ServerNote, sent: Option<&ServerNote>) -> ServerNote {
        let Some(s) = sent else { return server.clone() };
        let mut n = server.clone();
        if self.people.contains(asset) {
            n.people = s.people.clone();
        }
        let Some(f) = self.notes.get(asset) else { return n };
        if f.flag {
            n.flag = s.flag;
        }
        if f.rating {
            n.rating = s.rating;
        }
        if f.caption {
            n.caption = s.caption.clone();
        }
        if f.tags {
            n.tags = s.tags.clone();
        }
        if f.edits {
            n.edits = s.edits.clone();
        }
        n
    }
}

/// What was last written for the fields the server doesn't send back as notes.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Written {
    pub taken: Option<String>,
    pub place: Option<(f64, f64)>,
    /// Unix seconds of the last time they were queued, and how many times they were sent
    /// again because the server didn't show them (`verify`).
    pub at: i64,
    pub tries: u8,
}

impl Written {
    fn is_empty(&self) -> bool {
        self.taken.is_none() && self.place.is_none()
    }
}

/// Seconds after writing a date or place before checking that the server shows it.
pub(super) const VERIFY_AFTER: i64 = 15;
/// Times a date or place is sent again when the server doesn't show it.
const VERIFY_TRIES: u8 = 3;

/// The full name of a tag: its parents from the library's hierarchy, then itself.
pub fn path_of(tag: &str, parents: &BTreeMap<String, String>) -> String {
    let mut parts = vec![tag.trim().to_string()];
    let mut at = tag.to_string();
    // a loop in the hierarchy can't make this run forever
    for _ in 0..32 {
        let Some(p) = parents.get(&at).or_else(|| parents.iter().find(|(k, _)| crate::tags::key(k) == crate::tags::key(&at)).map(|(_, v)| v)) else { break };
        if p.trim().is_empty() || parts.iter().any(|x| crate::tags::key(x) == crate::tags::key(p)) {
            break;
        }
        parts.push(p.trim().to_string());
        at = p.clone();
    }
    parts.reverse();
    parts.join("/")
}

/// A date taken as the local time it shows (a year or month alone: its first day).
pub fn local_text(d: &crate::taken::DateTime) -> Option<String> {
    let secs = crate::taken::seconds(d)?;
    let t = chrono::DateTime::from_timestamp(secs, 0)?.with_timezone(&chrono::Local).naive_local();
    Some(t.format("%Y-%m-%dT%H:%M:%S").to_string())
}

/// The local time with the offset Immich should read it in: the picture's own time zone as
/// the server has it now (its local time minus its UTC time; Immich takes the zone from the
/// place), else this computer's at that date. Immich turns the date into the zone of the
/// picture's place, so with this offset it shows the time as written.
fn with_offset(local: &str, asset: Option<&Asset>, exif: Option<&api::sync::Exif>) -> Option<String> {
    use chrono::TimeZone;
    let naive = chrono::NaiveDateTime::parse_from_str(local, "%Y-%m-%dT%H:%M:%S").ok()?;
    let picture = || -> Option<i32> {
        let shown = naive_of(asset?.local_date_time.as_deref()?)?;
        let utc = chrono::DateTime::parse_from_rfc3339(exif?.date_time_original.as_deref()?).ok()?.naive_utc();
        let secs = i32::try_from((shown - utc).num_seconds()).ok()?;
        (secs.abs() <= 14 * 3600).then_some(secs)
    };
    let offset = picture().or_else(|| chrono::Local.from_local_datetime(&naive).earliest().map(|t| t.offset().local_minus_utc()))?;
    let tz = chrono::FixedOffset::east_opt(offset)?;
    Some(tz.from_local_datetime(&naive).single()?.to_rfc3339_opts(chrono::SecondsFormat::Secs, false))
}

fn sorted_tags(tags: &[String]) -> Vec<String> {
    let mut t: Vec<String> = tags.iter().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()).collect();
    t.sort();
    t.dedup_by(|a, b| crate::tags::key(a) == crate::tags::key(b));
    t
}

impl Engine {
    /// Compare the window's notes with what was last agreed with the server and queue the
    /// differences (called on the window's thread when the library is saved). Returns how
    /// many changes were queued.
    pub fn queue_from(&self, mut part: LibraryPart) -> Result<usize, String> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        if writes.sent.unsynced || writes.legacy_queue {
            if self.data.is_some() {
                let mut next = writes.clone();
                part.server_generation = next.notes.as_ref().map_or(0, |notes| notes.server_generation);
                next.notes = Some(part);
                if next.notes != writes.notes {
                    self.commit_writes(&mut writes, next)?;
                }
            }
            return Ok(0);
        }
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let mut next = writes.clone();
        let q = &mut next.queue;
        let before = q.ops.len();
        let mut queued = 0usize;
        let mut push = |q: &mut Queue, op: Op| {
            queued += 1;
            q.push(op);
        };
        let Sent { notes, written, albums, .. } = &mut next.sent;
        let empty = Meta::default();
        let pending_people = q.ops.iter().any(|(_, op)| op.about_people());
        // names of people: on which pictures each was, and what each picture gained
        let mut lost: HashMap<String, Vec<String>> = HashMap::new();
        let mut gained: HashMap<String, Vec<String>> = HashMap::new();
        for (key, s) in notes.iter_mut() {
            let Some(id) = self.asset_of(key).map(str::to_string) else { continue };
            // someone else's picture: only its owner can change it on the server, so what is
            // noted here stays here (and the record keeps the server's, so it isn't given back)
            if m.assets.get(&id).is_some_and(|a| !m.mine(a)) {
                continue;
            }
            let w = part.meta.get(key).unwrap_or(&empty);
            // pick and reject
            if w.flag != s.flag {
                let (was_pick, pick) = (s.flag == Flag::Pick, w.flag == Flag::Pick);
                let (was_reject, reject) = (s.flag == Flag::Reject, w.flag == Flag::Reject);
                if was_pick != pick {
                    push(q, Op::Favorite { asset: id.clone(), on: pick });
                }
                if was_reject != reject {
                    push(q, Op::Tag { asset: id.clone(), path: REJECT_TAG.into(), on: reject });
                }
                s.flag = w.flag;
            }
            let rating = w.rating.min(crate::library::MAX_RATING);
            if rating != s.rating {
                push(q, Op::Rating { asset: id.clone(), rating: (rating > 0).then_some(rating) });
                s.rating = rating;
            }
            if w.caption != s.caption {
                push(q, Op::Caption { asset: id.clone(), text: w.caption.clone() });
                s.caption = w.caption.clone();
            }
            // tags, compared ignoring case
            let wt = sorted_tags(&w.tags);
            if wt != s.tags {
                let keys = |v: &[String]| v.iter().map(|t| crate::tags::key(t)).collect::<HashSet<_>>();
                let (wk, sk) = (keys(&wt), keys(&s.tags));
                let on_server = m.tags_of(&id);
                for t in wt.iter().filter(|t| !sk.contains(&crate::tags::key(t))) {
                    push(q, Op::Tag { asset: id.clone(), path: path_of(t, &part.tag_parents), on: true });
                }
                for t in s.tags.iter().filter(|t| !wk.contains(&crate::tags::key(t))) {
                    // the path the server has it under
                    let path = on_server.iter().find(|p| leaf(p).eq_ignore_ascii_case(t)).cloned().unwrap_or_else(|| path_of(t, &part.tag_parents));
                    push(q, Op::Tag { asset: id.clone(), path, on: false });
                }
                s.tags = wt;
            }
            // the edit recipe (one of a newer AlbumCraft is never written over)
            if !s.edits_newer && w.edits != s.edits {
                push(q, Op::Edits { asset: id.clone(), ops: w.edits.clone() });
                s.edits = w.edits.clone();
            }
            // people: only a person renamed everywhere can be sent (below)
            if !pending_people && w.people != s.people {
                for n in s.people.iter().filter(|n| !w.people.contains(n)) {
                    lost.entry(n.clone()).or_default().push(key.clone());
                }
                let new: Vec<String> = w.people.iter().filter(|n| !s.people.contains(n)).cloned().collect();
                if !new.is_empty() {
                    gained.insert(key.clone(), new);
                }
            }
            // date taken and place: what was last written
            let wr = written.entry(key.clone()).or_default();
            let taken = w.taken.as_ref().and_then(local_text);
            if taken.is_some() && taken != wr.taken
                && let Some(when) = taken.clone()
            {
                push(q, Op::Date { asset: id.clone(), when });
                (wr.at, wr.tries) = (now_secs(), 0);
            }
            wr.taken = taken;
            let place = match &w.place {
                Some(crate::geo::Place::Set { lat, lon, .. }) => Some((*lat, *lon)),
                _ => None,
            };
            if place.is_some() && place != wr.place
                && let Some((lat, lon)) = place
            {
                push(q, Op::Place { asset: id.clone(), lat, lon });
                (wr.at, wr.tries) = (now_secs(), 0);
            }
            wr.place = place;
        }
        written.retain(|_, w| !w.is_empty());
        // a person renamed: every picture that had the name lost it and gained one same name
        for (name, keys) in &lost {
            let Some(person) = m.people.values().find(|p| p.name == *name && !p.is_hidden) else { continue };
            let had = notes.values().filter(|s| s.people.contains(name)).count();
            let news: HashSet<&String> = keys.iter().filter_map(|k| gained.get(k)).flat_map(|v| v.iter()).collect();
            let every = keys.iter().all(|k| gained.get(k).is_some_and(|g| g.len() == 1));
            if had != keys.len() || !every || news.len() != 1 {
                continue;
            }
            let Some(new) = news.into_iter().next().cloned() else { continue };
            if m.people.values().any(|p| p.name == new) {
                continue;
            }
            push(q, Op::PersonName { person: person.id.clone(), name: new.clone() });
            for k in keys {
                if let Some(s) = notes.get_mut(k) {
                    s.people.retain(|n| n != name);
                    s.people.push(new.clone());
                    s.people.sort();
                }
            }
        }
        // albums, by name; one album gone and one new together is a rename
        let mut matched: HashSet<String> = HashSet::new();
        let mut new_local = vec![];
        for al in part.albums.iter().filter(|a| a.server) {
            let found = albums.iter().find(|(id, (n, _))| *n == al.name && !matched.contains(*id)).map(|(id, _)| id.clone());
            match found {
                Some(id) => {
                    matched.insert(id.clone());
                    // someone else's album: pictures go in and out only as an editor
                    if matches!(m.album_role(&id), "owner" | "editor") {
                        self.queue_album_keys(q, albums, &id, al);
                    }
                }
                None => new_local.push(al),
            }
        }
        // an album gone and a new one with mostly its pictures (or the only two): renamed
        // (someone else's album gone from the window is not theirs to delete or rename: left as is)
        let gone: Vec<String> = albums.keys().filter(|id| !matched.contains(*id) && m.album_role(id) == "owner").cloned().collect();
        let only_pair = gone.len() == 1 && new_local.len() == 1;
        for id in gone {
            let had: HashSet<&String> = albums.get(&id).map(|e| e.1.iter().collect()).unwrap_or_default();
            let likeness = |al: &Album| {
                let both = al.keys.iter().filter(|k| had.contains(k)).count();
                let either = had.len() + al.keys.len() - both;
                if either == 0 { 1.0 } else { both as f64 / either as f64 }
            };
            let best = new_local.iter().enumerate().map(|(i, al)| (i, likeness(al))).max_by(|a, b| a.1.total_cmp(&b.1));
            match best {
                Some((i, l)) if only_pair || l >= 0.5 => {
                    let al = new_local.remove(i);
                    push(q, Op::AlbumRename { album: id.clone(), name: al.name.clone() });
                    if let Some(e) = albums.get_mut(&id) {
                        e.0 = al.name.clone();
                    }
                    self.queue_album_keys(q, albums, &id, al);
                }
                _ => {
                    push(q, Op::AlbumDelete { album: id.clone() });
                    albums.remove(&id);
                }
            }
        }
        for al in new_local {
            let temp = q.temp_album();
            let assets: Vec<String> = al.keys.iter().filter_map(|k| self.asset_of(k)).map(str::to_string).collect();
            push(q, Op::AlbumCreate { album: temp.clone(), name: al.name.clone(), assets });
            albums.insert(temp, (al.name.clone(), sorted_keys(&al.keys)));
        }
        if self.data.is_some() {
            part.meta.retain(|_, meta| !meta.is_empty());
            next.notes = Some(part);
        }
        let resume_albums = std::mem::take(&mut next.save_recovered_album_edits);
        if queued > 0 || q.ops.len() != before || next.notes != writes.notes || resume_albums {
            drop(m);
            self.commit_writes(&mut writes, next)?;
        }
        if resume_albums {
            self.poke();
        }
        Ok(queued)
    }

    /// Dates and places written a while ago that the server doesn't show are sent again (at
    /// most `VERIFY_TRIES` times): Immich shows a date in the time zone of the picture's place,
    /// which a place written with it changes, and a write can be lost when Immich reads the
    /// picture again at the same moment. Called with the changes (`take_changes`).
    pub(super) fn verify(&self, m: &Mirror, sent: &mut Sent, q: &mut Queue) -> bool {
        let now = now_secs();
        let mut queued = false;
        for (key, wr) in sent.written.iter_mut() {
            if wr.tries >= VERIFY_TRIES || now.saturating_sub(wr.at) < VERIFY_AFTER {
                continue;
            }
            let Some(id) = self.asset_of(key) else { continue };
            if q.ops.iter().any(|(_, o)| o.asset() == Some(id) && matches!(o, Op::Date { .. } | Op::Place { .. })) {
                continue;
            }
            let (Some(a), e) = (m.assets.get(id), m.exif.get(id)) else { continue };
            if !m.mine(a) {
                continue;
            }
            let mut again = false;
            if let Some(t) = &wr.taken
                && a.local_date_time.as_deref().and_then(|s| s.get(..19)) != Some(t.as_str())
            {
                q.push(Op::Date { asset: id.to_string(), when: t.clone() });
                again = true;
            }
            if let Some((lat, lon)) = wr.place {
                let shown = e.and_then(|e| Some((e.latitude?, e.longitude?)));
                if !shown.is_some_and(|(a, b)| (a - lat).abs() < 1e-4 && (b - lon).abs() < 1e-4) {
                    q.push(Op::Place { asset: id.to_string(), lat, lon });
                    again = true;
                }
            }
            if again {
                wr.tries += 1;
                wr.at = now;
                queued = true;
            }
        }
        queued
    }

    fn queue_album_keys(&self, q: &mut Queue, albums: &mut BTreeMap<String, (String, Vec<String>)>, id: &str, al: &Album) {
        let Some(entry) = albums.get_mut(id) else { return };
        let had: HashSet<&String> = entry.1.iter().collect();
        let has: HashSet<&String> = al.keys.iter().collect();
        let ids = |keys: Vec<&String>| keys.into_iter().filter_map(|k| self.asset_of(k)).map(str::to_string).collect::<Vec<_>>();
        let add = ids(al.keys.iter().filter(|k| !had.contains(k)).collect());
        let remove = ids(entry.1.iter().filter(|k| !has.contains(k)).collect());
        if !add.is_empty() {
            q.push(Op::AlbumAdd { album: id.to_string(), assets: add });
        }
        if !remove.is_empty() {
            q.push(Op::AlbumRemove { album: id.to_string(), assets: remove });
        }
        entry.1 = sorted_keys(&al.keys);
    }

    /// Changes waiting to be sent.
    pub fn waiting(&self) -> usize {
        self.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.len()
    }

    /// Send the waiting changes. Returns how many were taken by the server; stops at the first
    /// failure that isn't the server refusing the change (no network, signed out, the server
    /// failing), which is returned. `refused` is called with a message for each change dropped.
    pub fn send_queue(&self, refused: &dyn Fn(String)) -> Result<usize, api::Error> {
        let _sending = self.sending.lock().unwrap_or_else(PoisonError::into_inner);
        let ops = {
            let writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
            if !writes.in_flight.is_empty() {
                return Err(uncertain_write());
            }
            writes.queue.ops.iter().take(1_000).cloned().collect::<Vec<_>>()
        };
        if ops.is_empty() {
            return Ok(0);
        }
        let denied: HashSet<_> = {
            let mirror = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            ops.iter().filter(|(_, op)| !may_send(&mirror, op)).map(|(seq, _)| *seq).collect()
        };
        let mut completed: Vec<_> = denied.iter().copied().collect();
        if !denied.is_empty() {
            refused(crate::msg!("immich-write-permission-changed", "Some queued changes could not be sent because access changed on Immich.").into());
        }
        let ops = ops.into_iter().filter(|(seq, _)| !denied.contains(seq)).collect();
        let result = self.send_round(ops, refused, &mut completed);
        if !completed.is_empty() {
            if self.data.is_some() {
                self.save_mirror().map_err(api::Error::Local)?;
            }
            self.done(&completed, None, true)?;
            self.poke();
        }
        result
    }

    fn send_round(&self, ops: Vec<(u64, Op)>, refused: &dyn Fn(String), completed: &mut Vec<u64>) -> Result<usize, api::Error> {
        let mut sent = 0;
        let mut finish = |seqs: &[u64], r: Result<(), api::Error>, what: &str| -> Result<(), api::Error> {
            match r {
                Ok(()) => {
                    completed.extend_from_slice(seqs);
                    sent += seqs.len();
                    Ok(())
                }
                Err(e) if keeps(&e) => {
                    self.allow_retry()?;
                    Err(e)
                }
                Err(e) => {
                    refused(crate::msg!("immich-refused", "The server refused a change ({what}): {error}", what = what, error = e.to_string()).into());
                    completed.extend_from_slice(seqs);
                    Ok(())

                }
            }
        };
        // Immich writes each change into the picture's XMP sidecar and reads the picture
        // again: two writes to one picture close together can undo each other (seen on 3.4:
        // a place written right after a caption was lost). So all of a picture's fields go
        // in one call, and a picture just written to is left alone for a few seconds.
        let resting: HashSet<String> = {
            let mut r = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
            r.retain(|_, t| t.elapsed() < REST);
            r.keys().cloned().collect()
        };
        let mut fields: BTreeMap<String, Vec<(u64, Op)>> = BTreeMap::new();
        let mut tags: BTreeMap<(String, bool), Vec<(u64, String)>> = BTreeMap::new();
        let mut albums = vec![];
        for (seq, op) in &ops {
            match op {
                Op::Favorite { asset, .. } | Op::Rating { asset, .. } | Op::Caption { asset, .. } | Op::Date { asset, .. } | Op::Place { asset, .. } => {
                    if !resting.contains(asset) {
                        fields.entry(asset.clone()).or_default().push((*seq, op.clone()));
                    }
                }
                Op::Tag { .. } | Op::Edits { .. } => {}
                _ => albums.push((*seq, op.clone())),
            }
        }
        // tags and edits wait for the pictures written to now, too
        let written_now: HashSet<String> = fields.keys().cloned().collect();
        for (seq, op) in &ops {
            if let Op::Tag { asset, path, on } = op
                && !resting.contains(asset)
                && !fields.contains_key(asset)
            {
                tags.entry((path.clone(), *on)).or_default().push((*seq, asset.clone()));
            }
        }
        let rest = |ids: &[String]| {
            let mut r = self.recent.lock().unwrap_or_else(PoisonError::into_inner);
            for id in ids {
                r.insert(id.clone(), Instant::now());
            }
        };
        let split = |v: &[(u64, String)]| (v.iter().map(|x| x.0).collect::<Vec<_>>(), v.iter().map(|x| x.1.clone()).collect::<Vec<_>>());
        // pictures with only a favourite or only a rating: one call for many (culling)
        let mut bulk: BTreeMap<String, Vec<(u64, String)>> = BTreeMap::new();
        let mut single = vec![];
        for (asset, v) in fields {
            match v.as_slice() {
                [(seq, Op::Favorite { on, .. })] => bulk.entry(serde_json::json!({ "isFavorite": on }).to_string()).or_default().push((*seq, asset)),
                [(seq, Op::Rating { rating: r, .. })] => bulk.entry(serde_json::json!({ "rating": r }).to_string()).or_default().push((*seq, asset)),
                _ => single.push((asset, v)),
            }
        }
        for (body, v) in bulk {
            let body: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
            for chunk in v.chunks(500) {
                let (seqs, ids) = split(chunk);
                if !self.begin_request(&seqs)? {
                    continue;
                }
                rest(&ids);
                finish(&seqs, self.client.update_assets(&ids, body.clone()), &self.names(&ids))?;
            }
        }
        for (asset, v) in single {
            let mut body = serde_json::Map::new();
            let (picture, exif) = {
                let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
                (m.assets.get(&asset).cloned(), m.exif.get(&asset).cloned())
            };
            for (_, op) in &v {
                match op {
                    Op::Favorite { on, .. } => {
                        body.insert("isFavorite".into(), serde_json::json!(on));
                    }
                    Op::Rating { rating: r, .. } => {
                        body.insert("rating".into(), serde_json::json!(r));
                    }
                    Op::Caption { text, .. } => {
                        body.insert("description".into(), serde_json::json!(text));
                    }
                    Op::Date { when, .. } => {
                        if let Some(t) = with_offset(when, picture.as_ref(), exif.as_ref()) {
                            body.insert("dateTimeOriginal".into(), serde_json::json!(t));
                        }
                    }
                    Op::Place { lat, lon, .. } => {
                        body.insert("latitude".into(), serde_json::json!(lat));
                        body.insert("longitude".into(), serde_json::json!(lon));
                    }
                    _ => {}
                }
            }
            let seqs: Vec<u64> = v.iter().map(|x| x.0).collect();
            if !self.begin_request(&seqs)? {
                continue;
            }
            rest(std::slice::from_ref(&asset));
            finish(&seqs, self.client.update_asset(&asset, serde_json::Value::Object(body)), &self.names(std::slice::from_ref(&asset)))?;
        }
        if !tags.is_empty() {
            // the tags put on pictures, made when missing; those taken off must exist already
            let wanted: Vec<String> = tags.keys().filter(|(_, on)| *on).map(|(p, _)| p.clone()).collect::<BTreeSet<_>>().into_iter().collect();
            let made = if wanted.is_empty() { Ok(vec![]) } else { self.client.upsert_tags(&wanted) };
            let made = match made {
                Ok(t) => t,
                Err(e) if keeps(&e) => return Err(e),
                Err(e) => {
                    let seqs: Vec<u64> = tags.iter().filter(|((_, on), _)| *on).flat_map(|(_, v)| v.iter().map(|x| x.0)).collect();
                    finish(&seqs, Err(e), &wanted.join(", "))?;
                    vec![]
                }
            };
            {
                let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
                for t in &made {
                    m.tags.insert(t.id.clone(), t.clone());
                }
            }
            for ((path, on), v) in tags {
                let tag = self.mirror.read().unwrap_or_else(PoisonError::into_inner).tags.values().find(|t| t.value.eq_ignore_ascii_case(&path)).map(|t| t.id.clone());
                let (seqs, ids) = split(&v);
                let Some(tag) = tag else {
                    // taking off a tag the server doesn't have: nothing to do
                    finish(&seqs, Ok(()), &path)?;
                    continue;
                };
                if !self.begin_request(&seqs)? {
                    continue;
                }
                rest(&ids);
                let r = if on { self.client.tag_assets(std::slice::from_ref(&tag), &ids) } else { self.client.untag_assets(&tag, &ids) };
                let ok = r.is_ok();
                let label = format!("{path}: {}", self.names(&ids));
                if ok {
                    let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
                    let set = m.tagged.entry(tag.clone()).or_default();
                    for id in ids {
                        if on {
                            set.insert(id);
                        } else {
                            set.remove(&id);
                        }
                    }
                    if set.is_empty() {
                        m.tagged.remove(&tag);
                    }
                }
                finish(&seqs, r, &label)?;
            }
        }
        // edit recipes, for pictures not written to in this round
        for (seq, op) in &ops {
            let Op::Edits { asset, ops: recipe } = op else { continue };
            if resting.contains(asset) || written_now.contains(asset) {
                continue;
            }
            if !self.begin_request(&[*seq])? {
                continue;
            }
            rest(std::slice::from_ref(asset));
            let r = self.send_edits(asset, recipe);
            finish(&[*seq], r, &self.names(std::slice::from_ref(asset)))?;
        }
        // albums and people, in the order they were made
        let mut albums_made = 0;
        for (seq, _) in albums {
            // as the queue has it now (an album made just before has its real id)
            let Some(op) = self.current(seq) else { continue };
            let label = match &op {
                Op::AlbumCreate { name, .. } | Op::AlbumRename { name, .. } => name.clone(),
                Op::PersonName { name, .. } => name.clone(),
                Op::PersonMerge { into, .. } => self.mirror.read().unwrap_or_else(PoisonError::into_inner).people.get(into).map(|p| p.name.clone()).unwrap_or_default(),
                Op::PersonHide { .. } => crate::msg!("immich-person-hidden", "a person hidden").into(),
                Op::FaceNewPerson { name, .. } => name.clone(),
                Op::FaceMove { person, .. } => self.mirror.read().unwrap_or_else(PoisonError::into_inner).people.get(person).map(|p| p.name.clone()).unwrap_or_default(),
                _ => self.album_name(op.album().unwrap_or_default()),
            };
            if !self.begin_request(&[seq])? {
                continue;
            }
            let r = match &op {
                // an album whose making was refused: what followed can't be sent either
                _ if op.album().is_some_and(|a| a.starts_with("new-")) && !matches!(op, Op::AlbumCreate { .. }) => Ok(()),
                Op::AlbumCreate { album, name, assets } => match self.client.create_album(name, assets) {
                    Ok(id) => {
                        self.done(&[seq], Some((album, &id, name, assets)), true)?;
                        // The id mapping and removal of the create operation were committed together.
                        albums_made += 1;
                        continue;
                    }
                    Err(e) if uncertain_create(&e) => return Err(uncertain_write()),
                    Err(e) => Err(e),
                },
                Op::AlbumAdd { album, assets } => self.client.add_to_album(album, assets),
                Op::AlbumRemove { album, assets } => self.client.remove_from_album(album, assets),
                Op::AlbumRename { album, name } => self.client.rename_album(album, name),
                Op::AlbumDelete { album } => self.client.delete_album(album),
                Op::PersonName { person, name } => self.client.rename_person(person, name),
                Op::PersonMerge { into, from } => self.client.merge_people(into, std::slice::from_ref(from)),
                Op::PersonHide { person, hidden } => self.client.hide_person(person, *hidden),
                Op::FaceMove { face, person } => self.client.reassign_face(person, face),
                Op::FaceNewPerson { face, name } => match self.client.create_person(name) {
                    // the person exists from here: a refused face stays theirs to give again
                    Ok(id) => {
                        self.person_made(&id, name);
                        if self.data.is_some() {
                            self.save_mirror().map_err(api::Error::Local)?;
                        }
                        let move_face = Op::FaceMove { face: face.clone(), person: id };
                        self.record_created_person(seq, move_face)?;
                        // Leave the idempotent assignment queued for a later round.
                        continue;
                    }
                    Err(e) => Err(e),
                },
                _ => Ok(()),
            };
            if op.uncertain() {
                if r.as_ref().is_err_and(uncertain_create) {
                    return Err(uncertain_write());
                }
                if r.is_ok() && op.about_people() {
                    self.person_done(&op);
                    if self.data.is_some() {
                        self.save_mirror().map_err(api::Error::Local)?;
                    }
                    self.done(&[seq], None, true)?;
                    albums_made += 1;
                    continue;
                }
            } else if r.is_ok() && op.about_people() {
                self.person_done(&op);
            }
            finish(&[seq], r, &label)?;
        }
        Ok(sent + albums_made)
    }

    /// Write a picture's recipe to its metadata, and its turns and crop as Immich's own edits
    /// (an Immich mirror there is kept: AlbumCraft has no such step).
    fn send_edits(&self, asset: &str, recipe: &[crate::imaging::EditOp]) -> Result<(), api::Error> {
        use super::edits::{self, Action};
        let current = edits::immich_of(&self.mirror.read().unwrap_or_else(PoisonError::into_inner), asset);
        let dims = self.plain_dims(asset);
        let list: Vec<Action> = match dims {
            Some(d) => edits::to_immich(recipe, d).into_iter().chain(current.iter().filter(|a| matches!(a, Action::Mirror(_))).cloned()).collect(),
            // the size unknown: Immich's edits stay as they are
            None => current.clone(),
        };
        let value = edits::recipe_value(recipe, &edits::hash(&list));
        if serde_json::to_vec(&value).map_or(true, |b| b.len() > edits::MAX_RECIPE) {
            return Err(api::Error::Invalid(crate::msg!("immich-recipe-too-large", "the edits are too large to keep on the server").into()));
        }
        // Immich's edits first: a stop between the two leaves a recipe that reads them back
        let new_edits = if list == current {
            None
        } else if list.is_empty() {
            self.client.delete_edits(asset)?;
            Some(vec![])
        } else {
            Some(self.client.set_edits(asset, &list.iter().map(Action::edit).collect::<Vec<_>>())?)
        };
        self.client.put_metadata(asset, edits::KEY, &value)?;
        // the mirror as the server has it now (the sync says the same later)
        let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
        if let Some(new) = new_edits {
            m.edits.retain(|_, e| e.asset_id != asset);
            for e in new {
                m.edits.insert(e.id.clone(), e);
            }
        }
        m.metadata.entry(asset.to_string()).or_default().insert(edits::KEY.into(), value);
        drop(m);
        Ok(())
    }

    /// Record the sequences before the request. If another save superseded an operation
    /// since the send round was planned, skip this batch and replan on the next round.
    fn begin_request(&self, seqs: &[u64]) -> Result<bool, api::Error> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut uncertain = false;
        for seq in seqs {
            let Ok(index) = writes.queue.ops.binary_search_by_key(seq, |(s, _)| *s) else {
                return Ok(false);
            };
            let Some((_, op)) = writes.queue.ops.get(index) else { return Ok(false) };
            uncertain |= op.uncertain();
        }
        if uncertain {
            let mut next = writes.clone();
            next.in_flight = seqs.to_vec();
            let needs_review = next.legacy_review.iter().any(|seq| seqs.contains(seq));
            next.legacy_review.retain(|seq| !seqs.contains(seq));
            self.commit_writes(&mut writes, next).map_err(api::Error::Local)?;
            if needs_review {
                return Err(uncertain_write());
            }
        }
        Ok(true)
    }

    /// The caller can safely retry an idempotent request or one the server did not accept.
    fn allow_retry(&self) -> Result<(), api::Error> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        if writes.in_flight.is_empty() {
            return Ok(());
        }
        let mut next = writes.clone();
        next.in_flight.clear();
        self.commit_writes(&mut writes, next).map_err(api::Error::Local)
    }

    /// Commit the acknowledgement, including any new album id, in the same checkpoint.
    fn done(&self, seqs: &[u64], album_id: Option<(&str, &str, &str, &[String])>, acknowledged: bool) -> Result<(), api::Error> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = writes.clone();
        let seqs: HashSet<_> = seqs.iter().copied().collect();
        next.queue.ops.retain(|(s, _)| !seqs.contains(s));
        next.in_flight.retain(|seq| !seqs.contains(seq));
        next.legacy_review.retain(|seq| !seqs.contains(seq));
        next.awaiting_readback |= acknowledged && self.data.is_some();
        if let Some((temp, id, _, _)) = album_id {
            for (_, op) in &mut next.queue.ops {
                match op {
                    Op::AlbumAdd { album, .. } | Op::AlbumRemove { album, .. } | Op::AlbumRename { album, .. } | Op::AlbumDelete { album } if album == temp => *album = id.to_string(),
                    _ => {}
                }
            }
            if let Some(entry) = next.sent.albums.remove(temp) {
                next.sent.albums.insert(id.to_string(), entry);
            }
        }
        self.commit_writes(&mut writes, next).map_err(api::Error::Local)?;
        if let Some((_, id, name, assets)) = album_id {
            self.remember_album(id, name, assets);
        }
        Ok(())
    }

    fn record_created_person(&self, seq: u64, assignment: Op) -> Result<(), api::Error> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut next = writes.clone();
        let index = next.queue.ops.binary_search_by_key(&seq, |(seq, _)| *seq)
            .map_err(|_| uncertain_write())?;
        let Some((_, op)) = next.queue.ops.get_mut(index) else { return Err(uncertain_write()) };
        *op = assignment;
        next.in_flight.retain(|id| *id != seq);
        self.commit_writes(&mut writes, next).map_err(api::Error::Local)
    }

    pub fn resolve_interrupted(&self, retry: bool) -> Result<(), String> {
        self.with_sender(|| {
            let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
            let mut next = writes.clone();
            if next.in_flight.is_empty() {
                return Ok(());
            }
            if !retry {
                let albums: HashSet<_> = next.queue.ops.iter()
                    .filter(|(seq, _)| next.in_flight.contains(seq))
                    .filter_map(|(_, op)| op.album().map(str::to_string)).collect();
                next.queue.ops.retain(|(seq, op)| {
                    !next.in_flight.contains(seq) && !op.album().is_some_and(|id| albums.contains(id))
                });
                next.legacy_review.retain(|seq| next.queue.ops.binary_search_by_key(seq, |(seq, _)| *seq).is_ok());
            }
            next.in_flight.clear();
            self.commit_writes(&mut writes, next)?;
            self.set_status(|status| status.write_error = None);
            self.poke();
            self.send_soon();
            Ok(())
        })
    }

    fn current(&self, seq: u64) -> Option<Op> {
        self.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.iter().find(|(s, _)| *s == seq).map(|(_, o)| o.clone())
    }

    fn remember_album(&self, id: &str, name: &str, assets: &[String]) {
        let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
        m.albums.insert(id.to_string(), api::sync::Album { id: id.to_string(), name: name.to_string(), ..Default::default() });
        for a in assets {
            m.album_assets.insert((id.to_string(), a.clone()));
        }
    }

    fn album_name(&self, id: &str) -> String {
        self.mirror.read().unwrap_or_else(PoisonError::into_inner).albums.get(id).map(|a| a.name.clone()).unwrap_or_default()
    }

    /// The file names of some pictures, for a message.
    fn names(&self, ids: &[String]) -> String {
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let mut names: Vec<String> = ids.iter().take(3).map(|i| m.assets.get(i).map(|a| a.original_file_name.clone()).unwrap_or_else(|| i.clone())).collect();
        if ids.len() > 3 {
            names.push(format!("+{}", ids.len() - 3));
        }
        names.join(", ")
    }

    /// Publish an edited version of a picture (blocking): `file` (rendered by the caller) is
    /// uploaded, marked as made from it (`RENDERED_FROM`), stacked on it and shown for the
    /// stack, so the Immich apps show the picture as edited in AlbumCraft. A version published
    /// before is moved to the trash. Returns the new picture's id.
    pub fn publish(&self, key: &str, file: &Path) -> Result<String, api::Error> {
        let id = self.asset_of(key).ok_or_else(|| api::Error::Invalid("not a picture of this server".into()))?.to_string();
        let (created, before): (String, Vec<String>) = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            let a = m.assets.get(&id);
            let created = a.and_then(|a| a.file_created_at.clone().or(a.local_date_time.clone())).unwrap_or_else(|| chrono::Utc::now().to_rfc3339());
            let before = m
                .metadata
                .iter()
                .filter(|(_, md)| md.get(RENDERED_FROM).and_then(|v| v.get("source")).and_then(|v| v.as_str()) == Some(id.as_str()))
                .map(|(a, _)| a.clone())
                .collect();
            (created, before)
        };
        // marked with the upload: never shown here, not even for a moment
        let value = serde_json::json!({ "source": id, "format": 1 });
        let up = api::Upload { created: created.clone(), modified: created, metadata: vec![(RENDERED_FROM.into(), value.clone())], ..Default::default() };
        let (new, _) = self.client.upload_file(file, &up, &mut |_, _| true)?;
        self.mirror.write().unwrap_or_else(PoisonError::into_inner).metadata.entry(new.clone()).or_default().insert(RENDERED_FROM.into(), value.clone());
        // a file the server had already keeps its metadata as it was: set it again
        self.client.put_metadata(&new, RENDERED_FROM, &value)?;
        let old: Vec<String> = before.into_iter().filter(|b| *b != new).collect();
        if !old.is_empty() {
            self.client.trash(&old)?;
        }
        self.client.create_stack(&[new.clone(), id])?;
        let _ = self.save_mirror();
        self.poke();
        Ok(new)
    }

    /// Move pictures to Immich's trash (blocking: call off the window's thread).
    pub fn trash(&self, keys: &[String]) -> Result<usize, api::Error> {
        let ids: Vec<String> = keys.iter().filter_map(|k| self.asset_of(k)).map(str::to_string).collect();
        for chunk in ids.chunks(500) {
            self.client.trash(chunk)?;
        }
        // shown as gone at once; the sync stream says the same
        let now = chrono::Utc::now().to_rfc3339();
        let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
        for id in &ids {
            if let Some(a) = m.assets.get_mut(id) {
                a.deleted_at = Some(now.clone());
            }
        }
        drop(m);
        let _ = self.save_mirror();
        self.poke();
        Ok(ids.len())
    }
}

/// How long a picture just written to is left alone (see `send_queue`).
const REST: Duration = Duration::from_secs(5);

/// A malformed response can also follow a successful POST.
fn uncertain_create(e: &api::Error) -> bool {
    match e {
        api::Error::Network(_) | api::Error::Invalid(_) => true,
        api::Error::Http { status, .. } => *status >= 500 || *status == 408,
        _ => false,
    }
}

pub(super) fn uncertain_write() -> api::Error {
    api::Error::Local(crate::msg!("immich-write-uncertain", "Immich may have received a queued change. Check the server before retrying. The local queue was kept for recovery.").into())
}

fn may_send(mirror: &Mirror, op: &Op) -> bool {
    let own = |id: &str| mirror.assets.get(id).map_or(!mirror.complete, |asset| mirror.mine(asset));
    if let Some(asset) = op.asset() {
        return own(asset);
    }
    match op {
        Op::FaceMove { face, .. } | Op::FaceNewPerson { face, .. } => {
            mirror.faces.get(face).map_or(!mirror.complete, |face| own(&face.asset_id))
        }
        Op::AlbumAdd { album, .. } | Op::AlbumRemove { album, .. } => {
            album.starts_with("new-") || ((!mirror.complete || mirror.albums.contains_key(album))
                && matches!(mirror.album_role(album), "owner" | "editor"))
        }
        Op::AlbumRename { album, .. } | Op::AlbumDelete { album } => {
            album.starts_with("new-") || ((!mirror.complete || mirror.albums.contains_key(album))
                && mirror.album_role(album) == "owner")
        }
        _ => true,
    }
}

/// A failure after which the change stays in the queue for the next try.
fn keeps(e: &api::Error) -> bool {
    match e {
        api::Error::Network(_) | api::Error::Unauthorized | api::Error::Stopped => true,
        api::Error::Http { status, .. } => *status >= 500 || *status == 408 || *status == 429,
        _ => false,
    }
}

fn sorted_keys(keys: &[String]) -> Vec<String> {
    let mut k = keys.to_vec();
    k.sort();
    k.dedup();
    k
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account() -> Account {
        Account { address: "https://photos.example.com".into(), ..Default::default() }
    }

    fn mock_requests(replies: Vec<(&'static str, serde_json::Value, &'static str)>) -> (Account, std::thread::JoinHandle<()>) {
        use std::io::{BufRead, BufReader, Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        listener.set_nonblocking(true).unwrap();
        let thread = std::thread::spawn(move || {
            for (request, expected_body, response) in replies {
                let mut socket = (0..250).find_map(|_| match listener.accept() {
                    Ok((socket, _)) => Some(socket),
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20));
                        None
                    }
                    Err(e) => panic!("test server accept: {e}"),
                }).expect("expected the next request");
                socket.set_nonblocking(false).unwrap();
                socket.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
                let mut reader = BufReader::new(&socket);
                let mut header = String::new();
                reader.read_line(&mut header).unwrap();
                assert!(header.starts_with(request), "{header}");
                let mut length = 0;
                loop {
                    header.clear();
                    if reader.read_line(&mut header).unwrap() == 0 || header == "\r\n" {
                        break;
                    }
                    if let Some(value) = header.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = value.trim().parse().unwrap();
                    }
                }
                let mut body = vec![0; length];
                reader.read_exact(&mut body).unwrap();
                assert_eq!(serde_json::from_slice::<serde_json::Value>(&body).unwrap(), expected_body);
                write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{response}", response.len()).unwrap();
            }
        });
        (Account { address, ..Account::default() }, thread)
    }

    fn queue_album(engine: &Engine) -> u64 {
        let mut writes = engine.writes.lock().unwrap();
        let mut next = writes.clone();
        let temp = next.queue.temp_album();
        next.sent.albums.insert(temp.clone(), ("Test".into(), vec![]));
        next.queue.push(Op::AlbumCreate { album: temp.clone(), name: "Test".into(), assets: vec![] });
        let seq = next.queue.next;
        next.queue.push(Op::AlbumRename { album: temp, name: "New name".into() });
        engine.commit_writes(&mut writes, next).unwrap();
        seq
    }

    #[test]
    fn legacy_checkpoint_replays_uncertain_field_update() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let mut queue = Queue::default();
        queue.push(Op::Rating { asset: "photo".into(), rating: Some(5) });
        std::fs::write(path.join("writes.json"), serde_json::to_vec(&serde_json::json!({
            "queue": queue,
            "sent": {"generation": 2, "future_field": true},
            "in_flight": [1],
            "future_format_field": {"enabled": true}
        })).unwrap()).unwrap();

        let engine = Engine::open_in(account(), Some(path.into()), None).unwrap();
        assert_eq!(engine.given(), 2);
        assert_eq!(engine.waiting(), 1);
        assert!(!engine.status().interrupted_write);
        let before = std::fs::read(path.join("writes.json")).unwrap();
        assert!(engine.begin_request(&[1]).unwrap());
        assert_eq!(std::fs::read(path.join("writes.json")).unwrap(), before);
    }

    #[test]
    fn legacy_separate_files_are_read_without_new_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let mut queue = Queue::default();
        queue.push(Op::PersonHide { person: "person".into(), hidden: true });
        std::fs::write(path.join("queue.json"), serde_json::to_vec(&queue).unwrap()).unwrap();
        std::fs::write(path.join("sent.json"), br#"{"generation":7,"future_field":1}"#).unwrap();
        std::fs::write(path.join("library.json"), br#"{"server_generation":7}"#).unwrap();
        let engine = Engine::open_in(account(), Some(path.into()), None).unwrap();
        assert_eq!(engine.given(), 7);
        assert_eq!(engine.load_notes().unwrap().server_generation, 7);
        assert_eq!(engine.waiting(), 1);
    }

    #[test]
    fn legacy_creation_requires_a_decision_before_transmission() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let mut queue = Queue::default();
        queue.push(Op::AlbumCreate { album: "new-1".into(), name: "Archive".into(), assets: vec![] });
        std::fs::write(path.join("queue.json"), serde_json::to_vec(&queue).unwrap()).unwrap();
        std::fs::write(path.join("sent.json"), b"{}").unwrap();
        let engine = Engine::open_in(account(), Some(path.into()), None).unwrap();
        assert_eq!(engine.begin_request(&[1]), Err(uncertain_write()));
        assert!(engine.status().interrupted_write);
        drop(engine);

        let reopened = Engine::open_in(account(), Some(path.into()), None).unwrap();
        assert!(reopened.status().interrupted_write);
        reopened.resolve_interrupted(true).unwrap();
        assert!(reopened.begin_request(&[1]).unwrap());
    }

    #[test]
    fn assigned_person_id_survives_restart_before_face_move() {
        const PERSON: &str = "aaaaaaaa-0000-4000-8000-000000000001";
        const FACE: &str = "bbbbbbbb-0000-4000-8000-000000000002";
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let (account, server) = mock_requests(vec![
            ("POST /api/people ", serde_json::json!({"name":"Alex"}), r#"{"id":"aaaaaaaa-0000-4000-8000-000000000001"}"#),
            ("PUT /api/faces/aaaaaaaa-0000-4000-8000-000000000001 ", serde_json::json!({"id":FACE}), "{}"),
        ]);
        let engine = Engine::open_in(account.clone(), Some(data.clone()), None).unwrap();
        {
            let mut writes = engine.writes.lock().unwrap();
            let mut next = writes.clone();
            next.queue.push(Op::FaceNewPerson { face: FACE.into(), name: "Alex".into() });
            engine.commit_writes(&mut writes, next).unwrap();
        }
        assert_eq!(engine.send_queue(&|message| panic!("{message}")).unwrap(), 0);
        let assignment = Op::FaceMove { face: FACE.into(), person: PERSON.into() };
        drop(engine);
        let reopened = Engine::open_in(account, Some(data), None).unwrap();
        assert_eq!(reopened.current(1), Some(assignment));
        assert!(!reopened.status().interrupted_write);
        assert_eq!(reopened.send_queue(&|message| panic!("{message}")).unwrap(), 1);
        assert_eq!(reopened.waiting(), 0);
        server.join().unwrap();
    }

    #[test]
    fn discard_drops_only_the_interrupted_album_and_its_dependants() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let engine = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        let seq = queue_album(&engine);
        {
            let mut writes = engine.writes.lock().unwrap();
            let mut next = writes.clone();
            next.queue.push(Op::AlbumRename { album: "different-id".into(), name: "Test".into() });
            engine.commit_writes(&mut writes, next).unwrap();
        }
        assert!(engine.begin_request(&[seq]).unwrap());
        engine.resolve_interrupted(false).unwrap();
        drop(engine);
        let reopened = Engine::open_in(account(), Some(data), None).unwrap();
        assert_eq!(reopened.waiting(), 1);
        assert_eq!(reopened.current(seq + 2), Some(Op::AlbumRename { album: "different-id".into(), name: "Test".into() }));
        assert!(!reopened.status().interrupted_write);
    }

    #[test]
    fn queued_permissions_are_checked_again() {
        let mut mirror = Mirror::default();
        mirror.me = "me".into();
        mirror.complete = true;
        mirror.assets.insert("photo".into(), Asset { id: "photo".into(), owner_id: "partner".into(), ..Asset::default() });
        mirror.albums.insert("shared".into(), api::sync::Album::default());
        mirror.album_users.insert("shared".into(), [("me".into(), "viewer".into()), ("partner".into(), "owner".into())].into());
        let rating = Op::Rating { asset: "photo".into(), rating: Some(5) };
        let add = Op::AlbumAdd { album: "shared".into(), assets: vec!["photo".into()] };
        let name_face = Op::FaceNewPerson { face: "deleted-face".into(), name: "Alex".into() };
        assert!(!may_send(&mirror, &rating));
        assert!(!may_send(&mirror, &add));
        assert!(!may_send(&mirror, &name_face));
        mirror.album_users.get_mut("shared").unwrap().insert("me".into(), "editor".into());
        assert!(may_send(&mirror, &add));
    }

    #[test]
    fn acknowledged_album_and_new_id_are_committed_together() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        e.done(&[seq], Some(("new-1", "server-id", "Test", &[])), true).unwrap();
        drop(e);

        let reopened = Engine::open_in(account(), Some(data), None).unwrap();
        let writes = reopened.writes.lock().unwrap();
        assert!(writes.in_flight.is_empty());
        assert_eq!(writes.queue.ops, vec![(seq + 1, Op::AlbumRename { album: "server-id".into(), name: "New name".into() })]);
        assert!(writes.sent.albums.contains_key("server-id"));
        assert!(!writes.sent.albums.contains_key("new-1"));
    }

    #[test]
    fn unable_to_save_acknowledgement_keeps_request_paused() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("account");
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        let checkpoint = std::fs::read(data.join("writes.json")).unwrap();
        let blocked = data.join("writes.json");
        let backup = dir.path().join("saved");
        std::fs::rename(&blocked, &backup).unwrap();
        std::fs::create_dir(&blocked).unwrap();
        assert!(matches!(e.done(&[seq], Some(("new-1", "server-id", "Test", &[])), true), Err(api::Error::Local(_))));
        assert_eq!(e.send_queue(&|_| panic!("the request must stay pending")), Err(uncertain_write()));

        std::fs::remove_dir(&blocked).unwrap();
        std::fs::rename(backup, &blocked).unwrap();
        drop(e);
        assert_eq!(std::fs::read(data.join("writes.json")).unwrap(), checkpoint);
        let reopened = Engine::open_in(account(), Some(data), None).unwrap();
        assert_eq!(reopened.send_queue(&|_| panic!("the request must stay pending")), Err(uncertain_write()));
    }

    #[test]
    fn reopening_a_retired_writer_does_not_wait_for_old_engine_clones() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        assert!(Engine::open_in(account(), Some(data.clone()), None).is_err());
        {
            let _sending = e.sending.lock().unwrap();
            assert!(e.retire_after(|| -> Result<(), String> { panic!("busy writer must reject before the switch") }).is_err());
        }
        assert!(e.retire_after(|| Err::<(), _>("library switch failed".into())).is_err());
        assert!(Engine::open_in(account(), Some(data.clone()), None).is_err());
        e.retire_after(|| Ok(())).unwrap();
        let reopened = Engine::open_in(account(), Some(data), None).unwrap();
        assert!(e.save_mirror().is_err(), "retired engine cannot write with a replacement open");
        assert!(reopened.save_mirror().is_ok());
    }

    #[test]
    fn interrupted_request_does_not_replay_after_restart() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "immich::write::tests::interruption_child", "--ignored"])
            .env("ALBUMCRAFT_TEST_INTERRUPT_WRITE_DIR", &data)
            .output()
            .unwrap();
        assert_eq!(child.status.code(), Some(23), "{child:?}");
        let e = Engine::open_in(account(), Some(data), None).unwrap();
        assert_eq!(e.waiting(), 2);
        assert!(e.status().write_error.is_some());
        assert_eq!(e.send_queue(&|_| panic!("the request must stay pending")), Err(uncertain_write()));
        e.resolve_interrupted(true).unwrap();
        assert_eq!(e.waiting(), 2);
        assert!(!e.status().interrupted_write);
    }

    #[test]
    #[ignore = "subprocess fixture for interrupted_request_does_not_replay_after_restart"]
    fn interruption_child() {
        let dir = PathBuf::from(std::env::var_os("ALBUMCRAFT_TEST_INTERRUPT_WRITE_DIR").unwrap());
        let e = Engine::open_in(account(), Some(dir), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        std::process::exit(23);
    }

    #[test]
    fn tag_paths() {
        let parents: BTreeMap<String, String> = [("Paris".to_string(), "France".to_string()), ("France".to_string(), "Places".to_string()), ("A".to_string(), "B".to_string()), ("B".to_string(), "A".to_string())].into();
        assert_eq!(path_of("Paris", &parents), "Places/France/Paris");
        assert_eq!(path_of("paris", &parents), "Places/France/paris", "found ignoring case");
        assert_eq!(path_of("Sea", &parents), "Sea");
        assert_eq!(path_of("A", &parents), "B/A", "a loop stops");
    }

    #[test]
    #[ignore = "synthetic filesystem benchmark"]
    fn benchmark_checkpoint_batch() {
        let dir = tempfile::tempdir().unwrap();
        for count in [10_000, 50_000, 100_000, 200_000] {
            let data = dir.path().join(count.to_string());
            let engine = Engine::open_in(account(), Some(data.clone()), None).unwrap();
            let mut snapshot = WriteState::default();
            let mut notes = LibraryPart::default();
            for index in 0..count {
                let id = format!("{index:08x}-0000-4000-8000-000000000001");
                let key = format!("immich://photos.example.com/{id}/IMG_{index}.jpg");
                let caption = format!("Test caption for picture {index}");
                snapshot.sent.notes.insert(key.clone(), ServerNote {
                    rating: 3, caption: caption.clone(), tags: vec!["Studio".into()],
                    ..ServerNote::default()
                });
                notes.meta.insert(key, Meta { rating: 3, caption, tags: vec!["Studio".into()], ..Meta::default() });
                if index < 1_000 {
                    snapshot.queue.push(Op::Edits {
                        asset: id,
                        ops: vec![crate::imaging::EditOp::Rotate(1)],
                    });
                }
            }
            snapshot.notes = Some(notes);
            let seqs: Vec<_> = snapshot.queue.ops.iter().map(|(seq, _)| *seq).collect();
            let time = Instant::now();
            let bytes_initial = serde_json::to_vec(&snapshot).unwrap().len();
            let serialize = time.elapsed();
            let time = Instant::now();
            {
                let mut writes = engine.writes.lock().unwrap();
                engine.commit_writes(&mut writes, snapshot).unwrap();
            }
            for seq in &seqs {
                assert!(engine.begin_request(&[*seq]).unwrap());
            }
            engine.done(&seqs, None, true).unwrap();
            let bytes_final = std::fs::metadata(data.join("writes.json")).unwrap().len();
            println!("{count} assets, 1000 edits: initial checkpoint {bytes_initial} B; initial serialization {serialize:?}; initial and batch commit {} B in {:?}",
                bytes_initial as u64 + bytes_final, time.elapsed());
        }
    }

    #[test]
    fn a_newer_value_replaces_the_waiting_one() {
        let mut q = Queue::default();
        q.push(Op::Rating { asset: "a".into(), rating: Some(2) });
        q.push(Op::Rating { asset: "b".into(), rating: Some(2) });
        q.push(Op::Rating { asset: "a".into(), rating: Some(5) });
        q.push(Op::Tag { asset: "a".into(), path: "X".into(), on: true });
        q.push(Op::Tag { asset: "a".into(), path: "x".into(), on: false });
        let ops: Vec<&Op> = q.ops.iter().map(|(_, o)| o).collect();
        assert_eq!(ops, vec![&Op::Rating { asset: "b".into(), rating: Some(2) }, &Op::Rating { asset: "a".into(), rating: Some(5) }, &Op::Tag { asset: "a".into(), path: "x".into(), on: false }]);
        let seqs: Vec<u64> = q.ops.iter().map(|(s, _)| *s).collect();
        assert!(seqs.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn dates_carry_the_offset() {
        let d = crate::taken::parse("2019-07-14T10:30:00").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(local_text(&d).as_deref(), Some("2019-07-14T10:30:00"));
        let y = crate::taken::parse("1978").unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(local_text(&y).as_deref(), Some("1978-01-01T00:00:00"));
        // the picture's own zone: shown 14:00 for 12:00 UTC is +02:00
        let a = Asset { local_date_time: Some("2010-05-15T14:00:00.000Z".into()), ..Default::default() };
        let e = api::sync::Exif { date_time_original: Some("2010-05-15T12:00:00+00:00".into()), ..Default::default() };
        assert_eq!(with_offset("2019-01-02T10:30:00", Some(&a), Some(&e)).as_deref(), Some("2019-01-02T10:30:00+02:00"));
        // unknown: this computer's
        let s = with_offset("2019-01-02T10:30:00", None, None).unwrap_or_default();
        assert!(s.starts_with("2019-01-02T10:30:00") && s.len() > 19, "{s}");
        assert_eq!(with_offset("bad", None, None), None);
    }
}
