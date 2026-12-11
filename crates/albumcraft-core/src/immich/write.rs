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
    /// Sending it twice would make two albums or people: before it is sent again after an
    /// interruption, the server is looked at (`Engine::recover`). Every other change gives the
    /// same result when sent twice (a merge of a person already merged is skipped).
    pub(super) fn uncertain(&self) -> bool {
        matches!(self, Self::AlbumCreate { .. } | Self::FaceNewPerson { .. })
    }

    pub(super) fn recovery_detail(&self) -> Option<String> {
        match self {
            Self::AlbumCreate { name, .. } => Some(crate::msg!("immich-recover-album", "Create album “{name}”", name = name.clone()).into()),
            Self::FaceNewPerson { name, .. } => Some(crate::msg!("immich-recover-person", "Create person “{name}”", name = name.clone()).into()),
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

    pub(super) fn album(&self) -> Option<&str> {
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
    ///
    /// Each change the server took is recorded in the journal as it is answered (flushed once
    /// at the end: a change whose record is lost in a crash is sent again, which gives the same
    /// result). A change that is not safe to send twice is recorded, flushed, before it is sent.
    pub fn send_queue(&self, refused: &dyn Fn(String)) -> Result<usize, api::Error> {
        let _sending = self.sending.lock().unwrap_or_else(PoisonError::into_inner);
        let ops = {
            let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
            if !writes.in_flight.is_empty() {
                self.recover(&mut writes, false).map_err(api::Error::Local)?;
                if !writes.in_flight.is_empty() {
                    return Err(uncertain_write());
                }
                self.set_status(|s| s.write_error = None);
            }
            writes.queue.ops.iter().take(1_000).cloned().collect::<Vec<_>>()
        };
        if ops.is_empty() {
            return Ok(0);
        }
        let denied: Vec<u64> = {
            let mirror = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            ops.iter().filter(|(_, op)| !may_send(&mirror, op)).map(|(seq, _)| *seq).collect()
        };
        if !denied.is_empty() {
            self.ack(&denied, false)?;
            refused(crate::msg!("immich-write-permission-changed", "Some queued changes could not be sent because access changed on Immich.").into());
        }
        let ops = ops.into_iter().filter(|(seq, _)| !denied.contains(seq)).collect();
        let mut tagged = vec![];
        let result = self.send_round(ops, refused, &mut tagged);
        // tags put on or taken off: the stream doesn't say, so the mirror keeps them, saved
        // before the changes are marked as sent
        let saved = if tagged.is_empty() {
            Ok(())
        } else {
            let saved = if self.data.is_some() { self.save_mirror() } else { Ok(()) };
            saved.map_err(api::Error::Local).and_then(|()| self.ack(&tagged, true))
        };
        let flushed = self.flush_journal().map_err(api::Error::Local);
        let sent = result?;
        saved?;
        flushed?;
        if sent > 0 {
            self.poke();
        }
        Ok(sent)
    }

    /// The changes the server took (`readback`: the window waits for a sync) or refused.
    fn ack(&self, seqs: &[u64], readback: bool) -> Result<(), api::Error> {
        if seqs.is_empty() {
            return Ok(());
        }
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let readback = readback && self.data.is_some();
        self.record(&mut writes, journal::Record::Done { seqs: seqs.to_vec(), readback }).map_err(api::Error::Local)
    }

    fn send_round(&self, ops: Vec<(u64, Op)>, refused: &dyn Fn(String), tagged: &mut Vec<u64>) -> Result<usize, api::Error> {
        let mut sent = 0;
        // `later`: taken, but marked so only once the mirror is saved (tags)
        let mut finish = |seqs: &[u64], r: Result<(), api::Error>, what: &str, later: bool| -> Result<(), api::Error> {
            match r {
                Ok(()) => {
                    sent += seqs.len();
                    if later {
                        tagged.extend_from_slice(seqs);
                        Ok(())
                    } else {
                        self.ack(seqs, true)
                    }
                }
                Err(e) if keeps(&e) => {
                    self.release(seqs)?;
                    Err(e)
                }
                Err(e) => {
                    refused(crate::msg!("immich-refused", "The server refused a change ({what}): {error}", what = what, error = e.to_string()).into());
                    self.ack(seqs, false)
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
                finish(&seqs, self.client.update_assets(&ids, body.clone()), &self.names(&ids), false)?;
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
            finish(&seqs, self.client.update_asset(&asset, serde_json::Value::Object(body)), &self.names(std::slice::from_ref(&asset)), false)?;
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
                    finish(&seqs, Err(e), &wanted.join(", "), false)?;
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
                    finish(&seqs, Ok(()), &path, false)?;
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
                finish(&seqs, r, &label, ok)?;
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
            finish(&[*seq], r, &self.names(std::slice::from_ref(asset)), false)?;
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
                Op::AlbumCreate { name, assets, .. } => match self.client.create_album(name, assets) {
                    Ok(id) => {
                        // the new id and the end of the request in one record
                        self.made(seq, &id)?;
                        self.remember_album(&id, name, assets);
                        albums_made += 1;
                        continue;
                    }
                    Err(e) => Err(e),
                },
                Op::AlbumAdd { album, assets } => self.client.add_to_album(album, assets),
                Op::AlbumRemove { album, assets } => self.client.remove_from_album(album, assets),
                Op::AlbumRename { album, name } => self.client.rename_album(album, name),
                Op::AlbumDelete { album } => self.client.delete_album(album),
                Op::PersonName { person, name } => self.client.rename_person(person, name),
                Op::PersonMerge { into, from } => {
                    let merged = {
                        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
                        m.complete && !m.people.contains_key(from)
                    };
                    // merged already (sent before an interruption): nothing to send again
                    if merged { Ok(()) } else { self.client.merge_people(into, std::slice::from_ref(from)) }
                }
                Op::PersonHide { person, hidden } => self.client.hide_person(person, *hidden),
                Op::FaceMove { face, person } => self.client.reassign_face(person, face),
                Op::FaceNewPerson { name, .. } => match self.client.create_person(name) {
                    // the person exists from here: a refused face stays theirs to give again
                    Ok(id) => {
                        self.person_made(&id, name);
                        if self.data.is_some() {
                            self.save_mirror().map_err(api::Error::Local)?;
                        }
                        // the face's move to them stays queued (safe to send twice)
                        self.made(seq, &id)?;
                        continue;
                    }
                    Err(e) => Err(e),
                },
                _ => Ok(()),
            };
            // the server may have made it all the same: looked up before it is sent again
            if op.uncertain() && r.as_ref().is_err_and(uncertain_create) {
                return Err(uncertain_write());
            }
            if r.is_ok() && op.about_people() {
                self.person_done(&op);
            }
            finish(&[seq], r, &label, false)?;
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

    /// Before a request: false when another save replaced one of its changes since the round
    /// was planned (the next round sends the new value). A change that is not safe to send
    /// twice is recorded first, with what had its name on the server then.
    fn begin_request(&self, seqs: &[u64]) -> Result<bool, api::Error> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let mut uncertain = None;
        for seq in seqs {
            let Ok(index) = writes.queue.ops.binary_search_by_key(seq, |(s, _)| *s) else {
                return Ok(false);
            };
            let Some((_, op)) = writes.queue.ops.get(index) else { return Ok(false) };
            if op.uncertain() {
                uncertain = Some((*seq, op.clone()));
            }
        }
        if let Some((seq, op)) = uncertain {
            let known = {
                let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
                same_name(&m, &op).into_iter().map(str::to_string).collect()
            };
            self.record(&mut writes, journal::Record::Begin { seq, known, at: now_secs() }).map_err(api::Error::Local)?;
        }
        Ok(true)
    }

    /// The server said it did not take the request (signed out, too busy): it may be sent
    /// again as it is.
    fn release(&self, seqs: &[u64]) -> Result<(), api::Error> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        if !writes.in_flight.iter().any(|seq| seqs.contains(seq)) {
            return Ok(());
        }
        self.record(&mut writes, journal::Record::Release { seqs: seqs.to_vec() }).map_err(api::Error::Local)
    }

    /// The server made the album or person of `seq` with this id.
    fn made(&self, seq: u64, id: &str) -> Result<(), api::Error> {
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        let readback = self.data.is_some();
        self.record(&mut writes, journal::Record::Made { seq, id: id.to_string(), found: false, readback }).map_err(api::Error::Local)
    }

    /// Settle the requests that may have reached the server before an interruption (a crash,
    /// no answer, the answer not saved). Once a complete sync that started `RECOVER_AFTER`
    /// after the request shows the server as it is, each album or person of that name that was
    /// not there before is weighed (`likeness`): one that is certainly the one made is taken
    /// (and an album's pictures added again); when none can be, it was never made (sent again).
    /// A name alone proves nothing: the user may have made one in Immich's app meanwhile, or the
    /// mirror may not have shown an older one yet. When one may be ours but is not certainly,
    /// or several are, the user decides (Retry or Discard).
    /// `asked`: the user chose Retry, so it is settled now with what is known: one certainly
    /// made by the request is taken, else it is made again; one that is only perhaps ours is
    /// never taken for it.
    pub(super) fn recover(&self, writes: &mut WriteState, asked: bool) -> Result<(), String> {
        let synced = self.synced_at.load(std::sync::atomic::Ordering::Relaxed);
        for seq in writes.in_flight.clone() {
            let Ok(index) = writes.queue.ops.binary_search_by_key(&seq, |(s, _)| *s) else { continue };
            let Some((_, op)) = writes.queue.ops.get(index).cloned() else { continue };
            let begun = writes.begun.get(&seq).cloned().unwrap_or_default();
            let found: Option<String> = {
                let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
                let settled = m.complete && synced >= begun.at.saturating_add(RECOVER_AFTER);
                if !settled && !asked {
                    continue;
                }
                let mut ours: Vec<&str> = vec![];
                let mut unsure = 0;
                for id in same_name(&m, &op).into_iter().filter(|id| !begun.known.iter().any(|k| k == id) && !writes.sent.albums.contains_key(*id)) {
                    match likeness(&m, &op, id, &begun) {
                        Likeness::Ours => ours.push(id),
                        Likeness::Unsure => unsure += 1,
                        Likeness::NotOurs => {}
                    }
                }
                match (ours.as_slice(), unsure) {
                    ([id], 0) => Some(id.to_string()),
                    ([], 0) => None,
                    _ if asked => None,
                    // one that may be it, or several: not guessed
                    _ => continue,
                }
            };
            let readback = self.data.is_some();
            let record = match found {
                Some(id) => journal::Record::Made { seq, id, found: true, readback },
                None => journal::Record::Release { seqs: vec![seq] },
            };
            self.record(writes, record)?;
        }
        Ok(())
    }

    /// The user's decision on an interrupted change: Retry (looked up on the server first,
    /// `recover`) or Discard (dropped with what depends on it; nothing is undone on the server).
    pub fn resolve_interrupted(&self, retry: bool) -> Result<(), String> {
        self.with_sender(|| {
            let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
            if writes.in_flight.is_empty() {
                return Ok(());
            }
            if retry {
                self.recover(&mut writes, true)?;
            } else {
                for seq in writes.in_flight.clone() {
                    self.record(&mut writes, journal::Record::Discard { seq })?;
                }
            }
            drop(writes);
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

/// Seconds after an interrupted request before a sync is trusted to show whether the server
/// made what it asked for (a request cut off on this side may still be running there).
pub(super) const RECOVER_AFTER: i64 = 60;

/// How far this computer's clock and the server's may be apart.
const CLOCK_SKEW: i64 = 300;

/// What the server shows says of an album or person of the right name that was not there when
/// an interrupted request began (`Engine::recover`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Likeness {
    /// Made by this account, as the request makes it, while it ran: the one it made.
    Ours,
    /// Made as the request makes it, but when is not known or not while it ran (this computer's
    /// clock may be off; an older one may not have been in the mirror yet): the user decides.
    Unsure,
    /// Another user's, or not as the request makes it: made elsewhere.
    NotOurs,
}

/// `id`, of the name `op` gives, was not there when `begun`: is it the one `op` made? An album
/// is made with the request's pictures (an album made empty has none until its pictures, which
/// wait for its id, are added); a person is made without faces (the face named waits for its
/// id). Pictures added to the album since are allowed, pictures taken out are not.
fn likeness(m: &Mirror, op: &Op, id: &str, begun: &journal::Begun) -> Likeness {
    let (owner, created) = match op {
        Op::AlbumCreate { assets, .. } => {
            let Some(album) = m.albums.get(id) else { return Likeness::NotOurs };
            if m.album_role(id) != "owner" {
                return Likeness::NotOurs;
            }
            let has: HashSet<&str> = m.album_assets.range((id.to_string(), String::new())..).take_while(|(a, _)| a == id).map(|(_, asset)| asset.as_str()).collect();
            let as_made = if assets.is_empty() { has.is_empty() } else { assets.iter().all(|a| has.contains(a.as_str())) };
            if !as_made {
                return Likeness::NotOurs;
            }
            (album.owner_id.as_str(), album.created_at.as_deref())
        }
        Op::FaceNewPerson { face, .. } => {
            let Some(person) = m.people.get(id) else { return Likeness::NotOurs };
            if m.faces.values().any(|f| f.person_id.as_deref() == Some(id) && f.deleted_at.is_none() && f.id != *face) {
                return Likeness::NotOurs;
            }
            (person.owner_id.as_str(), person.created_at.as_deref())
        }
        _ => return Likeness::NotOurs,
    };
    if !owner.is_empty() && !m.me.is_empty() && owner != m.me {
        return Likeness::NotOurs;
    }
    // a request cut off here may run on the server until a sync started RECOVER_AFTER later
    let created = created.and_then(|c| chrono::DateTime::parse_from_rfc3339(c).ok()).map(|c| c.timestamp());
    match created {
        Some(c) if begun.at > 0 && c >= begun.at - CLOCK_SKEW && c <= begun.at + RECOVER_AFTER + CLOCK_SKEW => Likeness::Ours,
        _ => Likeness::Unsure,
    }
}

/// The albums (any owner) or people that have the name an album or person made by `op` will
/// have.
fn same_name<'m>(m: &'m Mirror, op: &Op) -> Vec<&'m str> {
    match op {
        Op::AlbumCreate { name, .. } => m.albums.values().filter(|a| a.name == *name).map(|a| a.id.as_str()).collect(),
        Op::FaceNewPerson { name, .. } => {
            let name = crate::tags::key(name.trim());
            m.people.values().filter(|p| crate::tags::key(p.name.trim()) == name).map(|p| p.id.as_str()).collect()
        }
        _ => vec![],
    }
}

/// A malformed response can also follow a successful POST.
fn uncertain_create(e: &api::Error) -> bool {
    match e {
        api::Error::Network(_) | api::Error::Invalid(_) => true,
        api::Error::Http { status, .. } => *status >= 500 || *status == 408,
        _ => false,
    }
}

pub(super) fn uncertain_write() -> api::Error {
    api::Error::Local(crate::msg!("immich-write-uncertain", "Immich may have made an album or person before the connection was cut. AlbumCraft looks for it on the server before making it again; other changes wait until then.").into())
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

    fn queue(engine: &Engine, ops: Vec<Op>) {
        let mut writes = engine.writes.lock().unwrap();
        let mut next = writes.clone();
        for op in ops {
            next.queue.push(op);
        }
        engine.commit_writes(&mut writes, next).unwrap();
    }

    fn uuid(n: usize) -> String {
        format!("{n:08x}-0000-4000-8000-000000000001")
    }

    /// An address where nothing answers: any request fails at once.
    fn nobody() -> Account {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        Account { address: format!("http://{}", listener.local_addr().unwrap()), ..Account::default() }
    }

    /// The server shows what it has now (a complete sync after the interruption); what it lists
    /// was made just now, by the server's clock.
    fn server_has(engine: &Engine, albums: &[(&str, &str)], people: &[(&str, &str)]) {
        made_at(engine, albums, people, now_secs());
    }

    fn made_at(engine: &Engine, albums: &[(&str, &str)], people: &[(&str, &str)], at: i64) {
        let created = chrono::DateTime::from_timestamp(at, 0).map(|t| t.to_rfc3339());
        let mut m = engine.mirror.write().unwrap();
        m.complete = true;
        for (id, name) in albums {
            m.albums.insert(id.to_string(), api::sync::Album { id: id.to_string(), name: name.to_string(), created_at: created.clone(), ..Default::default() });
        }
        for (id, name) in people {
            m.people.insert(id.to_string(), api::sync::Person { id: id.to_string(), name: name.to_string(), created_at: created.clone(), ..Default::default() });
        }
        drop(m);
        engine.synced_at.store(now_secs() + RECOVER_AFTER, std::sync::atomic::Ordering::Relaxed);
    }

    fn state(engine: &Engine) -> (Vec<(u64, Op)>, Vec<u64>, Vec<String>) {
        let w = engine.writes.lock().unwrap();
        (w.queue.ops.clone(), w.in_flight.clone(), w.sent.albums.keys().cloned().collect())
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
        let journal = std::fs::read(path.join("writes.journal")).unwrap();
        assert!(engine.begin_request(&[1]).unwrap());
        assert_eq!(std::fs::read(path.join("writes.json")).unwrap(), before);
        assert_eq!(std::fs::read(path.join("writes.journal")).unwrap(), journal, "an idempotent request leaves no mark");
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
        assert!(!engine.status().interrupted_write);
    }

    #[test]
    fn legacy_creation_is_looked_up_on_the_server_before_it_is_sent() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path();
        let mut queue = Queue::default();
        queue.push(Op::AlbumCreate { album: "new-1".into(), name: "Archive".into(), assets: vec![] });
        std::fs::write(path.join("queue.json"), serde_json::to_vec(&queue).unwrap()).unwrap();
        std::fs::write(path.join("sent.json"), b"{}").unwrap();
        let engine = Engine::open_in(nobody(), Some(path.into()), None).unwrap();
        // an older version may have made it without saying so: not sent before the server is read
        assert!(engine.status().interrupted_write);
        assert_eq!(engine.send_queue(&|m| panic!("{m}")), Err(uncertain_write()));
        // an empty album of that name: the older version kept no time to tell it by, so it may
        // be the user's own; the user decides
        server_has(&engine, &[("archive-id", "Archive")], &[]);
        assert_eq!(engine.send_queue(&|m| panic!("{m}")), Err(uncertain_write()));
        assert!(engine.status().interrupted_write);
        // the user knows it is that one: Discard keeps it as it is
        engine.resolve_interrupted(false).unwrap();
        assert_eq!(engine.waiting(), 0);
        assert!(!engine.status().interrupted_write);
    }

    #[test]
    fn interrupted_idempotent_requests_are_sent_again_without_asking() {
        // the window was closed while 500 favourites were being sent
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "immich::write::tests::interruption_child", "--ignored"])
            .env("ALBUMCRAFT_TEST_INTERRUPT_WRITE_DIR", &data)
            .env("ALBUMCRAFT_TEST_INTERRUPT_KIND", "favourites")
            .output()
            .unwrap();
        assert_eq!(child.status.code(), Some(23), "{child:?}");
        let (server, answered) = mock_requests(vec![("PUT /api/assets ", serde_json::json!({
            "ids": (0..500).map(uuid).collect::<Vec<_>>(), "isFavorite": true
        }), "")]);
        let e = Engine::open_in(server, Some(data), None).unwrap();
        assert_eq!(e.waiting(), 500);
        assert!(!e.status().interrupted_write && e.status().write_error.is_none(), "nothing to decide");
        assert!(e.take_changes(None).is_ok());
        assert_eq!(e.send_queue(&|m| panic!("{m}")), Ok(500));
        answered.join().unwrap();
        assert_eq!(e.waiting(), 0);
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
        queue(&engine, vec![Op::FaceNewPerson { face: FACE.into(), name: "Alex".into() }]);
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
        queue(&engine, vec![Op::AlbumRename { album: "different-id".into(), name: "Test".into() }]);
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
        let checkpoint = std::fs::read(data.join("writes.json")).unwrap();
        e.made(seq, "server-id").unwrap();
        assert_eq!(std::fs::read(data.join("writes.json")).unwrap(), checkpoint, "one record in the journal, not a checkpoint");
        drop(e);

        let reopened = Engine::open_in(account(), Some(data), None).unwrap();
        let writes = reopened.writes.lock().unwrap();
        assert!(writes.in_flight.is_empty());
        assert_eq!(writes.queue.ops, vec![(seq + 1, Op::AlbumRename { album: "server-id".into(), name: "New name".into() })]);
        assert!(writes.sent.albums.contains_key("server-id"));
        assert!(!writes.sent.albums.contains_key("new-1"));
    }

    #[test]
    fn an_album_made_whose_answer_was_not_saved_is_found_not_made_again() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        // the server made it, then the disk was full when its id was to be saved
        e.journal.lock().unwrap().as_mut().unwrap().fault = Some(journal::Fault::DiskFull);
        assert!(matches!(e.made(seq, &uuid(7)), Err(api::Error::Local(_))));
        assert_eq!(e.send_queue(&|_| panic!("the request must stay pending")), Err(uncertain_write()));
        drop(e);

        let (server, answered) = mock_requests(vec![("PATCH /api/albums/00000007-0000-4000-8000-000000000001 ", serde_json::json!({"albumName":"New name"}), "{}")]);
        let reopened = Engine::open_in(server, Some(data.clone()), None).unwrap();
        assert!(reopened.status().interrupted_write);
        // before a sync shows the server: still waiting, and nothing is made again
        assert_eq!(reopened.send_queue(&|_| panic!("the request must stay pending")), Err(uncertain_write()));
        server_has(&reopened, &[(&uuid(7), "Test")], &[]);
        assert_eq!(reopened.send_queue(&|m| panic!("{m}")), Ok(1), "only the rename is sent, to the album found");
        answered.join().unwrap();
        assert_eq!(state(&reopened), (vec![], vec![], vec![uuid(7)]));
    }

    #[test]
    fn an_album_never_made_is_sent_again_once_the_server_shows_none() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        let seq = queue_album(&e);
        // an album of that name that was there before is not taken for it
        server_has(&e, &[("older", "Test")], &[]);
        assert!(e.begin_request(&[seq]).unwrap());
        drop(e);
        let (server, answered) = mock_requests(vec![
            ("POST /api/albums ", serde_json::json!({"albumName":"Test","assetIds":[]}), r#"{"id":"00000009-0000-4000-8000-000000000001"}"#),
            ("PATCH /api/albums/00000009-0000-4000-8000-000000000001 ", serde_json::json!({"albumName":"New name"}), "{}"),
        ]);
        let reopened = Engine::open_in(server, Some(data), None).unwrap();
        server_has(&reopened, &[("older", "Test")], &[]);
        assert_eq!(reopened.send_queue(&|m| panic!("{m}")), Ok(2));
        answered.join().unwrap();
        assert_eq!(state(&reopened).0, vec![]);
    }

    #[test]
    fn several_new_albums_of_that_name_wait_for_the_user() {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        // two empty albums of that name made just now (one here, one in Immich's app at the
        // same moment): nothing tells which is ours
        server_has(&e, &[("b-id", "Test"), ("a-id", "Test")], &[]);
        assert_eq!(e.send_queue(&|_| panic!("ambiguous")), Err(uncertain_write()));
        assert!(e.status().interrupted_write);
        // Retry never picks one: it makes the album again (Discard would keep them as they are)
        e.resolve_interrupted(true).unwrap();
        let (ops, in_flight, sent) = state(&e);
        assert!(in_flight.is_empty());
        assert!(matches!(ops.first(), Some((s, Op::AlbumCreate { .. })) if *s == seq), "{ops:?}");
        assert!(!sent.iter().any(|id| id == "a-id" || id == "b-id"));
    }

    /// The request made an album with two pictures; meanwhile an album of the same name was made
    /// in Immich's app with another one. Ours is told apart by its pictures and taken.
    #[test]
    fn our_album_is_told_from_one_made_elsewhere_at_the_same_time() {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        queue(&e, vec![Op::AlbumCreate { album: "new-99".into(), name: "Trip".into(), assets: vec!["p1".into(), "p2".into()] }, Op::AlbumRename { album: "new-99".into(), name: "Trip 2026".into() }]);
        assert!(e.begin_request(&[1]).unwrap());
        server_has(&e, &[("theirs", "Trip"), ("ours", "Trip")], &[]);
        {
            let mut m = e.mirror.write().unwrap();
            for (album, asset) in [("theirs", "p9"), ("ours", "p1"), ("ours", "p2"), ("ours", "added-since")] {
                m.album_assets.insert((album.into(), asset.into()));
            }
        }
        let mut writes = e.writes.lock().unwrap();
        e.recover(&mut writes, false).unwrap();
        assert!(writes.in_flight.is_empty());
        // its pictures are added again (the same result twice), then the rename goes to it
        assert_eq!(writes.queue.ops, vec![(1, Op::AlbumAdd { album: "ours".into(), assets: vec!["p1".into(), "p2".into()] }), (2, Op::AlbumRename { album: "ours".into(), name: "Trip 2026".into() })]);
    }

    /// An album of that name made long before the request (the mirror had not shown it yet when
    /// the request began): perhaps ours by its content, not by its date. Not taken without the
    /// user; their Retry makes ours again.
    #[test]
    fn an_older_album_the_mirror_had_not_shown_is_not_taken() {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        made_at(&e, &[("last-year", "Test")], &[], now_secs() - 365 * 86_400);
        assert_eq!(e.send_queue(&|_| panic!("unsure")), Err(uncertain_write()));
        assert!(e.status().interrupted_write);
        e.resolve_interrupted(true).unwrap();
        let (ops, in_flight, sent) = state(&e);
        assert!(in_flight.is_empty() && !sent.contains(&"last-year".to_string()));
        assert!(matches!(ops.first(), Some((_, Op::AlbumCreate { .. }))));
    }

    /// Albums and people of another user are never taken for ours, even made just then and
    /// as the request makes them.
    #[test]
    fn another_users_album_or_person_is_never_ours() {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        e.mirror.write().unwrap().me = "me".into();
        let seq = queue_album(&e);
        queue(&e, vec![Op::FaceNewPerson { face: "f".into(), name: "Alex".into() }]);
        let person = seq + 2;
        assert!(e.begin_request(&[seq]).unwrap());
        assert!(e.begin_request(&[person]).unwrap());
        server_has(&e, &[("shared", "Test")], &[("theirs", "Alex")]);
        {
            let mut m = e.mirror.write().unwrap();
            m.albums.get_mut("shared").unwrap().owner_id = "partner".into();
            m.album_users.insert("shared".into(), [("me".into(), "editor".into()), ("partner".into(), "owner".into())].into());
            m.people.get_mut("theirs").unwrap().owner_id = "partner".into();
        }
        let mut writes = e.writes.lock().unwrap();
        e.recover(&mut writes, false).unwrap();
        assert!(writes.in_flight.is_empty(), "settled: neither is ours, both are made again");
        assert!(!writes.sent.albums.contains_key("shared"));
        assert!(writes.queue.ops.iter().any(|(s, op)| *s == person && matches!(op, Op::FaceNewPerson { .. })));
    }

    /// Meanwhile "Alex" was also named in Immich's app (a person with a face). Ours, made at
    /// the same moment without faces, is told apart and given the face.
    #[test]
    fn our_person_is_told_from_one_named_elsewhere_at_the_same_time() {
        const FACE: &str = "bbbbbbbb-0000-4000-8000-000000000002";
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        queue(&e, vec![Op::FaceNewPerson { face: FACE.into(), name: "Alex".into() }]);
        assert!(e.begin_request(&[1]).unwrap());
        server_has(&e, &[], &[("theirs", "Alex"), (&uuid(4), "Alex")]);
        e.mirror.write().unwrap().faces.insert("their-face".into(), api::sync::Face { id: "their-face".into(), asset_id: "a".into(), person_id: Some("theirs".into()), is_visible: true, ..Default::default() });
        let mut writes = e.writes.lock().unwrap();
        e.recover(&mut writes, false).unwrap();
        assert_eq!(writes.queue.ops, vec![(1, Op::FaceMove { face: FACE.into(), person: uuid(4) })]);
    }

    #[test]
    fn a_person_made_before_a_crash_is_found_and_given_the_face() {
        const FACE: &str = "bbbbbbbb-0000-4000-8000-000000000002";
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        server_has(&e, &[], &[("someone-else", "Sam")]);
        queue(&e, vec![Op::FaceNewPerson { face: FACE.into(), name: "Alex".into() }]);
        assert!(e.begin_request(&[1]).unwrap());
        drop(e);
        let reopened = Engine::open_in(account(), Some(data), None).unwrap();
        server_has(&reopened, &[], &[(&uuid(3), " alex ")]);
        let mut writes = reopened.writes.lock().unwrap();
        reopened.recover(&mut writes, false).unwrap();
        assert_eq!(writes.queue.ops, vec![(1, Op::FaceMove { face: FACE.into(), person: uuid(3) })]);
        assert!(writes.in_flight.is_empty());
    }

    /// While the request was cut off, the user made an album of the same name in Immich's app,
    /// with a picture in it. Ours was made empty: theirs is not taken for it.
    #[test]
    fn an_album_of_that_name_made_elsewhere_meanwhile_is_not_taken() {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        server_has(&e, &[("phone-album", "Test")], &[]);
        e.mirror.write().unwrap().album_assets.insert(("phone-album".into(), "phone-picture".into()));
        let mut writes = e.writes.lock().unwrap();
        e.recover(&mut writes, false).unwrap();
        assert!(writes.in_flight.is_empty(), "settled: made again");
        assert!(!writes.sent.albums.contains_key("phone-album"), "their album is not ours");
        assert!(writes.queue.ops.iter().any(|(_, op)| matches!(op, Op::AlbumCreate { .. })), "ours is made again");
        assert!(!writes.queue.ops.iter().any(|(_, op)| op.album() == Some("phone-album")), "nothing is sent to theirs");
    }

    /// While the request was cut off, the user named a face "Alex" in Immich's app: that person
    /// has a face of their own, ours had none yet. Theirs is not taken for it.
    #[test]
    fn a_person_of_that_name_made_elsewhere_meanwhile_is_not_taken() {
        const FACE: &str = "bbbbbbbb-0000-4000-8000-000000000002";
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        queue(&e, vec![Op::FaceNewPerson { face: FACE.into(), name: "Alex".into() }]);
        assert!(e.begin_request(&[1]).unwrap());
        server_has(&e, &[], &[("phone-person", "Alex")]);
        e.mirror.write().unwrap().faces.insert("their-face".into(), api::sync::Face { id: "their-face".into(), asset_id: "a".into(), person_id: Some("phone-person".into()), is_visible: true, ..Default::default() });
        let mut writes = e.writes.lock().unwrap();
        e.recover(&mut writes, false).unwrap();
        assert!(writes.in_flight.is_empty(), "settled: made again");
        assert_eq!(writes.queue.ops, vec![(1, Op::FaceNewPerson { face: FACE.into(), name: "Alex".into() })], "their person is not given our face");
    }

    #[test]
    fn a_merge_already_made_is_not_sent_again() {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(nobody(), Some(dir.path().into()), None).unwrap();
        queue(&e, vec![Op::PersonMerge { into: uuid(1), from: uuid(2) }]);
        server_has(&e, &[], &[(&uuid(1), "Alex")]);
        assert_eq!(e.send_queue(&|m| panic!("{m}")), Ok(1));
        assert_eq!(e.waiting(), 0);
    }

    #[test]
    fn changes_from_the_server_arrive_while_a_creation_is_unresolved() {
        let dir = tempfile::tempdir().unwrap();
        let e = Engine::open_in(account(), Some(dir.path().into()), None).unwrap();
        let seq = queue_album(&e);
        assert!(e.begin_request(&[seq]).unwrap());
        {
            let mut m = e.mirror.write().unwrap();
            m.assets.insert(uuid(1), Asset { id: uuid(1), kind: "IMAGE".into(), visibility: "timeline".into(), original_file_name: "a.jpg".into(), is_favorite: true, ..Asset::default() });
        }
        let changes = e.take_changes(None).unwrap();
        assert!(changes.notes.iter().any(|(_, c)| c.flag == Some(Flag::Pick)), "{:?}", changes.notes);
        assert!(e.status().interrupted_write);
    }

    #[test]
    fn a_full_disk_or_a_failed_flush_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        e.hide_person(&uuid(1), true).unwrap();
        let files = || (std::fs::read(data.join("writes.json")).unwrap(), std::fs::read(data.join("writes.journal")).unwrap());
        let before = files();
        for fault in [journal::Fault::DiskFull, journal::Fault::Flush] {
            e.journal.lock().unwrap().as_mut().unwrap().fault = Some(fault);
            assert!(e.hide_person(&uuid(2), true).is_err());
            assert_eq!(e.waiting(), 1, "{fault:?}");
            assert_eq!(files(), before, "{fault:?}");
        }
        e.hide_person(&uuid(2), true).unwrap();
        drop(e);
        assert_eq!(Engine::open_in(account(), Some(data), None).unwrap().waiting(), 2);
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_written_refuses_changes_and_keeps_the_rest() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("account");
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        queue(&e, vec![Op::Rating { asset: uuid(1), rating: Some(3) }]);
        e.hide_person(&uuid(1), true).unwrap();
        drop(e);
        let mode = |path: &Path, mode| std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
        mode(&data.join("writes.journal"), 0o444);
        mode(&data, 0o555);
        let e = Engine::open_in(account(), Some(data.clone()), None);
        // the lock file can't be made in a read-only folder when it is not there: it is
        let e = e.unwrap();
        assert_eq!(e.waiting(), 2, "read with its journal");
        let error = e.hide_person(&uuid(2), true).unwrap_err();
        assert!(error.contains("ermission"), "{error}");
        assert_eq!(e.waiting(), 2);
        mode(&data, 0o755);
        e.hide_person(&uuid(2), true).unwrap();
        drop(e);
        assert_eq!(Engine::open_in(account(), Some(data), None).unwrap().waiting(), 3);
    }

    #[test]
    fn records_fold_into_a_new_checkpoint_and_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        queue(&e, (0..20).map(|n| Op::Caption { asset: uuid(n), text: "x".into() }).collect());
        let epoch = e.writes.lock().unwrap().epoch;
        for seq in 1..=5 {
            e.ack(&[seq], true).unwrap();
        }
        assert_eq!(e.writes.lock().unwrap().epoch, epoch, "acknowledgements go to the journal");
        // past `COMPACT_AFTER`, the journal is folded into a checkpoint
        let big = |n| Op::Edits { asset: uuid(n), ops: vec![crate::imaging::EditOp::Rotate(1); 200_000] };
        let mut writes = e.writes.lock().unwrap();
        e.record(&mut writes, journal::Record::Queued { ops: vec![big(98)], people: vec![] }).unwrap();
        assert_eq!(writes.epoch, epoch);
        e.record(&mut writes, journal::Record::Queued { ops: vec![big(99)], people: vec![] }).unwrap();
        assert_eq!(writes.epoch, epoch + 1);
        // too long for a journal line: a checkpoint holds it
        let huge = Op::Edits { asset: uuid(97), ops: vec![crate::imaging::EditOp::Rotate(1); 400_000] };
        e.record(&mut writes, journal::Record::Queued { ops: vec![huge], people: vec![] }).unwrap();
        assert_eq!(writes.epoch, epoch + 2);
        let in_memory = writes.queue.ops.clone();
        drop(writes);
        assert!(std::fs::metadata(data.join("writes.journal")).unwrap().len() < 100);
        e.ack(&[6], true).unwrap();
        let expected: Vec<_> = in_memory.into_iter().filter(|(s, _)| *s != 6).collect();
        drop(e);
        let reopened = Engine::open_in(account(), Some(data), None).unwrap();
        assert_eq!(reopened.writes.lock().unwrap().queue.ops, expected);
        assert!(reopened.writes.lock().unwrap().awaiting_readback);
    }

    #[test]
    fn a_damaged_journal_or_checkpoint_is_kept_and_refused() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        queue(&e, (0..3).map(|n| Op::Caption { asset: uuid(n), text: "x".into() }).collect());
        e.ack(&[1], true).unwrap();
        e.ack(&[2], true).unwrap();
        drop(e);
        let path = data.join("writes.journal");
        let mut bytes = std::fs::read(&path).unwrap();
        let second = bytes.iter().position(|b| *b == b'\n').unwrap() + 5;
        bytes[second] ^= 0x20;
        std::fs::write(&path, &bytes).unwrap();
        assert!(Engine::open_in(account(), Some(data.clone()), None).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), bytes);

        let checkpoint = data.join("writes.json");
        std::fs::write(&checkpoint, b"{\"queue\":{\"ops\":[[1,").unwrap();
        assert!(Engine::open_in(account(), Some(data.clone()), None).is_err());
        assert_eq!(std::fs::read(&checkpoint).unwrap(), b"{\"queue\":{\"ops\":[[1,");
    }

    #[test]
    fn changes_recorded_from_two_threads_are_all_kept_and_a_second_client_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().to_path_buf();
        let e = Engine::open_in(account(), Some(data.clone()), None).unwrap();
        assert!(Engine::open_in(account(), Some(data.clone()), None).is_err(), "one writer per account folder");
        queue(&e, (0..100).map(|n| Op::Caption { asset: uuid(n), text: "x".into() }).collect());
        let acks = {
            let e = e.clone();
            std::thread::spawn(move || (1..=100).for_each(|seq| e.ack(&[seq], true).unwrap()))
        };
        for n in 0..100 {
            e.hide_person(&uuid(1000 + n), n % 2 == 0).unwrap();
        }
        acks.join().unwrap();
        let in_memory = e.writes.lock().unwrap().queue.ops.clone();
        assert_eq!(in_memory.len(), 100);
        drop(e);
        assert_eq!(Engine::open_in(account(), Some(data), None).unwrap().writes.lock().unwrap().queue.ops, in_memory);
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
        assert!(e.hide_person(&uuid(1), true).is_err(), "nor append to the journal");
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
        if std::env::var("ALBUMCRAFT_TEST_INTERRUPT_KIND").as_deref() == Ok("favourites") {
            queue(&e, (0..500).map(|n| Op::Favorite { asset: uuid(n), on: true }).collect());
            assert!(e.begin_request(&(1..=500).collect::<Vec<_>>()).unwrap());
        } else {
            let seq = queue_album(&e);
            assert!(e.begin_request(&[seq]).unwrap());
        }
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

    /// Times sending 1,000 edit recipes (one request each) to a local stand-in server, with
    /// 10,000, 50,000 and 100,000 pictures in the write state (`ALBUMCRAFT_BENCH_ASSETS` picks
    /// one). Run under `strace -f -y -e trace=write,pwrite64,fsync,fdatasync` to count the
    /// bytes written to the account folder and the flushes between the BENCH markers.
    #[test]
    #[ignore = "benchmark"]
    fn benchmark_edit_requests() {
        use std::io::{BufRead, BufReader, Read, Write};
        let counts: Vec<usize> = match std::env::var("ALBUMCRAFT_BENCH_ASSETS") {
            Ok(v) => vec![v.parse().unwrap()],
            Err(_) => vec![10_000, 50_000, 100_000],
        };
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for socket in listener.incoming() {
                let Ok(mut socket) = socket else { continue };
                let mut reader = BufReader::new(socket.try_clone().unwrap());
                let mut line = String::new();
                let mut length = 0;
                loop {
                    line.clear();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some(v) = line.to_ascii_lowercase().strip_prefix("content-length:") {
                        length = v.trim().parse().unwrap_or(0);
                    }
                }
                let mut body = vec![0; length];
                let _ = reader.read_exact(&mut body);
                let _ = write!(socket, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}");
            }
        });
        let peak = || std::fs::read_to_string("/proc/self/status").unwrap().lines().find(|l| l.starts_with("VmHWM")).unwrap().split_whitespace().nth(1).unwrap().parse::<u64>().unwrap();
        for count in counts {
            let dir = tempfile::tempdir().unwrap();
            let data = dir.path().join("account");
            let account = Account { address: address.clone(), ..Account::default() };
            let engine = Engine::open_in(account, Some(data.clone()), None).unwrap();
            let id = |n: usize| format!("{n:08x}-0000-4000-8000-000000000001");
            {
                let mut m = engine.mirror.write().unwrap();
                for n in 0..count {
                    m.assets.insert(id(n), Asset { id: id(n), kind: "IMAGE".into(), visibility: "timeline".into(), original_file_name: format!("IMG_{n}.jpg"), ..Asset::default() });
                }
                m.complete = true;
            }
            let mut writes = engine.writes.lock().unwrap();
            let mut next = writes.clone();
            let mut notes = LibraryPart::default();
            for n in 0..count {
                let key = format!("immich://{}/{}/IMG_{n}.jpg", engine.connection(), id(n));
                let caption = format!("Test caption for picture {n}");
                next.sent.notes.insert(key.clone(), ServerNote { rating: 3, caption: caption.clone(), tags: vec!["Studio".into()], ..ServerNote::default() });
                notes.meta.insert(key, Meta { rating: 3, caption, tags: vec!["Studio".into()], ..Meta::default() });
                if n < 1_000 {
                    next.queue.push(Op::Edits { asset: id(n), ops: vec![crate::imaging::EditOp::Rotate(1)] });
                }
            }
            next.notes = Some(notes);
            engine.commit_writes(&mut writes, next).unwrap();
            drop(writes);
            engine.save_mirror().unwrap();
            let checkpoint = std::fs::metadata(data.join("writes.json")).unwrap().len();
            let mirror = std::fs::metadata(data.join("mirror.json")).unwrap().len();
            // the peak from here on
            std::fs::write("/proc/self/clear_refs", "5").unwrap();
            let base = peak();
            eprintln!("BENCH-BEGIN {count}");
            let time = Instant::now();
            let sent = engine.send_queue(&|m| panic!("{m}")).unwrap();
            let elapsed = time.elapsed();
            eprintln!("BENCH-END {count}");
            assert_eq!(sent, 1_000);
            assert_eq!(engine.waiting(), 0);
            println!("{count} assets: writes.json {checkpoint} B, mirror.json {mirror} B; 1000 requests in {elapsed:?}; peak RSS {} KiB (+{} KiB over the state)", peak(), peak().saturating_sub(base));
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
