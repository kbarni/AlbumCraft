//! Exporting edited copies of pictures as new files (originals are never touched).

use crate::imaging::{self, EditOp};
use image::RgbaImage;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// A signature or logo laid on exported pictures (`Store.export_signature`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Signature {
    pub on: bool,
    /// A picture file (`logo`) rather than a line of text.
    pub use_logo: bool,
    pub text: String,
    pub logo: Option<String>,
    /// 0…8 = top-left … bottom-right in reading order.
    pub anchor: u8,
    /// Letter height, as a fraction of the picture's shorter side.
    pub text_size: f32,
    /// The logo's longer side, as a fraction of the picture's shorter side.
    pub logo_size: f32,
    pub opacity: f32,
    pub color: [u8; 3],
    /// A soft halo so the text reads on any picture.
    pub halo: bool,
}

impl Default for Signature {
    fn default() -> Self {
        Signature { on: false, use_logo: false, text: String::new(), logo: None, anchor: 8, text_size: 0.04, logo_size: 0.15, opacity: 0.85, color: [255, 255, 255], halo: true }
    }
}

impl Signature {
    /// Something would be drawn (switched on, with text or a logo file).
    pub fn shows(&self) -> bool {
        self.on && if self.use_logo { self.logo.is_some() } else { !self.text.trim().is_empty() }
    }
}

/// A fixed size a platform asks for: the copy is cropped to its shape (`framing`) and scaled to
/// it. `id` names it in commands; the window names it (`labels::export_format`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format {
    pub id: &'static str,
    pub width: u32,
    pub height: u32,
}

/// The formats offered, in the order shown.
pub const FORMATS: [Format; 13] = [
    Format { id: "youtube_video", width: 1920, height: 1080 },
    Format { id: "youtube_thumbnail", width: 1280, height: 720 },
    Format { id: "instagram_portrait", width: 1080, height: 1350 },
    Format { id: "instagram_square", width: 1080, height: 1080 },
    Format { id: "instagram_landscape", width: 1080, height: 566 },
    Format { id: "instagram_story", width: 1080, height: 1920 },
    Format { id: "tiktok", width: 1080, height: 1920 },
    Format { id: "facebook_post", width: 1200, height: 630 },
    Format { id: "x_post", width: 1600, height: 900 },
    Format { id: "linkedin_post", width: 1200, height: 627 },
    Format { id: "pinterest_pin", width: 1000, height: 1500 },
    Format { id: "screen_full_hd", width: 1920, height: 1080 },
    Format { id: "screen_4k", width: 3840, height: 2160 },
];

impl Format {
    pub fn by_id(id: &str) -> Option<Format> {
        FORMATS.iter().copied().find(|f| f.id == id)
    }

    /// Width / height.
    pub fn ratio(&self) -> f32 {
        self.width as f32 / self.height.max(1) as f32
    }
}

/// How the copies are made.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Longest side in pixels; 0 = the picture's own size.
    pub max_dim: u32,
    pub quality: u8,
    /// Keep the original's camera information (`exifinfo::exif_to_keep`).
    pub camera_info: bool,
    /// Written into the copy's EXIF (Artist, Copyright) when not empty, replacing the original's.
    pub creator: String,
    pub copyright: String,
    pub signature: Option<Signature>,
    /// Put the picture's notes (rating, caption, tags, people) in the copy's XMP.
    pub notes: bool,
    /// Keep the original's colour space (Display P3, Adobe RGB…) with its profile, instead of
    /// turning the copy into sRGB (`cms::keeping_colours`). For printing and further editing;
    /// copies for the web, mail and galleries stay sRGB.
    pub original_colours: bool,
    /// Cropped to this format's shape and scaled to its size (`max_dim` is then not used).
    pub format: Option<Format>,
    /// With a format: the whole picture inside it, this colour around it, instead of cropped.
    pub padding: Option<crate::framing::Padding>,
}

/// What a copy carries besides the picture: the position for its EXIF and XMP, and the notes
/// for its XMP (written when `Options.notes`).
#[derive(Clone, Debug, Default)]
pub struct Carried {
    pub gps: Option<crate::geo::LatLon>,
    pub notes: crate::xmp::XmpNotes,
    /// With a format: where its box sits (centre, fractions of the edited picture), else found
    /// from the faces (`faces`) and the picture itself (`framing::auto_at`).
    pub frame_at: Option<[f32; 2]>,
    /// The picture's faces (left, top, width, height in the unedited, upright picture).
    pub faces: Vec<[f32; 4]>,
}

impl Carried {
    /// The XMP packet for the copy, None when it would hold nothing. The date the user set is
    /// always in it (a year or a month alone can only be said there), the rest when
    /// `opts.notes`.
    fn packet(&self, opts: &Options) -> Option<String> {
        let mut n = if opts.notes { self.notes.clone() } else { crate::xmp::XmpNotes { date: self.notes.date, ..Default::default() } };
        if opts.notes {
            n.gps = self.gps.map(|g| [g.lat, g.lon]);
        }
        if n.is_empty() {
            return None;
        }
        crate::xmp::merge(None, &n, false).ok()
    }
}

/// Read a logo file for `sign` (any picture format; its transparency is kept).
pub fn load_logo(path: &str) -> Result<RgbaImage, String> {
    if crate::heif::is_heif(path) {
        return crate::heif::load(path, 0).ok_or_else(|| crate::msg!("export-logo-bad", "the logo {path} can't be read ({error})", path = path, error = "HEIF").to_string());
    }
    image::open(path).map(|i| i.to_rgba8()).map_err(|e| crate::msg!("export-logo-bad", "the logo {path} can't be read ({error})", path = path, error = e).to_string())
}

/// Draw the signature on a picture: the text (with `decor`'s text drawing) or `logo`.
pub fn sign(img: RgbaImage, sig: &Signature, logo: Option<&RgbaImage>) -> RgbaImage {
    if !sig.shows() {
        return img;
    }
    if sig.use_logo {
        let mut img = img;
        if let Some(l) = logo {
            crate::decor::stamp(&mut img, l, sig.anchor, sig.logo_size, sig.opacity);
        }
        return img;
    }
    let short = img.width().min(img.height()) as f32;
    // the text step measures letters by the picture's height
    let size = sig.text_size * short / img.height().max(1) as f32;
    let t = crate::decor::TextOverlay { text: sig.text.trim().to_string(), anchor: sig.anchor, size, color: sig.color, halo: sig.halo, ..Default::default() };
    let drawn = crate::decor::Decor::Text(t).apply(img.clone());
    if sig.opacity >= 0.999 { drawn } else { crate::decor::blend(&img, &drawn, sig.opacity) }
}

/// Export one picture with its edits as `<stem>.jpg` in `dir` (or `<stem>-1.jpg`, … when taken),
/// made as `opts` says, with `gps` in its EXIF and `logo` for a logo signature (`load_logo`).
/// Never overwrites a file, and removes its own half-written file when something fails.
pub fn export_one(key: &str, edits: &[EditOp], dir: &Path, stem: &str, opts: &Options, carried: &Carried, logo: Option<&RgbaImage>) -> Result<PathBuf, String> {
    let gps = carried.gps;
    // a format crops after the edits: read at full size, the size is set at the end
    let max_dim = if opts.format.is_some() { 0 } else { opts.max_dim };
    let (src, profile) = if opts.original_colours { crate::cms::keeping_colours(|| imaging::load_source(key, max_dim)) } else { (imaging::load_source(key, max_dim), None) };
    let src = src.ok_or_else(|| crate::msg!("export-unreadable", "the picture could not be read"))?;
    // the edits and the signature work on the pixels as they are, in that colour space
    let mut img = imaging::apply_all(&src, edits);
    let signed = |img: RgbaImage| match &opts.signature {
        Some(sig) => sign(img, sig, logo),
        None => img,
    };
    if let (Some(f), Some(pad)) = (opts.format, &opts.padding) {
        // signed before the background goes round it: on the picture, not on its border
        img = crate::framing::fit(&img, f.width, f.height, pad, signed);
    } else if let Some(f) = opts.format {
        let at = carried.frame_at.unwrap_or_else(|| {
            let size = [src.width() as f32, src.height() as f32];
            let faces: Vec<[f32; 4]> = carried.faces.iter().filter_map(|r| crate::geometry::rect_to_edited(edits, size, *r)).collect();
            crate::framing::auto_at(&img, &faces, f.ratio())
        });
        img = signed(crate::framing::apply(&img, f.width, f.height, at));
    } else {
        img = signed(img);
    }
    let rgb = image::DynamicImage::ImageRgba8(img).to_rgb8();
    // encoded before the file is made, so that a failure leaves nothing behind
    let mut jpeg = vec![];
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, opts.quality.clamp(1, 100));
    // the pictures are turned into sRGB as they are read (`cms`), unless their own colours were
    // kept: the copy says which
    let _ = image::ImageEncoder::set_icc_profile(&mut encoder, profile.clone().unwrap_or_else(crate::cms::srgb_icc));
    rgb.write_with_encoder(encoder).map_err(|e| e.to_string())?;
    let mut ifd0 = if opts.camera_info { crate::exifinfo::exif_to_keep(key) } else { craft_tiff::IfdBuilder::new() };
    for (tag, text) in [(craft_tiff::tags::ARTIST, &opts.creator), (craft_tiff::tags::COPYRIGHT, &opts.copyright)] {
        let text = text.trim();
        if !text.is_empty() {
            ifd0.set(tag, craft_tiff::Value::Ascii(text.to_string()));
        }
    }
    if let Some(d) = &carried.notes.date {
        set_exif_date(&mut ifd0, d);
    }
    // a ColorSpace copied from the original must agree with the profile: 1 = sRGB, else
    // "uncalibrated" (the interoperability directory, Adobe RGB's other mark, is never copied)
    if let Some(exif) = ifd0.children.get_mut(&craft_tiff::tags::EXIF_IFD)
        && exif.entries.contains_key(&EXIF_COLOR_SPACE)
    {
        exif.set(EXIF_COLOR_SPACE, craft_tiff::Value::Short(vec![if profile.is_some() { 0xFFFF } else { 1 }]));
    }
    if let Some(at) = gps {
        ifd0.set_child(craft_tiff::tags::GPS_IFD, crate::geo::exif_gps_ifd(at));
    }
    if !ifd0.entries.is_empty() || !ifd0.children.is_empty() {
        // an original field the writer refuses must not cost the location
        let with = crate::filemeta::write_exif_block(&ifd0, None).and_then(|b| crate::filemeta::jpeg_with_exif(&jpeg, &b));
        jpeg = match (with, gps) {
            (Ok(j), _) => j,
            (Err(_), None) => jpeg,
            (Err(_), Some(at)) => crate::filemeta::jpeg_with_exif(&jpeg, &crate::geo::exif_with_gps(at))?,
        };
    }
    if let Some(packet) = carried.packet(opts) {
        // a packet too large to go in (thousands of tags) leaves the copy without it
        if let Ok(j) = crate::xmp::jpeg_with_xmp(&jpeg, &packet) {
            jpeg = j;
        }
    }
    // a free name, never one already there; written whole or not at all (`craft-atomic`)
    let mut n = 0;
    loop {
        let out = if n == 0 { dir.join(format!("{stem}.jpg")) } else { dir.join(format!("{stem}-{n}.jpg")) };
        match craft_atomic::write_new(&out, &jpeg) {
            Ok(()) => return Ok(out),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 10_000 => n += 1,
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Put the date the user set in a copy's EXIF, in place of the camera's: when it was taken and
/// digitized (a year or a month alone as its first day, which EXIF needs; the XMP says how
/// much is known), without the camera's time zone and fractions of a second, which were about
/// the other date.
/// EXIF ColorSpace (in the Exif directory).
const EXIF_COLOR_SPACE: u16 = 0xA001;

fn set_exif_date(ifd0: &mut craft_tiff::IfdBuilder, d: &craft_metadata::DateTime) {
    use craft_tiff::{Value, tags};
    let exif = ifd0.children.entry(tags::EXIF_IFD).or_default();
    for tag in [tags::OFFSET_TIME_ORIGINAL, tags::OFFSET_TIME_DIGITIZED, tags::SUBSEC_TIME_ORIGINAL, tags::SUBSEC_TIME_DIGITIZED] {
        exif.entries.remove(&tag);
    }
    let text = crate::taken::exif_text(d);
    exif.set(tags::DATE_TIME_ORIGINAL, Value::Ascii(text.clone()));
    exif.set(tags::DATE_TIME_DIGITIZED, Value::Ascii(text));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Options {
        Options { max_dim: 64, quality: 80, camera_info: true, ..Default::default() }
    }

    #[test]
    fn a_format_crops_where_asked_and_sets_the_size() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-format-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // a 600 × 400 picture, dark on the left half and light on the right
        let src = dir.join("halves.png");
        image::RgbImage::from_fn(600, 400, |x, _| if x < 300 { image::Rgb([20, 20, 20]) } else { image::Rgb([230, 230, 230]) }).save(&src).unwrap();
        let key = src.to_string_lossy().to_string();
        let square = Format { id: "t", width: 200, height: 200 };
        let opts = Options { quality: 95, format: Some(square), max_dim: 50, ..Default::default() };
        let at_right = Carried { frame_at: Some([1.0, 0.5]), ..Default::default() };
        let out = export_one(&key, &[], &dir, "right", &opts, &at_right, None).unwrap();
        let img = image::open(&out).unwrap().to_rgb8();
        assert_eq!(img.dimensions(), (200, 200), "the format's size, not max_dim");
        // the box spans x 200…600 of the picture: its middle third (x 60 here, 320 there) is light
        assert!(img.get_pixel(60, 100)[0] > 200 && img.get_pixel(10, 100)[0] < 50, "the right part");
        let left = export_one(&key, &[], &dir, "left", &opts, &Carried { frame_at: Some([0.0, 0.5]), ..Default::default() }, None).unwrap();
        assert!(image::open(&left).unwrap().to_rgb8().get_pixel(140, 100)[0] < 50, "x 0…400: dark up to 300");
        // placed by itself over a face on the right
        let face = Carried { faces: vec![[0.8, 0.4, 0.1, 0.15]], ..Default::default() };
        let auto = export_one(&key, &[], &dir, "face", &opts, &face, None).unwrap();
        // (moved right enough to hold the face: x 130 here is light, where the left box is dark)
        assert!(image::open(&auto).unwrap().to_rgb8().get_pixel(130, 100)[0] > 200);
        assert!(image::open(&left).unwrap().to_rgb8().get_pixel(130, 100)[0] < 50);
        // never enlarged: 1920 × 1080 of a 600 × 400 picture is 600 × 337
        let hd = Options { format: Format::by_id("youtube_video"), ..opts };
        let big = export_one(&key, &[], &dir, "hd", &hd, &Carried::default(), None).unwrap();
        assert_eq!(image::image_dimensions(&big).unwrap(), (600, 337));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_format_can_keep_the_whole_picture() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-fit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // dark on the left half and light on the right: both are kept
        let src = dir.join("halves.png");
        image::RgbImage::from_fn(600, 400, |x, _| if x < 300 { image::Rgb([20, 20, 20]) } else { image::Rgb([230, 230, 230]) }).save(&src).unwrap();
        let key = src.to_string_lossy().to_string();
        let sig = Signature { on: true, text: "Ana".into(), anchor: 6, text_size: 0.2, halo: false, opacity: 1.0, ..Default::default() };
        let blue = crate::framing::Padding { color: [0, 0, 255], margin: 0.05 };
        let opts = Options { quality: 95, format: Some(Format { id: "t", width: 200, height: 200 }), padding: Some(blue), signature: Some(sig), ..Default::default() };
        let out = export_one(&key, &[], &dir, "fit", &opts, &Carried::default(), None).unwrap();
        let img = image::open(&out).unwrap().to_rgb8();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(img.dimensions(), (200, 200));
        // the picture is 180 × 120, from (10, 40)
        assert!(img.get_pixel(30, 60)[0] < 50 && img.get_pixel(170, 60)[0] > 200, "both halves");
        let is_blue = |p: &image::Rgb<u8>| p[2] > 200 && p[0] < 60 && p[1] < 60;
        assert!((0..200).all(|x| (0..36).chain(164..200).all(|y| is_blue(img.get_pixel(x, y)))), "nothing on the border");
        assert!((0..200).all(|y| is_blue(img.get_pixel(3, y)) && is_blue(img.get_pixel(196, y))));
        // the white signature is in the picture's own bottom left corner
        assert!((12..90).any(|x| (120..158).any(|y| img.get_pixel(x, y)[0] > 180)), "signed");
    }

    #[test]
    fn creator_and_copyright_replace_the_originals() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-credit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("original.jpg");
        crate::exifinfo::write_demo_jpeg(&original).unwrap();
        let key = original.to_string_lossy().to_string();
        let opts = Options { max_dim: 200, quality: 80, camera_info: true, creator: "Ana Pérez".into(), copyright: "© 2026 Ana Pérez".into(), signature: None, notes: false, original_colours: false, format: None, padding: None };
        let out = export_one(&key, &[], &dir, "credited", &opts, &Carried::default(), None).unwrap();
        let m = crate::filemeta::exif(&out).unwrap();
        let (artist, copyright, model) = (m.artist, m.copyright, m.model);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(artist.is_some_and(|a| a.contains("Ana P")), "artist");
        assert!(copyright.is_some_and(|c| c.contains("2026")), "copyright");
        assert!(model.is_some(), "the camera information is still there");
    }

    #[test]
    fn a_signature_changes_its_corner_only() {
        let pic = RgbaImage::from_pixel(300, 200, image::Rgba([40, 60, 80, 255]));
        let sig = Signature { on: true, text: "Ana".into(), anchor: 8, text_size: 0.15, halo: false, opacity: 1.0, ..Default::default() };
        let signed = sign(pic.clone(), &sig, None);
        let changed = |x0: u32, y0: u32, x1: u32, y1: u32| (x0..x1).any(|x| (y0..y1).any(|y| signed.get_pixel(x, y) != pic.get_pixel(x, y)));
        assert!(changed(150, 100, 300, 200), "bottom right is signed");
        assert!(!changed(0, 0, 150, 100), "top left is untouched");
        // off, or nothing to show: the picture as it was
        assert_eq!(sign(pic.clone(), &Signature { on: false, ..sig.clone() }, None), pic);
        assert_eq!(sign(pic.clone(), &Signature { use_logo: true, logo: None, ..sig }, None), pic);
    }

    #[test]
    fn export_never_overwrites() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.jpg"), b"keep me").unwrap();
        let key = format!("{}1", imaging::SAMPLE_PREFIX);
        export_one(&key, &[], &dir, "a", &small(), &Carried::default(), None).unwrap();
        export_one(&key, &[], &dir, "a", &small(), &Carried::default(), None).unwrap();
        let unreadable = export_one("/no/such/picture.jpg", &[], &dir, "b", &small(), &Carried::default(), None);
        let kept = std::fs::read(dir.join("a.jpg")).unwrap();
        let made = [dir.join("a-1.jpg"), dir.join("a-2.jpg")].map(|p| image::image_dimensions(p).ok());
        let b_exists = dir.join("b.jpg").exists();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(kept, b"keep me");
        assert!(made.iter().all(|d| d.is_some_and(|(w, h)| w.max(h) == 64)));
        assert!(unreadable.is_err() && !b_exists);
    }

    #[test]
    fn camera_information_is_copied_only_when_asked() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-exif-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("original.jpg");
        crate::exifinfo::write_demo_jpeg(&original).unwrap();
        let key = original.to_string_lossy().to_string();
        let at = crate::geo::LatLon { lat: 44.84, lon: -0.58 };
        let with = export_one(&key, &[], &dir, "with", &Options { max_dim: 200, quality: 80, camera_info: true, ..Default::default() }, &Carried { gps: Some(at), ..Default::default() }, None).unwrap();
        let without = export_one(&key, &[], &dir, "without", &Options { max_dim: 200, quality: 80, ..Default::default() }, &Carried { gps: Some(at), ..Default::default() }, None).unwrap();
        let read = |p: &Path| crate::exifinfo::read(&p.to_string_lossy());
        let (with_info, without_info) = (read(&with), read(&without));
        let gps = (crate::geo::file_gps(&with.to_string_lossy()), crate::geo::file_gps(&without.to_string_lossy()));
        let _ = std::fs::remove_dir_all(&dir);
        let with_info = with_info.expect("EXIF in the copy");
        assert_eq!(with_info.camera().as_deref(), Some("Example Camera Co. EC-10"));
        assert_eq!(with_info.iso, Some(160));
        // no embedded thumbnail: it would show the picture before its edits
        assert!(with_info.thumbnail.is_none());
        assert!(without_info.is_none_or(|i| i.camera().is_none()));
        // the location follows its own setting
        assert!(gps.0.is_some() && gps.1.is_some());
    }

    #[test]
    fn notes_go_into_the_copys_xmp_only_when_asked() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-xmp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("original.jpg");
        crate::exifinfo::write_demo_jpeg(&original).unwrap();
        let key = original.to_string_lossy().to_string();
        let notes = crate::xmp::XmpNotes {
            rating: Some(4),
            caption: Some("Low tide".into()),
            tags: Some(vec![vec!["Places".into(), "Brittany".into()]]),
            people: Some(vec!["Ann".into()]),
            ..Default::default()
        };
        let at = crate::geo::LatLon { lat: 47.5, lon: -3.1 };
        let carried = Carried { gps: Some(at), notes, ..Default::default() };
        let opts = |notes| Options { max_dim: 100, quality: 80, camera_info: true, notes, ..Default::default() };
        let with = export_one(&key, &[], &dir, "with", &opts(true), &carried, None).unwrap();
        let without = export_one(&key, &[], &dir, "without", &opts(false), &carried, None).unwrap();
        let read = |p: &Path| crate::xmp::read_embedded(p).packet.and_then(|t| crate::xmp::parse(&t));
        let (got, none) = (read(&with), read(&without));
        let still_jpeg = image::open(&with).is_ok();
        let exif = crate::exifinfo::read(&with.to_string_lossy());
        let _ = std::fs::remove_dir_all(&dir);
        let got = got.expect("XMP in the copy");
        assert_eq!((got.rating, got.caption.as_deref()), (Some(4), Some("Low tide")));
        assert_eq!(got.tags, Some(vec![vec!["Places".to_string(), "Brittany".to_string()]]));
        assert_eq!(got.people, Some(vec!["Ann".to_string()]));
        assert!(got.gps.is_some_and(|[la, lo]| (la - 47.5).abs() < 1e-6 && (lo + 3.1).abs() < 1e-6));
        assert!(none.is_none());
        assert!(still_jpeg);
        // the EXIF segment is still read
        assert!(exif.is_some_and(|i| i.camera().is_some()));
    }

    #[test]
    fn the_date_set_replaces_the_cameras() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-date-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let original = dir.join("original.jpg");
        crate::exifinfo::write_demo_jpeg(&original).unwrap();
        let key = original.to_string_lossy().to_string();
        let camera = crate::filemeta::exif(&original).and_then(|m| m.capture_time).expect("the demo has a date");
        let carry = |date: &str| Carried { notes: crate::xmp::XmpNotes { date: Some(crate::taken::parse(date).unwrap()), ..Default::default() }, ..Default::default() };
        let opts = |camera_info| Options { max_dim: 100, quality: 80, camera_info, ..Default::default() };
        let full = export_one(&key, &[], &dir, "full", &opts(true), &carry("1999-12-31T23:59:58"), None).unwrap();
        let bare = export_one(&key, &[], &dir, "bare", &opts(false), &carry("1999-12-31T23:59:58"), None).unwrap();
        let month = export_one(&key, &[], &dir, "month", &opts(true), &carry("1978-07"), None).unwrap();
        let plain = export_one(&key, &[], &dir, "plain", &opts(true), &Carried::default(), None).unwrap();
        let date = |p: &Path| crate::filemeta::exif(p).and_then(|m| m.capture_time).map(|d| d.to_iso());
        let xmp = |p: &Path| crate::xmp::read_embedded(p).packet.and_then(|t| crate::xmp::parse(&t)).and_then(|n| n.date).map(|d| d.to_iso());
        let got = [date(&full), date(&bare), date(&month), date(&plain), xmp(&full), xmp(&month), xmp(&plain)];
        let model = crate::filemeta::exif(&full).and_then(|m| m.model);
        let _ = std::fs::remove_dir_all(&dir);
        let s = |v: &str| Some(v.to_string());
        // EXIF: the date set, with or without the camera's information; a month as its first day
        assert_eq!(got[0], s("1999-12-31T23:59:58"));
        assert_eq!(got[1], s("1999-12-31T23:59:58"));
        assert_eq!(got[2], s("1978-07-01T00:00:00"));
        assert_eq!(got[3], Some(camera.to_iso()), "no date set: the camera's");
        // XMP: the date with its precision, even without the notes
        assert_eq!(got[4], s("1999-12-31T23:59:58"));
        assert_eq!(got[5], s("1978-07"));
        assert_eq!(got[6], None);
        assert!(model.is_some(), "the rest of the camera information stays");
    }

    #[test]
    fn copies_are_tagged_srgb() {
        let dir = std::env::temp_dir().join(format!("albumcraft-export-srgb-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("in.png");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([10, 200, 30, 255])).save(&src).unwrap();
        let out = export_one(&src.to_string_lossy(), &[], &dir, "out", &small(), &Carried::default(), None).unwrap();
        let head = crate::imaging::jpeg_head(&out.to_string_lossy()).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        let icc = craft_cms::Profile::parse(&head.icc.expect("an ICC profile")).unwrap();
        assert!(icc.same_colors(craft_cms::Builtin::Srgb.profile()));
    }

    /// A flat JPEG of `rgb`, with an embedded `icc` profile and an `exif` block when given.
    fn flat_jpeg(path: &Path, rgb: [u8; 3], icc: Option<Vec<u8>>, exif: Option<Vec<u8>>) {
        let mut jpeg = vec![];
        let mut enc = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg, 95);
        if let Some(p) = icc {
            image::ImageEncoder::set_icc_profile(&mut enc, p).unwrap();
        }
        image::RgbImage::from_pixel(32, 24, image::Rgb(rgb)).write_with_encoder(enc).unwrap();
        let file = match exif {
            Some(e) => crate::filemeta::jpeg_with_exif(&jpeg, &e).unwrap(),
            None => jpeg,
        };
        std::fs::write(path, file).unwrap();
    }

    /// The copy's profile, its middle pixel and its EXIF ColorSpace.
    fn colours_of(out: &Path) -> (craft_cms::Profile, image::Rgba<u8>, Option<u16>) {
        let key = out.to_string_lossy();
        let head = crate::imaging::jpeg_head(&key).unwrap();
        let icc = craft_cms::Profile::parse(head.icc.as_deref().expect("an ICC profile")).unwrap();
        let cs = head.exif.as_deref().and_then(craft_metadata::edit::exif_color_space);
        // the pixels as stored: decoded without any conversion
        let img = image::open(out).unwrap().to_rgba8();
        (icc, *img.get_pixel(16, 12), cs)
    }

    #[test]
    fn copies_can_keep_the_original_colour_space() {
        use craft_cms::Builtin;
        let dir = std::env::temp_dir().join(format!("albumcraft-export-keep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (p3, adobe, plain) = (dir.join("p3.jpg"), dir.join("adobe.jpg"), dir.join("plain.jpg"));
        flat_jpeg(&p3, [200, 120, 60], Some(Builtin::DisplayP3.profile().to_bytes().to_vec()), None);
        flat_jpeg(&adobe, [60, 180, 60], None, Some(crate::cms::tests::exif_marked(0xFFFF, Some(b"R03\0"))));
        flat_jpeg(&plain, [60, 180, 60], None, None);
        let keep = Options { original_colours: true, ..small() };
        let copy = |src: &Path, name: &str, opts: &Options| colours_of(&export_one(&src.to_string_lossy(), &[], &dir, name, opts, &Carried::default(), None).unwrap());

        // Display P3: the same pixels and the P3 profile; else turned into sRGB
        let (icc, px, _) = copy(&p3, "p3-kept", &keep);
        assert!(icc.same_colors(Builtin::DisplayP3.profile()));
        assert!(px[0].abs_diff(200) <= 4 && px[1].abs_diff(120) <= 4 && px[2].abs_diff(60) <= 4, "{px:?}");
        let (icc, px, _) = copy(&p3, "p3-srgb", &small());
        assert!(icc.same_colors(Builtin::Srgb.profile()));
        assert!(px[0] > 210, "{px:?}");

        // Adobe RGB marked only in the EXIF: the copy gets the profile, and its copied ColorSpace
        // agrees with it either way
        let (icc, px, cs) = copy(&adobe, "adobe-kept", &keep);
        assert!(icc.same_colors(Builtin::AdobeRgbCompat.profile()));
        assert!(px[0].abs_diff(60) <= 4 && px[1].abs_diff(180) <= 4, "{px:?}");
        assert_eq!(cs, Some(0xFFFF));
        let (icc, px, cs) = copy(&adobe, "adobe-srgb", &small());
        assert!(icc.same_colors(Builtin::Srgb.profile()));
        assert!(px[0] < 15, "{px:?}");
        assert_eq!(cs, Some(1), "an sRGB copy says sRGB");

        // no profile: sRGB whatever the setting
        let (icc, px, _) = copy(&plain, "plain-kept", &keep);
        assert!(icc.same_colors(Builtin::Srgb.profile()));
        assert!(px[0].abs_diff(60) <= 4, "{px:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
