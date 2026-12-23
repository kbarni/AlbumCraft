//! The import view's names (issue #12, phase 3): keep the card's names, a saved rename preset, a
//! camera's numbering, or a find and replace, with the extension options. Kept names without
//! extension options import as before (`Library::import`); anything else is a named import: the
//! plan (`import_plan`) is worked out off the window's thread as the choices change (an answer to
//! an older choice is dropped), each picture shows its new name or why it stays on the card, and
//! Import copies exactly that plan (`Library::import_named`, checked again by its fingerprint).
//! An import is not undone here: its receipt lists every copy.

use crate::app::{App, Dialog};
use crate::import_view::Importing;
use crate::i18n::tr;
use crate::import_plan::{Mode, Naming, Plan, Request};
use crate::import_view::ImportState;
use crate::theme::t;
use eframe::egui::{self, RichText};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// What a picture of the card becomes in the plan shown.
pub(crate) enum Row {
    /// Copied under this name.
    To(String),
    /// Left on the card, and why.
    Held(String),
}

/// The names part of the import view.
pub(crate) struct Named {
    pub naming: Naming,
    /// The saved rename presets' names and the camera profiles (id, name).
    pub presets: Vec<String>,
    pub profiles: Vec<(u32, String)>,
    /// The plan shown and the request it was made for.
    pub plan: Option<Box<Plan>>,
    pub plan_for: Option<Arc<Request>>,
    /// The plan shown is for the choices as they are, looked at once a frame (`look`): the
    /// tiles only ask this. Import itself compares again (`ready`, and the plan's fingerprint).
    pub current: bool,
    /// The request the choices ask for, and the choices it was made from.
    wanted: Option<(Choices, Option<Arc<Request>>)>,
    pub error: Option<String>,
    /// The request being planned, under the number `round`.
    pub asked: Option<Arc<Request>>,
    pub round: u64,
    /// The request as last seen, and when it changed (the plan waits until the choices rest).
    pub last: Option<Arc<Request>>,
    pub changed_at: f64,
    /// The user checked the camera numbering's doubts, and accepts that held-back pictures stay.
    pub confirmed: bool,
    pub accept_skips: bool,
    /// Each file of the card in the plan shown.
    pub rows: HashMap<String, Row>,
}

impl Named {
    pub fn from_store(store: &crate::library::Store) -> Named {
        Named {
            naming: Naming::default(),
            presets: store.rename_presets.iter().map(|p| p.name.clone()).collect(),
            profiles: store.camera_profiles.iter().map(|p| (p.id, p.name.clone())).collect(),
            plan: None,
            plan_for: None,
            current: false,
            wanted: None,
            error: None,
            asked: None,
            round: 0,
            last: None,
            changed_at: 0.0,
            confirmed: false,
            accept_skips: false,
            rows: HashMap::new(),
        }
    }

    /// The copies get other names than the card's: a named import.
    pub fn is_named(&self) -> bool {
        self.naming.mode != Mode::Keep || self.naming.lowercase_extension || self.naming.jpeg_to_jpg
    }

    fn set_plan(&mut self, plan: Option<Box<Plan>>) {
        let same = plan.as_ref().map(|p| p.fingerprint()) == self.plan.as_ref().map(|p| p.fingerprint());
        if !same {
            self.confirmed = false;
            self.accept_skips = false;
        }
        self.rows.clear();
        if let Some(p) = &plan {
            for g in &p.groups {
                for f in &g.files {
                    let row = match &g.skip {
                        None => Row::To(crate::files::name_of(&f.to)),
                        Some(r) => Row::Held(r.text()),
                    };
                    self.rows.insert(f.from.clone(), row);
                }
            }
        }
        self.plan = plan;
    }
}

/// All the view's choices that make a request, the checked pictures as a hash of the checks (a
/// card of 50,000 pictures: well under a millisecond, where their paths take six to copy).
#[derive(Clone, PartialEq)]
struct Choices {
    source: Option<PathBuf>,
    dest: Option<PathBuf>,
    naming: Naming,
    hide_dups: bool,
    items: u64,
    checked: u64,
}

impl Choices {
    fn of(st: &ImportState) -> Choices {
        use std::hash::Hasher;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        let mut bits = [0u8; 256];
        for part in st.checked.chunks(bits.len()) {
            for (b, c) in bits.iter_mut().zip(part) {
                *b = *c as u8;
            }
            h.write(&bits[..part.len()]);
        }
        Choices { source: st.source.clone(), dest: st.dest().ok(), naming: st.named.naming.clone(), hide_dups: st.hide_dups_on(), items: st.items_rev, checked: h.finish() }
    }
}

fn same(a: &Option<Arc<Request>>, b: &Option<Arc<Request>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b) || a == b,
        (a, b) => a.is_none() && b.is_none(),
    }
}

/// The request for the choices as they are, made again only when one changed, and whether the
/// plan shown is for it (`Named::current`). Once a frame, and after the names row changed them.
fn look(st: &mut ImportState) -> Option<Arc<Request>> {
    let choices = Choices::of(st);
    if st.named.wanted.as_ref().is_none_or(|w| w.0 != choices) {
        let req = request(st).map(Arc::new);
        // choices put back as they were: the plan's own request, so the next look is quick
        let req = if same(&req, &st.named.plan_for) { st.named.plan_for.clone() } else { req };
        st.named.wanted = Some((choices, req));
    }
    let req = st.named.wanted.as_ref().and_then(|w| w.1.clone());
    st.named.current = req.is_some() && same(&st.named.plan_for, &req);
    req
}

/// The named import the view's choices ask for (None: an ordinary import, or nothing chosen).
pub(crate) fn request(st: &ImportState) -> Option<Request> {
    if !st.named.is_named() {
        return None;
    }
    let source = st.source.as_ref()?;
    let dest = st.dest().ok()?;
    let files: Vec<String> = st.chosen().into_iter().filter_map(|i| st.items.get(i)).map(|c| c.path.clone()).collect();
    if files.is_empty() {
        return None;
    }
    Some(Request {
        source: source.to_string_lossy().into_owned(),
        destination: dest.to_string_lossy().into_owned(),
        files: Some(files),
        naming: st.named.naming.clone(),
        // pictures the library has are left out unless the user shows and checks them
        skip_duplicates: st.hide_dups_on(),
        ..Default::default()
    })
}

/// How many captures Import would copy now, when the plan shown is for the choices and approved
/// as far as the view asks (doubts confirmed, held-back pictures accepted).
pub(crate) fn ready(st: &ImportState) -> Option<usize> {
    let n = &st.named;
    let plan = n.plan.as_ref()?;
    if !n.current || plan.truncated || plan.totals.captures == 0 {
        return None;
    }
    if !plan.to_confirm().is_empty() && !n.confirmed {
        return None;
    }
    if plan.conflicts() > 0 && !n.accept_skips {
        return None;
    }
    Some(plan.totals.captures)
}

fn counter(c: Option<crate::camera_numbers::Counter>) -> String {
    c.map(|c| format!("{}/{:04}", c.cycle, c.frame)).unwrap_or_else(|| "–".into())
}

/// The names row of the bottom bar, and under it what the plan does.
pub(crate) fn naming_ui(ui: &mut egui::Ui, st: &mut ImportState) {
    let n = &mut st.named;
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tr!("import-names")).color(t().text_weak));
        let mode_text = |m: Mode| match m {
            Mode::Keep => tr!("import-names-keep"),
            Mode::Preset => tr!("import-names-preset"),
            Mode::Camera => tr!("import-names-camera"),
            Mode::Replace => tr!("import-names-replace"),
        };
        egui::ComboBox::from_id_salt("import_names").selected_text(mode_text(n.naming.mode)).show_ui(ui, |ui| {
            for m in [Mode::Keep, Mode::Preset, Mode::Camera, Mode::Replace] {
                ui.selectable_value(&mut n.naming.mode, m, mode_text(m));
            }
        });
        match n.naming.mode {
            Mode::Keep => {}
            Mode::Preset => {
                if n.presets.is_empty() {
                    ui.label(RichText::new(tr!("import-names-no-presets")).color(t().bad));
                } else {
                    let shown = if n.naming.preset.is_empty() { tr!("import-choose") } else { n.naming.preset.clone() };
                    egui::ComboBox::from_id_salt("import_preset").selected_text(shown).show_ui(ui, |ui| {
                        for p in &n.presets {
                            ui.selectable_value(&mut n.naming.preset, p.clone(), p);
                        }
                    });
                }
            }
            Mode::Camera => {
                if n.profiles.is_empty() {
                    ui.label(RichText::new(tr!("import-names-no-cameras")).color(t().bad));
                } else {
                    let shown = match n.naming.profile {
                        None => tr!("import-names-each-camera"),
                        Some(id) => n.profiles.iter().find(|p| p.0 == id).map(|p| p.1.clone()).unwrap_or_default(),
                    };
                    egui::ComboBox::from_id_salt("import_camera").selected_text(shown).show_ui(ui, |ui| {
                        ui.selectable_value(&mut n.naming.profile, None, tr!("import-names-each-camera"));
                        for (id, name) in &n.profiles {
                            ui.selectable_value(&mut n.naming.profile, Some(*id), name);
                        }
                    });
                }
            }
            Mode::Replace => {
                ui.add(egui::TextEdit::singleline(&mut n.naming.find).hint_text(tr!("import-names-find")).desired_width(110.0));
                ui.label(RichText::new("→").color(t().text_weak));
                ui.add(egui::TextEdit::singleline(&mut n.naming.replace).hint_text(tr!("import-names-replace-with")).desired_width(110.0));
                let mut case = !n.naming.ignore_case;
                if ui.checkbox(&mut case, tr!("import-names-match-case")).changed() {
                    n.naming.ignore_case = !case;
                }
            }
        }
        ui.checkbox(&mut n.naming.lowercase_extension, tr!("import-names-lower-ext"));
        ui.checkbox(&mut n.naming.jpeg_to_jpg, tr!("import-names-jpg"));
    });
    if !n.is_named() {
        return;
    }
    let wanted = look(st).is_some();
    let n = &mut st.named;
    let small = |text: String| RichText::new(text).size(12.5);
    if let Some(e) = &n.error {
        ui.label(small(e.clone()).color(t().bad));
        return;
    }
    let shown = n.plan.as_ref().filter(|_| n.current);
    let Some(plan) = shown else {
        if wanted {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(small(tr!("import-names-planning")).color(t().text_weak));
            });
        }
        return;
    };
    ui.horizontal_wrapped(|ui| {
        let t_ = &plan.totals;
        ui.label(small(tr!("import-names-summary", n = t_.captures, files = t_.files)).color(t().text_weak));
        if let Some((from, to)) = plan.copied().flat_map(|g| g.files.first()).map(|f| (crate::files::name_of(&f.from), crate::files::name_of(&f.to))).next() {
            ui.label(small(tr!("import-names-example", from = from, to = to)).color(t().text_strong));
        }
        for p in plan.profiles.iter().filter(|p| p.captures > 0) {
            let (before, after) = (counter(p.before), counter(p.after.or(p.before)));
            ui.label(small(tr!("import-names-counter", camera = p.name.clone(), before = before, after = after)).color(t().text_weak));
        }
        if t_.duplicates > 0 {
            ui.label(small(tr!("import-names-dups", n = t_.duplicates)).color(t().text_weak));
        }
    });
    let held = plan.conflicts();
    if held > 0 {
        let why = plan.groups.iter().find_map(|g| g.skip.as_ref().filter(|r| r.is_conflict())).map(|r| r.text()).unwrap_or_default();
        ui.label(small(tr!("import-names-held", n = held, why = why)).color(t().bad));
        ui.checkbox(&mut n.accept_skips, small(tr!("import-names-skip")));
    }
    for p in plan.profiles.iter().filter(|p| p.needs_confirmation()) {
        let doubts = crate::camera_numbers::doubts_text(&p.doubts);
        ui.label(small(tr!("import-names-doubts", camera = p.name.clone(), doubts = doubts)).color(t().bad));
    }
    if !plan.to_confirm().is_empty() {
        ui.checkbox(&mut n.confirmed, small(tr!("import-names-confirm")));
    }
    if plan.truncated {
        ui.label(small(tr!("import-truncated", n = crate::import::LIST_LIMIT)).color(t().bad));
    }
    ui.label(small(tr!("import-names-no-undo")).color(t().text_weak));
}

/// The new name of a picture of the card (or why it stays), for the preview panel and the grid.
pub(crate) fn row_of<'a>(st: &'a ImportState, path: &str) -> Option<&'a Row> {
    if !st.named.current || !st.named.is_named() {
        return None;
    }
    st.named.rows.get(path)
}

impl App {
    /// A named import committed (here: the import view or a command) or was recovered: its
    /// commits go into the library (counters, the new folder), saved, and the folders scanned.
    /// Whether the folders are being scanned again for it.
    pub(crate) fn import_ledger_tick(&mut self) -> bool {
        let generation = crate::import_tx::generation();
        if generation == self.import_gen || !self.persist {
            return false;
        }
        self.import_gen = generation;
        let Some(path) = crate::library::store_path() else { return false };
        let roots = self.store.roots.clone();
        if crate::import_tx::reconcile(&mut self.store, &path) > 0 {
            self.dirty = true;
            if self.store.roots != roots {
                self.rescan();
                return true;
            }
        }
        false
    }

    /// Each frame of the import view: ask for the plan once the choices rest for 300 ms.
    pub(crate) fn import_naming_tick(&mut self, now: f64) {
        let pictures = || -> Arc<Vec<(String, u64)>> { Arc::new(self.photos.iter().map(|p| (p.key.clone(), p.bytes)).collect()) };
        let file = if self.persist && !self.using_samples { crate::library::store_path() } else { None };
        let Some(st) = self.import.as_mut() else { return };
        let req = look(st);
        let n = &mut st.named;
        if !same(&req, &n.last) {
            n.last = req.clone();
            n.changed_at = now;
            n.error = None;
        }
        let Some(req) = req else { return };
        if n.current || n.asked.as_ref().is_some_and(|a| Arc::ptr_eq(a, &req) || **a == *req) {
            return;
        }
        if now - n.changed_at < 0.3 {
            self.ctx.request_repaint_after(std::time::Duration::from_millis(320));
            return;
        }
        // the sample pictures are not files: nothing to plan
        if self.using_samples {
            return;
        }
        n.round += 1;
        n.asked = Some(req.clone());
        let round = n.round;
        let lib = crate::import_plan::Library::of(&self.store, file, pictures(), &req.destination);
        self.lib.plan_import(round, (*req).clone(), lib);
    }

    pub(crate) fn on_import_plan(&mut self, round: u64, plan: Result<Box<Plan>, String>) {
        let Some(st) = self.import.as_mut() else { return };
        let n = &mut st.named;
        if round != n.round {
            return; // an answer to older choices
        }
        n.plan_for = n.asked.take();
        match plan {
            Ok(p) => {
                n.error = None;
                n.set_plan(Some(p));
            }
            Err(e) => {
                n.error = Some(e);
                n.set_plan(None);
            }
        }
    }

    /// Import: copy the plan shown, as approved.
    pub(crate) fn start_named_import(&mut self) {
        let Some(st) = self.import.as_ref() else { return };
        let (Some(req), Some(captures), Some(plan)) = (request(st), ready(st), st.named.plan.as_ref()) else { return };
        // the choices compared here once more, whatever the last frame found
        if st.named.plan_for.as_deref() != Some(&req) {
            return;
        }
        let approval = crate::import_tx::Approval {
            fingerprint: plan.fingerprint(),
            confirmed: if st.named.confirmed { plan.to_confirm() } else { vec![] },
            accept_skips: st.named.accept_skips,
            request_id: None,
        };
        let dest = PathBuf::from(&req.destination);
        let pictures = Arc::new(self.photos.iter().map(|p| (p.key.clone(), p.bytes)).collect());
        let lib = crate::import_plan::Library::of(&self.store, crate::library::store_path(), pictures, &req.destination);
        self.store.import_to = Some(st.dest_root.clone());
        self.dirty = true;
        let stop = Arc::new(AtomicBool::new(false));
        self.lib.import_named(req, approval, lib, self.store.imports.clone(), stop.clone());
        self.importing = Some(Importing { done: 0, total: captures, stop });
        self.leave_import();
        self.toast(tr!("import-started", n = captures, path = dest.display().to_string()));
    }

    /// A named import ended: its commits are in the library (counters, the folder), the new
    /// folder is shown, and what did not go as planned is told.
    pub(crate) fn on_import_named(&mut self, dest: PathBuf, result: Result<Box<crate::import_tx::Receipt>, String>, plan: Option<Box<Plan>>) {
        self.importing = None;
        let rescanned = self.import_ledger_tick();
        let r = match result {
            Ok(r) => r,
            Err(e) => {
                let mut text = tr!("import-named-failed", error = e);
                if let Some(p) = plan {
                    text += &format!("\n\n{}", tr!("import-names-summary", n = p.totals.captures, files = p.totals.files));
                }
                self.dialog = Some(Dialog::Info { title: tr!("bar-import"), text });
                return;
            }
        };
        let captures = r.committed.len();
        if captures > 0 {
            self.show_after_scan = Some(dest.clone());
            if !rescanned {
                self.rescan();
            }
        }
        let mut text = tr!("import-named-done", n = captures, files = r.files(), path = dest.display().to_string());
        let held = r.outcomes.iter().filter(|o| o.outcome != "committed").count();
        if held > 0 {
            text += &format!(" {}", tr!("import-named-held", n = held));
        }
        let trouble = r.status != crate::import_tx::Status::Complete || !r.attention.is_empty();
        if let Some(m) = &r.message {
            text += &format!("\n\n{m}");
        }
        for a in &r.attention {
            text += &format!("\n{a}");
        }
        if trouble || captures == 0 {
            text += &format!("\n\n{}", tr!("import-names-no-undo"));
            if self.dialog.is_none() {
                self.dialog = Some(Dialog::Info { title: tr!("bar-import"), text });
                return;
            }
        }
        self.toast(text);
    }
}

impl App {
    /// For `--screenshot` with ALBUMCRAFT_SHOT_VIEW=import: the card's pictures named by a camera's
    /// numbering across its counter's end, a name taken in the folder, the pictures the library
    /// has left out (a made-up plan: the sample pictures are not files).
    pub(crate) fn demo_naming(&mut self) {
        use crate::camera_numbers::{Counter, Doubt};
        use crate::import_plan::{Cameras, File, Group, Known, ProfilePlan, Reason, Resolved, Totals};
        let Some(st) = self.import.as_mut() else { return };
        // two cameras on one card, each capture numbered by its own: a Nikon going round from
        // 9999 to 0001 (one name already in the folder), a Canon whose counter was never set
        st.named.profiles = vec![(7, "Nikon Z 8".into()), (8, "Canon EOS R5".into())];
        st.named.naming = Naming { mode: Mode::Camera, profile: None, lowercase_extension: true, ..Default::default() };
        let Some(req) = request(st) else { return };
        let dest = req.destination.clone();
        let chosen: Vec<usize> = st.chosen();
        let mut groups = vec![];
        let mut nikon = (1u32, 9996u32);
        let mut canon = (1u32, 412u32);
        let (mut on_nikon, mut on_canon) = (0, 0);
        for (id, &i) in chosen.iter().enumerate() {
            let Some(c) = st.items.get(i) else { continue };
            let is_canon = id >= 7;
            let skip = (id == 4).then_some(Reason::Taken);
            let (frame, prefix, profile) = if is_canon { (&mut canon, "R5A", 8) } else { (&mut nikon, "DZZ30", 7) };
            let place = Counter { cycle: frame.0, frame: frame.1, taken: Some(c.taken) };
            let to = format!("{dest}/{prefix}{}{:04}.jpg", frame.0, frame.1);
            if skip.is_none() {
                *frame = if frame.1 == 9999 { (frame.0 + 1, 1) } else { (frame.0, frame.1 + 1) };
                if is_canon {
                    on_canon += 1;
                } else {
                    on_nikon += 1;
                }
            }
            groups.push(Group {
                id,
                key: format!("/media/card/DCIM/{}", c.name.to_lowercase()),
                folder: "/media/card/DCIM".into(),
                stem: c.name.clone(),
                files: vec![File { from: c.path.clone(), to, role: crate::rename::Role::Picture, len: c.bytes, modified: 0, id: 0, sample: 1, changed: 0, facts: None }],
                left: vec![],
                profile: Some(profile),
                suggested: Some(profile),
                place: skip.is_none().then_some(place),
                known: Known::New,
                skip,
            });
        }
        let profile = |id: u32, name: &str, prefix: &str, make: &str, model: &str, pattern: &str, before: Option<Counter>, at: (u32, u32), doubts: Vec<Doubt>, captures: usize| ProfilePlan {
            id,
            name: name.into(),
            prefix: prefix.into(),
            make: make.into(),
            model: model.into(),
            serial: String::new(),
            patterns: vec![pattern.into()],
            cycle_digits: 1,
            first_cycle: 1,
            before,
            after: Some(Counter { cycle: if at.1 == 1 { at.0 - 1 } else { at.0 }, frame: if at.1 == 1 { 9999 } else { at.1 - 1 }, taken: None }),
            start_cycle: 1,
            start_given: false,
            span: None,
            doubts,
            captures,
        };
        let copied = groups.iter().filter(|g| g.skip.is_none()).count();
        let plan = Plan {
            version: crate::import_plan::PLAN_VERSION,
            library: String::new(),
            source: req.source.clone(),
            source_real: req.source.clone(),
            destination: dest,
            destination_exists: false,
            destination_id: 0,
            naming: Resolved { rule: crate::rename::Rule { lowercase_extension: true, ..Default::default() }, cameras: Cameras::PerCapture, preset: None },
            skip_duplicates: true,
            import_partial: false,
            truncated: false,
            profiles: vec![
                profile(7, "Nikon Z 8", "DZZ30", "NIKON", "Z 8", "DSC_####", Some(Counter { cycle: 1, frame: 9995, taken: None }), nikon, vec![], on_nikon),
                profile(8, "Canon EOS R5", "R5A", "Canon", "Canon EOS R5", "IMG_####", None, canon, vec![Doubt::NoCounter], on_canon),
            ],
            totals: Totals { captures: copied, files: copied, bytes: 0, skipped: groups.len() - copied, duplicates: 3, conflicts: groups.len() - copied },
            groups,
        };
        let n = &mut st.named;
        let req = Arc::new(req);
        n.plan_for = Some(req.clone());
        n.last = Some(req);
        n.set_plan(Some(Box::new(plan)));
        n.accept_skips = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::Candidate;

    fn view(n: usize) -> ImportState {
        let mut st = ImportState::for_test(Named::from_store(&Default::default()));
        let items = (0..n).map(|i| Candidate { path: format!("/media/card/DCIM/100ND850/DSC_{i:05}.JPG"), name: format!("DSC_{i:05}.JPG"), taken: i as i64, bytes: 1, duplicate: false }).collect();
        st.set_items(items);
        st.named.naming.lowercase_extension = true;
        st
    }

    fn planned(st: &mut ImportState) {
        st.named.plan_for = look(st);
        assert!(st.named.plan_for.is_some());
        for c in &st.items {
            st.named.rows.insert(c.path.clone(), Row::To("x.jpg".into()));
        }
        look(st);
    }

    /// Every choice that changes the import makes the shown names out of date at the next look;
    /// put back, they count again.
    #[test]
    fn the_shown_names_follow_every_choice() {
        let mut st = view(5);
        planned(&mut st);
        let first = st.items[0].path.clone();
        assert!(row_of(&st, &first).is_some());
        type Change = (&'static str, fn(&mut ImportState));
        let changes: [Change; 6] = [
            ("a check", |st| st.checked[3] = !st.checked[3]),
            ("the folder's name", |st| st.name.push('x')),
            ("its place", |st| st.dest_root.push('x')),
            ("the source", |st| st.source = Some("/media/other".into())),
            ("a preset", |st| st.named.naming.preset = "other".into()),
            ("a camera", |st| st.named.naming.profile = Some(9)),
        ];
        for (what, change) in changes {
            let (checked, name, root, source, naming) = (st.checked.clone(), st.name.clone(), st.dest_root.clone(), st.source.clone(), st.named.naming.clone());
            change(&mut st);
            look(&mut st);
            assert!(row_of(&st, &first).is_none(), "{what}");
            (st.checked, st.name, st.dest_root, st.source, st.named.naming) = (checked, name, root, source, naming);
            look(&mut st);
            assert!(row_of(&st, &first).is_some(), "{what} put back");
        }
        // the card listed again: other pictures under the same number of checks
        let items = st.items.iter().cloned().map(|mut c| { c.path.push('x'); c }).collect();
        st.set_items(items);
        look(&mut st);
        assert!(row_of(&st, &first).is_none(), "the card listed again");
    }

    /// `cargo test --release row_lookup_speed -- --ignored --nocapture`: a frame's work on the
    /// names with 16 tiles in view.
    #[test]
    #[ignore]
    fn row_lookup_speed() {
        for n in [1_000, 10_000, 50_000] {
            let mut st = view(n);
            planned(&mut st);
            let paths: Vec<String> = st.items.iter().step_by(n / 16).take(16).map(|c| c.path.clone()).collect();
            let mut times: Vec<f64> = (0..50)
                .map(|_| {
                    let t0 = std::time::Instant::now();
                    look(&mut st); // the tick
                    look(&mut st); // the names row
                    assert_eq!(paths.iter().filter(|p| matches!(row_of(&st, p), Some(Row::To(_)))).count(), 16);
                    t0.elapsed().as_secs_f64() * 1e3
                })
                .collect();
            times.sort_by(f64::total_cmp);
            println!("{n} selected: a frame with 16 tiles {:.3} ms (median)", times[25]);
        }
    }
}
