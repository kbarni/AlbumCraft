//! An Immich server in the window: the sign-in dialog, showing the server's pictures beside
//! this computer's folders (the sidebar's section is in `shell.rs`), the connection's status
//! line, and the server's notes arriving (`Done::ServerChanged`). The library side is
//! `immich_library.rs`.

use crate::app::*;
use crate::i18n::tr;
use crate::immich::{self, api, Account, Changes};
use crate::library::Album;
use crate::theme::t;
use eframe::egui::{self, RichText};
use std::sync::mpsc::Receiver;

/// The sign-in dialog's fields, and the sign-in running in the background.
pub struct ImmichForm {
    pub address: String,
    pub email: String,
    pub password: String,
    pub busy: Option<Receiver<Result<(Account, api::Auth), String>>>,
    pub error: String,
}

/// What to tell the user about a failed sign-in.
fn explain(e: &api::Error) -> String {
    match e {
        api::Error::Address(why) => tr!("immich-bad-address", why = why.as_str()),
        api::Error::Network(why) => tr!("immich-unreachable", error = why.as_str()),
        api::Error::Unauthorized => tr!("immich-wrong-login"),
        api::Error::NoPasswordLogin => tr!("immich-no-password"),
        api::Error::Unsupported(v) => tr!("immich-too-old", version = v.to_string()),
        other => tr!("immich-failed", error = other.to_string()),
    }
}

impl App {
    /// The window shows an Immich server's pictures.
    pub fn showing_server(&self) -> bool {
        self.lib.remote_status().is_some()
    }

    pub fn open_immich_dialog(&mut self) {
        let a = self.store.immich.clone().unwrap_or_default();
        self.dialog = Some(Dialog::Immich(Box::new(ImmichForm {
            address: a.address,
            email: a.user_email,
            password: String::new(),
            busy: None,
            error: String::new(),
        })));
    }

    pub(crate) fn immich_dialog(&mut self, ctx: &egui::Context, mut f: Box<ImmichForm>) {
        let mut close = false;
        // the sign-in's answer
        if let Some(rx) = &f.busy {
            match rx.try_recv() {
                Ok(Ok((account, auth))) => {
                    f.busy = None;
                    match immich::save_secret(&account, &auth) {
                        Ok(()) => {
                            self.store.immich = Some(account);
                            self.dirty = true;
                            close = true;
                            // signed in again (or to another server): the engine starts anew
                            if self.showing_server() {
                                self.show_immich(false);
                            }
                            self.show_immich(true);
                        }
                        Err(e) => f.error = tr!("immich-failed", error = e),
                    }
                }
                Ok(Err(e)) => {
                    f.busy = None;
                    f.error = e;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(100)),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    f.busy = None;
                    f.error = tr!("immich-failed", error = "stopped");
                }
            }
        }
        let enter = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        let busy = f.busy.is_some();
        #[allow(deprecated)]
        let modal = egui::Modal::new(egui::Id::new("immich-sign-in")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading(tr!("immich-title"));
            ui.add_space(4.0);
            ui.label(RichText::new(tr!("immich-intro")).size(12.5).color(t().text_weak));
            ui.add_space(8.0);
            ui.add_enabled_ui(!busy, |ui| {
                ui.label(tr!("immich-address"));
                ui.add(egui::TextEdit::singleline(&mut f.address).hint_text("https://photos.example.com").desired_width(f32::INFINITY));
                ui.add_space(4.0);
                // a password only: Immich's sync stream refuses API keys
                ui.label(tr!("immich-email"));
                ui.add(egui::TextEdit::singleline(&mut f.email).desired_width(f32::INFINITY));
                ui.label(tr!("immich-password"));
                ui.add(egui::TextEdit::singleline(&mut f.password).password(true).desired_width(f32::INFINITY));
            });
            if !f.error.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(f.error.as_str()).color(t().bad));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let ready = !f.address.trim().is_empty() && !f.email.trim().is_empty() && !f.password.is_empty();
                if ui.add_enabled(ready && !busy, egui::Button::new(tr!("immich-sign-in"))).clicked() || (enter && ready && !busy) {
                    f.error.clear();
                    let (tx, rx) = std::sync::mpsc::channel();
                    let (address, email) = (f.address.clone(), f.email.clone());
                    // the password leaves the form here and is dropped after the one call
                    let password = std::mem::take(&mut f.password);
                    let wake = ui.ctx().clone();
                    std::thread::spawn(move || {
                        let r = std::panic::catch_unwind(|| immich::sign_in(&address, &email, &password));
                        let r = match r {
                            Ok(r) => r.map_err(|e| explain(&e)),
                            Err(_) => Err(tr!("immich-failed", error = "unexpected")),
                        };
                        let _ = tx.send(r);
                        wake.request_repaint();
                    });
                    f.busy = Some(rx);
                }
                if busy {
                    ui.spinner();
                    ui.label(tr!("immich-signing-in"));
                }
                if ui.button(tr!("button-cancel")).clicked() {
                    close = true;
                }
            });
        });
        if self.dialog.is_none() && !close && !modal.should_close() {
            self.dialog = Some(Dialog::Immich(f));
        }
    }

    /// Show the server's pictures beside this computer's (true), or no longer (false). No
    /// restart and no new scan of this computer's folders: only the server's part of the
    /// notes and of the list changes.
    pub fn show_immich(&mut self, on: bool) {
        if on == self.showing_server() {
            return;
        }
        let account = if on { self.store.immich.clone() } else { None };
        if on && account.is_none() {
            self.open_immich_dialog();
            return;
        }
        // a server picture, album or month open in a view would point at nothing
        if !on {
            self.leave_server_views();
        }
        match self.lib.show_server(&mut self.store, account) {
            Ok(()) => {
                self.store.use_immich = on;
                self.dirty = true;
                self.server_scanned = false;
                self.set_library(self.found_of(false), self.using_samples);
                if on {
                    // the mirror's list at once, then the sync's
                    self.lib.cached(self.store.roots.iter().filter(|r| crate::remote::is_remote(r)).cloned().collect(), vec![]);
                    self.lib.sync_server();
                    // a library of sample pictures only: the server's take their place
                    if self.using_samples {
                        self.set_library(vec![], false);
                    }
                } else if self.photos.is_empty() && self.store.roots.is_empty() {
                    self.rescan();
                }
            }
            Err(e) => self.error(tr!("immich-failed", error = e)),
        }
        self.refresh_server_people();
    }

    /// The window starts (or opened another library): the server signed in to is shown beside
    /// this computer's folders.
    pub fn open_server_at_start(&mut self) {
        if self.store.use_immich
            && let Some(account) = self.store.immich.clone()
        {
            self.server_scanned = false;
            if let Err(e) = self.lib.show_server(&mut self.store, Some(account)) {
                self.store.use_immich = false;
                self.error(tr!("immich-failed", error = e));
            }
            self.refresh_server_people();
        }
    }

    /// Close what shows the server's pictures (before they leave the window).
    fn leave_server_views(&mut self) {
        let remote = |k: &str| crate::remote::is_remote(k);
        self.view = View::Library;
        if let Source::Album(i) = self.source
            && self.store.albums.get(i).is_some_and(|a| a.server)
        {
            self.source = Source::Library;
        }
        let server_ids: Vec<usize> = self.selection.iter().copied().filter(|&id| self.photos.get(id).is_some_and(|p| remote(&p.key))).collect();
        for id in server_ids {
            self.selection.remove(&id);
        }
        if matches!(self.source, Source::ServerPerson(_)) {
            self.source = Source::Library;
        }
        self.tray_set = None;
        self.list_pick = None;
    }

    /// Forget the server's sign-in (the pictures' notes kept on this computer stay).
    pub fn sign_out_immich(&mut self) {
        self.show_immich(false);
        if let Some(a) = self.store.immich.take() {
            std::thread::spawn(move || immich::sign_out(&a));
        }
        self.store.use_immich = false;
        self.dirty = true;
    }

    /// The server's notes changed: put the changed fields into the window's notes.
    pub fn on_server_notes(&mut self, ch: Changes) {
        if !self.showing_server() {
            return;
        }
        let mut from_immich = 0;
        for (key, c) in &ch.notes {
            c.apply(self.store.meta.entry(key.clone()).or_default());
            // new edits: the tile is drawn again from the unedited thumbnail
            if c.edits.is_some()
                && let Some(&id) = self.key_index.get(key)
            {
                self.refresh_thumb(id);
                from_immich += usize::from(c.edits_from_immich);
            }
        }
        if from_immich > 0 {
            self.toast(tr!("immich-edits-taken", n = from_immich));
        }
        // the server's albums only: this computer's may have the same names
        let server_album = |albums: &[Album], name: &str| albums.iter().position(|a| a.server && a.name == name);
        for name in &ch.removed_albums {
            if let Some(i) = server_album(&self.store.albums, name) {
                self.store.albums.remove(i);
                // the albums after it moved up one place
                self.source = match self.source {
                    Source::Album(s) if s == i => Source::Library,
                    Source::Album(s) if s > i => Source::Album(s - 1),
                    ref other => other.clone(),
                };
            }
        }
        for c in ch.albums {
            let at = c.was.as_ref().and_then(|w| server_album(&self.store.albums, w)).or_else(|| server_album(&self.store.albums, &c.album.name));
            match at {
                Some(i) => self.store.albums[i] = c.album,
                None => self.store.albums.push(c.album),
            }
        }
        if let Source::Album(i) = self.source
            && i >= self.store.albums.len()
        {
            self.source = Source::Library;
        }
        for (child, parent) in ch.tag_parents {
            self.store.tag_parents.entry(child).or_insert(parent);
        }
        self.dirty = true;
        self.list_rev += 1;
    }

    /// The connection's state, in the status bar while the server is shown.
    pub fn immich_status(&mut self, ui: &mut egui::Ui) {
        let Some(s) = self.lib.remote_status() else { return };
        ui.separator();
        if s.syncing {
            ui.spinner();
            ui.label(RichText::new(tr!("immich-syncing")).size(12.0));
        } else if s.signed_out {
            ui.label(RichText::new(tr!("immich-signed-out")).size(12.0).color(t().bad));
            if ui.small_button(tr!("immich-sign-in")).clicked() {
                self.open_immich_dialog();
            }
        } else if let Some(e) = &s.error {
            ui.label(RichText::new(tr!("immich-offline")).size(12.0).color(t().bad)).on_hover_text(e.as_str());
        } else if s.online && s.waiting == 0 {
            ui.label(RichText::new(tr!("immich-up-to-date")).size(12.0).weak());
        }
        if s.waiting > 0 {
            ui.label(RichText::new(tr!("immich-waiting", n = s.waiting)).size(12.0).weak()).on_hover_text(tr!("immich-waiting-hint"));
        }
        if let Some((done, total)) = s.tags {
            ui.label(RichText::new(tr!("immich-reading-tags", done = done, total = total)).size(12.0).weak());
        }
    }
}
