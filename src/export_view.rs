//! `View::Export`: the options on the left (size, quality, signature or logo, what the files
//! say about themselves), the pictures on the right with the signature drawn on them (a click
//! leaves one out), the folder and the Export button at the bottom. The copies are made in the
//! background (`Library::export`); the signature, creator and copyright are kept for next time.
//!
//! A format (a platform's size, `export::FORMATS`) crops each copy to its shape: the grid shows
//! the box on each picture, placed at first over its faces or subject (`framing::auto_at`, on
//! the thumbnail), and a drag moves it (`ExportState.frames`, by key). Not kept for next time.
//! Or the whole picture is kept, on a background colour in that shape (`Store.export_fit`,
//! `export_padding`, kept): the grid then shows each copy as it will be.

use crate::app::*;
use crate::i18n::tr;
use crate::export::Signature;
use crate::icons;
use crate::library::Job;
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Sense, Stroke, TextureHandle, Vec2};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The sizes offered (longest side in pixels; 0 = the picture's own size).
pub(crate) const SIZES: [u32; 4] = [0, 2560, 1600, 800];

/// The name of one of the `SIZES`.
pub(crate) fn size_label(dim: u32) -> String {
    match dim {
        0 => tr!("export-size-original"),
        2560 => tr!("export-size-very-large"),
        1600 => tr!("export-size-large"),
        _ => tr!("export-size-small"),
    }
}

pub struct ExportState {
    pub ids: Vec<usize>,
    /// Pictures left out (clicked in the grid).
    pub skip: HashSet<usize>,
    pub max_dim: u32,
    /// The "Other size" value, kept while another size is chosen.
    pub custom: u32,
    pub quality: u8,
    /// Where Esc and Cancel go back to.
    pub back: View,
    /// The folder the copies go into.
    pub dest: String,
    /// The logo file asked for and its texture once it came (by path).
    pub logo_asked: Option<String>,
    pub logo_tex: Option<(String, TextureHandle)>,
    /// The platform's size the copies are cropped and scaled to (None: `max_dim`).
    pub format: Option<crate::export::Format>,
    /// Where the user dragged a picture's box (centre, fractions of the edited picture), by key.
    pub frames: HashMap<String, [f32; 2]>,
    /// Where the box goes by itself, by (key, format id), worked out from the thumbnail.
    pub auto: HashMap<(String, &'static str), [f32; 2]>,
}

impl ExportState {
    fn chosen(&self) -> Vec<usize> {
        self.ids.iter().copied().filter(|id| !self.skip.contains(id)).collect()
    }
}

impl App {
    /// Show the Export view for these pictures.
    pub fn open_export(&mut self, ids: Vec<usize>) {
        if ids.is_empty() {
            self.toast(tr!("export-select-first"));
            return;
        }
        let dest = self
            .store
            .export_to
            .clone()
            .or_else(|| dirs::picture_dir().map(|d| d.to_string_lossy().to_string()))
            .unwrap_or_default();
        let max_dim = self.store.export_size;
        let custom = if SIZES.contains(&max_dim) { 1200 } else { max_dim };
        let back = if self.view == View::Edit { View::Edit } else { View::Library };
        self.export = Some(Box::new(ExportState {
            ids,
            skip: HashSet::new(),
            max_dim,
            custom,
            quality: self.store.export_quality,
            back,
            dest,
            logo_asked: None,
            logo_tex: None,
            format: None,
            frames: HashMap::new(),
            auto: HashMap::new(),
        }));
        self.view = View::Export;
    }

    fn leave_export(&mut self) {
        let back = self.export.take().map(|e| e.back).unwrap_or(View::Library);
        self.view = back;
    }

    /// A picture file arrived; true when it was the logo this view asked for.
    pub fn on_export_file(&mut self, key: &str, img: Option<&image::RgbaImage>) -> bool {
        let Some(st) = self.export.as_mut() else { return false };
        if st.logo_asked.as_deref() != Some(key) {
            return false;
        }
        match img {
            Some(img) => {
                let tex = self.ctx.load_texture("export-logo", crate::app::picture_image(img), egui::TextureOptions::LINEAR);
                st.logo_tex = Some((key.to_string(), tex));
            }
            None => self.toast(tr!("export-logo-unreadable", path = key)),
        }
        true
    }

    fn start_export(&mut self) {
        let Some(st) = self.export.as_ref() else { return };
        let ids = st.chosen();
        if ids.is_empty() || st.dest.is_empty() {
            return;
        }
        let (dir, max_dim, quality) = (PathBuf::from(&st.dest), st.max_dim, st.quality);
        self.store.export_to = Some(st.dest.clone());
        self.dirty = true;
        let format = st.format;
        let mut jobs: Vec<crate::commands::ExportJob> = ids.iter().map(|&id| crate::commands::export_job(self, id)).collect();
        if let (Some(f), Some(st)) = (format, self.export.as_ref()) {
            // where the boxes were shown; one not worked out yet is placed by the export itself
            for j in &mut jobs {
                j.frame_at = st.frames.get(&j.key).or_else(|| st.auto.get(&(j.key.clone(), f.id))).copied();
            }
        }
        let task = self.start_task(tr!("export-task", n = jobs.len()));
        let mut opts = self.store.export_options(max_dim, quality);
        opts.format = format;
        opts.padding = (format.is_some() && self.store.export_fit).then_some(self.store.export_padding);
        self.lib.export(task, jobs, dir, opts, self.store.export_location);
        self.leave_export();
    }

    pub fn export_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if self.export.is_none() {
            self.view = View::Library;
            return;
        }
        if self.dialog.is_none() && !ctx.memory(|m| m.focused().is_some()) && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.leave_export();
            return;
        }
        // the logo, as a texture for the preview
        let sig = self.store.export_signature.clone();
        if let Some(st) = self.export.as_mut()
            && sig.on
            && sig.use_logo
            && let Some(path) = sig.logo.clone()
            && st.logo_asked.as_deref() != Some(path.as_str())
        {
            st.logo_asked = Some(path.clone());
            st.logo_tex = None;
            self.lib.request(Job::File { key: path, dim: crate::library::THUMB_DIM }, true);
        }
        self.export_top_bar(ui);
        self.export_bottom_bar(ui);
        let width = ui.available_width();
        egui::Panel::left("export_options")
            .exact_size((width / 4.0).clamp(290.0, 420.0))
            .frame(egui::Frame::new().fill(t().left_bg).inner_margin(egui::Margin::same(14)).stroke(Stroke::new(1.0, t().border)))
            .show(ui, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.export_options(ui));
            });
        egui::CentralPanel::default().frame(egui::Frame::new().fill(t().lightbox_bg).inner_margin(12)).show(ui, |ui| self.export_grid(ui));
    }

    fn export_top_bar(&mut self, ui: &mut egui::Ui) {
        let mut leave = false;
        let Some(st) = self.export.as_ref() else { return };
        let (n, total, back) = (st.chosen().len(), st.ids.len(), st.back);
        egui::Panel::top("export_top")
            .exact_size(60.0)
            .frame(egui::Frame::new().fill(t().toolbar_bg).inner_margin(egui::Margin::symmetric(16, 8)).stroke(Stroke::new(1.0, t().border)))
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    let label = format!("{}  {}", icons::ARROW_BACK, if back == View::Edit { tr!("view-back-editor") } else { tr!("view-back-library") });
                    if ui.add(egui::Button::new(RichText::new(label).size(13.5)).min_size(egui::vec2(0.0, 32.0))).on_hover_text(tr!("view-back-hint")).clicked() {
                        leave = true;
                    }
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new(tr!("export-title")).size(20.0).strong().color(t().text_strong));
                        let sub = if n == total { tr!("export-count-all", n = total) } else { tr!("export-count-some", n = n, total = total) };
                        ui.label(RichText::new(sub).size(12.0).color(t().text_weak));
                    });
                });
            });
        if leave {
            self.leave_export();
        }
    }

    fn export_bottom_bar(&mut self, ui: &mut egui::Ui) {
        let (mut go, mut cancel, mut choose) = (false, false, false);
        let Some(st) = self.export.as_ref() else { return };
        let n = st.chosen().len();
        let dest = st.dest.clone();
        egui::Panel::bottom("export_bottom")
            .frame(egui::Frame::new().fill(t().toolbar_bg).inner_margin(egui::Margin::symmetric(16, 10)).stroke(Stroke::new(1.0, t().border)))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr!("export-save-into")).color(t().text_weak));
                    let shown = if dest.is_empty() { tr!("export-choose-folder") } else { dest.clone() };
                    if ui.button(format!("{}  {shown}", icons::FOLDER)).on_hover_text(tr!("export-choose-folder-hint")).clicked() {
                        choose = true;
                    }
                });
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr!("export-safe")).size(12.5).color(t().text_weak));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let ok = n > 0 && !dest.is_empty();
                        let label = tr!("export-go", n = n);
                        let b = egui::Button::new(RichText::new(label).strong().color(if ok { Color32::WHITE } else { t().text_weak }))
                            .fill(if ok { t().accent } else { t().surface })
                            .min_size(egui::vec2(150.0, 32.0));
                        if ui.add_enabled(ok, b).clicked() {
                            go = true;
                        }
                        if ui.add(egui::Button::new(tr!("button-cancel")).min_size(egui::vec2(0.0, 32.0))).clicked() {
                            cancel = true;
                        }
                    });
                });
            });
        if choose {
            let mut dialog = craft_dialogs::FileDialog::folder().title(tr!("export-dialog-title"));
            if !dest.is_empty() {
                dialog = dialog.directory(&dest);
            }
            self.ask_file(dialog, crate::file_dialogs::FileJob::ExportDest);
        }
        if go {
            self.start_export();
        } else if cancel {
            self.leave_export();
        }
    }

    /// The left panel: size, signature and what the files say about themselves.
    fn export_options(&mut self, ui: &mut egui::Ui) {
        let mut changed = false;
        if let Some(st) = self.export.as_mut() {
            heading(ui, &tr!("export-size"));
            ui.horizontal(|ui| {
                ui.label(tr!("export-format"));
                let shown = st.format.map(|f| format_label(&f)).unwrap_or_else(|| tr!("export-format-none"));
                egui::ComboBox::from_id_salt("export_format").selected_text(shown).width(ui.available_width().min(260.0)).truncate().show_ui(ui, |ui| {
                    ui.selectable_value(&mut st.format, None, tr!("export-format-none"));
                    for f in crate::export::FORMATS {
                        ui.selectable_value(&mut st.format, Some(f), format_label(&f));
                    }
                });
            });
            if st.format.is_some() {
                ui.horizontal_wrapped(|ui| {
                    changed |= ui.radio_value(&mut self.store.export_fit, false, tr!("export-format-crop")).changed();
                    changed |= ui.radio_value(&mut self.store.export_fit, true, tr!("export-format-fit")).changed();
                });
                if self.store.export_fit {
                    let pad = &mut self.store.export_padding;
                    egui::Grid::new("padding_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                        ui.label(tr!("export-fit-background"));
                        ui.horizontal(|ui| {
                            changed |= ui.selectable_value(&mut pad.color, [255; 3], tr!("export-fit-white")).changed();
                            changed |= ui.selectable_value(&mut pad.color, [0; 3], tr!("export-fit-black")).changed();
                            changed |= ui.color_edit_button_srgb(&mut pad.color).on_hover_text(tr!("export-fit-custom")).changed();
                        });
                        ui.end_row();
                        ui.label(tr!("export-fit-margin"));
                        let slider = egui::Slider::new(&mut pad.margin, 0.0..=crate::framing::MAX_MARGIN).step_by(0.01);
                        changed |= ui.add(slider.custom_formatter(|v, _| format!("{:.0} %", v * 100.0)).custom_parser(percent)).on_hover_text(tr!("export-fit-margin-hint")).changed();
                        ui.end_row();
                    });
                    note(ui, &tr!("export-fit-note"));
                } else {
                    note(ui, &tr!("export-format-note"));
                }
            }
            ui.add_enabled_ui(st.format.is_none(), |ui| {
                for dim in SIZES {
                    ui.radio_value(&mut st.max_dim, dim, size_label(dim));
                }
                ui.horizontal(|ui| {
                    let other = !SIZES.contains(&st.max_dim);
                    if ui.radio(other, tr!("export-size-other")).clicked() {
                        st.max_dim = st.custom;
                    }
                    if ui.add(egui::DragValue::new(&mut st.custom).range(64..=20_000).suffix(tr!("export-size-pixels"))).changed() {
                        st.max_dim = st.custom;
                    }
                });
                note(ui, &tr!("export-size-note"));
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(tr!("export-quality"));
                ui.add(egui::Slider::new(&mut st.quality, 50..=100));
            });
        }

        heading(ui, &tr!("export-signature"));
        let creator = self.store.export_creator.trim().to_string();
        let mut pick_logo = false;
        let sig = &mut self.store.export_signature;
        let r = ui.checkbox(&mut sig.on, tr!("export-signature-on"));
        if r.changed() {
            changed = true;
            if sig.on && sig.text.trim().is_empty() && !creator.is_empty() {
                sig.text = format!("© {creator}");
            }
        }
        ui.add_enabled_ui(sig.on, |ui| {
            ui.horizontal(|ui| {
                changed |= ui.radio_value(&mut sig.use_logo, false, tr!("export-sig-text")).changed();
                changed |= ui.radio_value(&mut sig.use_logo, true, tr!("export-sig-logo")).changed();
            });
            if sig.use_logo {
                ui.horizontal(|ui| {
                    let name = sig.logo.as_deref().and_then(|l| std::path::Path::new(l).file_name()).map(|n| n.to_string_lossy().to_string());
                    if ui.button(if name.is_some() { tr!("export-logo-other") } else { tr!("export-logo-choose") }).clicked() {
                        pick_logo = true;
                    }
                    if let Some(n) = name {
                        ui.label(RichText::new(n).weak());
                    }
                });
                note(ui, &tr!("export-logo-note"));
            } else {
                changed |= ui.add(egui::TextEdit::singleline(&mut sig.text).hint_text(tr!("export-sig-text-hint")).desired_width(f32::INFINITY)).changed();
            }
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(tr!("export-sig-position"));
                changed |= anchor_picker(ui, &mut sig.anchor);
            });
            egui::Grid::new("signature_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(tr!("export-sig-size"));
                let size = if sig.use_logo { &mut sig.logo_size } else { &mut sig.text_size };
                let range = if sig.use_logo { 0.05..=0.6 } else { 0.01..=0.15 };
                changed |= ui.add(egui::Slider::new(size, range).custom_formatter(|v, _| format!("{:.0} %", v * 100.0)).custom_parser(percent)).on_hover_text(tr!("export-sig-size-hint")).changed();
                ui.end_row();
                ui.label(tr!("export-sig-opacity"));
                changed |= ui.add(egui::Slider::new(&mut sig.opacity, 0.1..=1.0).custom_formatter(|v, _| format!("{:.0} %", v * 100.0)).custom_parser(percent)).changed();
                ui.end_row();
                if !sig.use_logo {
                    ui.label(tr!("export-sig-colour"));
                    ui.horizontal(|ui| {
                        changed |= ui.color_edit_button_srgb(&mut sig.color).changed();
                        changed |= ui.checkbox(&mut sig.halo, tr!("export-sig-shadow")).on_hover_text(tr!("export-sig-shadow-hint")).changed();
                    });
                    ui.end_row();
                }
            });
        });

        heading(ui, &tr!("export-info"));
        changed |= ui
            .checkbox(&mut self.store.export_location, tr!("export-gps"))
            .on_hover_text(tr!("export-gps-hint"))
            .changed();
        changed |= ui.checkbox(&mut self.store.export_exif, tr!("export-exif")).on_hover_text(tr!("export-exif-hint")).changed();
        changed |= ui.checkbox(&mut self.store.export_notes, tr!("export-notes")).on_hover_text(tr!("export-notes-hint")).changed();
        changed |= ui.checkbox(&mut self.store.export_original_colours, tr!("export-original-colours")).on_hover_text(tr!("export-original-colours-hint")).changed();
        ui.add_space(4.0);
        egui::Grid::new("credit_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr!("export-creator"));
            changed |= ui.add(egui::TextEdit::singleline(&mut self.store.export_creator).hint_text(tr!("export-creator-hint")).desired_width(f32::INFINITY)).changed();
            ui.end_row();
            ui.label(tr!("export-copyright"));
            changed |= ui.add(egui::TextEdit::singleline(&mut self.store.export_copyright).hint_text(tr!("export-copyright-hint")).desired_width(f32::INFINITY)).changed();
            ui.end_row();
        });
        note(ui, &tr!("export-credit-note"));
        if changed {
            self.dirty = true;
        }
        if pick_logo {
            let dialog = craft_dialogs::FileDialog::open().title(tr!("export-logo-dialog")).filter(tr!("filter-pictures"), crate::file_dialogs::PICTURES);
            self.ask_file(dialog, crate::file_dialogs::FileJob::ExportLogo);
        }
    }

    /// The pictures, with the signature drawn where it will be; a click leaves one out or takes
    /// it back.
    fn export_grid(&mut self, ui: &mut egui::Ui) {
        let Some(st) = self.export.as_ref() else { return };
        let ids = st.ids.clone();
        let skip = st.skip.clone();
        let logo = st.logo_tex.clone();
        let sig = self.store.export_signature.clone();
        let format = st.format;
        // the whole picture on a background, or (`crop`) the part of it in the frame
        let padding = self.store.export_fit.then_some(self.store.export_padding);
        let crop = format.filter(|_| padding.is_none());
        let avail = ui.available_width();
        let cols = ((avail / 240.0).ceil() as usize).max(1);
        let cell = (avail - 8.0) / cols as f32;
        let rows = ids.len().div_ceil(cols);
        let mut toggle = None;
        let mut moved: Option<(String, [f32; 2])> = None;
        let mut placed = 0;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, cell, rows, |ui, range| {
            for row in range {
                let (line, _) = ui.allocate_exact_size(egui::vec2(avail - 8.0, cell), Sense::hover());
                for c in 0..cols {
                    let Some(&id) = ids.get(row * cols + c) else { break };
                    let r = Rect::from_min_size(Pos2::new(line.left() + c as f32 * cell, line.top()), Vec2::splat(cell)).shrink(8.0);
                    let sense = if crop.is_some() { Sense::click_and_drag() } else { Sense::click() };
                    let resp = ui.interact(r, ui.scope_id().with(("export_cell", id)), sense);
                    let p = ui.painter_at(r.expand(4.0));
                    self.want_thumb(id);
                    let tex = self.thumbs.get(&id);
                    let (pic, tile) = match (format, padding, tex) {
                        (Some(f), Some(pad), Some(tex)) => paint_fitted(&p, r, tex, f, &pad),
                        _ => {
                            let pic = crate::library_view::paint_thumb(&p, r, tex, true);
                            (pic, pic)
                        }
                    };
                    let out = skip.contains(&id);
                    // with a format: the part kept, the rest dimmed; the signature goes in its corner
                    let mut signed = pic;
                    if let Some(f) = crop
                        && self.thumbs.contains_key(&id)
                    {
                        // at most a few placed per frame (each looks at the thumbnail)
                        let at = self.frame_at(id, f, placed < 4, &mut placed);
                        let b = crate::framing::frame_box(pic.width().round() as u32, pic.height().round() as u32, f.ratio(), at);
                        let kept = Rect::from_min_max(pic.lerp_inside(egui::vec2(b[0], b[1])), pic.lerp_inside(egui::vec2(b[2], b[3])));
                        for side in [Rect::from_min_max(pic.min, Pos2::new(kept.left(), pic.bottom())), Rect::from_min_max(Pos2::new(kept.right(), pic.top()), pic.max), Rect::from_min_max(Pos2::new(kept.left(), pic.top()), Pos2::new(kept.right(), kept.top())), Rect::from_min_max(Pos2::new(kept.left(), kept.bottom()), Pos2::new(kept.right(), pic.bottom()))] {
                            if side.width() > 0.5 && side.height() > 0.5 {
                                p.rect_filled(side, 0, Color32::from_black_alpha(140));
                            }
                        }
                        p.rect_stroke(kept, 0, Stroke::new(1.5, Color32::WHITE), egui::StrokeKind::Inside);
                        signed = kept;
                        if resp.dragged() && !out {
                            let d = resp.drag_delta();
                            let to = [at[0] + d.x / pic.width().max(1.0), at[1] + d.y / pic.height().max(1.0)];
                            // kept as the centre of a box that fits, so the next drag starts from it
                            let nb = crate::framing::frame_box(pic.width().round() as u32, pic.height().round() as u32, f.ratio(), to);
                            if let Some(photo) = self.photos.get(id) {
                                moved = Some((photo.key.clone(), [(nb[0] + nb[2]) / 2.0, (nb[1] + nb[3]) / 2.0]));
                            }
                        }
                        if resp.hovered() && !out {
                            ui.ctx().set_cursor_icon(if resp.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
                        }
                    }
                    if self.thumbs.contains_key(&id) {
                        paint_signature(&p, signed, &sig, logo.as_ref().map(|l| &l.1));
                    }
                    if out {
                        p.rect_filled(tile, 0, Color32::from_black_alpha(150));
                    }
                    if resp.hovered() {
                        p.rect_stroke(tile.expand(2.0), 3, Stroke::new(2.0, t().select_border), egui::StrokeKind::Outside);
                    }
                    // the check circle, top left
                    let dot = tile.left_top() + egui::vec2(14.0, 14.0);
                    if out {
                        p.circle(dot, 10.0, Color32::from_black_alpha(90), Stroke::new(1.5, Color32::WHITE));
                    } else {
                        p.circle_filled(dot, 10.0, t().accent);
                        p.text(dot, egui::Align2::CENTER_CENTER, icons::CHECK, egui::FontId::proportional(13.0), Color32::WHITE);
                    }
                    let tip = if out {
                        tr!("export-left-out")
                    } else if crop.is_some() {
                        tr!("export-leave-out-or-drag")
                    } else {
                        tr!("export-leave-out")
                    };
                    let resp = resp.on_hover_text(tip);
                    if resp.clicked() {
                        toggle = Some(id);
                    }
                }
            }
        });
        if let (Some(id), Some(st)) = (toggle, self.export.as_mut())
            && !st.skip.remove(&id)
        {
            st.skip.insert(id);
        }
        if let (Some((key, at)), Some(st)) = (moved, self.export.as_mut()) {
            st.frames.insert(key, at);
        }
    }

    /// Where picture `id`'s box goes for format `f`: where the user dragged it, else over its
    /// faces or subject, worked out from the thumbnail (when `may_place`; the middle until then).
    fn frame_at(&mut self, id: usize, f: crate::export::Format, may_place: bool, placed: &mut usize) -> [f32; 2] {
        let Some(key) = self.photos.get(id).map(|p| p.key.clone()) else { return [0.5, 0.5] };
        let Some(st) = self.export.as_ref() else { return [0.5, 0.5] };
        if let Some(at) = st.frames.get(&key).or_else(|| st.auto.get(&(key.clone(), f.id))) {
            return *at;
        }
        let Some(base) = self.thumb_base.get(&id).filter(|_| may_place) else { return [0.5, 0.5] };
        *placed += 1;
        let edits = self.edits(id);
        let (w, h) = crate::imaging::fit(base.width(), base.height(), 160);
        let small = image::imageops::resize(base, w, h, image::imageops::FilterType::Triangle);
        let edited = crate::imaging::apply_all(&small, &edits);
        let size = [base.width() as f32, base.height() as f32];
        let faces: Vec<[f32; 4]> = crate::commands::face_rects(&self.store, self.face_groups.index.as_deref(), &key)
            .into_iter()
            .filter_map(|r| crate::geometry::rect_to_edited(&edits, size, r))
            .collect();
        let at = crate::framing::auto_at(&edited, &faces, f.ratio());
        if let Some(st) = self.export.as_mut() {
            st.auto.insert((key, f.id), at);
        }
        at
    }
}

/// A copy as `framing::fit` makes it, drawn in `cell`: the background in the format's shape and
/// the whole picture on it. Gives where the picture and the whole copy are.
fn paint_fitted(p: &egui::Painter, cell: Rect, tex: &TextureHandle, f: crate::export::Format, pad: &crate::framing::Padding) -> (Rect, Rect) {
    let s = (cell.width() / f.width as f32).min(cell.height() / f.height as f32);
    let tile = Rect::from_center_size(cell.center(), egui::vec2(f.width as f32, f.height as f32) * s);
    let [w, h] = tex.size();
    // worked out for a large picture of that shape: a thumbnail is smaller than the format
    let ([cw, ch], [pw, ph]) = crate::framing::fit_sizes(w as u32 * 64, h as u32 * 64, f.width, f.height, pad.margin);
    let pic = Rect::from_center_size(tile.center(), egui::vec2(tile.width() * pw as f32 / cw as f32, tile.height() * ph as f32 / ch as f32));
    let [r, g, b] = pad.color;
    p.rect_filled(tile.translate(egui::vec2(2.0, 2.0)), 1, Color32::from_black_alpha(45));
    p.rect_filled(tile, 0, Color32::from_rgb(r, g, b));
    p.image(tex.id(), pic, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    p.rect_stroke(tile, 0, Stroke::new(1.0, t().border_strong), egui::StrokeKind::Outside);
    (pic, tile)
}

/// A format's name with its size.
fn format_label(f: &crate::export::Format) -> String {
    format!("{} ({} × {})", crate::labels::export_format(f.id), f.width, f.height)
}

fn heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(12.0);
    ui.label(RichText::new(text).size(15.0).strong().color(t().text_strong));
    ui.add_space(4.0);
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(t().text_weak));
}

fn percent(s: &str) -> Option<f64> {
    s.trim().trim_end_matches('%').trim().parse::<f64>().ok().map(|v| v / 100.0)
}

/// Nine squares for the nine places a signature can go; true when one was clicked.
fn anchor_picker(ui: &mut egui::Ui, anchor: &mut u8) -> bool {
    const CELL: Vec2 = egui::vec2(20.0, 14.0);
    const GAP: f32 = 2.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(CELL.x * 3.0 + GAP * 2.0, CELL.y * 3.0 + GAP * 2.0), Sense::hover());
    let mut changed = false;
    for k in 0..9u8 {
        let (col, row) = ((k % 3) as f32, (k / 3) as f32);
        let r = Rect::from_min_size(rect.min + egui::vec2(col * (CELL.x + GAP), row * (CELL.y + GAP)), CELL);
        let resp = ui.interact(r, ui.scope_id().with(("export_anchor", k)), Sense::click());
        let on = *anchor == k;
        let fill = if on { t().accent } else if resp.hovered() { t().surface_hover } else { t().surface };
        ui.painter().rect_filled(r, 2, fill);
        ui.painter().rect_stroke(r, 2, Stroke::new(1.0, t().border_strong), egui::StrokeKind::Inside);
        if resp.clicked() && !on {
            *anchor = k;
            changed = true;
        }
    }
    changed
}

/// The signature drawn on a picture shown at `pic`, the way `export::sign` will draw it.
fn paint_signature(p: &egui::Painter, pic: Rect, sig: &Signature, logo: Option<&TextureHandle>) {
    if !sig.shows() {
        return;
    }
    let short = pic.width().min(pic.height());
    let alpha = (sig.opacity.clamp(0.0, 1.0) * 255.0) as u8;
    if sig.use_logo {
        let Some(tex) = logo else { return };
        let [w, h] = tex.size();
        let s = sig.logo_size * short / w.max(h).max(1) as f32;
        let size = egui::vec2(w as f32 * s, h as f32 * s);
        let (x, y) = crate::decor::anchored(sig.anchor, (pic.width(), pic.height()), (size.x, size.y), short * 0.03);
        let r = Rect::from_min_size(pic.min + egui::vec2(x, y), size);
        p.image(tex.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::from_white_alpha(alpha));
        return;
    }
    let px = (sig.text_size * short).max(4.0);
    let [cr, cg, cb] = sig.color;
    let galley = p.layout_no_wrap(sig.text.trim().to_string(), egui::FontId::proportional(px), Color32::from_rgba_unmultiplied(cr, cg, cb, alpha));
    let (x, y) = crate::decor::anchored(sig.anchor, (pic.width(), pic.height()), (galley.size().x, galley.size().y), px * 0.6);
    let at = pic.min + egui::vec2(x, y);
    if sig.halo {
        let light = cr as u32 + cg as u32 + cb as u32 > 382;
        let shade = if light { Color32::from_black_alpha(alpha / 2) } else { Color32::from_white_alpha(alpha / 2) };
        let halo = p.layout_no_wrap(sig.text.trim().to_string(), egui::FontId::proportional(px), shade);
        let d = (px * 0.06).max(1.0);
        for off in [egui::vec2(d, d), egui::vec2(-d, d), egui::vec2(d, -d), egui::vec2(-d, -d)] {
            p.galley(at + off, halo.clone(), shade);
        }
    }
    p.galley(at, galley, Color32::WHITE);
}
