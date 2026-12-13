//! The Batch rename dialog (`Dialog::BatchRename`): find and replace in the names of many
//! pictures at once, with a live preview of every new name and what can't be renamed. The plan
//! and the renaming are core's `rename` (shared with the `preview_rename` / `rename_pictures`
//! commands); this is only the window's side. Opened from the picture menu (the selection) and
//! the folder menu (the folder's pictures).

use crate::app::*;
use crate::i18n::tr;
use crate::rename::{self, Plan, Problem, Role, Rule, Snapshot, Status};
use crate::theme::t;
use eframe::egui::{self, RichText};

/// The dialog's state.
pub struct BatchRename {
    /// The pictures chosen, by key.
    pub keys: Vec<String>,
    pub rule: Rule,
    /// The preset's name field.
    pub preset_name: String,
    /// The folders as read when the dialog opened (read again before renaming).
    pub snapshot: Snapshot,
    pub plan: Plan,
    planned: Option<Rule>,
    /// Showing the confirmation step.
    pub confirm: bool,
    pub error: String,
}

impl BatchRename {
    pub fn new(keys: Vec<String>, snapshot: Snapshot, rule: Rule) -> BatchRename {
        let mut st = BatchRename { keys, rule, preset_name: String::new(), snapshot, plan: Plan::default(), planned: None, confirm: false, error: String::new() };
        st.replan();
        st
    }

    /// Plan again when the rule changed (the preview follows each key typed).
    fn replan(&mut self) {
        if self.planned.as_ref() != Some(&self.rule) {
            self.plan = rename::plan(&self.keys, &self.rule, &self.snapshot);
            self.planned = Some(self.rule.clone());
        }
    }
}

/// How a file's new name is shown: its colour and the note after it.
fn row_look(role: Role, status: &Status) -> (egui::Color32, String) {
    let role_note = match role {
        Role::Picture => String::new(),
        Role::Companion => tr!("batch-rename-companion"),
        Role::Sidecar => tr!("batch-rename-sidecar"),
    };
    let join = |a: String, b: String| if a.is_empty() { b } else if b.is_empty() { a } else { format!("{a} · {b}") };
    match status {
        Status::Rename => (t().text, role_note),
        Status::CaseOnly => (t().accent, join(role_note, tr!("batch-rename-case"))),
        Status::Unchanged => (t().text_weak, join(role_note, tr!("batch-rename-unchanged-row"))),
        Status::Skipped(p) => (t().bad, join(role_note, p.text())),
    }
}

impl App {
    /// Open the Batch rename dialog for these pictures (sample and server pictures are left
    /// out: they are no files here).
    pub fn open_batch_rename(&mut self, keys: Vec<String>) {
        let keys: Vec<String> = keys.into_iter().filter(|k| !k.starts_with(crate::imaging::SAMPLE_PREFIX) && !crate::remote::is_remote(k)).collect();
        if keys.is_empty() {
            self.toast(tr!("batch-rename-no-files"));
            return;
        }
        let snapshot = rename::with_claims(self.lib.rename_snapshot(&rename::dirs_of(&keys)), &self.store);
        self.dialog = Some(Dialog::BatchRename(Box::new(BatchRename::new(keys, snapshot, Rule::default()))));
    }

    pub(crate) fn batch_rename_dialog(&mut self, ctx: &egui::Context, mut st: Box<BatchRename>) {
        let mut close = false;
        st.replan();
        let pictures = st.keys.len();
        #[allow(deprecated)]
        let modal = egui::Modal::new(egui::Id::new("batch-rename")).show(ctx, |ui| {
            let width = (ctx.content_rect().width() - 80.0).clamp(360.0, 680.0);
            ui.set_width(width);
            ui.heading(tr!("batch-rename-title"));
            ui.add_space(4.0);
            ui.label(RichText::new(tr!("batch-rename-intro", n = pictures, count = crate::app::fmt_count(pictures))).color(t().text_weak));
            ui.add_space(8.0);
            if st.confirm {
                self.batch_rename_confirm(ui, &mut st, &mut close);
                return;
            }
            self.batch_rename_presets(ui, &mut st);
            ui.add_space(6.0);
            egui::Grid::new("batch-rename-rule").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                ui.label(tr!("batch-rename-find"));
                let r = ui.add(egui::TextEdit::singleline(&mut st.rule.find).desired_width(width - 140.0));
                if ui.memory(|m| m.focused().is_none()) {
                    r.request_focus();
                }
                ui.end_row();
                ui.label(tr!("batch-rename-replace"));
                ui.add(egui::TextEdit::singleline(&mut st.rule.replace).desired_width(width - 140.0));
                ui.end_row();
            });
            ui.horizontal_wrapped(|ui| {
                let mut match_case = !st.rule.ignore_case;
                if ui.checkbox(&mut match_case, tr!("batch-rename-match-case")).changed() {
                    st.rule.ignore_case = !match_case;
                }
                ui.checkbox(&mut st.rule.lowercase_extension, tr!("batch-rename-lower-ext"));
                ui.checkbox(&mut st.rule.jpeg_to_jpg, tr!("batch-rename-jpeg")).on_hover_text(tr!("batch-rename-jpeg-hint"));
            });
            st.replan();
            ui.add_space(6.0);
            let c = st.plan.counts();
            let mut parts = vec![tr!("batch-rename-will", n = c.renamed, count = crate::app::fmt_count(c.renamed))];
            if c.unchanged > 0 {
                parts.push(tr!("batch-rename-unchanged", n = c.unchanged, count = crate::app::fmt_count(c.unchanged)));
            }
            if c.skipped > 0 {
                parts.push(tr!("batch-rename-skipped", n = c.skipped, count = crate::app::fmt_count(c.skipped)));
            }
            ui.label(RichText::new(parts.join(" · ")).strong());
            ui.add_space(4.0);
            Self::batch_rename_preview(ui, &st.plan, width);
            if !st.error.is_empty() {
                ui.colored_label(t().bad, st.error.as_str());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let can = c.renamed > 0;
                let button = ui.add_enabled(can, egui::Button::new(tr!("batch-rename-button")));
                let button = if st.rule.is_empty() { button.on_disabled_hover_text(tr!("batch-rename-nothing")) } else { button };
                if button.clicked() {
                    st.error.clear();
                    st.confirm = true;
                }
                if ui.button(tr!("button-cancel")).clicked() {
                    close = true;
                }
            });
        });
        if self.dialog.is_none() && !close && !modal.should_close() {
            self.dialog = Some(Dialog::BatchRename(st));
        }
    }

    /// The preset drop-down, its name, Save and Delete.
    fn batch_rename_presets(&mut self, ui: &mut egui::Ui, st: &mut BatchRename) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("batch-rename-preset"));
            let shown = if st.preset_name.trim().is_empty() { tr!("batch-rename-preset-none") } else { st.preset_name.clone() };
            let mut chosen = None;
            egui::ComboBox::from_id_salt("batch-rename-preset").selected_text(shown).width(180.0).show_ui(ui, |ui| {
                if self.store.rename_presets.is_empty() {
                    ui.weak(tr!("batch-rename-preset-empty"));
                }
                for p in &self.store.rename_presets {
                    if ui.selectable_label(p.name == st.preset_name, &p.name).clicked() {
                        chosen = Some(p.clone());
                    }
                }
            });
            if let Some(p) = chosen {
                st.preset_name = p.name;
                st.rule = p.rule;
            }
            ui.add(egui::TextEdit::singleline(&mut st.preset_name).hint_text(tr!("batch-rename-preset-name")).desired_width(150.0));
            let named = !st.preset_name.trim().is_empty();
            if ui.add_enabled(named && !st.rule.is_empty(), egui::Button::new(tr!("batch-rename-preset-save"))).clicked() {
                match rename::save_preset(&mut self.store.rename_presets, &st.preset_name, &st.rule) {
                    Ok(()) => {
                        self.dirty = true;
                        st.preset_name = st.preset_name.trim().to_string();
                        self.toast(tr!("batch-rename-preset-saved", name = st.preset_name.as_str()));
                    }
                    Err(e) => st.error = e,
                }
            }
            let exists = rename::find_preset(&self.store.rename_presets, &st.preset_name).is_some();
            if exists && ui.button(tr!("batch-rename-preset-delete")).clicked() {
                let name = st.preset_name.trim().to_lowercase();
                self.store.rename_presets.retain(|p| p.name.to_lowercase() != name);
                self.dirty = true;
                st.preset_name.clear();
            }
        });
    }

    /// Every file of the plan: its name now, its new name, and a note (companion, sidecar,
    /// only the case, why it stays). Only the rows in view are laid out.
    fn batch_rename_preview(ui: &mut egui::Ui, plan: &Plan, width: f32) {
        let row_h = ui.text_style_height(&egui::TextStyle::Body) + 4.0;
        let col = ((width - 40.0) / 3.0).max(80.0);
        egui::Frame::new().fill(t().surface).corner_radius(6.0).inner_margin(6.0).show(ui, |ui| {
            egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show_rows(ui, row_h, plan.rows.len(), |ui, range| {
                for r in &plan.rows[range] {
                    let (colour, note) = row_look(r.role, &r.status);
                    let indent = if r.role == Role::Picture { 0.0 } else { 14.0 };
                    ui.horizontal(|ui| {
                        ui.set_height(row_h);
                        ui.add_space(indent);
                        let from = RichText::new(r.from_name()).color(if r.role == Role::Picture { t().text } else { t().text_weak });
                        // a column of fixed width, the name at its left
                        let cell = |ui: &mut egui::Ui, w: f32, text: RichText| {
                            ui.allocate_ui_with_layout(egui::vec2(w, row_h), egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                ui.set_width(w);
                                ui.add(egui::Label::new(text).truncate())
                            })
                            .inner
                        };
                        cell(ui, col - indent, from).on_hover_text(&r.from);
                        ui.label(RichText::new("→").color(t().text_weak));
                        let to = if r.status.moves() { r.to_name() } else { r.from_name() };
                        cell(ui, col, RichText::new(to).color(colour));
                        if !note.is_empty() {
                            ui.add(egui::Label::new(RichText::new(note).size(12.0).color(colour)).truncate());
                        }
                    });
                }
            });
        });
    }

    /// The question before renaming, and the renaming.
    fn batch_rename_confirm(&mut self, ui: &mut egui::Ui, st: &mut BatchRename, close: &mut bool) {
        let c = st.plan.counts();
        ui.label(RichText::new(tr!("batch-rename-confirm", n = c.renamed, count = crate::app::fmt_count(c.renamed))).strong());
        ui.label(RichText::new(tr!("batch-rename-confirm-safe")).color(t().text_weak));
        if c.skipped > 0 {
            ui.label(RichText::new(tr!("batch-rename-confirm-skipped", n = c.skipped, count = crate::app::fmt_count(c.skipped))).color(t().bad));
        }
        if !st.error.is_empty() {
            ui.colored_label(t().bad, st.error.as_str());
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(tr!("batch-rename-button")).clicked() {
                match self.run_batch_rename(st) {
                    Ok(()) => *close = true,
                    Err(e) => {
                        st.error = e;
                        st.confirm = false;
                    }
                }
            }
            if ui.button(tr!("batch-rename-back")).clicked() {
                st.confirm = false;
            }
        });
    }

    /// Rename what the preview shows, after reading the folders again: a plan that came out
    /// different (a file changed or appeared meanwhile) is shown again instead.
    fn run_batch_rename(&mut self, st: &mut BatchRename) -> Result<(), String> {
        let snapshot = rename::with_claims(self.lib.rename_snapshot(&rename::dirs_of(&st.keys)), &self.store);
        let fresh = rename::plan(&st.keys, &st.rule, &snapshot);
        if fresh.fingerprint() != st.plan.fingerprint() {
            st.snapshot = snapshot;
            st.plan = fresh;
            return Err(tr!("batch-rename-changed"));
        }
        let ex = rename::apply(self, &st.plan.moves(), None, &mut |_, _| {});
        if let Some(text) = rename::stranded_text(&ex) {
            self.error(text);
        }
        if ex.done.is_empty() {
            return Err(ex.error.unwrap_or_default());
        }
        if let Some(e) = ex.error {
            self.error(e);
        }
        let n = ex.done.len();
        if let Some(transaction) = ex.transaction {
            self.undoable(tr!("batch-rename-done", n = n, count = crate::app::fmt_count(n)), Undo::Renamed { transaction, accept_sidecars: false });
        }
        Ok(())
    }

    /// Put back the files of a batch rename (Undo), by its transaction: refused, changing
    /// nothing, when a file changed or was replaced, or an old name was taken meanwhile. XMP
    /// sidecars written since are put back only when the user says so (a second Undo).
    pub fn undo_batch_rename(&mut self, transaction: String, accept_sidecars: bool) {
        let ex = match rename::undo(self, &transaction, accept_sidecars, &mut |_, _| {}) {
            Ok(ex) => ex,
            Err(crate::rename_tx::Refused::No(e)) => return self.error(e),
            Err(crate::rename_tx::Refused::ModifiedSidecars(list)) => {
                let names: Vec<String> = list.iter().take(5).map(|p| crate::files::name_of(p)).collect();
                let n = list.len();
                let names = names.join(", ");
                self.undoable(tr!("batch-rename-undo-sidecars", n = n, names = names), Undo::Renamed { transaction, accept_sidecars: true });
                return;
            }
        };
        if let Some(text) = rename::stranded_text(&ex) {
            self.error(text);
        }
        if let Some(e) = ex.error {
            self.error(e);
        } else {
            let n = ex.done.len();
            self.toast(tr!("batch-rename-undone", n = n, count = crate::app::fmt_count(n)));
        }
    }
}
