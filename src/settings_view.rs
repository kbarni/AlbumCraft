//! The Settings dialog (`Dialog::Settings`): the sections in a list on the left, the chosen one
//! on the right. Changes apply and are saved at once; Esc or Close shuts it. Settings that also
//! have a place elsewhere (theme button, slideshow bar, Export dialog) change the same saved value.

use crate::app::*;
use crate::i18n::{self, tr};
use crate::icons;
use crate::library::{BarStyle, Cache, MonitorProfile, ScrollMode, fmt_bytes};
use crate::theme::{Mode, t};
use eframe::egui::{self, RichText};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SettingsSection {
    #[default]
    Interface,
    Folders,
    Editing,
    Slideshow,
    Export,
    Maps,
    Storage,
    Ai,
}

impl SettingsSection {
    pub const ALL: [SettingsSection; 8] = [
        SettingsSection::Interface,
        SettingsSection::Folders,
        SettingsSection::Editing,
        SettingsSection::Slideshow,
        SettingsSection::Export,
        SettingsSection::Maps,
        SettingsSection::Storage,
        SettingsSection::Ai,
    ];

    fn label(self) -> String {
        match self {
            SettingsSection::Interface => tr!("settings-section-interface"),
            SettingsSection::Folders => tr!("settings-section-folders"),
            SettingsSection::Editing => tr!("settings-section-editing"),
            SettingsSection::Slideshow => tr!("settings-section-slideshow"),
            SettingsSection::Export => tr!("settings-section-export"),
            SettingsSection::Maps => tr!("settings-section-maps"),
            SettingsSection::Storage => tr!("settings-section-storage"),
            SettingsSection::Ai => tr!("settings-section-ai"),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            SettingsSection::Interface => icons::DESKTOP,
            SettingsSection::Folders => icons::FOLDER,
            SettingsSection::Editing => icons::EDIT,
            SettingsSection::Slideshow => icons::PLAY,
            SettingsSection::Export => icons::EXPORT,
            SettingsSection::Maps => icons::MAP,
            SettingsSection::Storage => icons::DRIVE,
            SettingsSection::Ai => icons::AUTO_FIX,
        }
    }
}

/// A section's sub-heading.
pub(crate) fn group(ui: &mut egui::Ui, text: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(text).strong());
    ui.add_space(2.0);
}

pub(crate) fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).weak());
}

impl App {
    /// Open the Settings dialog (at `section`), and ask how big the caches are.
    pub fn open_settings(&mut self, section: SettingsSection) {
        self.cache_sizes = None;
        self.lib.cache_sizes();
        self.dialog = Some(Dialog::Settings { section });
    }

    pub(crate) fn settings_dialog(&mut self, ctx: &egui::Context, mut section: SettingsSection) {
        let mut close = false;
        let screen = ctx.content_rect().size();
        let size = egui::vec2((screen.x - 80.0).clamp(420.0, 820.0), (screen.y - 140.0).clamp(260.0, 520.0));
        #[allow(deprecated)]
        let modal = egui::Modal::new(egui::Id::new("settings")).show(ctx, |ui| {
            ui.set_width(size.x);
            ui.heading(tr!("settings-title"));
            ui.add_space(6.0);
            // a fixed size: inside a modal, separators and scroll areas would grow without end
            ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.set_min_size(size);
                ui.vertical(|ui| {
                    ui.set_width(160.0);
                    for s in SettingsSection::ALL {
                        let text = crate::color_icons::atoms(ui.ctx(), format!("{}  {}", s.icon(), s.label()), 14.0);
                        let b = egui::Button::new(text).selected(section == s).frame_when_inactive(false).min_size(egui::vec2(160.0, 30.0));
                        if ui.add(b).clicked() {
                            section = s;
                        }
                    }
                });
                ui.separator();
                let body = egui::vec2(size.x - 180.0, size.y);
                ui.allocate_ui_with_layout(body, egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(body);
                    egui::ScrollArea::vertical().id_salt(("settings", section as u8)).max_height(size.y).auto_shrink([false, true]).show(ui, |ui| {
                        ui.set_max_width(body.x - 16.0);
                        ui.heading(section.label());
                        match section {
                            SettingsSection::Interface => self.settings_interface(ui),
                            SettingsSection::Folders => self.settings_folders(ui),
                            SettingsSection::Editing => self.settings_editing(ui),
                            SettingsSection::Slideshow => self.settings_slideshow(ui),
                            SettingsSection::Export => self.settings_export(ui),
                            SettingsSection::Maps => self.settings_maps(ui),
                            SettingsSection::Storage => self.settings_storage(ui),
                            SettingsSection::Ai => self.settings_ai(ui),
                        }
                    });
                });
            });
            ui.separator();
            ui.horizontal(|ui| {
                note(ui, &tr!("settings-saved-note"));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tr!("button-close")).clicked() {
                        close = true;
                    }
                });
            });
        });
        // the folder list may have opened another dialog (none does today); keep it if so
        if self.dialog.is_none() && !close && !modal.should_close() {
            self.dialog = Some(Dialog::Settings { section });
        }
    }

    fn settings_interface(&mut self, ui: &mut egui::Ui) {
        group(ui, &tr!("settings-language"));
        let languages = i18n::available();
        let name_of = |code: &str| languages.iter().find(|l| l.0 == code).map(|l| l.1.clone());
        let system = tr!("settings-language-system", language = i18n::system_language().and_then(|c| name_of(&c)).unwrap_or_else(|| name_of("en").unwrap_or_default()));
        let shown = name_of(&self.store.language).unwrap_or_else(|| system.clone());
        let mut chosen = self.store.language.clone();
        egui::ComboBox::from_id_salt("language").selected_text(shown).show_ui(ui, |ui| {
            ui.selectable_value(&mut chosen, String::new(), system);
            for (code, name) in &languages {
                ui.selectable_value(&mut chosen, code.clone(), name);
            }
        });
        if chosen != self.store.language {
            i18n::set_language(&chosen);
            crate::theme::set_fonts(ui.ctx());
            self.store.language = chosen;
            self.dirty = true;
        }
        note(ui, &tr!("settings-language-note"));

        group(ui, &tr!("settings-theme"));
        let mut mode = Mode::from_name(&self.store.theme);
        let before = mode;
        for m in [Mode::System, Mode::Light, Mode::Dark] {
            ui.radio_value(&mut mode, m, m.label());
        }
        if mode != before {
            self.store.theme = mode.name().into();
            self.dirty = true;
        }

        group(ui, &tr!("settings-style"));
        let mut style = crate::theme::Style::from_name(&self.store.style);
        let before = style;
        for s in [crate::theme::Style::Calm, crate::theme::Style::Bright] {
            ui.radio_value(&mut style, s, s.label());
        }
        if style != before {
            self.store.style = style.name().into();
            self.dirty = true;
        }
        note(ui, &tr!("settings-style-note"));

        self.settings_monitor(ui);

        group(ui, &tr!("settings-bar"));
        let b = &mut self.store.bar_style;
        let mut changed = ui.radio_value(b, BarStyle::Compact, tr!("settings-bar-compact")).changed();
        changed |= ui.radio_value(b, BarStyle::Tray, tr!("settings-bar-tray")).changed();
        note(ui, &tr!("settings-bar-note"));

        group(ui, &tr!("settings-scroll"));
        let m = &mut self.store.scroll_mode;
        changed |= ui.radio_value(m, ScrollMode::Position, tr!("settings-scroll-position")).changed();
        changed |= ui.radio_value(m, ScrollMode::Speed, tr!("settings-scroll-speed")).changed();
        note(ui, &tr!("settings-scroll-note"));

        group(ui, &tr!("settings-thumb-size"));
        changed |= ui.add(egui::Slider::new(&mut self.store.thumb_size, 64.0..=256.0).show_value(false)).changed();

        group(ui, &tr!("settings-updates"));
        changed |= ui.checkbox(&mut self.store.check_updates, tr!("settings-updates-at-start")).changed();
        note(ui, &tr!("settings-updates-note", version = env!("CARGO_PKG_VERSION")));
        if ui.button(tr!("settings-updates-check-now")).clicked() {
            self.check_for_updates();
        }
        if changed {
            self.dirty = true;
        }
    }

    /// Settings › Interface › Monitor colour profile (monitor.rs).
    fn settings_monitor(&mut self, ui: &mut egui::Ui) {
        group(ui, &tr!("settings-monitor"));
        let current = self.store.monitor_profile.clone();
        let mut choice = current.clone();
        ui.radio_value(&mut choice, MonitorProfile::System, tr!("settings-monitor-system"));
        ui.radio_value(&mut choice, MonitorProfile::Off, tr!("settings-monitor-off"));
        let mut pick = false;
        ui.horizontal(|ui| {
            let file = matches!(current, MonitorProfile::File(_));
            // the file is set once one is picked
            if ui.radio(file, tr!("settings-monitor-file")).clicked() && !file {
                pick = true;
            }
            pick |= ui.button(tr!("settings-monitor-choose")).clicked();
        });
        if let MonitorProfile::File(path) = &current {
            ui.add(egui::Label::new(RichText::new(path).size(12.0).weak()).truncate());
        }
        if pick {
            let dialog = craft_dialogs::FileDialog::open().title(tr!("settings-monitor-pick-title")).filter(tr!("settings-monitor-filter"), &["icc", "icm", "ICC", "ICM"]);
            self.ask_file(dialog, crate::file_dialogs::FileJob::MonitorProfile);
        }
        if choice != current {
            self.set_monitor_profile(choice);
        }

        // what the setting gives
        let state = &self.monitor;
        let text = match &state.status {
            _ if state.reading() => tr!("settings-monitor-reading"),
            None => String::new(),
            Some(s) => {
                use crate::cms::DisplayStatus as D;
                match (&s.display, &s.problem) {
                    (D::Converted(name), _) => tr!("settings-monitor-converted", name = name),
                    (D::SameAsSrgb(name), _) => tr!("settings-monitor-same", name = name),
                    (D::Unusable(why), _) => tr!("settings-monitor-unusable", why = why),
                    (D::Srgb, Some(why)) => tr!("settings-monitor-problem", why = why),
                    (D::Srgb, None) if current == MonitorProfile::System && !crate::monitor::system_applies() => tr!("settings-monitor-macos"),
                    (D::Srgb, None) if current == MonitorProfile::System => tr!("settings-monitor-none"),
                    (D::Srgb, None) => String::new(),
                }
            }
        };
        let from = state.status.as_ref().and_then(|s| s.from.clone()).filter(|_| !state.reading() && current == MonitorProfile::System);
        if !text.is_empty() {
            ui.add(egui::Label::new(text).wrap());
        }
        if let Some(from) = from {
            ui.add(egui::Label::new(RichText::new(tr!("settings-monitor-from", from = from)).size(12.0).weak()).truncate());
        }
        if current == MonitorProfile::System && ui.add_enabled(!self.monitor.reading(), egui::Button::new(tr!("settings-monitor-again"))).on_hover_text(tr!("settings-monitor-again-hint")).clicked() {
            self.apply_monitor_profile();
        }
        note(ui, &tr!("settings-monitor-note"));
    }

    /// Show pictures through another monitor profile setting, saved.
    pub fn set_monitor_profile(&mut self, setting: MonitorProfile) {
        self.store.monitor_profile = setting;
        self.dirty = true;
        self.apply_monitor_profile();
    }

    fn settings_folders(&mut self, ui: &mut egui::Ui) {
        note(ui, &tr!("settings-folders-intro"));
        ui.add_space(6.0);
        let roots: Vec<String> = self.store.roots.iter().filter(|r| !crate::remote::is_remote(r)).cloned().collect();
        if roots.is_empty() {
            ui.weak(tr!("settings-folders-none"));
        }
        egui::Grid::new("settings_roots").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
            for r in &roots {
                ui.label(format!("{} {r}", icons::FOLDER));
                let n: usize = self.folders.iter().filter(|f| under(&f.path, r)).map(|f| f.photos.len()).sum();
                ui.label(RichText::new(tr!("count-pictures", n = n)).weak());
                ui.end_row();
            }
        });
        if !self.store.excluded.is_empty() {
            ui.label(RichText::new(tr!("settings-folders-left-out", n = self.store.excluded.len())).weak());
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new(crate::color_icons::atoms(ui.ctx(), format!("{} {}", icons::FOLDER, tr!("settings-folders-manage")), 13.5))).on_hover_text(tr!("settings-folders-manage-hint")).clicked() {
                self.open_folders(true);
            }
            if ui.button(format!("{} {}", icons::REFRESH, tr!("scan-again"))).on_hover_text(tr!("settings-folders-rescan-hint")).clicked() {
                self.rescan();
            }
        });
        ui.add_space(14.0);
        group(ui, &tr!("hot-title"));
        note(ui, &tr!("hot-intro"));
        ui.add_space(4.0);
        let mut on = self.store.hot_folder_on;
        if ui.checkbox(&mut on, tr!("hot-watch")).changed() {
            if on && self.store.hot_folder.is_empty() {
                self.choose_hot_folder();
            } else {
                self.store.hot_folder_on = on;
                self.dirty = true;
                self.watch_hot_folder();
            }
        }
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            if self.store.hot_folder.is_empty() {
                ui.weak(tr!("hot-none"));
            } else {
                ui.label(format!("{} {}", icons::FOLDER, self.store.hot_folder));
            }
            if ui.small_button(tr!("hot-choose")).clicked() {
                self.choose_hot_folder();
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            ui.add_enabled_ui(self.store.hot_folder_on, |ui| {
                if ui.checkbox(&mut self.store.hot_folder_show, tr!("hot-show")).on_hover_text(tr!("hot-show-hint")).changed() {
                    self.dirty = true;
                }
            });
        });
        ui.add_space(14.0);
        group(ui, &tr!("settings-folder-view"));
        let mut view = if self.store.folder_view == "tree" { "tree" } else { "years" };
        let before = view;
        ui.radio_value(&mut view, "years", tr!("folders-by-year"));
        ui.radio_value(&mut view, "tree", tr!("folders-as-on-disk"));
        if view != before {
            self.store.folder_view = view.into();
            self.dirty = true;
        }
        ui.add_space(14.0);
        group(ui, &tr!("settings-stacks"));
        let mut on = !self.store.no_auto_stacks;
        if ui.checkbox(&mut on, tr!("settings-stacks-by-name")).on_hover_text(tr!("settings-stacks-by-name-hint")).changed() {
            self.store.no_auto_stacks = !on;
            self.stacks_changed();
        }
        ui.add_space(14.0);
        group(ui, &tr!("settings-timeline-order"));
        let before = self.store.timeline_oldest_first;
        ui.radio_value(&mut self.store.timeline_oldest_first, false, tr!("timeline-newest-first"));
        ui.radio_value(&mut self.store.timeline_oldest_first, true, tr!("timeline-oldest-first"));
        if self.store.timeline_oldest_first != before {
            self.dirty = true;
        }
        ui.add_space(14.0);
        group(ui, &tr!("settings-xmp-title"));
        note(ui, &tr!("settings-xmp-intro"));
        ui.add_space(4.0);
        if ui.checkbox(&mut self.store.xmp_embedded, tr!("settings-xmp-embedded")).on_hover_text(tr!("settings-xmp-embedded-hint")).changed() {
            self.dirty = true;
        }
    }

    fn settings_editing(&mut self, ui: &mut egui::Ui) {
        group(ui, &tr!("settings-edit-opens"));
        let a = &mut self.store.edit_advanced;
        let mut changed = ui.radio_value(a, false, tr!("settings-edit-basic")).changed();
        changed |= ui.radio_value(a, true, tr!("settings-edit-advanced")).changed();
        group(ui, &tr!("settings-info-panel"));
        changed |= ui.checkbox(&mut self.store.info_open, tr!("settings-info-show")).changed();
        if changed {
            self.dirty = true;
        }
    }

    fn settings_slideshow(&mut self, ui: &mut egui::Ui) {
        let s = &mut self.store.slideshow;
        let mut changed = false;
        let mut pick_music = false;
        group(ui, &tr!("settings-timing"));
        ui.horizontal(|ui| {
            changed |= ui.checkbox(&mut s.auto_advance, tr!("settings-next-after")).changed();
            ui.add_enabled_ui(s.auto_advance, |ui| {
                changed |= ui.add(egui::Slider::new(&mut s.interval, 1.0..=60.0).logarithmic(true).suffix(" s").max_decimals(0)).changed();
            });
        });
        if s.auto_advance {
            note(ui, &tr!("settings-note-paused"));
        } else {
            note(ui, &tr!("settings-note-manual"));
        }

        group(ui, &tr!("settings-effects"));
        changed |= ui.checkbox(&mut s.fade, tr!("settings-fade")).changed();
        changed |= ui.checkbox(&mut s.motion, tr!("settings-motion")).changed();
        ui.add_enabled_ui(s.motion, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(24.0);
                changed |= ui.radio_value(&mut s.strong_motion, false, tr!("settings-motion-subtle")).changed();
                changed |= ui.radio_value(&mut s.strong_motion, true, tr!("settings-motion-medium")).changed();
            });
        });
        changed |= ui.checkbox(&mut s.captions, tr!("settings-captions")).changed();
        note(ui, &tr!("settings-viewer-note"));

        group(ui, &tr!("settings-music"));
        match s.music.clone() {
            Some(path) => {
                changed |= ui.checkbox(&mut s.music_on, tr!("settings-music-play")).changed();
                let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(path.clone());
                ui.horizontal(|ui| {
                    ui.label(format!("{} {name}", icons::MUSIC)).on_hover_text(&path);
                    if ui.button(tr!("settings-music-another")).clicked() {
                        pick_music = true;
                    }
                    if ui.button(tr!("button-remove")).clicked() {
                        s.music = None;
                        s.music_on = false;
                        changed = true;
                    }
                });
            }
            None => {
                if ui.add(egui::Button::new(crate::color_icons::atoms(ui.ctx(), format!("{} {}", icons::MUSIC, tr!("settings-music-choose")), 13.5))).clicked() {
                    pick_music = true;
                }
            }
        }
        ui.add_space(8.0);
        note(ui, &tr!("settings-movies-note"));
        if changed {
            self.dirty = true;
        }
        if pick_music {
            self.ask_file(crate::slideshow_view::music_dialog(), crate::file_dialogs::FileJob::Music(crate::file_dialogs::MusicFor::Saved));
        }
    }

    fn settings_export(&mut self, ui: &mut egui::Ui) {
        note(ui, &tr!("settings-export-note"));
        group(ui, &tr!("settings-export-size"));
        let mut changed = false;
        for dim in crate::export_view::SIZES {
            changed |= ui.radio_value(&mut self.store.export_size, dim, crate::export_view::size_label(dim)).changed();
        }
        group(ui, &tr!("settings-export-quality"));
        changed |= ui.add(egui::Slider::new(&mut self.store.export_quality, 50..=100)).changed();
        group(ui, &tr!("settings-export-info"));
        changed |= ui
            .checkbox(&mut self.store.export_location, tr!("settings-export-gps"))
            .on_hover_text(tr!("settings-export-gps-hint"))
            .changed();
        changed |= ui
            .checkbox(&mut self.store.export_exif, tr!("settings-export-exif"))
            .on_hover_text(tr!("settings-export-exif-hint"))
            .changed();
        changed |= ui
            .checkbox(&mut self.store.export_notes, tr!("settings-export-notes"))
            .on_hover_text(tr!("settings-export-notes-hint"))
            .changed();
        changed |= ui
            .checkbox(&mut self.store.export_original_colours, tr!("settings-export-original-colours"))
            .on_hover_text(tr!("export-original-colours-hint"))
            .changed();
        ui.add_space(6.0);
        egui::Grid::new("settings_credit").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr!("settings-creator"));
            changed |= ui.add(egui::TextEdit::singleline(&mut self.store.export_creator).hint_text(tr!("settings-creator-hint")).desired_width(280.0)).changed();
            ui.end_row();
            ui.label(tr!("settings-copyright"));
            changed |= ui.add(egui::TextEdit::singleline(&mut self.store.export_copyright).hint_text(tr!("settings-copyright-hint")).desired_width(280.0)).changed();
            ui.end_row();
        });
        note(ui, &tr!("settings-credit-note"));
        if changed {
            self.dirty = true;
        }
    }

    fn settings_maps(&mut self, ui: &mut egui::Ui) {
        group(ui, &tr!("settings-maps-online"));
        let mut online = self.store.online_maps == Some(true);
        if ui.checkbox(&mut online, tr!("settings-maps-use")).changed() {
            self.store.online_maps = Some(online);
            self.dirty = true;
        }
        note(ui, &tr!("settings-maps-note"));
        group(ui, &tr!("settings-maps-tiles"));
        let tiles = self.cache_sizes.map(|c| c.1);
        self.cache_row(ui, tiles, Cache::Tiles, &tr!("settings-maps-tiles-after"));
    }

    fn settings_storage(&mut self, ui: &mut egui::Ui) {
        group(ui, &tr!("settings-notes"));
        note(ui, &tr!("settings-notes-note"));
        if let Some(path) = crate::library::store_path() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(path.to_string_lossy()).monospace().size(12.0));
                if ui.add(egui::Button::new(crate::color_icons::atoms(ui.ctx(), format!("{} {}", icons::FOLDER, tr!("notice-show")), 12.0)).small()).clicked()
                    && let Err(e) = crate::library_view::reveal_in_file_manager(&path)
                {
                    self.toast(tr!("notice-no-file-manager", error = e.to_string()));
                }
            });
        }
        ui.add_space(4.0);
        let custom = crate::library::library_folder().is_some();
        ui.horizontal(|ui| {
            // not while the library must not be saved (it could not be read, or a screenshot)
            if ui.add_enabled(self.persist, egui::Button::new(crate::color_icons::atoms(ui.ctx(), format!("{} {}", icons::FOLDER, tr!("settings-library-change")), 13.5))).on_hover_text(tr!("settings-library-change-hint")).clicked() {
                self.choose_library_location();
            }
            // also when the chosen folder can't be reached (then this library is not saved): the
            // way back to the library in the app's data folder
            if custom && ui.button(tr!("settings-library-default")).on_hover_text(tr!("settings-library-default-hint")).clicked() {
                if self.persist {
                    self.relocate_library(None);
                } else {
                    self.open_library_in(ui.ctx(), None);
                }
            }
        });
        note(ui, &tr!("settings-library-note"));
        note(ui, &tr!("settings-library-portable"));
        group(ui, &tr!("settings-thumbs"));
        let thumbs = self.cache_sizes.map(|c| c.0);
        self.cache_row(ui, thumbs, Cache::Thumbs, &tr!("settings-thumbs-after"));
    }

    /// Ask for the folder to keep the library file in.
    pub(crate) fn choose_library_location(&mut self) {
        self.ask_file(craft_dialogs::FileDialog::folder().title(tr!("choose-folder-dialog")), crate::file_dialogs::FileJob::LibraryLocation);
    }

    /// Save the library in `folder` from now on (None: the app's data folder). When a library is
    /// there already, ask whether to open it instead (`Dialog::LibraryThere`).
    pub(crate) fn relocate_library(&mut self, folder: Option<std::path::PathBuf>) {
        match self.lib.relocate(&mut self.store, folder.clone()) {
            Ok(crate::library::Relocated::Moved(path)) => {
                self.dirty = false;
                self.toast(tr!("settings-library-moved", path = path.display().to_string()));
            }
            Ok(crate::library::Relocated::Exists(path)) => {
                self.dialog = Some(Dialog::LibraryThere { folder, path: path.display().to_string() });
            }
            Err(e) => self.error(tr!("settings-library-move-failed", error = e)),
        }
    }

    /// Open the library saved in `folder` in place of this one (which stays where it is).
    /// False when it can't be opened (the user was told why).
    pub(crate) fn open_library_in(&mut self, ctx: &egui::Context, folder: Option<std::path::PathBuf>) -> bool {
        // this library's latest changes first, where it is now
        if self.dirty && self.persist {
            self.lib.save(&mut self.store, true);
            self.dirty = false;
        }
        let store = match self.lib.open_library_in(folder) {
            Ok(s) => s,
            Err(e) => {
                self.error(tr!("settings-library-open-failed", error = e));
                return false;
            }
        };
        self.store = store;
        self.smart_edit = None;
        // the library could not be read at the start: this one can be saved
        self.persist = self.shot.is_none();
        if let Ok(v) = std::env::var("ALBUMCRAFT_THEME") {
            self.store.theme = v;
        }
        if let Ok(v) = std::env::var("ALBUMCRAFT_STYLE") {
            self.store.style = v;
        }
        i18n::set_language(&self.store.language);
        crate::theme::set_fonts(ctx);
        // nothing of the other library's choices may point into this one
        self.view = View::Library;
        self.source = Source::Library;
        self.selection.clear();
        self.anchor = None;
        self.cursor = None;
        self.before_click = None;
        self.tray_set = None;
        self.list_pick = None;
        self.search.clear();
        self.search_terms.clear();
        self.search_index = None;
        self.filter = Default::default();
        self.notices.clear();
        self.smart.recheck();
        self.packs_at = f64::NEG_INFINITY;
        self.list_rev += 1;
        self.rescan();
        self.toast(tr!("settings-library-opened", path = crate::library::store_path().map(|p| p.display().to_string()).unwrap_or_default()));
        true
    }

    /// The size of a cache and a button to empty it.
    fn cache_row(&mut self, ui: &mut egui::Ui, bytes: Option<u64>, which: Cache, after: &str) {
        ui.horizontal(|ui| {
            ui.label(match bytes {
                Some(b) => tr!("cache-on-disk", size = fmt_bytes(b)),
                None => tr!("cache-measuring"),
            });
            if ui.add_enabled(bytes.is_some_and(|b| b > 0), egui::Button::new(tr!("cache-empty"))).on_hover_text(after).clicked() {
                self.cache_sizes = None;
                self.lib.clear_cache(which);
            }
        });
    }
}

impl App {
    fn settings_ai(&mut self, ui: &mut egui::Ui) {
        note(ui, &tr!("settings-ai-intro"));
        if !crate::ai::runtime::available() {
            ui.add_space(4.0);
            let why = match crate::ai::runtime::missing_library() {
                Some(file) => tr!("settings-ai-library-missing", file = file),
                None => tr!("settings-ai-unavailable"),
            };
            ui.label(RichText::new(why).color(t().bad));
        }
        ui.add_space(6.0);
        if ui.checkbox(&mut self.store.ai_enabled, RichText::new(tr!("settings-ai-enable")).strong()).on_hover_text(tr!("settings-ai-enable-hint")).changed() {
            self.dirty = true;
            // at once rather than at the next look (every 2 s)
            self.smart.recheck();
            if !self.store.ai_enabled {
                self.analysis = Default::default();
            }
        }
        if !self.store.ai_enabled {
            note(ui, &tr!("settings-ai-off-note"));
        }
        let on = self.store.ai_enabled;
        ui.add_enabled_ui(on, |ui| self.settings_ai_body(ui));
    }

    fn settings_ai_body(&mut self, ui: &mut egui::Ui) {
        group(ui, &tr!("settings-ai-networks"));
        let now = ui.input(|i| i.time);
        if now - self.packs_at > 1.0 {
            self.packs_at = now;
            self.packs = self.lib.model_packs();
        }
        if self.packs.is_empty() {
            ui.label(tr!("settings-ai-soon"));
            ui.add_space(2.0);
            for (title, text) in [
                (tr!("settings-ai-faces"), tr!("settings-ai-faces-text")),
                (tr!("settings-ai-search"), tr!("settings-ai-search-text")),
                (tr!("settings-ai-tags"), tr!("settings-ai-tags-text")),
            ] {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(title).strong());
                    ui.label(text);
                });
                ui.add_space(2.0);
            }
        }
        let downloading = |id: &str, tasks: &[RunningTask]| tasks.iter().any(|t| t.label == download_label(id));
        let (mut download, mut remove, mut turn_faces_on, mut delete_faces) = (None, None, false, false);
        // smart search: one network, picked from the list (Multilingual unless another is chosen)
        let search: Vec<&crate::analysis::PackState> = self.packs.iter().filter(|p| p.pack.search.is_some()).collect();
        let chosen = crate::smart_search::chosen(&self.store.search_pack).map(|p| p.id.clone()).unwrap_or_default();
        if let Some(p) = search.iter().find(|p| p.pack.id == chosen).or(search.first()).copied() {
            let mut pick = p.pack.id.clone();
            ui.horizontal(|ui| {
                ui.label(tr!("settings-ai-search-uses"));
                egui::ComboBox::from_id_salt("search_pack").selected_text(&p.pack.title).width(220.0).show_ui(ui, |ui| {
                    for s in &search {
                        ui.selectable_value(&mut pick, s.pack.id.clone(), &s.pack.title);
                    }
                });
            });
            if pick != p.pack.id {
                self.store.search_pack = pick;
                self.dirty = true;
                self.smart.recheck();
            }
            let pack = &p.pack;
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr!("settings-ai-pack-size", size = fmt_bytes(pack.bytes()), licence = pack.licence.as_str())).size(12.0).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if p.installed {
                        if ui.button(tr!("settings-ai-remove")).on_hover_text(tr!("settings-ai-remove-hint")).clicked() {
                            remove = Some(pack.id.clone());
                        }
                        ui.label(RichText::new(format!("{} {}", icons::CHECK, tr!("settings-ai-downloaded"))).size(12.0).color(t().good));
                    } else if downloading(&pack.id, &self.tasks) {
                        ui.spinner();
                        ui.label(RichText::new(tr!("settings-ai-downloading")).size(12.0).weak());
                    } else if ui.add_enabled(crate::ai::runtime::available(), egui::Button::new(tr!("settings-ai-download"))).clicked() {
                        download = Some(pack.id.clone());
                    }
                });
            });
            if !pack.about.is_empty() {
                note(ui, &pack.about);
            }
            // a network not chosen any more, still taking room on this computer
            for o in search.iter().filter(|o| o.installed && o.pack.id != pack.id) {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr!("settings-ai-other-kept", pack = o.pack.title.as_str(), size = fmt_bytes(o.pack.bytes()))).size(12.0).weak());
                    if ui.small_button(tr!("settings-ai-remove")).on_hover_text(tr!("settings-ai-remove-hint")).clicked() {
                        remove = Some(o.pack.id.clone());
                    }
                });
            }
            ui.add_space(6.0);
        }
        // faces: asked once, changed here; the Faces pack gives the vectors that group them
        if let Some(p) = self.packs.iter().find(|p| p.pack.faces.is_some()) {
            let pack = &p.pack;
            let mut on = self.store.faces_enabled == Some(true);
            if ui.checkbox(&mut on, RichText::new(tr!("settings-faces-enable")).strong()).on_hover_text(tr!("settings-faces-enable-hint")).changed() {
                if on {
                    turn_faces_on = true;
                } else {
                    self.store.faces_enabled = Some(false);
                    self.dirty = true;
                    self.smart.recheck();
                }
            }
            note(ui, &tr!("settings-faces-privacy"));
            ui.horizontal(|ui| {
                ui.label(RichText::new(&pack.title).strong());
                ui.label(RichText::new(tr!("settings-ai-pack-size", size = fmt_bytes(pack.bytes()), licence = pack.licence.as_str())).size(12.0).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if p.installed {
                        if ui.button(tr!("settings-ai-remove")).on_hover_text(tr!("settings-ai-remove-hint")).clicked() {
                            remove = Some(pack.id.clone());
                        }
                        ui.label(RichText::new(format!("{} {}", icons::CHECK, tr!("settings-ai-downloaded"))).size(12.0).color(t().good));
                    } else if downloading(&pack.id, &self.tasks) {
                        ui.spinner();
                        ui.label(RichText::new(tr!("settings-ai-downloading")).size(12.0).weak());
                    } else if ui.add_enabled(crate::ai::runtime::available(), egui::Button::new(tr!("settings-ai-download"))).clicked() {
                        download = Some(pack.id.clone());
                    }
                });
            });
            if !pack.about.is_empty() {
                note(ui, &pack.about);
            }
            if on && !p.installed {
                note(ui, &tr!("settings-faces-without-pack"));
            }
            if on {
                ui.add_space(4.0);
                ui.label(RichText::new(tr!("settings-faces-excluded")).strong());
                if self.store.faces_excluded.is_empty() {
                    note(ui, &tr!("settings-faces-excluded-none"));
                }
                let mut look_again = None;
                for (i, e) in self.store.faces_excluded.iter().enumerate() {
                    // a picture, or a folder (with everything under it)
                    let icon = if self.key_index.contains_key(e) { icons::PHOTOS } else { icons::FOLDER };
                    let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
                    ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(tr!("button-remove")).on_hover_text(tr!("settings-faces-excluded-remove-hint")).clicked() {
                            look_again = Some(i);
                        }
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(egui::Label::new(format!("{icon} {e}")).truncate()).on_hover_text(e.as_str());
                        });
                    });
                }
                if let Some(i) = look_again.filter(|&i| i < self.store.faces_excluded.len()) {
                    self.store.faces_excluded.remove(i);
                    self.dirty = true;
                }
                ui.add_space(4.0);
            }
            if ui.button(tr!("settings-faces-delete")).on_hover_text(tr!("settings-faces-delete-hint")).clicked() {
                delete_faces = true;
            }
            if let Some(index) = self.face_groups.index.as_ref().filter(|_| on) {
                let (found, grouped) = index.counts();
                let groups = index.groups.iter().filter(|g| g.faces.len() >= crate::faces::MIN_GROUP).count();
                note(ui, &tr!("settings-faces-count", faces = fmt_count(found), grouped = fmt_count(grouped), groups = fmt_count(groups)));
            }
            ui.add_space(6.0);
        }
        // other packs (none yet besides search and faces)
        for p in self.packs.iter().filter(|p| p.pack.search.is_none() && p.pack.faces.is_none()) {
            let pack = &p.pack;
            ui.horizontal(|ui| {
                ui.label(RichText::new(&pack.title).strong());
                ui.label(RichText::new(tr!("settings-ai-pack-size", size = fmt_bytes(pack.bytes()), licence = pack.licence.as_str())).size(12.0).weak());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if p.installed {
                        if ui.button(tr!("settings-ai-remove")).on_hover_text(tr!("settings-ai-remove-hint")).clicked() {
                            remove = Some(pack.id.clone());
                        }
                        ui.label(RichText::new(format!("{} {}", icons::CHECK, tr!("settings-ai-downloaded"))).size(12.0).color(t().good));
                    } else if downloading(&pack.id, &self.tasks) {
                        ui.spinner();
                        ui.label(RichText::new(tr!("settings-ai-downloading")).size(12.0).weak());
                    } else if ui.add_enabled(crate::ai::runtime::available(), egui::Button::new(tr!("settings-ai-download"))).clicked() {
                        download = Some(pack.id.clone());
                    }
                });
            });
            if !pack.about.is_empty() {
                note(ui, &pack.about);
            }
            ui.add_space(6.0);
        }
        if delete_faces {
            self.dialog = Some(crate::app::Dialog::DeleteFaces);
        }
        if turn_faces_on {
            self.turn_faces_on();
        }
        if let Some(id) = download {
            self.download_pack(&id);
        }
        if let Some(id) = remove {
            if let Err(e) = self.lib.remove_pack(&id) {
                self.error(tr!("settings-ai-remove-failed", error = e.to_string()));
            }
            self.packs_at = f64::NEG_INFINITY;
        }

        group(ui, &tr!("settings-ai-analysis"));
        note(ui, &tr!("settings-ai-analysis-text"));
        ui.add_space(2.0);
        let a = self.analysis;
        ui.label(if a.active() {
            let (done, total) = (fmt_count(a.done), fmt_count(a.total));
            if a.paused { tr!("settings-ai-progress-paused", n = a.total, done = done, total = total) } else { tr!("settings-ai-progress", n = a.total, done = done, total = total) }
        } else if self.packs.iter().any(|p| p.installed) {
            tr!("settings-ai-all-analysed")
        } else {
            tr!("settings-ai-nothing")
        });
        if ui.checkbox(&mut self.store.analysis_paused, tr!("settings-ai-pause")).changed() {
            self.dirty = true;
        }
    }

    /// A pack's download is running.
    pub fn downloading_pack(&self, id: &str) -> bool {
        self.tasks.iter().any(|t| t.label == download_label(id))
    }

    /// Download a pack of networks, as a task in the status bar.
    pub fn download_pack(&mut self, id: &str) {
        let task = self.start_task(download_label(id));
        self.lib.download_pack(task, id.to_string());
    }
}

/// The status bar's label of a pack's download (also how a running download is recognised).
fn download_label(id: &str) -> String {
    let title = crate::ai::models::manifest().pack(id).map(|p| p.title.as_str()).unwrap_or(id);
    tr!("settings-ai-download-task", pack = title)
}

/// `path` is the folder `root` or inside it.
fn under(path: &str, root: &str) -> bool {
    path.strip_prefix(root).is_some_and(|rest| rest.is_empty() || rest.starts_with(['/', '\\']) || root.ends_with(['/', '\\']))
}

#[cfg(test)]
mod tests {
    #[test]
    fn folders_under_a_root() {
        assert!(super::under("/p/a", "/p/a"));
        assert!(super::under("/p/a/b", "/p/a"));
        assert!(super::under("/p/a/b", "/p/a/"));
        assert!(!super::under("/p/ab", "/p/a"));
        assert!(super::under("C:\\p\\a", "C:\\p"));
    }
}
