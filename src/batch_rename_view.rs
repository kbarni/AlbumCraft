//! The Batch rename dialog (`Dialog::BatchRename`): find and replace in the names of many
//! pictures at once, or name them by their camera's numbering, with a live preview of every new
//! name and what can't be renamed. The plan and the renaming are core's `rename` and
//! `camera_numbers` (shared with the `preview_rename` / `rename_pictures` commands); this is only
//! the window's side. Opened from the picture menu (the selection) and the folder menu (the
//! folder's pictures).

use crate::app::*;
use crate::camera_numbers::{self as cameras, Counter, Facts, Learned, Numbered, Profile};
use crate::i18n::tr;
use crate::rename::{self, Plan, Role, Rule, Snapshot, Status};
use crate::theme::t;
use eframe::egui::{self, RichText};
use std::collections::HashMap;

/// The dialog's state.
pub struct BatchRename {
    /// The pictures chosen, by key.
    pub keys: Vec<String>,
    pub rule: Rule,
    /// Naming by a camera's numbering rather than find and replace.
    pub camera_mode: bool,
    /// The preset's name field.
    pub preset_name: String,
    /// The folders as read when the dialog opened (read again before renaming).
    pub snapshot: Snapshot,
    /// The pictures' camera facts, read the first time camera numbering is chosen.
    pub facts: Option<HashMap<String, Facts>>,
    /// The cycle the user gave the batch's first picture (None: from the counter).
    pub start_cycle: Option<u32>,
    /// The user looked at the cycle the numbering doubts.
    pub cycle_checked: bool,
    pub plan: Plan,
    pub numbered: Option<Numbered>,
    planned: Option<(Rule, Option<u32>, Option<Profile>)>,
    /// A camera profile being made or changed (the editor replaces the preview).
    pub editing: Option<Editing>,
    /// What learning the counter from these pictures found, shown until used or dismissed.
    pub learned: Option<Learned>,
    /// The user looked at the doubts of what was learned.
    pub learned_checked: bool,
    /// Showing the confirmation step.
    pub confirm: bool,
    pub error: String,
}

/// The camera editor's fields.
pub struct Editing {
    pub profile: Profile,
    /// The patterns as typed, separated by commas.
    pub patterns: String,
    /// The counter's fields (set by hand).
    pub cycle: u32,
    pub frame: u32,
}

impl Editing {
    fn of(profile: Profile) -> Editing {
        let patterns = profile.patterns.join(", ");
        let (cycle, frame) = profile.counter.map(|c| (c.cycle, c.frame)).unwrap_or((profile.first_cycle, 0));
        Editing { profile, patterns, cycle, frame }
    }

    /// The profile with the patterns typed.
    fn profile(&self) -> Profile {
        let mut p = self.profile.clone();
        p.patterns = self.patterns.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        p
    }
}

impl BatchRename {
    pub fn new(keys: Vec<String>, snapshot: Snapshot, rule: Rule) -> BatchRename {
        let mut st = BatchRename {
            camera_mode: rule.camera.is_some(),
            keys,
            rule,
            preset_name: String::new(),
            snapshot,
            facts: None,
            start_cycle: None,
            cycle_checked: false,
            learned_checked: false,
            plan: Plan::default(),
            numbered: None,
            planned: None,
            editing: None,
            learned: None,
            confirm: false,
            error: String::new(),
        };
        st.replan(&[]);
        st
    }

    /// The camera chosen, if camera numbering is.
    fn profile<'a>(&self, profiles: &'a [Profile]) -> Option<&'a Profile> {
        let id = self.rule.camera.filter(|_| self.camera_mode)?;
        profiles.iter().find(|p| p.id == id)
    }

    /// Plan again when the rule, the cycle or the camera changed (the preview follows each key
    /// typed).
    fn replan(&mut self, profiles: &[Profile]) {
        let profile = self.profile(profiles).cloned();
        let key = (self.rule.clone(), self.start_cycle, profile.clone());
        if self.planned.as_ref() == Some(&key) {
            return;
        }
        match profile.filter(|p| p.check().is_ok()) {
            Some(p) if self.camera_mode => {
                let facts = self.facts.clone().unwrap_or_default();
                let (plan, numbered) = cameras::plan(&p, &self.keys, &self.rule, &self.snapshot, &facts, self.start_cycle);
                if self.numbered.as_ref().map(|n| (&n.doubts, n.start_cycle)) != Some((&numbered.doubts, numbered.start_cycle)) {
                    self.cycle_checked = false;
                }
                self.plan = plan;
                self.numbered = Some(numbered);
            }
            _ if self.camera_mode => {
                self.plan = Plan::default();
                self.numbered = None;
            }
            _ => {
                let mut rule = self.rule.clone();
                rule.camera = None;
                self.plan = rename::plan(&self.keys, &rule, &self.snapshot);
                self.numbered = None;
            }
        }
        self.planned = Some(key);
    }

    /// Open the camera editor on this profile.
    pub fn edit_camera(&mut self, profile: Profile) {
        self.editing = Some(Editing::of(profile));
    }

    /// What the confirmation stands for: the plan, and with camera numbering the camera and its
    /// counter's outcome (`camera_numbers::fingerprint`): renaming finds it again or shows the new
    /// preview.
    fn approval(&self, profiles: &[cameras::Profile]) -> String {
        let camera = self.rule.camera.filter(|_| self.camera_mode).and_then(|id| profiles.iter().find(|p| p.id == id));
        match (camera, &self.numbered) {
            (Some(p), Some(n)) => cameras::fingerprint(&self.plan, p, n),
            _ => self.plan.fingerprint(),
        }
    }

    /// The numbering needs the user to look at the cycle, and they haven't yet.
    fn cycle_unchecked(&self) -> bool {
        self.camera_mode && self.numbered.as_ref().is_some_and(|n| !n.doubts.is_empty()) && !self.cycle_checked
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

/// "Counter: cycle 1, frame 8333 (May 1, 2024)", or that it is not set.
pub(crate) fn counter_text(c: Option<Counter>) -> String {
    match c {
        None => tr!("batch-camera-counter-none"),
        Some(c) => {
            let (cycle, frame) = (c.cycle.to_string(), c.frame.to_string());
            match c.taken {
                Some(ts) => tr!("batch-camera-counter-date", cycle = cycle, frame = frame, date = crate::library::fmt_date(ts)),
                None => tr!("batch-camera-counter", cycle = cycle, frame = frame),
            }
        }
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

    /// Camera numbering chosen: read the pictures' cameras once, and choose the profile they
    /// point to when nothing is chosen yet.
    fn batch_rename_use_cameras(&mut self, st: &mut BatchRename) {
        if st.facts.is_none() {
            st.facts = Some(self.lib.camera_facts(&rename::with_companions(&st.keys, &st.snapshot)));
        }
        if st.rule.camera.is_none_or(|id| !self.store.camera_profiles.iter().any(|p| p.id == id)) {
            let facts: Vec<Facts> = st.facts.iter().flat_map(|f| f.values().cloned()).collect();
            st.rule.camera = cameras::suggest(&self.store.camera_profiles, &facts).or_else(|| (self.store.camera_profiles.len() == 1).then(|| self.store.camera_profiles[0].id));
        }
    }

    pub(crate) fn batch_rename_dialog(&mut self, ctx: &egui::Context, mut st: Box<BatchRename>) {
        let mut close = false;
        if st.camera_mode && st.facts.is_none() {
            self.batch_rename_use_cameras(&mut st);
        }
        st.replan(&self.store.camera_profiles);
        let pictures = st.keys.len();
        #[allow(deprecated)]
        let modal = egui::Modal::new(egui::Id::new("batch-rename")).show(ctx, |ui| {
            let width = (ctx.content_rect().width() - 80.0).clamp(360.0, 680.0);
            ui.set_width(width);
            ui.heading(tr!("batch-rename-title"));
            ui.add_space(4.0);
            let count = crate::app::fmt_count(pictures);
            let intro = if st.camera_mode { tr!("batch-rename-intro-camera", n = pictures, count = count) } else { tr!("batch-rename-intro", n = pictures, count = count) };
            ui.label(RichText::new(intro).color(t().text_weak));
            ui.add_space(8.0);
            if st.confirm {
                self.batch_rename_confirm(ui, &mut st, &mut close);
                return;
            }
            if st.editing.is_some() {
                self.batch_camera_editor(ui, &mut st, width);
                return;
            }
            self.batch_rename_presets(ui, &mut st);
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.selectable_label(!st.camera_mode, tr!("batch-rename-mode-replace")).clicked() {
                    st.camera_mode = false;
                    st.rule.camera = None;
                }
                if ui.selectable_label(st.camera_mode, tr!("batch-rename-mode-camera")).clicked() && !st.camera_mode {
                    st.camera_mode = true;
                    self.batch_rename_use_cameras(&mut st);
                }
            });
            ui.add_space(4.0);
            if st.camera_mode {
                self.batch_camera_section(ui, &mut st, width);
            } else {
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
            }
            ui.horizontal_wrapped(|ui| {
                if !st.camera_mode {
                    let mut match_case = !st.rule.ignore_case;
                    if ui.checkbox(&mut match_case, tr!("batch-rename-match-case")).changed() {
                        st.rule.ignore_case = !match_case;
                    }
                }
                ui.checkbox(&mut st.rule.lowercase_extension, tr!("batch-rename-lower-ext"));
                ui.checkbox(&mut st.rule.jpeg_to_jpg, tr!("batch-rename-jpeg")).on_hover_text(tr!("batch-rename-jpeg-hint"));
            });
            st.replan(&self.store.camera_profiles);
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
                let can = c.renamed > 0 && !st.cycle_unchecked();
                let button = ui.add_enabled(can, egui::Button::new(tr!("batch-rename-button")));
                let button = if st.cycle_unchecked() {
                    button.on_disabled_hover_text(tr!("batch-camera-check-first"))
                } else if st.rule.is_empty() {
                    button.on_disabled_hover_text(tr!("batch-rename-nothing"))
                } else {
                    button
                };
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

    /// Camera numbering: the camera, its counter, the cycle the batch starts in, and learning
    /// the counter from these pictures.
    fn batch_camera_section(&mut self, ui: &mut egui::Ui, st: &mut BatchRename, width: f32) {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("batch-camera-label"));
            let chosen = st.profile(&self.store.camera_profiles).map(|p| p.name.clone()).unwrap_or_else(|| tr!("batch-camera-none"));
            let mut pick = None;
            egui::ComboBox::from_id_salt("batch-camera").selected_text(chosen).width(200.0).show_ui(ui, |ui| {
                for p in &self.store.camera_profiles {
                    if ui.selectable_label(st.rule.camera == Some(p.id), &p.name).clicked() {
                        pick = Some(p.id);
                    }
                }
            });
            if let Some(id) = pick {
                st.rule.camera = Some(id);
                st.start_cycle = None;
                st.learned = None;
            }
            if let Some(p) = st.profile(&self.store.camera_profiles)
                && ui.button(tr!("batch-camera-edit")).clicked()
            {
                st.editing = Some(Editing::of(p.clone()));
            }
            if ui.button(tr!("batch-camera-new")).clicked() {
                let mut p = Profile::default();
                // the pictures' camera, as a start
                if let Some(f) = st.facts.as_ref().and_then(|f| f.values().find(|f| f.model.is_some())) {
                    p.make = f.make.clone().unwrap_or_default();
                    p.model = f.model.clone().unwrap_or_default();
                    p.serial = f.serial.clone().unwrap_or_default();
                    p.name = p.model.clone();
                }
                st.editing = Some(Editing::of(p));
            }
        });
        let Some(profile) = st.profile(&self.store.camera_profiles).cloned() else {
            ui.label(RichText::new(tr!("batch-camera-no-profiles")).color(t().text_weak));
            return;
        };
        if let Err(e) = profile.check() {
            ui.colored_label(t().bad, e);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(counter_text(profile.counter)).color(t().text_weak));
            if ui.small_button(tr!("batch-camera-learn")).clicked() {
                let facts = st.facts.clone().unwrap_or_default();
                st.learned = Some(cameras::learn(&profile, &st.keys, &facts, st.start_cycle));
                st.learned_checked = false;
            }
        });
        if let Some(l) = st.learned.clone() {
            self.batch_camera_learned(ui, st, &profile, &l);
        }
        let numbered = st.numbered.clone().unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.label(tr!("batch-camera-start"));
            let mut cycle = st.start_cycle.unwrap_or(numbered.start_cycle);
            let max = 10u32.saturating_pow(profile.cycle_digits).saturating_sub(1);
            if ui.add(egui::DragValue::new(&mut cycle).range(0..=max)).changed() {
                st.start_cycle = Some(cycle);
            }
            if st.start_cycle.is_some() {
                if ui.small_button(tr!("batch-camera-start-auto")).on_hover_text(tr!("batch-camera-start-auto-hint")).clicked() {
                    st.start_cycle = None;
                }
            } else if profile.counter.is_some() {
                ui.label(RichText::new(tr!("batch-camera-from-counter")).color(t().text_weak));
            }
            if let Some(((c0, _), (c1, _))) = numbered.span
                && c1 > c0
            {
                ui.label(RichText::new(tr!("batch-camera-span", first = c0.to_string(), last = c1.to_string())).color(t().text_weak));
            }
        });
        if !numbered.doubts.is_empty() {
            for d in &numbered.doubts {
                ui.add(egui::Label::new(RichText::new(d.text()).color(t().accent)).wrap());
            }
            ui.checkbox(&mut st.cycle_checked, tr!("batch-camera-checked"));
        }
        let _ = width;
    }

    /// What learning found, and Use this counter.
    fn batch_camera_learned(&mut self, ui: &mut egui::Ui, st: &mut BatchRename, profile: &Profile, l: &Learned) {
        egui::Frame::new().fill(t().surface).corner_radius(6.0).inner_margin(6.0).show(ui, |ui| {
            match l.counter {
                Some(c) => {
                    let other = l.other_names + l.other_camera;
                    let text = tr!(
                        "batch-camera-learned",
                        cycle = c.cycle.to_string(),
                        frame = c.frame.to_string(),
                        renamed = l.renamed,
                        camera = l.camera_named,
                        other = other
                    );
                    ui.add(egui::Label::new(text).wrap());
                }
                None => {
                    ui.label(tr!("batch-camera-learned-nothing"));
                }
            }
            for d in &l.doubts {
                ui.add(egui::Label::new(RichText::new(d.text()).color(t().accent)).wrap());
            }
            if !l.doubts.is_empty() {
                ui.checkbox(&mut st.learned_checked, tr!("batch-camera-checked-counter"));
            }
            let usable = l.doubts.is_empty() || st.learned_checked;
            ui.horizontal(|ui| {
                if let Some(c) = l.counter
                    && ui.add_enabled(usable, egui::Button::new(tr!("batch-camera-use-counter"))).clicked()
                {
                    cameras::set_counter(&mut self.store.camera_profiles, profile.id, Some(c), "learned");
                    self.dirty = true;
                    self.toast(tr!("batch-camera-counter-set", cycle = c.cycle.to_string(), frame = c.frame.to_string()));
                    st.learned = None;
                }
                if ui.button(tr!("button-cancel")).clicked() {
                    st.learned = None;
                }
            });
        });
    }

    /// The camera editor: what the camera is, its names, how names are made, and its counter.
    fn batch_camera_editor(&mut self, ui: &mut egui::Ui, st: &mut BatchRename, width: f32) {
        let Some(ed) = st.editing.as_mut() else { return };
        let field = width - 170.0;
        egui::Grid::new("batch-camera-editor").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
            ui.label(tr!("batch-camera-name"));
            ui.add(egui::TextEdit::singleline(&mut ed.profile.name).desired_width(field));
            ui.end_row();
            ui.label(tr!("batch-camera-make"));
            ui.add(egui::TextEdit::singleline(&mut ed.profile.make).desired_width(field));
            ui.end_row();
            ui.label(tr!("batch-camera-model"));
            ui.add(egui::TextEdit::singleline(&mut ed.profile.model).desired_width(field));
            ui.end_row();
            ui.label(tr!("batch-camera-serial"));
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut ed.profile.serial).desired_width(field - 150.0));
                if let Some(f) = st.facts.as_ref().and_then(|f| f.values().find(|f| f.model.is_some())).cloned()
                    && ui.small_button(tr!("batch-camera-from-pictures")).clicked()
                {
                    ed.profile.make = f.make.unwrap_or_default();
                    ed.profile.model = f.model.unwrap_or_default();
                    ed.profile.serial = f.serial.unwrap_or_default();
                }
            });
            ui.end_row();
            ui.label(tr!("batch-camera-patterns"));
            ui.add(egui::TextEdit::singleline(&mut ed.patterns).desired_width(field)).on_hover_text(tr!("batch-camera-patterns-hint"));
            ui.end_row();
            ui.label(tr!("batch-camera-prefix"));
            ui.add(egui::TextEdit::singleline(&mut ed.profile.prefix).desired_width(field));
            ui.end_row();
            ui.label(tr!("batch-camera-cycle-digits"));
            ui.horizontal(|ui| {
                ui.add(egui::DragValue::new(&mut ed.profile.cycle_digits).range(1..=4));
                ui.label(tr!("batch-camera-first-cycle"));
                ui.add(egui::DragValue::new(&mut ed.profile.first_cycle).range(0..=9999));
            });
            ui.end_row();
        });
        let p = ed.profile();
        ui.add_space(4.0);
        match p.check() {
            Ok(()) => {
                let digits = p.frame_digits() as usize;
                let frame = 8333 % 10u32.saturating_pow(p.frame_digits()).max(1);
                let from = p.patterns.first().map(|pat| {
                    let mut f = format!("{frame:0digits$}").chars().collect::<Vec<_>>().into_iter();
                    pat.chars().map(|c| if c == '#' { f.next().unwrap_or('0') } else { c }).collect::<String>()
                });
                let cycle = p.first_cycle.saturating_add(1);
                if let (Some(from), Ok(to)) = (from, p.name_of(cycle, frame)) {
                    ui.label(RichText::new(tr!("batch-camera-example", from = from, to = to)).color(t().text_weak));
                }
            }
            Err(e) => {
                ui.colored_label(t().bad, e);
            }
        }
        // the counter, by hand (only for a saved camera)
        if p.id != 0 {
            ui.add_space(4.0);
            ui.label(RichText::new(counter_text(p.counter)).color(t().text_weak));
            ui.horizontal_wrapped(|ui| {
                ui.label(tr!("batch-camera-set-counter"));
                ui.label(tr!("batch-camera-cycle"));
                ui.add(egui::DragValue::new(&mut ed.cycle).range(0..=9999));
                ui.label(tr!("batch-camera-frame"));
                ui.add(egui::DragValue::new(&mut ed.frame).range(0..=p.max_frame()));
                if ui.button(tr!("batch-camera-set")).clicked() {
                    let c = Counter { cycle: ed.cycle, frame: ed.frame, taken: None };
                    cameras::set_counter(&mut self.store.camera_profiles, p.id, Some(c), "set");
                    ed.profile.counter = Some(c);
                    self.dirty = true;
                }
                if p.counter.is_some() && ui.button(tr!("batch-camera-clear-counter")).clicked() {
                    cameras::set_counter(&mut self.store.camera_profiles, p.id, None, "set");
                    ed.profile.counter = None;
                    self.dirty = true;
                }
            });
        }
        if !st.error.is_empty() {
            ui.colored_label(t().bad, st.error.as_str());
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.add_enabled(p.check().is_ok(), egui::Button::new(tr!("batch-camera-save"))).clicked() {
                match cameras::save(&mut self.store.camera_profiles, p.clone()) {
                    Ok(id) => {
                        self.dirty = true;
                        st.rule.camera = Some(id);
                        st.editing = None;
                        st.error.clear();
                    }
                    Err(e) => st.error = e,
                }
            }
            if p.id != 0 && ui.button(tr!("batch-camera-delete")).clicked() {
                self.store.camera_profiles.retain(|x| x.id != p.id);
                self.dirty = true;
                st.rule.camera = None;
                st.editing = None;
            }
            if ui.button(tr!("button-cancel")).clicked() {
                st.editing = None;
                st.error.clear();
            }
        });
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
                st.camera_mode = p.rule.camera.is_some();
                st.rule = p.rule;
                if st.camera_mode {
                    self.batch_rename_use_cameras(st);
                }
            }
            ui.add(egui::TextEdit::singleline(&mut st.preset_name).hint_text(tr!("batch-rename-preset-name")).desired_width(150.0));
            let named = !st.preset_name.trim().is_empty();
            if ui.add_enabled(named && !st.rule.is_empty(), egui::Button::new(tr!("batch-rename-preset-save"))).clicked() {
                let mut rule = st.rule.clone();
                if !st.camera_mode {
                    rule.camera = None;
                }
                match rename::save_preset(&mut self.store.rename_presets, &st.preset_name, &rule) {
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
        if let Some(n) = st.numbered.as_ref().filter(|_| st.camera_mode)
            && let Some(after) = n.after
        {
            ui.label(RichText::new(tr!("batch-camera-confirm-counter", cycle = after.cycle.to_string(), frame = after.frame.to_string())).color(t().text_weak));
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
    /// different (a file changed or appeared meanwhile) is shown again instead. With camera
    /// numbering, the camera's counter moves once the files are renamed.
    fn run_batch_rename(&mut self, st: &mut BatchRename) -> Result<(), String> {
        let snapshot = rename::with_claims(self.lib.rename_snapshot(&rename::dirs_of(&st.keys)), &self.store);
        let previous = std::mem::replace(&mut st.snapshot, snapshot);
        let before = st.approval(&self.store.camera_profiles);
        st.planned = None;
        st.replan(&self.store.camera_profiles);
        if st.approval(&self.store.camera_profiles) != before {
            return Err(tr!("batch-rename-changed"));
        }
        drop(previous);
        if st.cycle_unchecked() {
            return Err(tr!("batch-camera-check-first"));
        }
        let numbering = st.rule.camera.filter(|_| st.camera_mode).zip(st.numbered.as_ref());
        let ex = rename::apply_numbered(self, &st.plan, numbering);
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
    /// sidecars written since are put back only when the user says so (a second Undo). A
    /// camera's counter moved by the rename goes back in the same save.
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
            // the camera's counter went back with the files (`rename::undo`), when nothing moved it since
            let n = ex.done.len();
            self.toast(tr!("batch-rename-undone", n = n, count = crate::app::fmt_count(n)));
        }
    }
}
