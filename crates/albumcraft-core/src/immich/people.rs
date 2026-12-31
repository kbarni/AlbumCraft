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
    /// Immich's id of the face.
    pub id: String,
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

/// The id of a person the server hasn't made yet starts with this.
pub const NEW_PERSON: &str = "new-";

/// A face of a server picture, as the editor shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct PictureFace {
    pub face: ServerFace,
    /// Their person (None: Immich found the face but gave it to nobody).
    pub person: Option<String>,
    /// Their person's name (empty: not named).
    pub name: String,
}

/// What naming a face did to the names on its picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceNamed {
    /// A name the picture no longer has (its person has no other face there).
    pub removed: Option<String>,
    /// The name it has now.
    pub name: String,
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
        Op::FaceMove { face, person } => {
            if let Some(f) = faces.get_mut(face) {
                f.person_id = Some(person.clone());
            }
        }
        Op::FaceNewPerson { face, name } => {
            // until the server made them: a person known by the face's id
            let id = format!("{NEW_PERSON}{face}");
            people.insert(id.clone(), api::sync::Person { id: id.clone(), name: name.clone(), ..Default::default() });
            if let Some(f) = faces.get_mut(face) {
                f.person_id = Some(id);
            }
        }
        _ => {}
    }
}

impl Engine {
    fn pending_people(&self) -> Vec<Op> {
        self.writes.lock().unwrap_or_else(PoisonError::into_inner).queue.ops.iter()
            .filter(|(_, op)| op.about_people()).map(|(_, op)| op.clone()).collect()
    }

    /// The mirror's people and faces with the changes waiting to be sent applied (copied only
    /// when there are some).
    fn people_now<'m>(m: &'m Mirror, ops: &[Op]) -> (Cow<'m, People>, Cow<'m, Faces>) {
        if ops.is_empty() {
            return (Cow::Borrowed(&m.people), Cow::Borrowed(&m.faces));
        }
        let (mut people, mut faces) = (m.people.clone(), m.faces.clone());
        for op in ops {
            overlay(&mut people, &mut faces, op);
        }
        (Cow::Owned(people), Cow::Owned(faces))
    }

    /// Each shown picture's visible faces, in the order of their ids (their places).
    fn faces_by_asset(faces: &Faces) -> BTreeMap<&str, Vec<&api::sync::Face>> {
        let mut by_asset: BTreeMap<&str, Vec<&api::sync::Face>> = BTreeMap::new();
        for f in faces.values().filter(|f| f.deleted_at.is_none() && f.is_visible) {
            by_asset.entry(f.asset_id.as_str()).or_default().push(f);
        }
        by_asset
    }

    /// The faces Immich found on a picture, with their people (hidden people's faces left
    /// out); changes waiting to be sent applied.
    pub fn picture_faces(&self, key: &str) -> Vec<PictureFace> {
        let Some(asset) = self.asset_of(key).map(str::to_string) else { return vec![] };
        let ops = self.pending_people();
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let (people, faces) = Self::people_now(&m, &ops);
        let mut list: Vec<&api::sync::Face> = faces.values().filter(|f| f.asset_id == asset && f.deleted_at.is_none() && f.is_visible).collect();
        list.sort_by(|a, b| a.id.cmp(&b.id));
        list.iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let rect = f.rect()?;
                let person = f.person_id.as_deref().and_then(|p| people.get(p));
                if person.is_some_and(|p| p.is_hidden) {
                    return None;
                }
                Some(PictureFace {
                    face: ServerFace { id: f.id.clone(), key: key.to_string(), index: i.min(u16::MAX as usize) as u16, rect },
                    person: person.map(|p| p.id.clone()),
                    name: person.map(|p| p.name.trim().to_string()).unwrap_or_default(),
                })
            })
            .collect()
    }

    /// Name one face of a picture: given to the person of that name when there is one;
    /// else its person is named when it is their only face, else it becomes a new person of
    /// its own. The record of what the server says gets the picture's names as they will be
    /// (the window changes its notes the same way, from the answer).
    pub fn name_face(&self, key: &str, face: &str, name: &str) -> Result<FaceNamed, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(crate::msg!("immich-person-name-empty", "A name is needed.").into());
        }
        api::client::check_id(face).map_err(|e| e.to_string())?;
        let (op, now, removed) = {
            let ops = self.pending_people();
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            let (people, faces) = Self::people_now(&m, &ops);
            let f = faces.get(face).ok_or("the face is not on the server any more")?;
            let current = f.person_id.as_deref().and_then(|p| people.get(p));
            let same = people.values().filter(|p| !p.name.trim().is_empty()).find(|p| crate::tags::key(p.name.trim()) == crate::tags::key(name));
            let (op, now) = match (same, current) {
                (Some(t), Some(c)) if t.id == c.id => return Ok(FaceNamed { removed: None, name: t.name.trim().to_string() }),
                (Some(t), _) => (Op::FaceMove { face: face.to_string(), person: t.id.clone() }, t.name.trim().to_string()),
                // the person's only face: naming the person names it
                (None, Some(c)) if !c.id.starts_with(NEW_PERSON) && faces.values().filter(|o| o.person_id.as_deref() == Some(c.id.as_str()) && o.deleted_at.is_none()).count() <= 1 => {
                    (Op::PersonName { person: c.id.clone(), name: name.to_string() }, name.to_string())
                }
                (None, _) => (Op::FaceNewPerson { face: face.to_string(), name: name.to_string() }, name.to_string()),
            };
            // the old name leaves the picture when no other face there is that person's
            let removed = current.filter(|c| !c.name.trim().is_empty() && crate::tags::key(c.name.trim()) != crate::tags::key(&now)).filter(|c| {
                !faces.values().any(|o| o.id != face && o.asset_id == f.asset_id && o.deleted_at.is_none() && o.person_id.as_deref() == Some(c.id.as_str()))
            });
            (op, now, removed.map(|c| c.name.trim().to_string()))
        };
        let renamed_person = match &op {
            Op::PersonName { person, .. } => self.people(false).into_iter().find(|p| &p.id == person).map(|p| p.pictures).unwrap_or_default(),
            _ => vec![key.to_string()],
        };
        {
            let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
            let mut people = vec![];
            for k in &renamed_person {
                if let Some(s) = writes.sent.notes.get(k) {
                    let mut names = s.people.clone();
                    if let Some(r) = &removed {
                        names.retain(|p| p != r);
                    }
                    if !names.contains(&now) {
                        names.push(now.clone());
                        names.sort();
                    }
                    people.push((k.clone(), names));
                }
            }
            self.record(&mut writes, super::journal::Record::Queued { ops: vec![op], people })?;
        }
        self.send_soon();
        Ok(FaceNamed { removed, name: now })
    }

    /// The server made a person (for a face named here).
    pub(super) fn person_made(&self, id: &str, name: &str) {
        let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
        m.people.insert(id.to_string(), api::sync::Person { id: id.to_string(), name: name.to_string(), ..Default::default() });
    }

    /// The people of the account with a face on a shown picture, named ones first (by name),
    /// then the others with the most faces first; hidden ones only when `hidden`. Changes
    /// waiting to be sent are already applied.
    pub fn people(&self, hidden: bool) -> Vec<ServerPerson> {
        let ops = self.pending_people();
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        let (people, faces) = Self::people_now(&m, &ops);
        // each picture's faces in the order of their ids: their places
        let by_asset = Self::faces_by_asset(&faces);
        let mut found: BTreeMap<&str, ServerPerson> = BTreeMap::new();
        for (asset, list) in &by_asset {
            let Some(a) = m.assets.get(*asset).filter(|a| shown(&m, a)) else { continue };
            let key = self.key_of(a);
            for (i, f) in list.iter().enumerate() {
                let (Some(pid), Some(rect)) = (f.person_id.as_deref(), f.rect()) else { continue };
                let Some(p) = people.get(pid).filter(|p| p.is_hidden == hidden) else { continue };
                let entry = found.entry(pid).or_insert_with(|| ServerPerson { id: p.id.clone(), name: p.name.trim().to_string(), faces: vec![], pictures: vec![], cover: None });
                let face = ServerFace { id: f.id.clone(), key: key.clone(), index: i.min(u16::MAX as usize) as u16, rect };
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
            let ops = self.pending_people();
            let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
            let (people, _) = Self::people_now(&m, &ops);
            people.values().filter(|p| p.id != person && !p.name.trim().is_empty()).find(|p| crate::tags::key(p.name.trim()) == crate::tags::key(name)).cloned()
        };
        let (op, named, name) = match same {
            Some(p) => (Op::PersonMerge { into: p.id.clone(), from: person.to_string() }, Named::Merged(p.id.clone()), p.name.trim().to_string()),
            None => (Op::PersonName { person: person.to_string(), name: name.to_string() }, Named::Named, name.to_string()),
        };
        {
            let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
            let mut people = vec![];
            for k in pictures {
                if let Some(s) = writes.sent.notes.get(k)
                    && !s.people.contains(&name)
                {
                    let mut names = s.people.clone();
                    names.push(name.clone());
                    names.sort();
                    people.push((k.clone(), names));
                }
            }
            self.record(&mut writes, super::journal::Record::Queued { ops: vec![op], people })?;
        }
        self.send_soon();
        Ok(named)
    }

    /// Hide a person nobody named (a stranger), or show them again.
    pub fn hide_person(&self, person: &str, hidden: bool) -> Result<(), String> {
        api::client::check_id(person).map_err(|e| e.to_string())?;
        let mut writes = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        self.record(&mut writes, super::journal::Record::Queued { ops: vec![Op::PersonHide { person: person.to_string(), hidden }], people: vec![] })?;
        self.send_soon();
        Ok(())
    }

    /// The server took a change about people: the mirror says so too.
    pub(super) fn person_done(&self, op: &Op) {
        let mut m = self.mirror.write().unwrap_or_else(PoisonError::into_inner);
        let Mirror { people, faces, .. } = &mut *m;
        overlay(people, faces, op);
    }

    /// The text Immich read in each shown picture, by key (for the search box).
    pub fn texts(&self) -> HashMap<String, String> {
        let m = self.mirror.read().unwrap_or_else(PoisonError::into_inner);
        m.texts().into_iter().filter_map(|(id, t)| Some((self.key_of(m.assets.get(id).filter(|a| shown(&m, a))?), t))).collect()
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
