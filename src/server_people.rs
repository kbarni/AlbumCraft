//! The Immich server's people in the window: Immich finds the faces of server pictures and
//! groups them by person; AlbumCraft lists them with this computer's people (one list by
//! name), shows their faces, and names, merges or hides them on the server
//! (core `immich/people.rs`).
//!
//! A named server person is a name on their pictures (`Meta.people`, from the server's notes),
//! so they are the person of that name everywhere (sidebar, search, `Source::Person`), merged
//! with this computer's person of the same name. A server person nobody named yet is shown
//! like an unnamed group of this computer (`Source::ServerPerson`, by Immich's id). Their
//! faces are cut from the server's pictures with the boxes Immich found, like this computer's.

use crate::app::{App, Source, TraySet};
use crate::i18n::tr;
use crate::immich::people::{Named, PictureFace, ServerPerson};
use crate::theme::t;
use eframe::egui::{self, RichText, Sense, Vec2};
use std::collections::{HashMap, HashSet};

/// The server's people as last read from the engine.
#[derive(Default)]
pub struct ServerPeople {
    pub list: Vec<ServerPerson>,
    pub hidden: Vec<ServerPerson>,
    /// Person id → their pictures.
    pictures: HashMap<String, HashSet<String>>,
    /// A face (picture key, place) → its box, for cutting it out.
    pub rects: HashMap<(String, u16), [f32; 4]>,
    /// Name fields of the People page being typed in, by person id.
    editing: HashMap<String, String>,
    /// What others share with the account (their pictures and albums).
    pub shared: crate::immich::Shared,
    /// The text the server read in its pictures, by key (found by the search box).
    pub texts: HashMap<String, String>,
    /// The faces of the picture open in the editor: its key, the `list_rev` they were read at.
    picture: Option<(String, u64, Vec<PictureFace>)>,
}

impl App {
    /// Read the server's people again (after a sync, a change of ours, showing the server).
    pub fn refresh_server_people(&mut self) {
        let list = self.lib.server_people(false);
        let hidden = self.lib.server_people(true);
        let sp = &mut self.server_people;
        sp.pictures = list.iter().chain(&hidden).map(|p| (p.id.clone(), p.pictures.iter().cloned().collect())).collect();
        sp.rects = list.iter().chain(&hidden).flat_map(|p| p.faces.iter()).map(|f| ((f.key.clone(), f.index), f.rect)).collect();
        sp.list = list;
        sp.hidden = hidden;
        sp.texts = self.lib.server_texts();
        sp.shared = self.lib.server_shared();
        if let Source::ServerPerson(id) = &self.source
            && !self.server_people.pictures.contains_key(id)
        {
            self.source = Source::People;
        }
        self.list_rev += 1;
    }

    /// The faces Immich found on a server picture (read again after each change).
    pub fn server_picture_faces(&mut self, key: &str) -> Vec<PictureFace> {
        let rev = self.list_rev;
        if let Some((k, r, list)) = &self.server_people.picture
            && k == key
            && *r == rev
        {
            return list.clone();
        }
        let list = self.lib.server_faces(key);
        for f in &list {
            self.server_people.rects.insert((f.face.key.clone(), f.face.index), f.face.rect);
        }
        self.server_people.picture = Some((key.to_string(), rev, list.clone()));
        list
    }

    /// Name one face of a server picture: sent to the server, and the picture's names here
    /// changed the same way at once.
    pub fn name_server_face(&mut self, key: &str, face: &str, name: &str) {
        match self.lib.name_server_face(key, face, name) {
            Ok(named) => {
                let m = self.store.meta.entry(key.to_string()).or_default();
                if let Some(r) = &named.removed {
                    m.people.retain(|p| crate::tags::key(p) != crate::tags::key(r));
                }
                if !m.people.iter().any(|p| crate::tags::key(p) == crate::tags::key(&named.name)) {
                    m.people.push(named.name.clone());
                }
                self.dirty = true;
                self.people_changed();
                self.refresh_server_people();
            }
            Err(e) => self.error(e),
        }
    }

    /// Someone else's album that the account may only look at: their name.
    pub fn album_view_only(&self, idx: usize) -> Option<String> {
        let a = self.store.albums.get(idx).filter(|a| a.server)?;
        self.server_people.shared.albums.get(&a.name).filter(|s| !s.can_edit).map(|s| s.owner.clone())
    }

    /// Someone else's album (any role): their name.
    pub fn album_shared_by(&self, idx: usize) -> Option<String> {
        let a = self.store.albums.get(idx).filter(|a| a.server)?;
        self.server_people.shared.albums.get(&a.name).map(|s| s.owner.clone())
    }

    /// Say that this album can't be changed here; true when so.
    pub fn refuse_view_only(&mut self, idx: usize) -> bool {
        let Some(owner) = self.album_view_only(idx) else { return false };
        let name = self.store.albums[idx].name.clone();
        self.toast(tr!("immich-album-view-only", name = name.as_str(), owner = owner.as_str()));
        true
    }

    pub fn server_person(&self, id: &str) -> Option<&ServerPerson> {
        self.server_people.list.iter().chain(&self.server_people.hidden).find(|p| p.id == id)
    }

    /// The picture has a face of this server person.
    pub fn in_server_person(&self, id: usize, person: &str) -> bool {
        self.photos.get(id).is_some_and(|p| self.server_people.pictures.get(person).is_some_and(|s| s.contains(&p.key)))
    }

    /// The face shown for the server person of this name (named ones only).
    pub fn server_cover_named(&self, name: &str) -> Option<(String, u16)> {
        let key = crate::tags::key(name);
        let p = self.server_people.list.iter().find(|p| !p.name.is_empty() && crate::tags::key(&p.name) == key)?;
        p.cover.as_ref().map(|f| (f.key.clone(), f.index))
    }

    /// The unnamed server people (most faces first).
    pub fn server_unnamed(&self) -> Vec<ServerPerson> {
        self.server_people.list.iter().filter(|p| p.name.is_empty()).cloned().collect()
    }

    /// Name a server person: sent to the server (another person's name makes them one), and
    /// put on their pictures here at once. Returns the name they have now.
    pub fn name_server_person(&mut self, person: &str, name: &str) -> Result<String, String> {
        let name = name.trim();
        if name.is_empty() {
            return Err(tr!("person-name-empty"));
        }
        let pictures: Vec<String> = self.server_person(person).map(|p| p.pictures.clone()).unwrap_or_default();
        let named = self.lib.name_server_person(person, name, &pictures)?;
        let name = match &named {
            Named::Named => name.to_string(),
            Named::Merged(into) => self.server_person(into).map(|p| p.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| name.to_string()),
        };
        for k in &pictures {
            let m = self.store.meta.entry(k.clone()).or_default();
            if !m.people.iter().any(|p| crate::tags::key(p) == crate::tags::key(&name)) {
                m.people.push(name.clone());
            }
        }
        if matches!(named, Named::Merged(_)) {
            self.toast(tr!("people-merged", name = name.as_str()));
        }
        if self.source == Source::ServerPerson(person.to_string()) {
            self.source = Source::Person(name.clone());
            self.pick_set(TraySet::Person(name.clone()));
        }
        self.dirty = true;
        self.people_changed();
        self.refresh_server_people();
        Ok(name)
    }

    /// Hide a server person (a stranger), or show them again.
    pub fn hide_server_person(&mut self, person: &str, hidden: bool) {
        match self.lib.hide_server_person(person, hidden) {
            Ok(()) => {
                if hidden && self.source == Source::ServerPerson(person.to_string()) {
                    self.source = Source::People;
                    self.tray_set = None;
                }
                self.refresh_server_people();
            }
            Err(e) => self.error(tr!("immich-failed", error = e)),
        }
    }

    /// The right-click menu of an unnamed server person's row.
    pub fn server_person_menu(&mut self, ui: &mut egui::Ui, id: &str) {
        if ui.button(tr!("person-edit")).clicked() {
            self.edit_server_person(id);
            ui.close();
        }
        if ui.button(tr!("faces-hide")).on_hover_text(tr!("immich-person-hide-hint")).clicked() {
            self.hide_server_person(id, true);
            ui.close();
        }
    }

    /// The Person dialog for an unnamed server person.
    pub fn edit_server_person(&mut self, id: &str) {
        self.dialog = Some(crate::app::Dialog::Person { name: String::new(), old: None, group: None, server: Some(id.to_string()), caption: String::new(), text: String::new(), error: String::new() });
    }

    /// One server person on the People page; gives the source to open when their pictures are
    /// asked for.
    pub(crate) fn server_person_block(&mut self, ui: &mut egui::Ui, p: &ServerPerson, hidden: bool, face: f32, cover_side: f32) -> Option<Source> {
        let mut open = None;
        let source = if p.name.is_empty() { Source::ServerPerson(p.id.clone()) } else { Source::Person(p.name.clone()) };
        ui.horizontal(|ui| {
            let (cover, resp) = ui.allocate_exact_size(Vec2::splat(cover_side), Sense::click());
            if let Some(c) = &p.cover {
                self.paint_face(ui, cover, &(c.key.clone(), c.index), 8.0);
            }
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                open = Some(source.clone());
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let current = p.name.clone();
                    let mut text = self.server_people.editing.get(&p.id).cloned().unwrap_or_else(|| current.clone());
                    let field = ui.add(egui::TextEdit::singleline(&mut text).hint_text(tr!("people-add-name")).desired_width(220.0));
                    let done = field.lost_focus() || (field.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)));
                    if field.has_focus() && !done {
                        self.server_people.editing.insert(p.id.clone(), text.clone());
                    } else {
                        self.server_people.editing.remove(&p.id);
                    }
                    if done && text.trim() != current && !text.trim().is_empty() {
                        let r = if current.is_empty() {
                            self.name_server_person(&p.id, &text).map(|_| ())
                        } else {
                            // a named person: renamed on all of their pictures, which the
                            // server takes as the person's new name
                            let (caption, description) = self.person_texts(&current);
                            self.save_person(Some(&current), None, None, &text, &caption, &description).map(|_| self.refresh_server_people())
                        };
                        if let Err(e) = r {
                            self.error(e);
                        }
                    }
                    ui.label(RichText::new(tr!("people-pictures", n = p.pictures.len())).color(t().text_weak));
                    ui.label(RichText::new(tr!("immich-person-from-server")).size(11.0).color(t().text_weak)).on_hover_text(tr!("immich-person-from-server-hint"));
                    if ui.button(tr!("people-show-pictures")).clicked() {
                        open = Some(source.clone());
                    }
                    let label = if hidden { tr!("faces-unhide") } else { tr!("faces-hide") };
                    if ui.button(label).on_hover_text(tr!("immich-person-hide-hint")).clicked() {
                        self.hide_server_person(&p.id, !hidden);
                    }
                });
            });
        });
        ui.add_space(6.0);
        // as many faces as one row holds, then how many more
        let room = ui.available_width();
        let fit = ((room + 4.0) / (face + 4.0)).floor().max(1.0) as usize;
        let shown = if p.faces.len() > fit { fit - 1 } else { p.faces.len() };
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let step = (p.faces.len() / shown.max(1)).max(1);
            for f in p.faces.iter().step_by(step).take(shown) {
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(face), Sense::click());
                self.paint_face(ui, r, &(f.key.clone(), f.index), 6.0);
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    open = Some(source.clone());
                }
            }
            if p.faces.len() > shown {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(face), Sense::hover());
                ui.painter().rect_filled(r, 6.0, t().surface_hover);
                ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, format!("+{}", p.faces.len() - shown), egui::FontId::proportional(15.0), t().text_weak);
            }
        });
        open
    }
}
