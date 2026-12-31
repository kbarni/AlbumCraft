//! Smart albums in the window (saved searches, core's `smart_albums`): finding their pictures,
//! saving what the search bar looks for as one, their sidebar rows, and changing the search of
//! one in the bar (`App::smart_edit`). Core's `Finder` decides whether a picture matches, for
//! the bar and for the smart albums alike, from what the window knows already (`Known`).

use crate::app::*;
use crate::i18n::tr;
use crate::icons;
use crate::library::Meta;
use crate::smart_albums::{Facts, Finder, SavedSearch, SmartAlbum, Term};
use crate::theme::t;
use eframe::egui::{self, RichText, Stroke};
use std::collections::HashMap;
use std::rc::Rc;

/// What the window knows about its pictures: no file is read.
pub struct Known<'a> {
    app: &'a App,
    /// `App::search_hay`, when there are words to look for.
    hay: Rc<Vec<String>>,
}

impl Facts for Known<'_> {
    fn meta(&self, id: usize) -> Option<&Meta> {
        self.app.meta(id)
    }
    fn people(&self, id: usize) -> Vec<String> {
        self.app.people_of(id)
    }
    fn is_at(&self, id: usize, place: &str) -> bool {
        let words = self.app.photos.get(id).and_then(|p| self.app.geo.place_terms.get(&p.key));
        words.is_some_and(|(_, _, w)| w.iter().any(|x| x.eq_ignore_ascii_case(place)))
    }
    fn faces(&self, id: usize) -> Option<usize> {
        self.app.face_groups.index.as_ref()?.people_count(&self.app.photos.get(id)?.key)
    }
    fn months(&self, id: usize) -> Option<(i32, i32)> {
        crate::smart_albums::months_of(self.app.user_taken(id).as_ref(), || self.app.taken.get(&id).copied())
    }
    fn says(&self, id: usize, words: &[String]) -> bool {
        self.hay.get(id).is_some_and(|h| words.iter().all(|w| h.contains(w.as_str())))
    }
}

/// The pictures of a smart album.
#[derive(Default)]
pub struct SmartSet {
    /// By picture number.
    has: Vec<bool>,
    pub count: usize,
}

impl SmartSet {
    pub fn contains(&self, id: usize) -> bool {
        self.has.get(id).copied().unwrap_or(false)
    }

    pub fn ids(&self) -> Vec<usize> {
        self.has.iter().enumerate().filter(|(_, has)| **has).map(|(id, _)| id).collect()
    }
}

/// How long the sidebar's counts may take in one frame.
const COUNT_TIME: std::time::Duration = std::time::Duration::from_millis(8);

/// What a `SmartSet` was made from: (list_rev, place_rev, taken_rev, pictures) and the search.
type SetKey = ((u64, u64, u64, usize), SavedSearch);
pub type SmartSets = HashMap<u32, (SetKey, Rc<SmartSet>)>;

fn filter_of(s: &SavedSearch) -> Filter {
    Filter { picks: s.picks, min_rating: s.min_rating, hide_rejects: s.hide_rejects, people: s.people, dates: s.dates }
}

fn terms_of(s: &SavedSearch) -> Vec<SearchTerm> {
    s.terms
        .iter()
        .map(|t| match t {
            Term::Tag(n) => SearchTerm::Tag(n.clone()),
            Term::Place(n) => SearchTerm::Place(n.clone()),
            Term::Person(n) => SearchTerm::Person(n.clone()),
        })
        .collect()
}

/// A chosen word as it is saved; None for "More like this".
fn term_of(t: &SearchTerm) -> Option<Term> {
    match t {
        SearchTerm::Tag(n) => Some(Term::Tag(n.clone())),
        SearchTerm::Place(n) => Some(Term::Place(n.clone())),
        SearchTerm::Person(n) => Some(Term::Person(n.clone())),
        SearchTerm::Like(_) => None,
    }
}

/// What a search looks for, in one line: "“beach” · Grandma · 4 stars or more · 2015 – 2020".
pub fn summary(s: &SavedSearch) -> String {
    let mut parts: Vec<String> = vec![];
    if !s.text.is_empty() {
        parts.push(tr!("smart-text", text = s.text.as_str()));
    }
    parts.extend(s.terms.iter().map(|t| match t {
        Term::Tag(n) | Term::Place(n) | Term::Person(n) => n.clone(),
    }));
    if s.picks {
        parts.push(tr!("nav-picks"));
    }
    if s.min_rating > 0 {
        parts.push(tr!("filter-or-more", rating = crate::library_view::rating_label(s.min_rating)));
    }
    match s.people {
        PeopleFilter::Any => {}
        PeopleFilter::WithPeople => parts.push(tr!("filter-people-with")),
        PeopleFilter::Portrait => parts.push(tr!("filter-people-portrait")),
        PeopleFilter::Group => parts.push(tr!("filter-people-group")),
        PeopleFilter::NoPeople => parts.push(tr!("filter-people-none")),
    }
    if let Some(range) = s.dates {
        parts.push(crate::timeline::range_title(range));
    }
    if s.hide_rejects {
        parts.push(tr!("smart-no-rejects"));
    }
    parts.join(" · ")
}

impl App {
    /// What the search box and the filters look for (not "More like this": its ranking chooses
    /// those, looks_like.rs).
    pub fn bar_finder(&self) -> Finder {
        let f = &self.filter;
        let terms = self.search_terms.iter().filter_map(term_of).collect();
        Finder::new(&self.store, &SavedSearch { text: self.search.clone(), terms, picks: f.picks, min_rating: f.min_rating, hide_rejects: f.hide_rejects, people: f.people, dates: f.dates })
    }

    /// What `finder` asks about the pictures.
    pub fn facts(&self, finder: &Finder) -> Known<'_> {
        Known { app: self, hay: if finder.has_words() { self.search_hay() } else { Rc::new(vec![]) } }
    }

    /// What a smart album's pictures depend on, now.
    fn smart_key(&self, s: &SavedSearch) -> (u64, u64, u64, usize) {
        // places and dates are read in the background: only the searches that use them follow
        let places = if s.text.is_empty() && !s.terms.iter().any(|t| matches!(t, Term::Place(_))) { 0 } else { self.geo.place_rev };
        let taken = if s.dates.is_some() { self.taken_rev } else { 0 };
        (self.list_rev, places, taken, self.photos.len())
    }

    /// The pictures of a smart album, found again when something they depend on changed.
    pub fn smart_set(&self, id: u32) -> Rc<SmartSet> {
        let Some(album) = self.store.smart_album(id) else { return Default::default() };
        let s = &album.search;
        let revs = self.smart_key(s);
        if let Some(((r, search), set)) = self.smart_sets.borrow().get(&id)
            && *r == revs
            && search == s
        {
            return set.clone();
        }
        let finder = Finder::new(&self.store, s);
        let known = self.facts(&finder);
        let has: Vec<bool> = (0..self.photos.len()).map(|p| finder.matches(p, &known)).collect();
        let set = Rc::new(SmartSet { count: has.iter().filter(|h| **h).count(), has });
        self.smart_sets.borrow_mut().insert(id, ((revs, s.clone()), set.clone()));
        set
    }

    /// How many pictures each smart album has, for the sidebar. In a large library finding them
    /// takes a few milliseconds per album: after `COUNT_TIME` the others show their last count
    /// and follow in the next frames, so that rating pictures stays smooth.
    fn smart_counts(&self, ctx: &egui::Context) -> Vec<usize> {
        let start = std::time::Instant::now();
        let mut out = vec![];
        for a in &self.store.smart_albums {
            let last = self.smart_sets.borrow().get(&a.id).map(|((revs, search), set)| (*revs == self.smart_key(&a.search) && *search == a.search, set.count));
            out.push(match last {
                Some((true, n)) => n,
                _ if start.elapsed() < COUNT_TIME => self.smart_set(a.id).count,
                _ => {
                    ctx.request_repaint();
                    last.map_or(0, |(_, n)| n)
                }
            });
        }
        out
    }

    /// The bar has something in it that could be saved as a smart album.
    pub fn can_offer_smart(&self) -> bool {
        self.smart_edit.is_none() && !matches!(self.source, Source::Smart(_)) && (self.searching() || self.filter.is_active())
    }

    /// What the bar looks for, to save in a smart album; or why it can't be saved.
    pub fn savable_search(&self) -> Result<SavedSearch, String> {
        let mut terms = vec![];
        for term in &self.search_terms {
            terms.push(term_of(term).ok_or_else(|| tr!("smart-no-like"))?);
        }
        let f = &self.filter;
        let mut picks = f.picks;
        match &self.source {
            Source::Library | Source::Timeline => {}
            Source::Picks => picks = true,
            Source::Person(n) => {
                if !terms.iter().any(|t| matches!(t, Term::Person(p) if crate::tags::key(p) == crate::tags::key(n))) {
                    terms.insert(0, Term::Person(n.clone()));
                }
            }
            Source::Group(_) | Source::ServerPerson(_) => return Err(tr!("smart-name-person")),
            Source::Album(_) | Source::Smart(_) | Source::Server | Source::People | Source::Faces(_) => return Err(tr!("smart-not-here", all = tr!("nav-all"))),
        }
        let text = self.search.split_whitespace().collect::<Vec<_>>().join(" ");
        let s = SavedSearch { text, terms, picks, min_rating: f.min_rating, hide_rejects: f.hide_rejects, people: f.people, dates: f.dates };
        if s.is_empty() { Err(tr!("smart-nothing")) } else { Ok(s) }
    }

    fn clear_bar(&mut self) {
        self.search.clear();
        self.search_terms.clear();
        self.search_popup = false;
        self.filter = Filter::default();
        self.selection.clear();
    }

    /// Show a smart album (the search box then looks inside it).
    pub fn show_smart(&mut self, id: u32) {
        if self.smart_edit.take().is_some() {
            // the bar held the search being changed
            self.clear_bar();
        }
        self.source = Source::Smart(id);
        self.pick_set(TraySet::Smart(id));
    }

    /// The search box's button: ask for the name of a new smart album.
    pub fn ask_smart_album(&mut self) {
        match self.savable_search() {
            Ok(search) => {
                // what it looks for is a fair name when it is short
                let name = Some(summary(&search)).filter(|n| n.chars().count() <= 40).unwrap_or_default();
                self.search_popup = false;
                self.dialog = Some(Dialog::SmartAlbum { id: None, name, search });
            }
            Err(why) => self.toast(why),
        }
    }

    /// The dialog's Create or Rename.
    pub fn name_smart_album(&mut self, id: Option<u32>, name: &str, search: &SavedSearch) {
        match id {
            Some(id) => {
                if let Some(a) = self.store.smart_album_mut(id) {
                    a.name = name.trim().to_string();
                }
            }
            None => {
                let id = self.store.add_smart_album(name, search.clone());
                self.clear_bar();
                self.show_smart(id);
            }
        }
        self.dirty = true;
    }

    /// Put a smart album's search in the bar, to change it.
    pub fn edit_smart(&mut self, id: u32) {
        let Some(s) = self.store.smart_album(id).map(|a| a.search.clone()) else { return };
        self.clear_bar();
        self.tray_set = None;
        self.list_pick = None;
        self.source = Source::Library;
        self.search_terms = terms_of(&s);
        self.filter = filter_of(&s);
        self.search = s.text;
        self.smart_edit = Some(id);
    }

    /// Update (`save`) or Cancel: back to the smart album.
    pub fn end_smart_edit(&mut self, save: bool) {
        let Some(id) = self.smart_edit else { return };
        if save {
            match self.savable_search() {
                Ok(s) => {
                    if let Some(a) = self.store.smart_album_mut(id) {
                        a.search = s;
                        self.dirty = true;
                    }
                }
                Err(why) => {
                    self.toast(why);
                    return;
                }
            }
        }
        self.show_smart(id);
    }

    /// While a smart album's search is changed: a line under the top bar with Update and Cancel.
    pub fn smart_edit_strip(&mut self, ui: &mut egui::Ui) {
        // an agent deleted the one shown
        if let Source::Smart(id) = self.source
            && self.store.smart_album(id).is_none()
        {
            self.source = Source::Library;
            self.tray_set = None;
            self.list_pick = None;
        }
        let Some(id) = self.smart_edit else { return };
        let Some(name) = self.store.smart_album(id).map(|a| a.name.clone()) else {
            self.smart_edit = None;
            return;
        };
        let mut end = None;
        egui::Panel::top("smart_edit")
            .frame(egui::Frame::new().fill(t().select_bg).inner_margin(egui::Margin::symmetric(18, 6)).stroke(Stroke::new(1.0, t().border)))
            .show(ui, |ui| {
                // the buttons on the right, the text cut short in what they leave
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr!("button-cancel")).clicked() {
                        end = Some(false);
                    }
                    let why = self.savable_search().err();
                    let update = ui.add_enabled(why.is_none(), egui::Button::new(tr!("smart-update")));
                    if update.on_disabled_hover_text(why.unwrap_or_default()).clicked() {
                        end = Some(true);
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let text = format!("{}  {}", icons::AUTO_FIX, tr!("smart-editing", name = name));
                        ui.add(egui::Label::new(RichText::new(text).color(t().text)).truncate());
                    });
                });
            });
        if let Some(save) = end {
            self.end_smart_edit(save);
        }
    }

    /// The smart albums as sidebar rows, below the albums of this computer.
    pub fn smart_rows(&mut self, ui: &mut egui::Ui) {
        let mut delete = None;
        let counts = self.smart_counts(ui.ctx());
        let list: Vec<(u32, String)> = self.store.smart_albums.iter().map(|a| (a.id, a.name.clone())).collect();
        for ((id, name), n) in list.into_iter().zip(counts) {
            let r = crate::shell::nav_row(ui, icons::AUTO_FIX, &name, Some(n), self.source == Source::Smart(id) || self.smart_edit == Some(id));
            if r.clicked() {
                self.show_smart(id);
            }
            let r = match self.store.smart_album(id) {
                Some(a) => r.on_hover_text(summary(&a.search)),
                None => r,
            };
            r.context_menu(|ui| {
                if ui.button(tr!("album-rename")).clicked() {
                    self.dialog = Some(Dialog::SmartAlbum { id: Some(id), name: name.clone(), search: Default::default() });
                    ui.close();
                }
                if ui.button(tr!("smart-edit")).clicked() {
                    self.edit_smart(id);
                    ui.close();
                }
                if ui.button(tr!("smart-duplicate")).clicked() {
                    self.duplicate_smart(id);
                    ui.close();
                }
                if ui.button(tr!("smart-to-album")).on_hover_text(tr!("smart-to-album-hint")).clicked() {
                    self.smart_to_album(id);
                    ui.close();
                }
                if ui.button(tr!("smart-delete")).clicked() {
                    delete = Some(id);
                    ui.close();
                }
                ui.separator();
                if ui.button(tr!("album-show-map")).clicked() {
                    let ids = self.smart_set(id).ids();
                    self.show_set_on_map(name.clone(), &ids);
                    ui.close();
                }
                if ui.button(tr!("album-slideshow")).clicked() {
                    self.show_smart(id);
                    let list = self.visible_flat();
                    let first = list.first().copied().unwrap_or(0);
                    self.start_slideshow(list, first);
                    ui.close();
                }
            });
        }
        if let Some(id) = delete {
            self.delete_smart(id);
        }
    }

    fn duplicate_smart(&mut self, id: u32) {
        let Some(at) = self.store.smart_albums.iter().position(|a| a.id == id) else { return };
        let SmartAlbum { name, search, .. } = self.store.smart_albums[at].clone();
        let new = self.store.add_smart_album(&tr!("smart-copy-name", name = name), search);
        // beside the one it is a copy of
        if let Some(copy) = self.store.smart_albums.pop() {
            self.store.smart_albums.insert(at + 1, copy);
        }
        self.dirty = true;
        self.show_smart(new);
    }

    /// An ordinary album with the pictures found now.
    fn smart_to_album(&mut self, id: u32) {
        let Some(name) = self.store.smart_album(id).map(|a| a.name.clone()) else { return };
        let mut keys: Vec<(usize, String)> = self.smart_set(id).ids().into_iter().filter_map(|p| Some((p, self.photos.get(p)?.key.clone()))).collect();
        // an album keeps its own order: by date, as a story is told
        keys.sort_by_cached_key(|(p, _)| self.taken_at(*p).or_else(|| Some(self.photos.get(*p)?.modified)).unwrap_or(0));
        self.store.albums.push(crate::library::Album::new(name.clone(), keys.into_iter().map(|(_, k)| k).collect()));
        self.dirty = true;
        self.toast(tr!("smart-to-album-done", name = name));
    }

    fn delete_smart(&mut self, id: u32) {
        let Some(at) = self.store.smart_albums.iter().position(|a| a.id == id) else { return };
        let album = self.store.smart_albums.remove(at);
        if self.smart_edit == Some(id) {
            self.smart_edit = None;
            self.clear_bar();
        }
        if self.source == Source::Smart(id) {
            self.source = Source::Library;
        }
        self.tray_set = None;
        self.list_pick = None;
        self.smart_sets.borrow_mut().remove(&id);
        self.dirty = true;
        self.undoable(tr!("smart-deleted", name = album.name.as_str()), Undo::SmartAlbum { at, album });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `n` pictures in one folder: every second one tagged Sea, every third with 4 stars,
    /// every fifth of Anna, every seventh a pick, every eleventh rejected; two a day.
    fn app(n: usize) -> App {
        let mut app = App::new(&eframe::CreationContext::_new_kittest(egui::Context::default()), Some("unused.png".into()));
        let files = (0..n).map(|i| (format!("/p/img{i:05}.jpg"), 1_500_000_000 + i as i64 * 43_200, 1000)).collect();
        app.set_library(vec![("/p".into(), files)], false);
        for i in 0..n {
            let key = app.photos[i].key.clone();
            let k: usize = key.trim_start_matches("/p/img").trim_end_matches(".jpg").parse().unwrap();
            let m = app.store.meta.entry(key).or_default();
            if k % 2 == 0 {
                m.tags = vec!["Sea".into()];
            }
            if k % 3 == 0 {
                m.rating = 4;
            }
            if k % 5 == 0 {
                m.people = vec!["Anna".into()];
            }
            if k % 7 == 0 {
                m.flag = crate::library::Flag::Pick;
            } else if k % 11 == 0 {
                m.flag = crate::library::Flag::Reject;
            }
        }
        app.list_rev += 1;
        app
    }

    fn count(app: &App, search: SavedSearch) -> usize {
        let finder = Finder::new(&app.store, &search);
        let known = app.facts(&finder);
        (0..app.photos.len()).filter(|&id| finder.matches(id, &known)).count()
    }

    #[test]
    fn each_condition_counts_and_all_must_be_met() {
        let a = app(210);
        let none = SavedSearch::default;
        assert_eq!(count(&a, SavedSearch { terms: vec![Term::Tag("sea".into())], ..none() }), 105);
        assert_eq!(count(&a, SavedSearch { terms: vec![Term::Person("anna".into())], ..none() }), 42);
        assert_eq!(count(&a, SavedSearch { min_rating: 4, ..none() }), 70);
        assert_eq!(count(&a, SavedSearch { min_rating: 5, ..none() }), 0);
        assert_eq!(count(&a, SavedSearch { picks: true, ..none() }), 30);
        // 0, 77 and 154 are multiples of 7 too: picks
        assert_eq!(count(&a, SavedSearch { hide_rejects: true, ..none() }), 210 - (20 - 3));
        assert_eq!(count(&a, SavedSearch { text: "img0000 anna".into(), ..none() }), 2);
        assert_eq!(count(&a, SavedSearch { terms: vec![Term::Tag("Sea".into()), Term::Person("Anna".into())], min_rating: 4, ..none() }), 7);
        // no picture was looked at for faces
        assert_eq!(count(&a, SavedSearch { people: PeopleFilter::NoPeople, ..none() }), 0);
        // no place is known
        assert_eq!(count(&a, SavedSearch { terms: vec![Term::Place("Italy".into())], ..none() }), 0);
    }

    #[test]
    fn dates_are_the_months_taken() {
        let mut a = app(10);
        for id in 0..10 {
            let key = a.photos[id].key.clone();
            a.store.meta.entry(key).or_default().taken = crate::taken::parse(if id < 4 { "2019-03-05" } else { "2020-01-01" }).ok();
        }
        let march = crate::timeline::month_index(2019, 3);
        assert_eq!(count(&a, SavedSearch { dates: Some((march, march)), ..Default::default() }), 4);
    }

    #[test]
    fn saved_shown_searched_and_kept_up_to_date() {
        let mut a = app(210);
        a.search_terms = vec![SearchTerm::Tag("Sea".into())];
        a.filter.min_rating = 4;
        assert!(a.can_offer_smart());
        a.ask_smart_album();
        let Some(Dialog::SmartAlbum { id: None, search, .. }) = a.dialog.take() else { panic!("no dialog") };
        a.name_smart_album(None, "Sea", &search);
        let id = a.store.smart_albums[0].id;
        assert!(a.source == Source::Smart(id) && !a.searching() && !a.filter.is_active());
        assert_eq!((a.visible_count(), a.smart_set(id).count, a.tray().len()), (35, 35, 35));
        // the bar looks inside it
        a.search_terms = vec![SearchTerm::Person("Anna".into())];
        assert_eq!(a.visible_count(), 7);
        a.search_terms.clear();
        // a note changes: the album follows
        let first = a.visible_flat()[0];
        a.meta_mut(first).rating = 1;
        a.list_rev += 1;
        assert_eq!((a.visible_count(), a.smart_set(id).count), (34, 34));
    }

    #[test]
    fn the_search_is_changed_in_the_bar() {
        let mut a = app(210);
        let search = SavedSearch { text: "img".into(), terms: vec![Term::Tag("Sea".into())], picks: true, ..Default::default() };
        let id = a.store.add_smart_album("x", search.clone());
        a.edit_smart(id);
        assert_eq!(a.savable_search().unwrap(), search);
        // cancelled: as it was
        a.filter.picks = false;
        a.end_smart_edit(false);
        assert!(a.source == Source::Smart(id) && a.smart_edit.is_none() && !a.filter.is_active() && !a.searching());
        assert_eq!(a.store.smart_album(id).unwrap().search, search);
        a.edit_smart(id);
        a.filter.picks = false;
        a.end_smart_edit(true);
        assert!(!a.store.smart_album(id).unwrap().search.picks);
        assert_eq!(a.visible_count(), 105);
        // nothing left to look for: refused, still being changed
        a.edit_smart(id);
        a.clear_bar();
        a.end_smart_edit(true);
        assert_eq!(a.smart_edit, Some(id));
    }

    #[test]
    fn what_is_shown_becomes_a_condition_or_a_reason() {
        let mut a = app(20);
        a.filter.min_rating = 3;
        a.source = Source::Person("Anna".into());
        assert_eq!(a.savable_search().unwrap().terms, [Term::Person("Anna".into())]);
        a.source = Source::Picks;
        assert!(a.savable_search().unwrap().picks);
        for s in [Source::Album(0), Source::Group(1), Source::Server] {
            a.source = s;
            assert!(a.savable_search().is_err());
        }
        a.source = Source::Library;
        a.search_terms = vec![SearchTerm::Like("/p/img00001.jpg".into())];
        assert!(a.savable_search().is_err());
    }

    #[test]
    fn deleted_and_brought_back() {
        let mut a = app(20);
        let search = SavedSearch { min_rating: 4, ..Default::default() };
        let (one, two) = (a.store.add_smart_album("one", search.clone()), a.store.add_smart_album("two", search));
        a.show_smart(two);
        a.delete_smart(one);
        // the one shown is still the one shown
        assert_eq!(a.visible_count(), 7);
        a.show_smart(two);
        a.delete_smart(two);
        assert!(a.source == Source::Library && a.store.smart_albums.is_empty());
        let Some(NoticeAction::Undo(undo)) = a.notices.pop().and_then(|n| n.action) else { panic!("no Undo") };
        a.undo_action(undo);
        assert_eq!(a.store.smart_albums[0].name, "two");
        a.smart_to_album(two);
        assert_eq!(a.store.albums.last().map(|x| (x.name.as_str(), x.keys.len())), Some(("two", 7)));
    }

    /// An agent's commands act through the window, several before the next frame.
    #[test]
    fn commands_see_what_the_window_shows() {
        let mut a = app(210);
        let run = |a: &mut App, name: &str, args: serde_json::Value| crate::commands::run(a, name, &args).and_then(|o| o.finish()).map(|r| r.value).unwrap();
        let search = SavedSearch { text: "img000".into(), terms: vec![Term::Tag("Sea".into())], ..Default::default() };
        let id = a.store.add_smart_album("x", search);
        assert_eq!(run(&mut a, "list_smart_albums", serde_json::json!({}))[0]["pictures"], 50);
        assert_eq!(a.smart_set(id).count, 50);
        let odd = a.photos.iter().find(|p| p.key.ends_with("img00001.jpg")).unwrap().key.clone();
        run(&mut a, "tag_photos", serde_json::json!({ "keys": [odd], "add_tags": ["Sea"] }));
        assert_eq!(run(&mut a, "search_photos", serde_json::json!({ "smart_album": "x" }))["total"], 51);
        let made = run(&mut a, "create_smart_album", serde_json::json!({ "name": "y", "people": ["Anna"], "min_rating": 4 }));
        assert_eq!(made["pictures"], 14);
    }

    /// The counts are right in the end, however little is done in each frame.
    #[test]
    fn the_sidebar_counts_catch_up() {
        let mut a = app(210);
        for n in 1..=5 {
            a.store.add_smart_album("x", SavedSearch { min_rating: n, ..Default::default() });
        }
        let ctx = egui::Context::default();
        let settled = |a: &App| (0..50).map(|_| a.smart_counts(&ctx)).last().unwrap();
        assert_eq!(settled(&a), [70, 70, 70, 70, 0]);
        let id = (0..210).find(|&id| a.rating(id) == 4).unwrap();
        a.meta_mut(id).rating = 5;
        a.list_rev += 1;
        assert_eq!(settled(&a), [70, 70, 70, 70, 1]);
    }

    /// cargo test --release smart_albums_perf -- --ignored --nocapture
    #[test]
    #[ignore]
    fn smart_albums_perf() {
        let mut a = app(50_000);
        for i in 0..20 {
            let text = if i % 2 == 0 { "img anna".to_string() } else { String::new() };
            a.store.add_smart_album("x", SavedSearch { text, terms: vec![Term::Tag("Sea".into())], min_rating: 1 + i % 4, ..Default::default() });
        }
        let ids: Vec<u32> = a.store.smart_albums.iter().map(|x| x.id).collect();
        for _ in 0..3 {
            a.list_rev += 1;
            let t = std::time::Instant::now();
            a.search_hay();
            println!("the text to search: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
            let t = std::time::Instant::now();
            let n: usize = ids.iter().map(|&id| a.smart_set(id).count).sum();
            println!("20 smart albums, 50 000 pictures: {:.1} ms ({n} found)", t.elapsed().as_secs_f64() * 1000.0);
        }
    }
}
