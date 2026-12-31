//! Regression tests from the independent review of camera numbering (Astra-6.3, December 2026).

use crate::camera_numbers::{self as camera, Doubt, Facts, Profile};
use crate::rename::{self, Problem, Rule, Status};
use std::fs;
use std::path::{Path, PathBuf};

fn dir(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("albumcraft-camera-audit-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn profile() -> Profile {
    Profile { name: "Camera A".into(), prefix: "DZZ30".into(), first_cycle: 1, ..Default::default() }
}

fn photo(d: &Path, name: &str) -> String {
    let path = d.join(name);
    fs::write(&path, b"file").unwrap();
    path.to_str().unwrap().into()
}

fn facts(key: &str, serial: &str, seconds: i64, ms: u32) -> (String, Facts) {
    (key.into(), Facts { taken: Some(seconds), subsec: Some(ms), serial: Some(serial.into()), ..Default::default() })
}

/// A raw file and its JPEG from different bodies and times are held back whichever of them was
/// chosen: the companion's camera information is read too.
#[test]
fn an_unselected_raw_companion_cannot_bypass_camera_checks() {
    let d = dir("companion");
    let jpeg = photo(&d, "DSC_8333.JPG");
    let raw = photo(&d, "DSC_8333.NEF");
    let keys = [jpeg.clone(), raw.clone()];
    let facts = [facts(&jpeg, "A", 100, 1), facts(&raw, "B", 300, 2)].into_iter().collect();
    let snap = rename::snapshot(&rename::dirs_of(&keys));
    let run = |selected: &[String]| camera::plan(&profile(), selected, &Rule::default(), &snap, &facts, Some(1)).0;
    for selected in [&keys[..], &keys[..1], &keys[1..]] {
        let plan = run(selected);
        assert!(plan.moves().is_empty(), "{plan:#?}");
        assert!(plan.rows.iter().any(|r| r.status == Status::Skipped(Problem::Disagree)));
    }
    let _ = fs::remove_dir_all(&d);
}

/// A camera removed and another added never share a number: a preset or an Undo naming the
/// first must not find the second.
#[test]
fn profile_ids_outlive_camera_deletion() {
    let mut list = Vec::new();
    let first = camera::save(&mut list, profile()).unwrap();
    list.clear();
    let second = camera::save(&mut list, Profile { name: "Camera B".into(), ..profile() }).unwrap();
    assert_ne!(first, second);
    assert!(first != 0 && second != 0);
}

/// Learning from an archive keeps the fraction of a second: 0001 taken just after 9999 in the
/// same second goes on to the next cycle; without the fractions the result must be confirmed.
#[test]
fn archive_rollover_during_one_second_is_not_silently_discarded() {
    let d = dir("rollover");
    let high = photo(&d, "DZZ3019999.jpg");
    let later = photo(&d, "DSC_0001.jpg");
    let with: std::collections::HashMap<String, Facts> = [facts(&high, "A", 100, 10), facts(&later, "A", 100, 950)].into_iter().collect();
    let learned = camera::learn(&profile(), &[high.clone(), later.clone()], &with, None);
    assert_eq!(learned.counter.map(|c| (c.cycle, c.frame)), Some((2, 1)), "{learned:?}");
    // without the fraction of a second: counted, and a doubt to confirm
    let without: std::collections::HashMap<String, Facts> = with.into_iter().map(|(k, mut f)| {
        f.subsec = None;
        (k, f)
    }).collect();
    let learned = camera::learn(&profile(), &[high, later], &without, None);
    assert!(learned.doubts.iter().any(|d| matches!(d, Doubt::SameSecond { pictures: 1 })), "{learned:?}");
    let _ = fs::remove_dir_all(&d);
}

/// The counter the preview shows is the one the rename sets: from the groups really renamed.
#[test]
fn preview_predicts_the_counter_after_skipping_conflicts() {
    let d = dir("predict");
    let a = photo(&d, "DSC_8333.JPG");
    let b = photo(&d, "DSC_8334.JPG");
    photo(&d, "DZZ3018334.JPG");
    let facts = [facts(&a, "A", 100, 1), facts(&b, "A", 101, 2)].into_iter().collect();
    let keys = [a, b];
    let snap = rename::snapshot(&rename::dirs_of(&keys));
    let (plan, n) = camera::plan(&profile(), &keys, &Rule::default(), &snap, &facts, Some(1));
    let expected = n.only(&rename::renamed_groups(&plan)).after;
    assert_eq!(plan.moves().len(), 1);
    assert_eq!(n.after, expected);
    assert_eq!(n.after.map(|c| c.frame), Some(8333));
    let _ = fs::remove_dir_all(&d);
}

/// A preview approved for one camera can't rename for another, even one giving the same names.
#[test]
fn preview_cannot_advance_a_different_camera_with_identical_names() {
    use crate::commands::{self, Headless, Host};
    use crate::filemeta;
    use crate::library::Store;
    use craft_tiff::{IfdBuilder, Value, tags};
    use serde_json::json;
    let d = dir("other-camera");
    let mut jpeg = Vec::new();
    image::RgbImage::new(8, 8).write_with_encoder(image::codecs::jpeg::JpegEncoder::new(&mut jpeg)).unwrap();
    let mut exif = IfdBuilder::new();
    exif.set(tags::DATE_TIME_ORIGINAL, Value::Ascii("2024:05:01 10:00:00".into()));
    let mut root = IfdBuilder::new();
    root.set_child(tags::EXIF_IFD, exif);
    let pic = d.join("DSC_8333.JPG");
    fs::write(&pic, filemeta::jpeg_with_exif(&jpeg, &filemeta::write_exif_block(&root, None).unwrap()).unwrap()).unwrap();
    let db = d.join("library.json");
    let mut store = Store { roots: vec![d.to_str().unwrap().into()], ..Default::default() };
    camera::save(&mut store.camera_profiles, profile()).unwrap();
    camera::save(&mut store.camera_profiles, Profile { name: "Camera B".into(), ..profile() }).unwrap();
    store.save_to(&db).unwrap();
    let mut h = Headless::open(db).unwrap();
    let mut args = json!({"camera_profile":"Camera A","keys":[pic],"start_cycle":1});
    let preview = commands::run(&mut h, "preview_rename", &args).unwrap().finish().unwrap().value;
    assert_eq!(preview["counts"]["renamed"], 1);
    args["plan"] = preview["plan"].clone();
    args["camera_profile"] = json!("Camera B");
    let result = commands::run(&mut h, "rename_pictures", &args).and_then(|o| o.finish());
    assert!(result.is_err() && pic.exists() && h.store().camera_profiles.iter().all(|p| p.counter.is_none()), "{result:?}");
    // the same preview, applied with its own camera, renames
    args["camera_profile"] = json!("Camera A");
    let result = commands::run(&mut h, "rename_pictures", &args).and_then(|o| o.finish());
    assert!(result.is_ok() && !pic.exists(), "{result:?}");
    let _ = fs::remove_dir_all(&d);
}
