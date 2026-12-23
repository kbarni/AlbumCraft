//! Camera numbering (issue #12, phase 2): names that keep the camera's own frame number and add
//! how many times its counter has gone round, so `DSC_8333.JPG` of a camera's second cycle
//! becomes `DZZ3018333.jpg` (prefix `DZZ30`, cycle `1`, frame `8333`) and stays unique when the
//! camera counts from 0001 again.
//!
//! - A **profile** (`Profile`, `Store.camera_profiles`) describes one camera: its make, model and
//!   serial number (each optional), the names it writes (`DSC_####`, `#` for each digit), the
//!   prefix and the width of the cycle number, and a **counter**: the highest cycle and frame
//!   accepted so far, with the time of that picture.
//! - **Numbering a batch** (`number`) is pure: the batch's pictures in the order they were taken
//!   (`in_order`: by date, then by the EXIF fraction of a second; pictures of one second without
//!   it, a burst, go on from the frame before, so 9998, 9999, 0001 of one second keep that order);
//!   a frame number lower than the one before means the counter went round, when that skips less
//!   than half a cycle. Whatever makes the cycle or the camera uncertain gives a `Doubt`: no
//!   counter yet, pictures older than the counter, a jump that looks like a reset, one frame
//!   number twice (copies in two folders, or two cameras), several camera bodies where the profile
//!   names none, pictures without the serial number the profile names. The starting cycle is
//!   proposed, and the user confirms the doubts (or types another cycle) before anything is
//!   renamed. A raw file and its JPEG that disagree (date, model or serial number) are not
//!   renamed (`Problem::Disagree`).
//! - The counter moves only with the files renamed, in the same save as the rename's record
//!   (`rename::apply_numbered` → `advance`), and never back; Undo puts it back, from that record,
//!   when nothing moved it since (`CounterChange`).
//! - **Learning** a counter from an archive (`learn`) only reads names: renamed ones give their
//!   cycle and frame, camera ones are numbered from the newest renamed one or a cycle the user
//!   gives. It is shown first and set only when the user confirms, and confirms its doubts too
//!   (names out of order by date, camera names without a date left out, several bodies).
//!
//! Nothing here reads a file but `facts` (the EXIF camera, serial number and date taken).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The most `history` entries a profile keeps (the oldest go first).
const HISTORY: usize = 500;

/// One camera.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Profile {
    /// Its number in the library (never reused).
    pub id: u32,
    pub name: String,
    /// What its EXIF says; empty: any. Compared ignoring case and surrounding spaces.
    pub make: String,
    pub model: String,
    pub serial: String,
    /// The names the camera writes, `#` for each digit of the frame number, letters compared
    /// ignoring case: `DSC_####`, `_DSC####`.
    pub patterns: Vec<String>,
    /// Put before the cycle and the frame number.
    pub prefix: String,
    /// How many digits the cycle number has (1: cycles 0 to 9).
    pub cycle_digits: u32,
    /// The number of the camera's first cycle.
    pub first_cycle: u32,
    /// The highest cycle and frame accepted so far.
    pub counter: Option<Counter>,
    /// What set the counter, newest last.
    pub history: Vec<Assignment>,
}

impl Default for Profile {
    fn default() -> Self {
        Profile {
            id: 0,
            name: String::new(),
            make: String::new(),
            model: String::new(),
            serial: String::new(),
            patterns: vec!["DSC_####".into()],
            prefix: String::new(),
            cycle_digits: 1,
            first_cycle: 0,
            counter: None,
            history: vec![],
        }
    }
}

/// Where a camera's count stands.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Counter {
    pub cycle: u32,
    pub frame: u32,
    /// When that picture was taken (Unix seconds, this computer's time zone); none when set by
    /// hand.
    pub taken: Option<i64>,
}

impl Counter {
    fn place(&self) -> (u32, u32) {
        (self.cycle, self.frame)
    }
}

/// One change of a counter, kept with the profile.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Assignment {
    /// "rename", "import", "learned" or "set".
    pub how: String,
    /// When (Unix seconds).
    pub at: i64,
    pub pictures: usize,
    /// The first and last cycle / frame of the batch.
    pub from: (u32, u32),
    pub to: (u32, u32),
    pub counter: Option<Counter>,
}

/// What a picture's EXIF says about its camera.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Facts {
    pub make: Option<String>,
    pub model: Option<String>,
    pub serial: Option<String>,
    /// Date taken (Unix seconds, this computer's time zone), only when it is a full date and time.
    pub taken: Option<i64>,
    /// The fraction of that second (EXIF SubSecTimeOriginal), in milliseconds, when written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subsec: Option<u32>,
}

/// EXIF BodySerialNumber (in the EXIF directory).
const BODY_SERIAL: u16 = 0xA431;
/// EXIF SubSecTimeOriginal: the digits of the fraction of a second of DateTimeOriginal.
const SUBSEC_ORIGINAL: u16 = 0x9291;

/// Milliseconds from SubSecTimeOriginal's digits ("5" = 500 ms, "123456" = 123 ms).
fn subsec_ms(text: &str) -> Option<u32> {
    let digits: String = text.trim().chars().take_while(|c| c.is_ascii_digit()).take(3).collect();
    if digits.is_empty() {
        return None;
    }
    let n: u32 = digits.parse().ok()?;
    Some(n * 10u32.pow(3 - digits.len() as u32))
}

/// The camera facts of a picture file: make and model, serial number (EXIF, else XMP), date
/// taken. Reads only the file's metadata blocks; a server's or sample picture has none.
pub fn facts(path: &str) -> Facts {
    if path.starts_with(crate::imaging::SAMPLE_PREFIX) || crate::remote::is_remote(path) {
        return Facts::default();
    }
    let blocks = crate::filemeta::blocks(std::path::Path::new(path));
    let clean = |s: Option<String>| s.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let Some(exif) = blocks.exif.as_deref() else {
        let m = craft_metadata::from_embedded(&blocks);
        return Facts { make: clean(m.make), model: clean(m.model), serial: clean(m.serial_number), taken: None, subsec: None };
    };
    let m = craft_metadata::try_read_exif(exif).ok();
    let tiff = craft_tiff::Tiff::parse(crate::filemeta::tiff_of(exif)).ok();
    let serial = tiff.as_ref().and_then(|t| t.find(BODY_SERIAL)).and_then(|e| e.value.as_str());
    let serial = clean(serial).or_else(|| clean(craft_metadata::from_embedded(&blocks).serial_number));
    let taken = m.as_ref().and_then(crate::import::taken_of);
    let subsec = tiff.as_ref().and_then(|t| t.find(SUBSEC_ORIGINAL)).and_then(|e| e.value.as_str()).and_then(|s| subsec_ms(&s)).filter(|_| taken.is_some());
    Facts { make: clean(m.as_ref().and_then(|m| m.make.clone())), model: clean(m.as_ref().and_then(|m| m.model.clone())), serial, taken, subsec }
}

fn same_text(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl Profile {
    /// How many digits the frame number has (the `#` of the first pattern).
    pub fn frame_digits(&self) -> u32 {
        self.patterns.first().map(|p| p.chars().filter(|&c| c == '#').count() as u32).unwrap_or(0)
    }

    /// The highest frame number before the camera counts again from the start.
    pub fn max_frame(&self) -> u32 {
        10u32.saturating_pow(self.frame_digits()).saturating_sub(1)
    }

    /// The profile can number pictures: a prefix or patterns that leave no doubt, digits in each
    /// pattern (the same number in all), a cycle of 1 to 4 digits. English, for the window's
    /// message and agents.
    pub fn check(&self) -> Result<(), String> {
        let digits = self.frame_digits();
        if self.patterns.is_empty() || !(1..=9).contains(&digits) {
            return Err(crate::msg!("camera-check-pattern", "Give the camera's names with a # for each digit, like DSC_####.").into());
        }
        if self.patterns.iter().any(|p| p.chars().filter(|&c| c == '#').count() as u32 != digits) {
            return Err(crate::msg!("camera-check-digits", "Every pattern needs the same number of #.").into());
        }
        if !(1..=4).contains(&self.cycle_digits) {
            return Err(crate::msg!("camera-check-cycle", "The cycle number has 1 to 4 digits.").into());
        }
        if self.name.trim().is_empty() {
            return Err(crate::msg!("camera-check-name", "Give the camera a name.").into());
        }
        crate::files::check_name(&format!("{}0", self.prefix)).map(|_| ())
    }

    /// The frame number in a camera's name (`DSC_8333` → 8333), when it follows a pattern.
    pub fn frame_of(&self, stem: &str) -> Option<u32> {
        self.patterns.iter().find_map(|p| frame_in(p, stem))
    }

    /// The cycle and frame in a name this profile gave (`DZZ3018333` → (1, 8333)), letters
    /// compared ignoring case.
    pub fn numbered(&self, stem: &str) -> Option<(u32, u32)> {
        let rest = strip_prefix_ignoring_case(stem, &self.prefix)?;
        let (cw, fw) = (self.cycle_digits as usize, self.frame_digits() as usize);
        if rest.len() != cw + fw || !rest.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        Some((rest[..cw].parse().ok()?, rest[cw..].parse().ok()?))
    }

    /// The name of a cycle and frame; refused when the cycle needs more digits than given.
    pub fn name_of(&self, cycle: u32, frame: u32) -> Result<String, String> {
        if cycle >= 10u32.saturating_pow(self.cycle_digits) {
            return Err(crate::msg!("camera-cycle-too-big", "Cycle {cycle} needs more digits than the profile gives.", cycle = cycle).into());
        }
        let (cw, fw) = (self.cycle_digits as usize, self.frame_digits() as usize);
        Ok(format!("{}{cycle:0cw$}{frame:0fw$}", self.prefix))
    }

    /// The facts don't name another camera: each of make, model and serial number is either not
    /// set in the profile, not known for the picture, or the same.
    pub fn accepts(&self, f: &Facts) -> bool {
        let fits = |want: &str, have: &Option<String>| want.trim().is_empty() || have.as_deref().is_none_or(|h| same_text(want, h));
        fits(&self.make, &f.make) && fits(&self.model, &f.model) && fits(&self.serial, &f.serial)
    }

    /// How many of make, model and serial number the picture shows to be this camera's.
    fn score(&self, f: &Facts) -> usize {
        [(&self.make, &f.make), (&self.model, &f.model), (&self.serial, &f.serial)]
            .iter()
            .filter(|(want, have)| !want.trim().is_empty() && have.as_deref().is_some_and(|h| same_text(want, h)))
            .count()
    }
}

/// The frame number of `stem` when it follows `pattern` (`#` a digit, other characters the same
/// letter whatever the case).
fn frame_in(pattern: &str, stem: &str) -> Option<u32> {
    let (p, s): (Vec<char>, Vec<char>) = (pattern.chars().collect(), stem.chars().collect());
    if p.len() != s.len() || !p.contains(&'#') {
        return None;
    }
    let mut frame: u32 = 0;
    for (pc, sc) in p.iter().zip(&s) {
        if *pc == '#' {
            frame = frame.checked_mul(10)?.checked_add(sc.to_digit(10)?)?;
        } else if !pc.to_lowercase().eq(sc.to_lowercase()) {
            return None;
        }
    }
    Some(frame)
}

fn strip_prefix_ignoring_case<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let mut rest = s;
    for pc in prefix.chars() {
        let mut it = rest.chars();
        let sc = it.next()?;
        if !pc.to_lowercase().eq(sc.to_lowercase()) {
            return None;
        }
        rest = it.as_str();
    }
    Some(rest)
}

/// The profile the pictures' cameras point to: the one profile that matches more of make, model
/// and serial number than any other, and that no picture contradicts. None when two match as
/// well (two bodies of one model without serial numbers): the user chooses.
pub fn suggest(profiles: &[Profile], facts: &[Facts]) -> Option<u32> {
    let mut best: Vec<(usize, u32)> = profiles
        .iter()
        .filter(|p| facts.iter().all(|f| p.accepts(f)))
        .map(|p| (facts.iter().map(|f| p.score(f)).max().unwrap_or(0), p.id))
        .filter(|(score, _)| *score > 0)
        .collect();
    best.sort_by_key(|b| std::cmp::Reverse(b.0));
    match best.as_slice() {
        [(s, id), rest @ ..] if rest.first().is_none_or(|(t, _)| t < s) => Some(*id),
        _ => None,
    }
}

/// One picture (or a raw file and its JPEG) of a batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Capture {
    /// (folder, name without extension as stacks compare it, `stacks::name_key`), as
    /// `rename::plan_by` groups files: a raw file and its JPEG are one capture.
    pub group: (String, String),
    pub frame: u32,
    pub taken: Option<i64>,
    /// The fraction of that second, in milliseconds (EXIF SubSecTimeOriginal).
    pub subsec: Option<u32>,
    /// The camera's serial number, when the pictures give it.
    pub serial: Option<String>,
}

/// Why the user must look at the starting cycle before renaming.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "reason")]
pub enum Doubt {
    /// The camera's counter was never set: the first cycle is only a guess.
    NoCounter,
    /// Some pictures were taken before the picture the counter stands at.
    OlderThanCounter,
    /// The frame number fell from `after` to `then`, skipping more than half a cycle: the camera's
    /// numbering may have been reset rather than gone round.
    Reset { after: u32, then: u32 },
    /// A frame number comes twice in a row (copies in two folders, or another camera): both are
    /// put in the same cycle.
    SameFrame { frame: u32 },
    /// The profile names no serial number and the pictures come from `bodies` camera bodies:
    /// their counts are apart.
    SeveralBodies { bodies: usize },
    /// The profile names a serial number and `pictures` of them don't give one.
    NoSerial { pictures: usize },
    /// Learning: `pictures` renamed names are not in the order of their dates.
    OutOfOrder { pictures: usize },
    /// Learning: `pictures` camera names have no date and were left out: the counter may be
    /// too low.
    NoDate { pictures: usize },
    /// Learning: `pictures` camera names were taken in the same second as the highest renamed
    /// one, without the fraction of a second that orders them: they may come before it.
    SameSecond { pictures: usize },
}

impl Doubt {
    pub fn text(&self) -> String {
        match self {
            Doubt::NoCounter => crate::msg!("camera-doubt-no-counter", "This camera's counter is not set yet: check the starting cycle.").into(),
            Doubt::OlderThanCounter => crate::msg!("camera-doubt-older", "Some pictures are older than the camera's counter: check the starting cycle.").into(),
            Doubt::Reset { after, then } => {
                crate::msg!("camera-doubt-reset", "The number falls from {after} to {then}: the camera's numbering may have been reset. Check the cycles.", after = after, then = then).into()
            }
            Doubt::SameFrame { frame } => {
                crate::msg!("camera-doubt-same-frame", "Frame {frame} is there twice (copies in two folders, or another camera): both get the same cycle. Check them.", frame = frame).into()
            }
            Doubt::SeveralBodies { bodies } => crate::msg!(
                "camera-doubt-bodies",
                "These pictures come from several camera bodies of this model ({bodies} serial numbers), whose counts are apart: give the camera a serial number, or check the cycles.",
                bodies = bodies
            )
            .into(),
            Doubt::NoSerial { pictures } => {
                crate::msg!("camera-doubt-no-serial", "Pictures that don't give the camera's serial number: {pictures}. Check they come from this camera.", pictures = pictures).into()
            }
            Doubt::OutOfOrder { pictures } => crate::msg!("camera-doubt-out-of-order", "Renamed pictures out of order by date: {pictures}. Check the counter.", pictures = pictures).into(),
            Doubt::NoDate { pictures } => {
                crate::msg!("camera-doubt-no-date", "Camera names without a date taken, left out: {pictures}. The counter may be too low.", pictures = pictures).into()
            }
            Doubt::SameSecond { pictures } => crate::msg!(
                "camera-doubt-same-second",
                "Camera names taken in the same second as the highest renamed one, without the fraction of a second to order them: {pictures}. The counter may be one cycle too high.",
                pictures = pictures
            )
            .into(),
        }
    }
}

/// The texts of a list of doubts, one after the other.
pub fn doubts_text(doubts: &[Doubt]) -> String {
    doubts.iter().map(Doubt::text).collect::<Vec<_>>().join(" ")
}

/// A batch numbered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Numbered {
    /// Each group's cycle.
    pub cycles: HashMap<(String, String), u32>,
    /// Each group's place (cycle, frame, date taken).
    pub places: HashMap<(String, String), Counter>,
    /// The cycle the batch starts in.
    pub start_cycle: u32,
    /// Why the cycle must be confirmed, if it must.
    pub doubts: Vec<Doubt>,
    /// The counter before, and after when the batch takes it further.
    pub before: Option<Counter>,
    pub after: Option<Counter>,
    /// Groups without a date taken (left out).
    pub no_date: Vec<(String, String)>,
    /// The batch's first and last place (cycle, frame).
    pub span: Option<((u32, u32), (u32, u32))>,
}

/// The batch's pictures in the order they were taken: by date; pictures of the same second
/// by the fraction of the second when every one of them gives a different one, else (a burst)
/// by frame number going on from `prev` (the frame before, or the counter's), so a burst that
/// crosses the camera's last number (9998, 9999, 0001) keeps its order. A burst with no frame
/// before starts after the largest gap between its numbers.
pub fn in_order(mut dated: Vec<&Capture>, max: u32, mut prev: Option<u32>) -> Vec<&Capture> {
    dated.sort_by_key(|c| (c.taken, c.subsec, c.frame));
    let span = max as u64 + 1;
    let ahead = |from: u32, to: u32| (to as u64 + span - (from as u64 % span)) % span;
    let mut out = Vec::with_capacity(dated.len());
    for tie in dated.chunk_by(|a, b| a.taken == b.taken) {
        let mut tie = tie.to_vec();
        let fractions: std::collections::HashSet<u32> = tie.iter().filter_map(|c| c.subsec).collect();
        if tie.len() > 1 && fractions.len() != tie.len() {
            let from = prev.unwrap_or_else(|| {
                // the burst starts at the frame after the largest gap between its numbers
                let mut frames: Vec<u32> = tie.iter().map(|c| c.frame).collect();
                frames.sort_unstable();
                let mut best = (0, frames[0]);
                for (i, f) in frames.iter().enumerate() {
                    let before = if i == 0 { frames[frames.len() - 1] } else { frames[i - 1] };
                    let gap = match ahead(before, *f) {
                        0 => span,
                        g => g,
                    };
                    if gap > best.0 {
                        best = (gap, *f);
                    }
                }
                best.1
            });
            tie.sort_by_key(|c| (ahead(from, c.frame), c.group.clone()));
        }
        prev = tie.last().map(|c| c.frame);
        out.extend(tie);
    }
    out
}

/// Number a batch for `profile`: in the order taken (`in_order`), the cycle going up each time
/// the frame number falls. `start`: the cycle the batch starts in, as the user set it; else from
/// the counter. Groups without a date are left out (`no_date`).
pub fn number(profile: &Profile, captures: &[Capture], start: Option<u32>) -> Numbered {
    let mut out = Numbered { before: profile.counter, ..Default::default() };
    let mut dated: Vec<&Capture> = vec![];
    for c in captures {
        match c.taken {
            Some(_) => dated.push(c),
            None => out.no_date.push(c.group.clone()),
        }
    }
    let mut doubts: Vec<Doubt> = vec![];
    let mut doubt = |d: Doubt| {
        if !doubts.contains(&d) {
            doubts.push(d);
        }
    };
    // who took them
    let serials: std::collections::HashSet<String> = dated.iter().filter_map(|c| c.serial.as_ref()).map(|s| s.trim().to_lowercase()).collect();
    if profile.serial.trim().is_empty() && serials.len() > 1 {
        doubt(Doubt::SeveralBodies { bodies: serials.len() });
    }
    let unknown = dated.iter().filter(|c| c.serial.is_none()).count();
    if !profile.serial.trim().is_empty() && unknown > 0 {
        doubt(Doubt::NoSerial { pictures: unknown });
    }
    let max = profile.max_frame();
    let first = dated.iter().min_by_key(|c| (c.taken, c.subsec)).copied();
    let (mut cycle, mut last) = match (start, profile.counter) {
        (Some(s), _) => (s, None),
        (None, Some(c)) => match first {
            // taken before the counter's picture: proposed in the counter's cycle, or the one
            // before when its number is higher (it can't be later in the same cycle)
            Some(f) if c.taken.is_some_and(|t| f.taken < Some(t)) => {
                doubt(Doubt::OlderThanCounter);
                (if f.frame > c.frame { c.cycle.saturating_sub(1) } else { c.cycle }, None)
            }
            _ => (c.cycle, Some(c.frame)),
        },
        (None, None) => {
            doubt(Doubt::NoCounter);
            (profile.first_cycle, None)
        }
    };
    let dated = in_order(dated, max, last);
    let mut first_cycle = None;
    let mut last_place = None;
    for c in &dated {
        if let Some(l) = last {
            if c.frame == l {
                // the same number again: a copy, or another camera; never a whole cycle between
                doubt(Doubt::SameFrame { frame: c.frame });
            } else if c.frame < l {
                // gone round: frames l+1..=max, then 1..=frame
                let skipped = (max - l.min(max)) + c.frame;
                if skipped > max / 2 {
                    doubt(Doubt::Reset { after: l, then: c.frame });
                }
                cycle = cycle.saturating_add(1);
            }
        }
        first_cycle.get_or_insert(cycle);
        out.cycles.insert(c.group.clone(), cycle);
        out.places.insert(c.group.clone(), Counter { cycle, frame: c.frame, taken: c.taken });
        last = Some(c.frame);
        last_place = Some(Counter { cycle, frame: c.frame, taken: c.taken });
    }
    out.doubts = doubts;
    out.start_cycle = first_cycle.unwrap_or(cycle);
    if let (Some(f), Some(l)) = (dated.first(), last_place) {
        out.span = Some(((out.start_cycle, f.frame), l.place()));
    }
    // further on, both by number and by date: never back
    out.after = last_place.filter(|l| profile.counter.is_none_or(|c| l.place() > c.place() && (c.taken.is_none() || l.taken >= c.taken)));
    out
}

impl Numbered {
    /// The batch as far as `groups` were really renamed (the others stayed: a name taken…): the
    /// counter after it and its span come from those only.
    pub fn only(&self, groups: &std::collections::HashSet<(String, String)>) -> Numbered {
        let mut kept: Vec<Counter> = self.places.iter().filter(|(g, _)| groups.contains(*g)).map(|(_, c)| *c).collect();
        kept.sort_by_key(|c| (c.taken, c.cycle, c.frame));
        let last = kept.iter().max_by_key(|c| c.place()).copied();
        let mut out = Numbered {
            cycles: self.cycles.iter().filter(|(g, _)| groups.contains(*g)).map(|(g, c)| (g.clone(), *c)).collect(),
            places: self.places.iter().filter(|(g, _)| groups.contains(*g)).map(|(g, c)| (g.clone(), *c)).collect(),
            start_cycle: self.start_cycle,
            doubts: self.doubts.clone(),
            before: self.before,
            after: None,
            no_date: self.no_date.clone(),
            span: kept.first().zip(last).map(|(f, l)| (f.place(), l.place())),
        };
        out.after = last.filter(|l| self.before.is_none_or(|c| l.place() > c.place() && (c.taken.is_none() || l.taken >= c.taken)));
        out
    }
}

/// The captures of a batch: each group's frame number, date taken and serial number. Groups
/// whose name doesn't follow the camera's pattern, whose pictures name another camera, or whose
/// pictures (a raw file and its JPEG) disagree on the date (more than 2 s), the model or the
/// serial number, are given back apart with the reason.
pub fn captures(profile: &Profile, keys: &[String], facts: &HashMap<String, Facts>) -> (Vec<Capture>, HashMap<(String, String), crate::rename::Problem>) {
    use crate::rename::{Problem, dir_and_name, split_name};
    let mut order: Vec<(String, String)> = vec![];
    let mut seen: HashMap<(String, String), Vec<Facts>> = HashMap::new();
    let mut refused: HashMap<(String, String), Problem> = HashMap::new();
    for key in keys {
        let Some((dir, name)) = dir_and_name(key) else { continue };
        let group = (dir, crate::stacks::name_key(split_name(&name).0));
        let f = facts.get(key).cloned().unwrap_or_default();
        if !profile.accepts(&f) {
            refused.insert(group.clone(), Problem::OtherCamera);
        }
        seen.entry(group.clone())
            .or_insert_with(|| {
                order.push(group.clone());
                vec![]
            })
            .push(f);
    }
    let mut out = vec![];
    for group in order {
        if refused.contains_key(&group) {
            continue;
        }
        let all = seen.remove(&group).unwrap_or_default();
        let differ = |get: &dyn Fn(&Facts) -> Option<String>| {
            let known: std::collections::HashSet<String> = all.iter().filter_map(get).map(|s| s.trim().to_lowercase()).collect();
            known.len() > 1
        };
        let dates: Vec<i64> = all.iter().filter_map(|f| f.taken).collect();
        let far = dates.iter().max().zip(dates.iter().min()).is_some_and(|(a, b)| a - b > 2);
        if far || differ(&|f| f.model.clone()) || differ(&|f| f.serial.clone()) {
            refused.insert(group, Problem::Disagree);
            continue;
        }
        let taken = all.iter().find_map(|f| f.taken);
        let subsec = all.iter().find(|f| f.taken == taken && f.subsec.is_some()).and_then(|f| f.subsec);
        let serial = all.iter().find_map(|f| f.serial.clone());
        match profile.frame_of(&group.1) {
            Some(frame) => out.push(Capture { taken, subsec, serial, group, frame }),
            None => {
                refused.insert(group, Problem::NoNumber);
            }
        }
    }
    (out, refused)
}

/// A batch rename by camera numbering: the plan, and how the batch was numbered.
pub fn plan(profile: &Profile, keys: &[String], rule: &crate::rename::Rule, snap: &crate::rename::Snapshot, facts: &HashMap<String, Facts>, start: Option<u32>) -> (crate::rename::Plan, Numbered) {
    use crate::rename::Problem;
    // every picture of each group: a raw file and its JPEG must agree, whichever was chosen
    let (caps, refused) = captures(profile, &crate::rename::with_companions(keys, snap), facts);
    let numbered = number(profile, &caps, start);
    let frames: HashMap<&(String, String), u32> = caps.iter().map(|c| (&c.group, c.frame)).collect();
    let plan = crate::rename::plan_by(keys, rule, snap, &mut |dir, stem| {
        let group = (dir.to_string(), crate::stacks::name_key(stem));
        if let Some(p) = refused.get(&group) {
            return Err(p.clone());
        }
        match (numbered.cycles.get(&group), frames.get(&group)) {
            (Some(&cycle), Some(&frame)) => profile.name_of(cycle, frame).map_err(Problem::Invalid),
            _ => Err(Problem::NoDate),
        }
    });
    // the counter and span shown are those of the groups the plan renames (a group held back
    // keeps its number free): what the commit will set (`Numbered::only`)
    let numbered = numbered.only(&crate::rename::renamed_groups(&plan));
    (plan, numbered)
}

/// What an approval of a camera-numbered preview stands for: the plan's files and names, the
/// camera (its number and settings, not its history) and how its counter goes. A preview of one
/// camera can't be applied with another, nor after the counter moved.
pub fn fingerprint(plan: &crate::rename::Plan, profile: &Profile, numbered: &Numbered) -> String {
    use sha1::{Digest, Sha1};
    let mut h = Sha1::new();
    h.update(plan.fingerprint().as_bytes());
    let p = profile;
    h.update(format!("\0{}\0{}\0{}\0{}\0{}\0{:?}\0{}\0{}\0{}\0{:?}", p.id, p.name, p.make, p.model, p.serial, p.patterns, p.prefix, p.cycle_digits, p.first_cycle, p.counter).as_bytes());
    h.update(format!("\0{}\0{:?}\0{:?}\0{:?}\0{:?}", numbered.start_cycle, numbered.before, numbered.after, numbered.span, numbered.doubts).as_bytes());
    h.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect()
}

/// How a counter changed, to put it back (Undo).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct CounterChange {
    pub profile: u32,
    pub before: Option<Counter>,
    pub after: Option<Counter>,
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

fn record(p: &mut Profile, how: &str, pictures: usize, span: Option<((u32, u32), (u32, u32))>) {
    let (from, to) = span.unwrap_or_default();
    p.history.push(Assignment { how: how.into(), at: now(), pictures, from, to, counter: p.counter });
    if p.history.len() > HISTORY {
        let extra = p.history.len() - HISTORY;
        p.history.drain(..extra);
    }
}

/// After the batch was renamed (or imported): its place becomes the counter when it is further
/// on, and the batch goes into the history. Never moves the counter back.
pub fn advance(profiles: &mut [Profile], id: u32, numbered: &Numbered, pictures: usize, how: &str) -> Option<CounterChange> {
    let p = profiles.iter_mut().find(|p| p.id == id)?;
    let before = p.counter;
    if let Some(after) = numbered.after
        && p.counter.is_none_or(|c| after.place() > c.place())
    {
        p.counter = Some(after);
    }
    record(p, how, pictures, numbered.span);
    Some(CounterChange { profile: id, before, after: p.counter })
}

/// `advance` for captures committed by an import (`import_tx::reconcile`): their places, as
/// planned; the counter goes to the furthest when it is further on, by number and by date
/// (`Numbered::only`), and the batch goes into the history once.
pub fn advance_places(profiles: &mut [Profile], id: u32, places: &[((String, String), Counter)], how: &str) -> Option<CounterChange> {
    let before = profiles.iter().find(|p| p.id == id)?.counter;
    let numbered = Numbered { places: places.iter().cloned().collect(), before, ..Default::default() };
    let groups: std::collections::HashSet<(String, String)> = places.iter().map(|(g, _)| g.clone()).collect();
    advance(profiles, id, &numbered.only(&groups), groups.len(), how)
}

/// Undo `advance`: the counter goes back when nothing moved it since. False when it was left.
pub fn put_back(profiles: &mut [Profile], change: &CounterChange) -> bool {
    let Some(p) = profiles.iter_mut().find(|p| p.id == change.profile) else { return false };
    if p.counter != change.after {
        return false;
    }
    p.counter = change.before;
    record(p, "undo", 0, None);
    true
}

/// Set a counter by hand (or from `learn`, confirmed). `None` clears it.
pub fn set_counter(profiles: &mut [Profile], id: u32, counter: Option<Counter>, how: &str) -> Option<CounterChange> {
    let p = profiles.iter_mut().find(|p| p.id == id)?;
    let before = p.counter;
    p.counter = counter;
    let span = counter.map(|c| (c.place(), c.place()));
    record(p, how, 0, span);
    Some(CounterChange { profile: id, before, after: counter })
}

/// A number for a new profile: chosen at random among 2³¹, so a camera removed and another added
/// don't share one (a saved preset or an Undo naming the removed camera must not find the new
/// one), and never one in use.
fn new_id(profiles: &[Profile]) -> u32 {
    loop {
        let mut b = [0u8; 4];
        let n = if getrandom::fill(&mut b).is_ok() {
            u32::from_le_bytes(b) & 0x7fff_ffff
        } else {
            // no randomness from the system: after every number in use, mixed with the time
            let max = profiles.iter().map(|p| p.id).max().unwrap_or(0);
            max.wrapping_add(1).max((now() as u32) & 0x7fff_ffff)
        };
        if n != 0 && !profiles.iter().any(|p| p.id == n) {
            return n;
        }
    }
}

/// Add a profile (id 0: a new one gets a new number, `new_id`) or change one, keeping its counter and
/// history: those change only by numbering, learning or `set_counter`.
pub fn save(profiles: &mut Vec<Profile>, mut profile: Profile) -> Result<u32, String> {
    profile.check()?;
    let lower = profile.name.trim().to_lowercase();
    if profiles.iter().any(|p| p.id != profile.id && p.name.trim().to_lowercase() == lower) {
        return Err(crate::msg!("camera-check-same-name", "Another camera has that name.").into());
    }
    match profiles.iter_mut().find(|p| profile.id != 0 && p.id == profile.id) {
        Some(p) => {
            profile.counter = p.counter;
            profile.history = std::mem::take(&mut p.history);
            *p = profile;
            Ok(p.id)
        }
        None => {
            profile.id = new_id(profiles);
            profile.counter = None;
            profile.history.clear();
            let id = profile.id;
            profiles.push(profile);
            Ok(id)
        }
    }
}

/// What reading an archive's names found.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Learned {
    /// The counter it gives; none when no name told anything.
    pub counter: Option<Counter>,
    /// Pictures named by this profile, and with the camera's own names.
    pub renamed: usize,
    pub camera_named: usize,
    /// Pictures of another camera, names that follow neither, camera names without a date.
    pub other_camera: usize,
    pub other_names: usize,
    pub no_date: usize,
    /// Renamed pictures whose order by number is not their order by date.
    pub out_of_order: usize,
    /// Why the result should be looked at before it is used: setting the counter then needs the
    /// user's confirmation.
    pub doubts: Vec<Doubt>,
}

/// A renamed picture found by `learn`: its place (cycle, frame), date and fraction of a second.
type Placed = ((u32, u32), Option<i64>, Option<u32>);

/// Read a counter from pictures already named (an archive): the highest cycle and frame of the
/// names this profile gives, then the camera's own names taken after it, numbered on from there
/// (or from `start`, the cycle the user says the oldest of them is in, when there is no renamed
/// one). Reads only names and the facts given; sets nothing.
pub fn learn(profile: &Profile, keys: &[String], facts: &HashMap<String, Facts>, start: Option<u32>) -> Learned {
    use crate::rename::{dir_and_name, split_name};
    let mut out = Learned::default();
    let mut renamed: Vec<Placed> = vec![];
    let mut camera_keys: Vec<String> = vec![];
    let mut seen: std::collections::HashSet<(String, String)> = Default::default();
    for key in keys {
        let Some((dir, name)) = dir_and_name(key) else { continue };
        let stem = split_name(&name).0.to_string();
        let f = facts.get(key).cloned().unwrap_or_default();
        // a stack (a raw file and its JPEG, names in any case) is one picture
        let first = seen.insert((dir, crate::stacks::name_key(&stem)));
        if !profile.accepts(&f) {
            out.other_camera += first as usize;
        } else if let Some(place) = profile.numbered(&stem) {
            if first {
                renamed.push((place, f.taken, f.subsec));
            }
        } else if profile.frame_of(&stem).is_some() {
            camera_keys.push(key.clone());
        } else {
            out.other_names += first as usize;
        }
    }
    out.renamed = renamed.len();
    renamed.sort_by_key(|r| r.0);
    out.out_of_order = renamed.windows(2).filter(|w| matches!((w[0].1, w[1].1), (Some(a), Some(b)) if b < a)).count();
    let high = renamed.last().map(|&((cycle, frame), taken, _)| Counter { cycle, frame, taken });
    let high_subsec = renamed.last().and_then(|r| r.2);
    // camera names: after the highest renamed one, numbered on from it
    let mut from = profile.clone();
    from.counter = high;
    let (caps, _) = captures(&from, &camera_keys, facts);
    // taken after it, to the fraction of a second as batch numbering orders them (`in_order`): a
    // burst can cross 9999 → 0001 within one second. Without the fractions, a picture of that
    // very second can't be placed: it counts, and the result must be confirmed.
    let mut same_second = 0;
    let caps: Vec<Capture> = caps
        .into_iter()
        .filter(|c| {
            let Some(h) = high else { return true };
            let (Some(ht), Some(t)) = (h.taken, c.taken) else { return true };
            if t != ht {
                return t > ht;
            }
            match (high_subsec, c.subsec) {
                (Some(a), Some(b)) => b > a,
                _ => {
                    same_second += 1;
                    true
                }
            }
        })
        .collect();
    out.camera_named = caps.len();
    let numbered = number(&from, &caps, if high.is_some() { None } else { Some(start.unwrap_or(profile.first_cycle)) });
    out.no_date = numbered.no_date.len();
    out.doubts = numbered.doubts.clone();
    if numbered.doubts.is_empty() && high.is_none() && start.is_none() && !caps.is_empty() {
        out.doubts.push(Doubt::NoCounter);
    }
    if out.out_of_order > 0 {
        out.doubts.push(Doubt::OutOfOrder { pictures: out.out_of_order });
    }
    if out.no_date > 0 {
        out.doubts.push(Doubt::NoDate { pictures: out.no_date });
    }
    if same_second > 0 {
        out.doubts.push(Doubt::SameSecond { pictures: same_second });
    }
    out.counter = match (high, numbered.after) {
        (Some(h), Some(a)) if a.place() > h.place() => Some(a),
        (Some(h), _) => Some(h),
        (None, a) => a,
    };
    out
}

/// A small JPEG with a camera's EXIF (make, model, serial number, date taken), for tests.
#[cfg(test)]
pub(crate) fn write_test_jpeg(path: &std::path::Path, model: &str, serial: &str, date: &str) {
    write_test_jpeg_subsec(path, model, serial, date, None)
}

/// `write_test_jpeg` with EXIF SubSecTimeOriginal.
#[cfg(test)]
pub(crate) fn write_test_jpeg_subsec(path: &std::path::Path, model: &str, serial: &str, date: &str, subsec: Option<&str>) {
    use craft_tiff::{IfdBuilder, Value, tags};
    let mut jpeg = Vec::new();
    image::RgbImage::new(16, 16).write_with_encoder(image::codecs::jpeg::JpegEncoder::new(&mut jpeg)).unwrap();
    let ascii = |s: &str| Value::Ascii(s.into());
    let mut ifd0 = IfdBuilder::new();
    ifd0.set(tags::MAKE, ascii("NIKON CORPORATION")).set(tags::MODEL, ascii(model));
    let mut ex = IfdBuilder::new();
    ex.set(tags::DATE_TIME_ORIGINAL, ascii(date)).set(BODY_SERIAL, ascii(serial));
    if let Some(sub) = subsec {
        ex.set(SUBSEC_ORIGINAL, ascii(sub));
    }
    ifd0.set_child(tags::EXIF_IFD, ex);
    let block = crate::filemeta::write_exif_block(&ifd0, None).unwrap();
    std::fs::write(path, crate::filemeta::jpeg_with_exif(&jpeg, &block).unwrap()).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rename::{Entry, Rule, Snapshot, Status};

    fn nikon() -> Profile {
        Profile { id: 1, name: "Nikon Z6".into(), make: "NIKON CORPORATION".into(), model: "NIKON Z 6".into(), serial: "3012345".into(), patterns: vec!["DSC_####".into(), "_DSC####".into()], prefix: "DZZ30".into(), ..Default::default() }
    }

    fn cap(stem: &str, frame: u32, taken: i64) -> Capture {
        Capture { group: ("/p".into(), stem.into()), frame, taken: Some(taken), subsec: None, serial: Some("3012345".into()) }
    }

    #[test]
    fn names_keep_the_frame_and_add_the_cycle() {
        let p = nikon();
        assert_eq!(p.frame_digits(), 4);
        assert_eq!(p.max_frame(), 9999);
        assert_eq!(p.frame_of("DSC_8333"), Some(8333));
        assert_eq!(p.frame_of("dsc_8333"), Some(8333));
        assert_eq!(p.frame_of("_DSC0042"), Some(42));
        assert_eq!(p.frame_of("DSC_833"), None);
        assert_eq!(p.frame_of("DSC_8333-2"), None);
        assert_eq!(p.frame_of("IMG_8333"), None);
        assert_eq!(p.name_of(1, 8333).unwrap(), "DZZ3018333");
        assert_eq!(p.name_of(0, 7).unwrap(), "DZZ3000007");
        assert!(p.name_of(10, 1).is_err(), "one digit holds cycles 0 to 9");
        assert_eq!(p.numbered("DZZ3018333"), Some((1, 8333)));
        assert_eq!(p.numbered("dzZ3018333"), Some((1, 8333)), "a later case-only rename still reads");
        assert_eq!(p.numbered("DZZ30183"), None);
        assert!(p.check().is_ok());
        assert!(Profile { patterns: vec!["DSC_####".into(), "IMG###".into()], ..nikon() }.check().is_err());
        assert!(Profile { patterns: vec!["DSC_".into()], ..nikon() }.check().is_err());
        assert!(Profile { prefix: "a/b".into(), ..nikon() }.check().is_err());
    }

    /// The serial number comes from EXIF BodySerialNumber, which craft-metadata's model leaves
    /// out; make, model and date taken from the model.
    #[test]
    fn facts_are_read_from_the_exif() {
        let dir = std::env::temp_dir().join(format!("albumcraft-facts-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("DSC_8333.JPG");
        write_test_jpeg(&path, "NIKON Z 6", "3012345 ", "2024:05:01 10:00:00");
        let f = facts(&path.to_string_lossy());
        assert_eq!(f.make.as_deref(), Some("NIKON CORPORATION"));
        assert_eq!(f.model.as_deref(), Some("NIKON Z 6"));
        assert_eq!(f.serial.as_deref(), Some("3012345"));
        let d = craft_metadata::DateTime { year: 2024, month: 5, day: 1, hour: 10, minute: 0, second: 0, ..Default::default() };
        assert_eq!(f.taken, crate::filemeta::local_seconds(&d));
        assert_eq!(f.subsec, None);
        write_test_jpeg_subsec(&path, "NIKON Z 6", "3012345", "2024:05:01 10:00:00", Some("37"));
        assert_eq!(facts(&path.to_string_lossy()).subsec, Some(370));
        assert_eq!((subsec_ms("5"), subsec_ms("123456"), subsec_ms(" 07 "), subsec_ms("x")), (Some(500), Some(123), Some(70), None));
        assert_eq!(suggest(&[nikon()], &[f]), Some(1));
        assert_eq!(facts("/no/such/file.jpg"), Facts::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cameras_are_told_apart_by_make_model_and_serial() {
        let a = nikon();
        let b = Profile { id: 2, name: "Second Z6".into(), serial: "3099999".into(), ..nikon() };
        let canon = Profile { id: 3, name: "Canon".into(), make: "Canon".into(), model: "Canon EOS R6".into(), serial: String::new(), ..nikon() };
        let f = |serial: Option<&str>| Facts { make: Some("NIKON CORPORATION".into()), model: Some("NIKON Z 6".into()), serial: serial.map(Into::into), taken: None, subsec: None };
        assert!(a.accepts(&f(Some("3012345"))));
        assert!(!a.accepts(&f(Some("3099999"))));
        assert!(a.accepts(&f(None)), "no serial in the file: chosen by hand, not refused");
        let all = [a, b, canon];
        assert_eq!(suggest(&all, &[f(Some("3099999"))]), Some(2));
        assert_eq!(suggest(&all, &[f(Some("3012345"))]), Some(1));
        assert_eq!(suggest(&all, &[f(None)]), None, "two bodies of one model and no serial: the user chooses");
        let r6 = Facts { make: Some("Canon".into()), model: Some("Canon EOS R6".into()), ..Default::default() };
        assert_eq!(suggest(&all, &[r6]), Some(3));
        assert_eq!(suggest(&all, &[Facts::default()]), None);
    }

    #[test]
    fn the_cycle_goes_up_when_the_camera_counts_again() {
        let mut p = nikon();
        p.counter = Some(Counter { cycle: 1, frame: 9990, taken: Some(1_000) });
        // in the order taken, whatever the order given: 9995, 9999, then 0001 and 0002
        let caps = [cap("DSC_0002", 2, 1_400), cap("DSC_9995", 9995, 1_100), cap("DSC_0001", 1, 1_300), cap("DSC_9999", 9999, 1_200)];
        let n = number(&p, &caps, None);
        assert_eq!(n.doubts, vec![]);
        assert_eq!(n.cycles[&("/p".into(), "DSC_9995".into())], 1);
        assert_eq!(n.cycles[&("/p".into(), "DSC_9999".into())], 1);
        assert_eq!(n.cycles[&("/p".into(), "DSC_0001".into())], 2);
        assert_eq!(n.cycles[&("/p".into(), "DSC_0002".into())], 2);
        assert_eq!(n.start_cycle, 1);
        assert_eq!(n.after, Some(Counter { cycle: 2, frame: 2, taken: Some(1_400) }));
        assert_eq!(n.span, Some(((1, 9995), (2, 2))));
        // a batch starting below the counter's frame: the next cycle
        let n = number(&p, &[cap("DSC_0010", 10, 2_000)], None);
        assert_eq!((n.start_cycle, n.doubts.clone()), (2, vec![]));
    }

    #[test]
    fn doubtful_batches_ask_for_the_cycle() {
        let mut p = nikon();
        // no counter yet: the first cycle, to confirm
        let n = number(&p, &[cap("DSC_8333", 8333, 10)], None);
        assert_eq!((n.start_cycle, n.doubts.clone()), (0, vec![Doubt::NoCounter]));
        // the user says which cycle: no doubt, numbered from there
        let n = number(&p, &[cap("DSC_8333", 8333, 10)], Some(1));
        assert_eq!((n.cycles[&("/p".into(), "DSC_8333".into())], n.doubts.clone()), (1, vec![]));
        // older than the counter
        p.counter = Some(Counter { cycle: 2, frame: 100, taken: Some(5_000) });
        let n = number(&p, &[cap("DSC_4000", 4000, 4_000)], None);
        assert_eq!(n.doubts, vec![Doubt::OlderThanCounter]);
        assert_eq!(n.start_cycle, 1, "taken before 2-0100 with a higher number: the cycle before");
        assert_eq!(n.after, None, "an older batch never moves the counter back");
        let n = number(&p, &[cap("DSC_0050", 50, 4_000)], None);
        assert_eq!((n.start_cycle, n.after), (2, None));
        // the user says cycle 2 for it anyway: still not past the counter's date
        let n = number(&p, &[cap("DSC_4000", 4000, 4_000)], Some(2));
        assert_eq!(n.after, None);
        // the frame falls by more than half a cycle: a reset, maybe
        p.counter = Some(Counter { cycle: 2, frame: 3_000, taken: Some(5_000) });
        let n = number(&p, &[cap("DSC_0005", 5, 6_000)], None);
        assert_eq!(n.doubts, vec![Doubt::Reset { after: 3_000, then: 5 }]);
        // missing date: left out
        let n = number(&p, &[Capture { group: ("/p".into(), "DSC_3001".into()), frame: 3001, taken: None, subsec: None, serial: None }], None);
        assert_eq!(n.no_date.len(), 1);
        assert!(n.cycles.is_empty());
    }

    /// A key in the made-up folder `/p`, joined as the system joins paths (`\\` on Windows).
    fn pk(name: &str) -> String {
        std::path::Path::new("/p").join(name).to_string_lossy().into_owned()
    }

    fn snap(names: &[&str]) -> Snapshot {
        let list = names.iter().map(|n| Entry { name: n.to_string(), is_file: true, len: 1, modified: 1, id: 0 }).collect();
        Snapshot { dirs: [("/p".to_string(), list)].into_iter().collect(), ..Default::default() }
    }

    #[test]
    fn a_raw_file_and_its_jpeg_get_the_same_number() {
        let mut p = nikon();
        p.counter = Some(Counter { cycle: 1, frame: 8000, taken: Some(100) });
        let s = snap(&["DSC_8333.JPG", "DSC_8333.NEF", "DSC_8333.NEF.xmp", "IMG_0001.JPG", "DSC_8334.JPG"]);
        let keys: Vec<String> = ["DSC_8333.JPG", "DSC_8333.NEF", "IMG_0001.JPG", "DSC_8334.JPG"].iter().map(|n| pk(n)).collect();
        let shot = |t| Facts { make: Some("NIKON CORPORATION".into()), model: Some("NIKON Z 6".into()), serial: Some("3012345".into()), taken: Some(t), subsec: None };
        let mut facts: HashMap<String, Facts> = keys.iter().map(|k| (k.clone(), shot(200))).collect();
        facts.insert(pk("DSC_8334.JPG"), Facts { serial: Some("3099999".into()), ..shot(300) });
        let rule = Rule { lowercase_extension: true, ..Default::default() };
        let (plan, numbered) = plan(&p, &keys, &rule, &s, &facts, None);
        let to = |from: &str| plan.rows.iter().find(|r| r.from == pk(from)).map(|r| (r.to_name(), r.status.clone()));
        assert_eq!(to("DSC_8333.JPG"), Some(("DZZ3018333.jpg".into(), Status::Rename)));
        assert_eq!(to("DSC_8333.NEF"), Some(("DZZ3018333.nef".into(), Status::Rename)));
        assert_eq!(to("DSC_8333.NEF.xmp"), Some(("DZZ3018333.nef.xmp".into(), Status::Rename)));
        assert_eq!(to("IMG_0001.JPG").map(|t| t.1), Some(Status::Skipped(crate::rename::Problem::NoNumber)));
        assert_eq!(to("DSC_8334.JPG").map(|t| t.1), Some(Status::Skipped(crate::rename::Problem::OtherCamera)));
        assert_eq!(numbered.after, Some(Counter { cycle: 1, frame: 8333, taken: Some(200) }));
    }

    /// Upstream's stacks: a raw file named in other case than its JPEG, and a JPEG with its Live
    /// Photo video, are one stack each. Each stack is one capture (numbered and counted once,
    /// whichever of its files were chosen), and all its files and sidecars get that number.
    #[test]
    fn a_stack_is_numbered_once_whatever_the_case_of_its_names() {
        let mut p = nikon();
        p.counter = Some(Counter { cycle: 1, frame: 8000, taken: Some(100) });
        let s = snap(&["DSC_8333.JPG", "dsc_8333.NEF", "dsc_8333.NEF.xmp", "Dsc_8333.xmp", "DSC_8334.JPG", "DSC_8334.MOV"]);
        // both files of the first stack chosen, only the photo of the second
        let keys: Vec<String> = ["DSC_8333.JPG", "dsc_8333.NEF", "DSC_8334.JPG"].iter().map(|n| pk(n)).collect();
        let shot = |t| Facts { make: Some("NIKON CORPORATION".into()), model: Some("NIKON Z 6".into()), serial: Some("3012345".into()), taken: Some(t), subsec: None };
        let facts: HashMap<String, Facts> = [(pk("DSC_8333.JPG"), shot(200)), (pk("dsc_8333.NEF"), shot(200)), (pk("DSC_8334.JPG"), shot(300))].into_iter().collect();
        let (caps, refused) = captures(&p, &keys, &facts);
        assert_eq!((caps.len(), refused.len()), (2, 0), "{caps:?}");
        let rule = Rule { lowercase_extension: true, ..Default::default() };
        let (plan, numbered) = plan(&p, &keys, &rule, &s, &facts, None);
        let to = |from: &str| plan.rows.iter().find(|r| r.from == pk(from)).map(|r| (r.to_name(), r.status.clone()));
        assert_eq!(to("DSC_8333.JPG"), Some(("DZZ3018333.jpg".into(), Status::Rename)));
        assert_eq!(to("dsc_8333.NEF"), Some(("DZZ3018333.nef".into(), Status::Rename)));
        assert_eq!(to("dsc_8333.NEF.xmp"), Some(("DZZ3018333.nef.xmp".into(), Status::Rename)));
        assert_eq!(to("Dsc_8333.xmp"), Some(("DZZ3018333.xmp".into(), Status::Rename)));
        assert_eq!(to("DSC_8334.JPG"), Some(("DZZ3018334.jpg".into(), Status::Rename)));
        if crate::video::is_video_extension("mov") {
            assert_eq!(to("DSC_8334.MOV"), Some(("DZZ3018334.mov".into(), Status::Rename)));
        }
        assert_eq!(plan.rows.iter().filter(|r| r.from == pk("DSC_8333.JPG") || r.from == pk("dsc_8333.NEF")).count(), 2, "each file once");
        // the counter counts two pictures, not four files
        let groups = crate::rename::renamed_groups(&plan);
        assert_eq!(groups.len(), 2, "{groups:?}");
        assert_eq!(numbered.only(&groups).after, Some(Counter { cycle: 1, frame: 8334, taken: Some(300) }));
        let mut ps = vec![p];
        advance(&mut ps, 1, &numbered.only(&groups), groups.len(), "rename");
        assert_eq!(ps[0].history.last().map(|h| h.pictures), Some(2));
    }

    /// Only a stack's cover chosen (a closed tile): its raw file's camera information is read
    /// too, and a raw file from another shot (another date) holds the stack back.
    #[test]
    fn a_stack_whose_files_disagree_is_held_back_when_only_its_cover_is_chosen() {
        let mut p = nikon();
        p.counter = Some(Counter { cycle: 1, frame: 8000, taken: Some(100) });
        let s = snap(&["DSC_8333.JPG", "dsc_8333.NEF"]);
        let keys = vec![pk("DSC_8333.JPG")];
        let all = crate::rename::with_companions(&keys, &s);
        assert_eq!(all, vec![pk("DSC_8333.JPG"), pk("dsc_8333.NEF")]);
        let shot = |t| Facts { make: Some("NIKON CORPORATION".into()), model: Some("NIKON Z 6".into()), serial: Some("3012345".into()), taken: Some(t), subsec: None };
        let facts: HashMap<String, Facts> = [(pk("DSC_8333.JPG"), shot(200)), (pk("dsc_8333.NEF"), shot(90_000))].into_iter().collect();
        let (plan, numbered) = plan(&p, &keys, &Rule::default(), &s, &facts, None);
        for r in &plan.rows {
            assert!(matches!(r.status, Status::Skipped(crate::rename::Problem::Disagree)), "{:?}", plan.rows);
        }
        assert!(numbered.places.is_empty());
        // the same shot: one number for both
        let facts: HashMap<String, Facts> = [(pk("DSC_8333.JPG"), shot(200)), (pk("dsc_8333.NEF"), shot(201))].into_iter().collect();
        let (plan, _) = super::plan(&p, &keys, &Rule::default(), &s, &facts, None);
        assert!(plan.rows.iter().all(|r| r.status == Status::Rename && r.to_name().starts_with("DZZ3018333.")), "{:?}", plan.rows);
        // learning a counter counts the stack once
        let learned = learn(&p, &[pk("DZZ3018333.JPG"), pk("dzz3018333.NEF")], &HashMap::new(), None);
        assert_eq!(learned.renamed, 1);
    }

    #[test]
    fn counters_move_forward_only_and_undo_puts_them_back() {
        let mut ps = vec![nikon()];
        ps[0].counter = Some(Counter { cycle: 1, frame: 100, taken: Some(10) });
        let n = number(&ps[0], &[cap("DSC_0200", 200, 20)], None);
        let change = advance(&mut ps, 1, &n, 1, "rename").unwrap();
        assert_eq!(ps[0].counter, Some(Counter { cycle: 1, frame: 200, taken: Some(20) }));
        assert_eq!(ps[0].history.last().map(|h| (h.how.as_str(), h.from, h.to)), Some(("rename", (1, 200), (1, 200))));
        // an older batch, its cycle confirmed: history only
        let old = number(&ps[0], &[cap("DSC_0050", 50, 5)], Some(1));
        advance(&mut ps, 1, &old, 1, "rename");
        assert_eq!(ps[0].counter.map(|c| c.frame), Some(200));
        // only the groups really renamed count
        let both = number(&ps[0], &[cap("DSC_0300", 300, 30), cap("DSC_0400", 400, 40)], None);
        let first: std::collections::HashSet<_> = [("/p".to_string(), "DSC_0300".to_string())].into_iter().collect();
        assert_eq!(both.after.map(|c| c.frame), Some(400));
        assert_eq!(both.only(&first).after.map(|c| c.frame), Some(300));
        assert_eq!(both.only(&Default::default()).after, None);
        // undo the first: back to 100
        assert!(put_back(&mut ps, &change));
        assert_eq!(ps[0].counter.map(|c| c.frame), Some(100));
        // a second undo finds the counter moved since: left alone
        assert!(!put_back(&mut ps, &change));
    }

    #[test]
    fn profiles_keep_their_counter_when_changed() {
        let mut ps = vec![];
        let id = save(&mut ps, Profile { id: 0, ..nikon() }).unwrap();
        set_counter(&mut ps, id, Some(Counter { cycle: 3, frame: 1, taken: None }), "set");
        save(&mut ps, Profile { id, prefix: "NZ6".into(), counter: None, ..nikon() }).unwrap();
        assert_eq!((ps[0].prefix.as_str(), ps[0].counter.map(|c| c.cycle)), ("NZ6", Some(3)));
        assert!(save(&mut ps, Profile { id: 0, ..nikon() }).is_err(), "two cameras of one name");
        let id2 = save(&mut ps, Profile { id: 0, name: "Spare".into(), ..nikon() }).unwrap();
        assert!(id2 != id && id2 != 0);
        // the profile is kept in library.json: an older reader of a newer field still loads it
        let json = serde_json::to_string(&ps).unwrap();
        let back: Vec<Profile> = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ps);
        let partial: Profile = serde_json::from_str(r#"{"id":7,"name":"Old","future_field":1}"#).unwrap();
        assert_eq!((partial.cycle_digits, partial.patterns.len()), (1, 1));
    }

    #[test]
    fn an_archive_gives_the_counter() {
        let p = nikon();
        let shot = |t| Facts { model: Some("NIKON Z 6".into()), serial: Some("3012345".into()), taken: Some(t), ..Default::default() };
        let names = [("DZZ3009990.jpg", 10), ("DZZ3009990.nef", 10), ("DZZ3010004.jpg", 20), ("DZZ3010002.jpg", 30), ("DSC_0007.JPG", 40), ("DSC_0009.JPG", 50), ("DSC_0003.JPG", 5), ("Holiday.jpg", 60)];
        let keys: Vec<String> = names.iter().map(|(n, _)| format!("/a/{n}")).collect();
        let facts: HashMap<String, Facts> = names.iter().map(|(n, t)| (format!("/a/{n}"), shot(*t))).collect();
        let l = learn(&p, &keys, &facts, None);
        assert_eq!((l.renamed, l.camera_named, l.other_names), (3, 2, 1), "{l:?}");
        assert_eq!(l.out_of_order, 1, "1-0002 taken after 1-0004");
        // DSC_0007 and 0009 come after 1-0004: the same cycle; DSC_0003 is older and ignored
        assert_eq!(l.counter, Some(Counter { cycle: 1, frame: 9, taken: Some(50) }));
        assert_eq!(l.doubts, vec![Doubt::OutOfOrder { pictures: 1 }], "setting it needs a confirmation");
        // camera names only: from the cycle the user gives
        let only: Vec<String> = keys.iter().filter(|k| k.contains("DSC_")).cloned().collect();
        let l = learn(&p, &only, &facts, None);
        assert_eq!(l.doubts, vec![Doubt::NoCounter]);
        let l = learn(&p, &only, &facts, Some(4));
        assert_eq!((l.counter.map(|c| c.place()), l.doubts), (Some((4, 9)), vec![]));
        // a camera name without a date is left out: the counter may be too low
        let mut facts = facts;
        facts.insert("/a/DSC_0011.JPG".into(), Facts { model: Some("NIKON Z 6".into()), serial: Some("3012345".into()), ..Default::default() });
        let mut with = only.clone();
        with.push("/a/DSC_0011.JPG".into());
        let l = learn(&p, &with, &facts, Some(4));
        assert_eq!((l.counter.map(|c| c.place()), l.doubts), (Some((4, 9)), vec![Doubt::NoDate { pictures: 1 }]));
    }

    fn burst(stem: &str, frame: u32, taken: i64, subsec: Option<u32>) -> Capture {
        Capture { subsec, ..cap(stem, frame, taken) }
    }

    fn cycle_of(n: &Numbered, stem: &str) -> u32 {
        n.cycles[&("/p".to_string(), stem.to_string())]
    }

    /// A burst shot in one second: without fractions of a second the frames go on from the one
    /// before, so a burst crossing 9999 → 0001 puts 0001 and 0002 in the next cycle; with them,
    /// the fractions give the order.
    #[test]
    fn bursts_of_one_second_keep_their_order() {
        let mut p = nikon();
        p.counter = Some(Counter { cycle: 1, frame: 9990, taken: Some(1_000) });
        let caps = [burst("DSC_0002", 2, 2_000, None), burst("DSC_9998", 9998, 2_000, None), burst("DSC_0001", 1, 2_000, None), burst("DSC_9999", 9999, 2_000, None)];
        let n = number(&p, &caps, None);
        assert_eq!(n.doubts, vec![], "a burst over the rollover is not a reset");
        assert_eq!([cycle_of(&n, "DSC_9998"), cycle_of(&n, "DSC_9999"), cycle_of(&n, "DSC_0001"), cycle_of(&n, "DSC_0002")], [1, 1, 2, 2]);
        assert_eq!(n.after.map(|c| c.place()), Some((2, 2)));
        // the same burst as a first batch, with no frame before: it starts after the largest gap
        let n = number(&nikon(), &caps, Some(1));
        assert_eq!([cycle_of(&n, "DSC_9998"), cycle_of(&n, "DSC_9999"), cycle_of(&n, "DSC_0001"), cycle_of(&n, "DSC_0002")], [1, 1, 2, 2]);
        assert_eq!(n.span, Some(((1, 9998), (2, 2))));
        // fractions of the second give the order when every picture has its own
        let caps = [burst("DSC_0101", 101, 2_000, Some(900)), burst("DSC_0100", 100, 2_000, Some(100)), burst("DSC_0102", 102, 2_001, Some(0))];
        let n = number(&p, &caps, Some(3));
        let order: Vec<u32> = in_order(caps.iter().collect(), 9999, None).iter().map(|c| c.frame).collect();
        assert_eq!(order, [100, 101, 102]);
        assert_eq!(n.doubts, vec![]);
        // a burst inside a cycle, in one second, given in any order
        let caps = [burst("DSC_0503", 503, 2_000, None), burst("DSC_0501", 501, 2_000, None), burst("DSC_0502", 502, 2_000, None)];
        let order: Vec<u32> = in_order(caps.iter().collect(), 9999, Some(400)).iter().map(|c| c.frame).collect();
        assert_eq!(order, [501, 502, 503]);
    }

    /// The same frame number twice (a copy in another folder, or another camera) is put in the
    /// same cycle, never a whole cycle later, and must be checked.
    #[test]
    fn a_frame_number_twice_is_a_doubt_not_a_new_cycle() {
        let mut p = nikon();
        p.counter = Some(Counter { cycle: 1, frame: 100, taken: Some(1_000) });
        let a = cap("DSC_0200", 200, 2_000);
        let b = Capture { group: ("/copy".into(), "DSC_0200".into()), ..cap("DSC_0200", 200, 2_000) };
        let n = number(&p, &[a.clone(), b.clone()], None);
        assert_eq!(n.doubts, vec![Doubt::SameFrame { frame: 200 }]);
        assert_eq!((n.cycles[&a.group], n.cycles[&b.group]), (1, 1));
        // the counter's own frame again: the same cycle, to check
        let n = number(&p, &[cap("DSC_0100", 100, 2_000)], None);
        assert_eq!((cycle_of(&n, "DSC_0100"), n.doubts.clone()), (1, vec![Doubt::SameFrame { frame: 100 }]));
        assert_eq!(n.after, None, "not further than the counter");
    }

    /// Several bodies of one model: a profile without a serial number doubts a batch from two
    /// bodies; one with a serial number refuses the other body and doubts pictures without one.
    #[test]
    fn several_bodies_of_one_model_are_doubted() {
        let mut p = Profile { serial: String::new(), ..nikon() };
        p.counter = Some(Counter { cycle: 1, frame: 100, taken: Some(1_000) });
        let a = cap("DSC_0200", 200, 2_000);
        let b = Capture { serial: Some("3099999".into()), ..cap("DSC_0300", 300, 3_000) };
        assert_eq!(number(&p, &[a.clone(), b.clone()], None).doubts, vec![Doubt::SeveralBodies { bodies: 2 }]);
        assert_eq!(number(&p, std::slice::from_ref(&a), None).doubts, vec![]);
        let mut q = nikon();
        q.counter = p.counter;
        let none = Capture { serial: None, ..cap("DSC_0400", 400, 4_000) };
        assert_eq!(number(&q, &[a.clone(), none], None).doubts, vec![Doubt::NoSerial { pictures: 1 }]);
        assert_eq!(number(&q, &[a], None).doubts, vec![]);
        // the batch's facts: the other body is refused before numbering
        let keys = vec![pk("DSC_0200.JPG"), pk("DSC_0300.JPG")];
        let f = |serial: &str, t| Facts { model: Some("NIKON Z 6".into()), serial: Some(serial.into()), taken: Some(t), ..Default::default() };
        let facts: HashMap<String, Facts> = [(pk("DSC_0200.JPG"), f("3012345", 2_000)), (pk("DSC_0300.JPG"), f("3099999", 3_000))].into_iter().collect();
        let (caps, refused) = captures(&q, &keys, &facts);
        assert_eq!(caps.len(), 1);
        assert_eq!(refused.get(&("/p".to_string(), crate::stacks::name_key("DSC_0300"))), Some(&crate::rename::Problem::OtherCamera));
    }

    /// A raw file and its JPEG that disagree on the date, the model or the serial number are
    /// not numbered at all: which one tells the truth is not known.
    #[test]
    fn a_raw_and_jpeg_that_disagree_are_left_out() {
        let p = Profile { serial: String::new(), ..nikon() };
        let f = |serial: &str, t| Facts { model: Some("NIKON Z 6".into()), serial: Some(serial.into()), taken: Some(t), ..Default::default() };
        let keys: Vec<String> = ["DSC_0001.JPG", "DSC_0001.NEF", "DSC_0002.JPG", "DSC_0002.NEF", "DSC_0003.JPG", "DSC_0003.NEF"].iter().map(|n| pk(n)).collect();
        let facts: HashMap<String, Facts> = [
            (keys[0].clone(), f("1", 1_000)),
            (keys[1].clone(), f("1", 1_001)),
            (keys[2].clone(), f("1", 2_000)),
            (keys[3].clone(), f("1", 2_100)),
            (keys[4].clone(), f("1", 3_000)),
            (keys[5].clone(), f("2", 3_000)),
        ]
        .into_iter()
        .collect();
        let (caps, refused) = captures(&p, &keys, &facts);
        assert_eq!(caps.iter().map(|c| c.frame).collect::<Vec<_>>(), [1], "a second apart is the same shot");
        for stem in ["DSC_0002", "DSC_0003"] {
            assert_eq!(refused.get(&("/p".to_string(), crate::stacks::name_key(stem))), Some(&crate::rename::Problem::Disagree), "{stem}");
        }
    }

    /// A camera reset (the numbering started again at 0001 by the user, not by going round), and
    /// pictures older than the counter (historical ones found later).
    #[test]
    fn resets_and_older_pictures_never_move_the_counter_back() {
        let mut p = nikon();
        p.counter = Some(Counter { cycle: 3, frame: 4_000, taken: Some(10_000) });
        // historical pictures found later: older than the counter, proposed in its cycle or the
        // one before, never moving it
        let n = number(&p, &[cap("DSC_5000", 5_000, 5_000), cap("DSC_5001", 5_001, 5_001)], None);
        assert_eq!((n.start_cycle, n.after, n.doubts.clone()), (2, None, vec![Doubt::OlderThanCounter]));
        // a reset after the counter: the cycle goes up, but it must be confirmed
        let n = number(&p, &[cap("DSC_0001", 1, 20_000), cap("DSC_0002", 2, 20_001)], None);
        assert_eq!((n.start_cycle, n.doubts.clone()), (4, vec![Doubt::Reset { after: 4_000, then: 1 }]));
        // confirmed by giving the cycle: no doubt left, the counter goes on from there
        let n = number(&p, &[cap("DSC_0001", 1, 20_000), cap("DSC_0002", 2, 20_001)], Some(4));
        assert_eq!((n.doubts.clone(), n.after.map(|c| c.place())), (vec![], Some((4, 2))));
    }

    /// `cargo test --release -p albumcraft-core camera_numbering_speed -- --ignored --nocapture`:
    /// numbering and planning a card of 1,000 and 10,000 pictures (half with a raw file and its
    /// sidecar), the count going round every 9,999, and learning the counter back from them.
    #[test]
    #[ignore]
    fn camera_numbering_speed() {
        let mut p = nikon();
        p.cycle_digits = 2;
        for n in [1_000usize, 10_000] {
            let name = |i: usize| format!("DSC_{:04}", i % 9999 + 1);
            let mut list = vec![];
            for i in 0..n {
                list.push(format!("{}.JPG", name(i)));
                if i % 2 == 0 {
                    list.push(format!("{}.NEF", name(i)));
                    list.push(format!("{}.NEF.xmp", name(i)));
                }
            }
            // one folder per cycle: a name comes back after 9,999 pictures
            let mut dirs: HashMap<String, Vec<Entry>> = HashMap::new();
            let mut keys = vec![];
            let mut facts = HashMap::new();
            for i in 0..n {
                let dir = format!("/p/{}", i / 9999);
                let e = dirs.entry(dir.clone()).or_default();
                e.push(Entry { name: format!("{}.JPG", name(i)), is_file: true, len: 1, modified: 1, id: 0 });
                if i % 2 == 0 {
                    e.push(Entry { name: format!("{}.NEF", name(i)), is_file: true, len: 1, modified: 1, id: 0 });
                    e.push(Entry { name: format!("{}.NEF.xmp", name(i)), is_file: true, len: 1, modified: 1, id: 0 });
                }
                let key = std::path::Path::new(&dir).join(format!("{}.JPG", name(i))).to_string_lossy().into_owned();
                facts.insert(key.clone(), Facts { make: Some("NIKON CORPORATION".into()), model: Some("NIKON Z 6".into()), serial: Some("3012345".into()), taken: Some(1_000 + i as i64), subsec: None });
                keys.push(key);
            }
            let s = Snapshot { dirs: dirs.into_iter().collect(), ..Default::default() };
            let rule = Rule { lowercase_extension: true, ..Default::default() };
            let t = std::time::Instant::now();
            let (plan, numbered) = plan(&p, &keys, &rule, &s, &facts, Some(1));
            let planned = t.elapsed();
            let renamed: Vec<String> = plan.rows.iter().filter(|r| r.status.moves() && r.role == crate::rename::Role::Picture).map(|r| r.to.clone()).collect();
            let renamed_facts: HashMap<String, Facts> = plan.rows.iter().filter(|r| r.role == crate::rename::Role::Picture).filter_map(|r| facts.get(&r.from).map(|f| (r.to.clone(), f.clone()))).collect();
            let t = std::time::Instant::now();
            let l = learn(&p, &renamed, &renamed_facts, None);
            println!("{n} pictures, {} files: plan {planned:?}, {:?}, last {:?}; learn {:?} -> {:?}", list.len(), plan.counts(), numbered.after.map(|c| c.place()), t.elapsed(), l.counter.map(|c| c.place()));
            assert_eq!(l.counter.map(|c| c.place()), numbered.after.map(|c| c.place()));
        }
    }
}
