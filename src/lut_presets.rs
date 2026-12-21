//! LUTs in the editor's Presets tab: Apply LUT… (a `.cube` file or a Hald CLUT picture put on
//! this picture only) and New preset from LUT… (kept under My presets, `Store.lut_presets`, for
//! any picture). Files are picked with `FileJob::Lut` and brought in off the window's thread
//! (`Library::import_lut` → `Done::LutImported`); the tables of My presets are read into memory
//! the same way (`Library::load_luts`) before their tiles are drawn. A LUT is a preset look
//! (`Look::Lut`): choosing one replaces the picture's look, and the intensity slider is shared.

use crate::app::*;
use crate::i18n::tr;
use crate::library::LutPreset;
use crate::looks::Look;
use eframe::egui;
use std::collections::HashSet;

/// The window's LUT state.
#[derive(Default)]
pub struct LutUi {
    /// LUTs asked to be read into memory (not asked again).
    pub asked: HashSet<String>,
    /// The name being typed for a preset (its LUT id, the text), from its tile's menu.
    pub renaming: Option<(String, String)>,
}

/// The file picker for LUTs.
fn lut_dialog(title: String) -> craft_dialogs::FileDialog {
    craft_dialogs::FileDialog::open().title(title).filter(tr!("lut-filter"), &["cube", "CUBE", "png", "PNG"])
}

impl App {
    /// Apply LUT…: pick a file and put it on the picture open in the editor.
    pub fn ask_apply_lut(&mut self) {
        let key = self.photos.get(self.edit.id).map(|p| p.key.clone());
        if key.is_some() {
            self.ask_file(lut_dialog(tr!("lut-apply-title")), crate::file_dialogs::FileJob::Lut { apply_to: key });
        }
    }

    /// New preset from LUT…: pick a file and keep it under My presets.
    pub fn ask_lut_preset(&mut self) {
        self.ask_file(lut_dialog(tr!("lut-new-title")), crate::file_dialogs::FileJob::Lut { apply_to: None });
    }

    /// The answer of `Library::import_lut`.
    pub fn on_lut_imported(&mut self, apply_to: Option<String>, result: Result<crate::luts::Imported, String>) {
        let got = match result {
            Ok(g) => g,
            Err(e) => return self.error(e),
        };
        self.look_previews = None;
        match apply_to {
            Some(key) => {
                let Some(&id) = self.key_index.get(&key) else { return };
                let look = Look::Lut { id: got.id, name: got.name };
                self.change_edits(id, "", |e| crate::steps::set_look(e, Some((look, 1.0))));
            }
            None => {
                let name = got.name.clone();
                crate::commands::add_lut_preset(&mut self.store, &got.id, &got.name);
                self.dirty = true;
                self.toast(tr!("lut-preset-added", name = name));
            }
        }
    }

    /// Ask for the tables of My presets not looked for yet.
    pub fn load_lut_presets(&mut self) {
        let ids: Vec<String> = self.store.lut_presets.iter().filter(|p| crate::luts::known(&p.id).is_none() && !self.luts.asked.contains(&p.id)).map(|p| p.id.clone()).collect();
        if !ids.is_empty() {
            self.luts.asked.extend(ids.iter().cloned());
            self.lib.load_luts(ids);
        }
    }

    /// Take a preset out of My presets, with Undo (pictures that use it keep it).
    fn remove_lut_preset(&mut self, id: &str) {
        let Some(at) = self.store.lut_presets.iter().position(|p| p.id == id) else { return };
        let preset = self.store.lut_presets.remove(at);
        self.dirty = true;
        self.look_previews = None;
        self.undoable(tr!("lut-preset-removed", name = preset.name.clone()), Undo::LutPreset { at, preset });
    }

    /// Undo of `remove_lut_preset`.
    pub fn restore_lut_preset(&mut self, at: usize, preset: LutPreset) {
        if !self.store.lut_presets.iter().any(|p| p.id == preset.id) {
            let at = at.min(self.store.lut_presets.len());
            self.store.lut_presets.insert(at, preset);
            self.dirty = true;
            self.look_previews = None;
        }
    }

    /// The menu of a My presets tile: its name to change, and Remove.
    pub fn lut_preset_menu(&mut self, ui: &mut egui::Ui, preset: &LutPreset) {
        if !matches!(&self.luts.renaming, Some((id, _)) if *id == preset.id) {
            self.luts.renaming = Some((preset.id.clone(), preset.name.clone()));
        }
        ui.label(tr!("lut-preset-name"));
        let mut done = false;
        if let Some((_, text)) = self.luts.renaming.as_mut() {
            let r = ui.add(egui::TextEdit::singleline(text).desired_width(180.0));
            done = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        }
        if ui.button(tr!("lut-preset-rename")).clicked() || done {
            if let Some((id, text)) = self.luts.renaming.take() {
                let name = crate::commands::lut_name(&text);
                if !name.is_empty() {
                    crate::commands::rename_lut_preset(&mut self.store, &id, &name);
                    self.dirty = true;
                    self.look_previews = None;
                }
            }
            ui.close();
        }
        ui.separator();
        if ui.button(tr!("lut-preset-remove")).clicked() {
            self.luts.renaming = None;
            self.remove_lut_preset(&preset.id);
            ui.close();
        }
    }
}
