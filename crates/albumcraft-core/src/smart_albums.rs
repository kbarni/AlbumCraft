//! Smart albums: saved searches. An album of this kind holds no pictures of its own, only what
//! to look for; the pictures that match are found again whenever the library or its notes
//! change. The window does the matching (`smart_albums_view.rs`); here are what is saved and
//! how it follows renamed tags and people.

use crate::library::Store;
use serde::{Deserialize, Serialize};

/// Pictures by the faces found in them (only pictures looked at for faces count).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum PeopleFilter {
    #[default]
    Any,
    /// One face or more.
    WithPeople,
    /// One face.
    Portrait,
    /// Three faces or more.
    Group,
    /// No face.
    NoPeople,
}

impl PeopleFilter {
    pub fn matches(self, faces: Option<usize>) -> bool {
        match (self, faces) {
            (PeopleFilter::Any, _) => true,
            (_, None) => false,
            (PeopleFilter::WithPeople, Some(n)) => n >= 1,
            (PeopleFilter::Portrait, Some(n)) => n == 1,
            (PeopleFilter::Group, Some(n)) => n >= 3,
            (PeopleFilter::NoPeople, Some(n)) => n == 0,
        }
    }
}

/// A word chosen in the search box: matches exactly, in any letter case.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum Term {
    /// The tag or one under it.
    Tag(String),
    /// A place name set by the user, a city, a region or a country.
    Place(String),
    Person(String),
}

/// What a smart album looks for: a picture is in it when all of this is true.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug, Default)]
#[serde(default)]
pub struct SavedSearch {
    /// Typed text: every word is in the picture's names, notes, people or places.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub terms: Vec<Term>,
    /// Only picks.
    pub picks: bool,
    /// At least this many stars (0 = any).
    pub min_rating: u8,
    /// Leave rejected pictures out.
    pub hide_rejects: bool,
    pub people: PeopleFilter,
    /// Taken in these months (years × 12 + month, from 0; both included).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dates: Option<(i32, i32)>,
}

impl SavedSearch {
    /// It asks for nothing: every picture would match.
    pub fn is_empty(&self) -> bool {
        *self == SavedSearch::default()
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct SmartAlbum {
    /// Its number, for good (its place in the list changes when others are deleted).
    pub id: u32,
    pub name: String,
    #[serde(default)]
    pub search: SavedSearch,
}

/// The searches of all the smart albums, by album number: what an Undo puts back.
pub type Searches = Vec<(u32, SavedSearch)>;

impl Store {
    pub fn smart_album(&self, id: u32) -> Option<&SmartAlbum> {
        self.smart_albums.iter().find(|a| a.id == id)
    }

    pub fn smart_album_mut(&mut self, id: u32) -> Option<&mut SmartAlbum> {
        self.smart_albums.iter_mut().find(|a| a.id == id)
    }

    fn free_smart_id(&self) -> u32 {
        self.smart_albums.iter().map(|a| a.id).max().map_or(1, |n| n.saturating_add(1))
    }

    /// Add a smart album at the end of the list; its number.
    pub fn add_smart_album(&mut self, name: &str, search: SavedSearch) -> u32 {
        let id = self.free_smart_id();
        self.smart_albums.push(SmartAlbum { id, name: name.trim().to_string(), search });
        id
    }

    /// Put a deleted smart album back at its place (with a new number when its own was given
    /// to another one meanwhile).
    pub fn restore_smart_album(&mut self, at: usize, mut album: SmartAlbum) {
        if self.smart_album(album.id).is_some() {
            album.id = self.free_smart_id();
        }
        self.smart_albums.insert(at.min(self.smart_albums.len()), album);
    }

    pub fn smart_searches(&self) -> Searches {
        self.smart_albums.iter().map(|a| (a.id, a.search.clone())).collect()
    }

    /// Put searches back (an Undo); smart albums made since keep theirs.
    pub fn restore_smart_searches(&mut self, searches: Searches) {
        for (id, search) in searches {
            if let Some(a) = self.smart_album_mut(id) {
                a.search = search;
            }
        }
    }

    /// A tag was renamed or merged: the smart albums that look for it follow.
    pub(crate) fn tag_renamed_in_smart_albums(&mut self, from: &str, to: &str) {
        self.rename_terms(|t| if let Term::Tag(n) = t { Some(n) } else { None }, from, to);
    }

    /// A person was renamed, or found to be someone who has a name already.
    pub(crate) fn person_renamed_in_smart_albums(&mut self, from: &str, to: &str) {
        self.rename_terms(|t| if let Term::Person(n) = t { Some(n) } else { None }, from, to);
    }

    fn rename_terms(&mut self, name_of: impl Fn(&mut Term) -> Option<&mut String>, from: &str, to: &str) {
        let from = crate::tags::key(from);
        for a in &mut self.smart_albums {
            let mut changed = false;
            for t in &mut a.search.terms {
                if let Some(n) = name_of(t).filter(|n| crate::tags::key(n) == from) {
                    *n = to.to_string();
                    changed = true;
                }
            }
            if changed {
                // a merge can leave the same word twice
                let mut seen: Vec<Term> = vec![];
                a.search.terms.retain(|t| {
                    let new = !seen.contains(t);
                    if new {
                        seen.push(t.clone());
                    }
                    new
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn looking_for(terms: Vec<Term>) -> SavedSearch {
        SavedSearch { terms, ..Default::default() }
    }

    #[test]
    fn saved_and_read_back() {
        let mut s = Store::default();
        assert!(!serde_json::to_string(&s).unwrap().contains("smart_albums"));
        let search = SavedSearch {
            text: "beach".into(),
            terms: vec![Term::Tag("Sea".into()), Term::Person("Anna".into()), Term::Place("Italy".into())],
            picks: true,
            min_rating: 4,
            hide_rejects: true,
            people: PeopleFilter::Portrait,
            dates: Some((24180, 24251)),
        };
        s.add_smart_album(" Best ", search.clone());
        let back: Store = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.smart_albums, vec![SmartAlbum { id: 1, name: "Best".into(), search }]);
    }

    #[test]
    fn what_is_missing_asks_for_nothing() {
        let a: SmartAlbum = serde_json::from_str(r#"{"id":3,"name":"x","search":{"min_rating":2}}"#).unwrap();
        assert_eq!(a.search, SavedSearch { min_rating: 2, ..Default::default() });
        assert!(SavedSearch::default().is_empty() && !a.search.is_empty());
    }

    #[test]
    fn numbers_stay_one_of_a_kind() {
        let mut s = Store::default();
        let (a, b) = (s.add_smart_album("a", Default::default()), s.add_smart_album("b", Default::default()));
        let gone = s.smart_albums.remove(1);
        let c = s.add_smart_album("c", Default::default());
        assert_eq!(b, c);
        s.restore_smart_album(1, gone);
        let ids: Vec<u32> = s.smart_albums.iter().map(|a| a.id).collect();
        assert_eq!(s.smart_albums.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert!(ids[0] == a && ids[1] != ids[2] && ids[2] == c);
    }

    #[test]
    fn tags_are_followed() {
        let mut s = Store::default();
        s.meta.entry("/p/1.jpg".into()).or_default().tags = vec!["Sea".into(), "Beach".into()];
        let id = s.add_smart_album("a", looking_for(vec![Term::Tag("sea".into()), Term::Person("Sea".into()), Term::Tag("Beach".into())]));
        let before = s.smart_searches();
        crate::tags::rename(&mut s, "Sea", "Ocean").unwrap();
        assert_eq!(s.smart_album(id).unwrap().search.terms, [Term::Tag("Ocean".into()), Term::Person("Sea".into()), Term::Tag("Beach".into())]);
        // merged with a tag the search has already: once
        crate::tags::rename(&mut s, "Ocean", "beach").unwrap();
        assert_eq!(s.smart_album(id).unwrap().search.terms, [Term::Tag("Beach".into()), Term::Person("Sea".into())]);
        // an Undo leaves alone what was made since
        let new = s.add_smart_album("b", looking_for(vec![Term::Tag("Beach".into())]));
        s.restore_smart_searches(before.clone());
        assert_eq!(s.smart_album(id).unwrap().search, before[0].1);
        assert_eq!(s.smart_album(new).unwrap().search.terms.len(), 1);
    }

    #[test]
    fn people_are_followed() {
        let mut s = Store::default();
        s.person_names.insert(3, "Jon".into());
        s.person_names.insert(4, "Anna".into());
        s.meta.entry("/p/1.jpg".into()).or_default().people = vec!["Grandma".into()];
        let id = s.add_smart_album("a", looking_for(vec![Term::Person("Jon".into())]));
        let typed = s.add_smart_album("b", looking_for(vec![Term::Person("grandma".into())]));
        let of = |s: &Store, id| s.smart_album(id).unwrap().search.terms.clone();
        // the group's name changed on the People page
        crate::faces::set_name(&mut s, 3, "John", false).unwrap();
        assert_eq!(of(&s, id), [Term::Person("John".into())]);
        // a name only typed on pictures
        crate::faces::rename_person(&mut s, Some("Grandma"), None, "Rose").unwrap();
        assert_eq!(of(&s, typed), [Term::Person("Rose".into())]);
        // John is Anna after all
        crate::faces::merge_groups(&mut s, 3, 4);
        assert_eq!(of(&s, id), [Term::Person("Anna".into())]);
    }
}
