//! The server's people and its smart search: Immich finds the faces, groups them into people
//! and searches by content on the server; AlbumCraft shows them and names, merges or hides
//! people there (nothing is analysed on this computer for server pictures).
//!
//! The faces come with the sync stream (their boxes too), so the list of people and each
//! face's place are worked out from the mirror; a face is named by its picture's key and its
//! place among that picture's faces (by face id), as faces of this computer's pictures are,
//! so the window cuts and shows them the same way. Changes waiting in the queue are shown at
//! once (`overlay`); once the server took one, the mirror is changed the same way (the sync
//! says the same later).

use super::write::Op;
use super::*;
use std::borrow::Cow;

/// How many pictures smart search asks the server for.
pub const SEARCH_SIZE: u32 = 250;

/// One face on a server picture.
#[derive(Clone, Debug, PartialEq)]
pub struct ServerFace {
    pub key: String,
    /// Its place among the picture's faces.
    pub index: u16,
    /// x, y, width, height as fractions of the upright picture.
    pub rect: [f32; 4],
}

/// A person of the server (Immich's grouping of faces).
#[derive(Clone, Debug, PartialEq)]
pub struct ServerPerson {
    pub id: String,
    /// Empty: nobody named them yet.
    pub name: String,
    pub faces: Vec<ServerFace>,
    /// Pictures with at least one of their faces.
    pub pictures: Vec<String>,
    /// The face shown for them (the one Immich chose, else their first).
    pub cover: Option<ServerFace>,
}

type People = BTreeMap<String, api::sync::Person>;
type Faces = BTreeMap<String, api::sync::Face>;

/// What naming a person did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Named {
    /// The person has the name now.
    Named,
    /// The name was another person's: the two are one person now (that one's id).
    Merged(String),
}

/// The ops about people, applied to a copy of the mirror's people and faces.
fn overlay(people: &mut People, faces: &mut Faces, op: &Op) {
    match op {
        Op::PersonName { person, name } => {
            if let Some(p) = people.get_mut(person) {
                p.name = name.clone();
            }
        }
        Op::PersonHide { person, hidden } => {
            if let Some(p) = people.get_mut(person) {
                p.is_hidden = *hidden;
            }
        }
        Op::PersonMerge { into, from } if people.contains_key(into) && people.remove(from).is_some() => {
            for f in faces.values_mut().filter(|f| f.person_id.as_deref() == Some(from)) {
                f.person_id = Some(into.clone());
            }
        }
        _ => {}
    }
}

impl Engine {
    /// The mirror's people and faces with the changes waiting to be sent applied (copied only
    /// when there are some).
    fn people_now<'m>(&self, m: &'m Mirror) -> (Cow<'m, People>, Cow<'m, Faces>) {
        let ops: Vec<Op> = self.queue.lock().unwrap_or_else(PoisonError::into_inner).ops.iter().filter(|(_, o)| matches!(o, Op::PersonName { .. } | Op::PersonMerge { .. } | Op::PersonHide { .. })).map(|(_, o)| o.clone()).collect();
        if ops.is_empty() {
            return (Cow::Borrowed(&m.people), Cow::Borrowed(&m.faces));
        }
        let (mut people, mut faces) = (m.people.clone(), m.faces.clone());
        for op in &ops {
            overlay(&mut people, &mut faces, op);
        }
        (Cow::Owned(people), Cow::Owned(faces))
    }

    /// The people of the account with a face on a shown picture, named ones first (by name),
    /// then the others with the most faces first; hidden ones only when `hidden`. Changes
    /// waiting to be sent are already applied.
    pub fn people(&self, hidden: bool) -> Vec<ServerPerson> {
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let (people, faces) = self.people_now(&m);
        // each picture's faces in the order of their ids: their places
        let mut by_asset: BTreeMap<&str, Vec<&api::sync::Face>> = BTreeMap::new();
        for f in faces.values().filter(|f| f.deleted_at.is_none() && f.is_visible) {
            by_asset.entry(f.asset_id.as_str()).or_default().push(f);
        }
        let mut found: BTreeMap<&str, ServerPerson> = BTreeMap::new();
        for (asset, list) in &by_asset {
            let Some(a) = m.assets.get(*asset).filter(|a| shown(&m, a)) else { continue };
            let key = self.key_of(a);
            for (i, f) in list.iter().enumerate() {
                let (Some(pid), Some(rect)) = (f.person_id.as_deref(), f.rect()) else { continue };
                let Some(p) = people.get(pid).filter(|p| p.is_hidden == hidden) else { continue };
                let entry = found.entry(pid).or_insert_with(|| ServerPerson { id: p.id.clone(), name: p.name.trim().to_string(), faces: vec![], pictures: vec![], cover: None });
                let face = ServerFace { key: key.clone(), index: i.min(u16::MAX as usize) as u16, rect };
                if p.face_asset_id.as_deref() == Some(*asset) && entry.cover.is_none() {
                    entry.cover = Some(face.clone());
                }
                if entry.pictures.last() != Some(&key) {
                    entry.pictures.push(key.clone());
                }
                entry.faces.push(face);
            }
        }
        let mut out: Vec<ServerPerson> = found
            .into_values()
            .map(|mut p| {
                if p.cover.is_none() {
                    p.cover = p.faces.first().cloned();
                }
                p
            })
            .collect();
        out.sort_by(|a, b| match (a.name.is_empty(), b.name.is_empty()) {
            (false, false) => crate::tags::key(&a.name).cmp(&crate::tags::key(&b.name)),
            (false, true) => std::cmp::Ordering::Less,
            (true, false) => std::cmp::Ordering::Greater,
            (true, true) => b.faces.len().cmp(&a.faces.len()).then(a.id.cmp(&b.id)),
        });
        out
    }

    /// Name a person of the server. A name that is another person's makes them one person
    /// (Immich's merge). `pictures` are the person's pictures as the window shows them: the
    /// record of what the server says gets the name on them, as the window's notes will
    /// (the window puts it there itself), so it is not taken for a name typed here.
    pub fn name_person(&self, person: &str, name: &str, pictures: &[String]) -> Result<Named, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(crate::msg!("immich-person-name-empty", "A name is needed.").into());
        }
        api::client::check_id(person).map_err(|e| e.to_string())?;
        let same = {
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            let (people, _) = self.people_now(&m);
            people.values().filter(|p| p.id != person && !p.name.trim().is_empty()).find(|p| crate::tags::key(p.name.trim()) == crate::tags::key(name)).cloned()
        };
        let (op, named, name) = match same {
            Some(p) => (Op::PersonMerge { into: p.id.clone(), from: person.to_string() }, Named::Merged(p.id.clone()), p.name.trim().to_string()),
            None => (Op::PersonName { person: person.to_string(), name: name.to_string() }, Named::Named, name.to_string()),
        };
        {
            let mut sent = self.sent.lock().unwrap_or_else(PoisonError::into_inner);
            for k in pictures {
                if let Some(s) = sent.notes.get_mut(k)
                    && !s.people.contains(&name)
                {
                    s.people.push(name.clone());
                    s.people.sort();
                }
            }
            self.save_sent(&sent);
        }
        let mut q = self.queue.lock().unwrap_or_else(PoisonError::into_inner);
        q.push(op);
        self.save_queue(&q);
        let waiting = q.ops.len();
        drop(q);
        self.set_status(|s| s.waiting = waiting);
        self.send_soon();
        Ok(named)
    }

    /// Hide a person nobody named (a stranger), or show them again.
    pub fn hide_person(&self, person: &str, hidden: bool) -> Result<(), String> {
        api::client::check_id(person).map_err(|e| e.to_string())?;
        let mut q = self.queue.lock().unwrap_or_else(PoisonError::into_inner);
        q.push(Op::PersonHide { person: person.to_string(), hidden });
        self.save_queue(&q);
        let waiting = q.ops.len();
        drop(q);
        self.set_status(|s| s.waiting = waiting);
        self.send_soon();
        Ok(())
    }

    /// The server took a change about people: the mirror says so too.
    pub(super) fn person_done(&self, op: &Op) {
        let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
        let Mirror { people, faces, .. } = &mut *m;
        overlay(people, faces, op);
        drop(m);
        let _ = self.save_mirror();
    }

    /// Immich's smart search: the keys of the shown pictures that match the text, or that
    /// look like a picture of this server (another picture: nothing), best first.
    pub fn smart_search(&self, query: &crate::smart_search::Query) -> Result<Vec<String>, String> {
        let q = match query {
            crate::smart_search::Query::Text(t) => api::SmartQuery::Text(t.clone()),
            crate::smart_search::Query::Like(key) => match self.asset_of(key) {
                Some(id) => api::SmartQuery::Like(id.to_string()),
                None => return Ok(vec![]),
            },
        };
        let ids = self.client.smart_search(&q, SEARCH_SIZE).map_err(|e| e.to_string())?;
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let own = match &q {
            api::SmartQuery::Like(id) => Some(id.as_str()),
            api::SmartQuery::Text(_) => None,
        };
        Ok(ids.iter().filter(|id| Some(id.as_str()) != own).filter_map(|id| m.assets.get(id)).filter(|a| shown(&m, a)).map(|a| self.key_of(a)).collect())
    }
}
