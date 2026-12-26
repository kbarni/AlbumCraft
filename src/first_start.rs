//! The first start (`Dialog::FirstStart`): when there is no library yet, AlbumCraft asks which
//! folders to show and where to keep the notes before it reads or writes anything. The choices
//! stay in the dialog until Start; closing the window before leaves nothing behind, and the
//! question comes again at the next start.

use crate::app::*;
use crate::i18n::tr;
use crate::icons;
use crate::library::{LIBRARY_FILE, Relocated, Store};
use crate::settings_view::{group, note};
use crate::theme::t;
use eframe::egui::{self, RichText};
use std::path::PathBuf;

#[derive(Default)]
pub struct FirstStart {
    /// The library folders chosen so far.
    pub roots: Vec<String>,
    /// Where to keep the library file (None: the app's data folder).
    pub folder: Option<PathBuf>,
    /// A library is there already: it is opened, with its own folders, instead of a new one.
    pub there: bool,
}

impl FirstStart {
    /// Add a folder, with `Store::add_root`'s checks.
    fn add_root(&mut self, path: &str) -> Result<(), String> {
        let mut s = Store { roots: std::mem::take(&mut self.roots), ..Default::default() };
        let added = s.add_root(path);
        self.roots = s.roots;
        added
    }

    /// The library file, as it will be called there.
    fn file(&self) -> Option<PathBuf> {
        match &self.folder {
            Some(f) => Some(f.join(LIBRARY_FILE)),
            None => crate::library::default_store_path(),
        }
    }
}

impl App {
    /// Ask how to start. The system's Pictures folder is proposed, not read.
    pub(crate) fn open_first_start(&mut self) {
        let folder = crate::library::library_folder();
        self.dialog = Some(Dialog::FirstStart(FirstStart {
            roots: self.lib.suggested_folder().into_iter().collect(),
            there: self.lib.library_in(folder.as_deref()),
            folder,
        }));
    }

    pub(crate) fn first_start_dialog(&mut self, ctx: &egui::Context, mut st: FirstStart) {
        let mut start = false;
        let screen = ctx.content_rect().size();
        #[allow(deprecated)]
        let id = egui::Id::new("first-start");
        // Esc or a click beside it does nothing: there is no library to go back to
        egui::Modal::new(id).show(ctx, |ui| {
            ui.set_width((screen.x - 80.0).clamp(420.0, 600.0));
            ui.heading(tr!("first-start-title"));
            note(ui, &tr!("first-start-intro"));
            // a library that is there already has its own folders
            ui.add_enabled_ui(!st.there, |ui| {
                group(ui, &tr!("folders-title"));
                note(ui, &tr!("settings-folders-intro"));
                ui.add_space(4.0);
                if st.roots.is_empty() {
                    ui.weak(tr!("settings-folders-none"));
                }
                let mut remove = None;
                egui::ScrollArea::vertical().max_height((screen.y - 460.0).clamp(60.0, 200.0)).show(ui, |ui| {
                    for (i, r) in st.roots.iter().enumerate() {
                        ui.horizontal(|ui| {
                            if ui.add(egui::Button::new(icons::CLOSE).frame(false)).on_hover_text(tr!("button-remove")).clicked() {
                                remove = Some(i);
                            }
                            ui.add(egui::Label::new(format!("{} {r}", icons::FOLDER)).truncate());
                        });
                    }
                });
                if let Some(i) = remove {
                    st.roots.remove(i);
                }
                ui.add_space(4.0);
                if ui.add(egui::Button::new(crate::color_icons::atoms(ui.ctx(), format!("{} {}", icons::ADD, tr!("add-folder")), 13.5))).clicked() {
                    self.add_library_folder();
                }
            });
            ui.add_space(6.0);
            group(ui, &tr!("settings-notes"));
            note(ui, &tr!("settings-notes-note"));
            if let Some(file) = st.file() {
                ui.add(egui::Label::new(RichText::new(file.to_string_lossy()).monospace().size(12.0)).truncate());
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let change = egui::Button::new(crate::color_icons::atoms(ui.ctx(), format!("{} {}", icons::FOLDER, tr!("settings-library-change")), 13.5));
                if ui.add(change).on_hover_text(tr!("settings-library-change-hint")).clicked() {
                    self.choose_library_location();
                }
                if st.folder.is_some() && ui.button(tr!("settings-library-default")).on_hover_text(tr!("settings-library-default-hint")).clicked() {
                    st.folder = None;
                    st.there = self.lib.library_in(None);
                }
            });
            if st.there {
                ui.add_space(4.0);
                ui.label(format!("{}  {}", icons::INFO, tr!("first-start-library-there")));
            }
            ui.add_space(8.0);
            ui.separator();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let text = if st.there { tr!("library-there-open") } else { tr!("first-start-start") };
                start = ui.add(egui::Button::new(RichText::new(text).color(egui::Color32::WHITE).strong()).fill(t().accent)).clicked();
            });
        });
        if start {
            self.finish_first_start(ctx, st);
        } else {
            self.dialog = Some(Dialog::FirstStart(st));
        }
    }

    /// Start with these choices; when the library can't be kept or opened there, say so and
    /// keep asking.
    fn finish_first_start(&mut self, ctx: &egui::Context, mut st: FirstStart) {
        let started = if st.there {
            self.open_library_in(ctx, st.folder.clone())
        } else {
            // beside what an agent may have added meanwhile
            let before = self.store.roots.clone();
            for r in &st.roots {
                let _ = self.store.add_root(r);
            }
            let placed = if st.folder == crate::library::library_folder() {
                Ok(true)
            } else {
                match self.lib.relocate(&mut self.store, st.folder.clone()) {
                    Ok(Relocated::Moved(_)) => Ok(true),
                    // one appeared since the folder was chosen: offer to open it
                    Ok(Relocated::Exists(_)) => Ok(false),
                    Err(e) => Err(e),
                }
            };
            if let Err(e) = &placed {
                self.error(tr!("settings-library-move-failed", error = e.as_str()));
            }
            let started = placed == Ok(true);
            if started {
                self.dirty = true;
                self.rescan();
            } else {
                self.store.roots = before;
            }
            started
        };
        if !started {
            st.there = self.lib.library_in(st.folder.as_deref());
            self.dialog = Some(Dialog::FirstStart(st));
        } else if self.store.online_maps.is_none() {
            self.dialog = Some(Dialog::OnlineMaps);
        }
    }

    /// A library folder picked while the dialog is open: added to the dialog only.
    pub(crate) fn add_folder_to_first_start(&mut self, dir: &str) -> bool {
        let Some(Dialog::FirstStart(st)) = &mut self.dialog else { return false };
        if let Err(e) = st.add_root(dir) {
            self.toast(e);
        }
        true
    }

    /// The folder for the notes, picked while the dialog is open: kept in the dialog only.
    pub(crate) fn first_start_location(&mut self, folder: &std::path::Path) -> bool {
        let there = self.lib.library_in(Some(folder));
        let Some(Dialog::FirstStart(st)) = &mut self.dialog else { return false };
        st.folder = Some(folder.to_path_buf());
        st.there = there;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asking(roots: &[&str]) -> App {
        let context = eframe::CreationContext::_new_kittest(egui::Context::default());
        let mut app = App::new(&context, Some(PathBuf::from("unused.png")));
        app.dirty = false;
        app.dialog = Some(Dialog::FirstStart(FirstStart {
            roots: roots.iter().map(|s| s.to_string()).collect(),
            folder: crate::library::library_folder(),
            there: false,
        }));
        app
    }

    fn state(app: &App) -> &FirstStart {
        let Some(Dialog::FirstStart(st)) = &app.dialog else { panic!("the first-start dialog closed") };
        st
    }

    #[test]
    fn choices_stay_in_the_dialog_until_start() {
        let mut app = asking(&["/p/a"]);
        assert!(app.add_folder_to_first_start("/q"));
        // a folder around another takes its place, one inside another is refused
        assert!(app.add_folder_to_first_start("/p"));
        assert!(app.add_folder_to_first_start("/q/sub"));
        assert_eq!(state(&app).roots, ["/q", "/p"]);
        assert!(app.store.roots.is_empty());
        assert!(!app.dirty && !app.scanning);

        let Some(Dialog::FirstStart(st)) = app.dialog.take() else { panic!() };
        app.finish_first_start(&egui::Context::default(), st);
        assert_eq!(app.store.roots, ["/q", "/p"]);
        assert!(app.dirty && app.scanning);
        assert!(matches!(app.dialog, Some(Dialog::OnlineMaps)));
        // from now on a picked folder is the library's business
        assert!(!app.add_folder_to_first_start("/r"));
    }

    #[test]
    fn a_library_in_the_chosen_folder_is_noticed_and_left_alone() {
        let dir = std::env::temp_dir().join(format!("albumcraft-first-start-{}", std::process::id()));
        let (empty, used) = (dir.join("empty"), dir.join("used"));
        std::fs::create_dir_all(&empty).unwrap();
        std::fs::create_dir_all(&used).unwrap();
        std::fs::write(used.join(LIBRARY_FILE), b"{}").unwrap();
        let mut app = asking(&[]);
        assert!(app.first_start_location(&used));
        assert!(state(&app).there);
        assert!(app.first_start_location(&empty));
        assert!(!state(&app).there);
        assert_eq!(state(&app).file(), Some(empty.join(LIBRARY_FILE)));
        // nothing was written by choosing
        assert_eq!(std::fs::read_dir(&empty).unwrap().count(), 0);
        assert_eq!(std::fs::read(used.join(LIBRARY_FILE)).unwrap(), b"{}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
