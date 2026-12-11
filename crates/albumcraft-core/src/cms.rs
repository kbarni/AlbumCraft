//! Colour management, with the suite's `craft-cms` (pure-Rust ICC v2/v4).
//!
//! AlbumCraft works in sRGB: every picture is turned into sRGB as it is decoded, from the ICC
//! profile it carries (a Display P3 photo from a phone, an Adobe RGB one from a camera) or the
//! colour description of a HEIF / AVIF file (`nclx`). Thumbnails, the viewer, edits, the AI
//! features and every copy made from the picture then show the right colours. Exported JPEGs
//! say so with an sRGB profile (`srgb_icc`).
//!
//! A picture with no profile whose EXIF marks it Adobe RGB (ColorSpace "uncalibrated" with the
//! interoperability index `R03`, as cameras set to Adobe RGB write it) is read as Adobe RGB.
//!
//! Left as they are: pictures without a profile or such a mark (taken as sRGB), sRGB ones, and profiles that
//! can't apply to the decoded RGB samples (CMYK, Lab, broken ones). Gray profiles are applied to
//! the gray samples, spread over R, G and B.

use craft_cms::{Builtin, ColorSpace, Profile, Transform, TransformOptions};
use image::RgbaImage;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

/// Where a picture's colours are described.
#[derive(Debug, Clone, Copy)]
pub enum Source<'a> {
    /// An embedded ICC profile.
    Icc(&'a [u8]),
    /// An ITU-T H.273 colour description (HEIF / AVIF `nclx`): colour primaries and transfer
    /// characteristics. `linear`: the samples were already decoded to linear light (PQ, HLG).
    Cicp { primaries: u16, transfer: u16, linear: bool },
    /// Adobe RGB (1998), marked only in the EXIF (see `exif_adobe_rgb`).
    AdobeRgb,
}

/// A picture's colours: its ICC profile, else Adobe RGB when `adobe_rgb` (its EXIF says so),
/// else None (sRGB). The profile wins over the EXIF mark.
pub fn source_of(icc: Option<&[u8]>, adobe_rgb: bool) -> Option<Source<'_>> {
    match icc {
        Some(p) => Some(Source::Icc(p)),
        None if adobe_rgb => Some(Source::AdobeRgb),
        None => None,
    }
}

/// Whether an EXIF block (TIFF data, with or without the `Exif\0\0` prefix) marks the picture
/// Adobe RGB: ColorSpace 0xFFFF (uncalibrated) and InteropIndex `R03` (DCF's Adobe RGB option).
pub fn exif_adobe_rgb(exif: &[u8]) -> bool {
    let tiff = exif.strip_prefix(b"Exif\0\0").unwrap_or(exif);
    craft_metadata::compat_orientation::summarize(tiff).adobe_rgb_hint
}

std::thread_local! {
    /// Set inside `keeping_colours`: the profile of what was read, instead of converting it.
    static KEEPING: std::cell::RefCell<Option<Option<Vec<u8>>>> = const { std::cell::RefCell::new(None) };
}

/// Read a picture with `read` (`imaging::load_source` and the like, on this thread) without
/// turning it into sRGB, when its colours can travel with it: an RGB ICC profile other than sRGB,
/// Adobe RGB marked in the EXIF, or a HEIF / AVIF colour description. The pixels then stay in
/// that colour space and its profile is returned to be embedded in the copy; anything else (no
/// profile, sRGB, gray, CMYK, HDR) is converted to sRGB as usual and None is returned.
pub fn keeping_colours<T>(read: impl FnOnce() -> T) -> (T, Option<Vec<u8>>) {
    let before = KEEPING.with(|k| k.replace(Some(None)));
    let out = read();
    let kept = KEEPING.with(|k| std::mem::replace(&mut *k.borrow_mut(), before)).flatten();
    (out, kept)
}

/// The profile a source's colours can be kept in (see `keeping_colours`), None when it must be
/// turned into sRGB.
fn keepable(source: Source) -> Option<Vec<u8>> {
    let (profile, bytes) = match source {
        Source::Icc(b) => (Profile::parse(b).ok()?, Some(b.to_vec())),
        Source::AdobeRgb => (Builtin::AdobeRgbCompat.profile().clone(), None),
        Source::Cicp { linear: true, .. } => return None,
        Source::Cicp { primaries, transfer, linear } => (craft_cms::builtin::cicp_rgb(primaries, transfer, linear)?, None),
    };
    if profile.color_space != ColorSpace::Rgb || profile.same_colors(Builtin::Srgb.profile()) {
        return None;
    }
    // it must also work as a source (what a viewer of the copy will do with it)
    Transform::with_options(&profile, Builtin::Srgb.profile(), TransformOptions::default()).ok()?;
    Some(bytes.unwrap_or_else(|| profile.to_bytes().to_vec()))
}

/// The transform from a source to sRGB, None when there is nothing to do (sRGB already) or
/// nothing that can be done (or, inside `keeping_colours`, the colours are kept). Built once per
/// profile (a few milliseconds) and kept.
pub fn to_srgb(source: Source) -> Option<Arc<Transform>> {
    if KEEPING.with(|k| k.borrow().is_some())
        && let Some(p) = keepable(source)
    {
        KEEPING.with(|k| *k.borrow_mut() = Some(Some(p)));
        return None;
    }
    type Cache = HashMap<Vec<u8>, Option<Arc<Transform>>>;
    static CACHE: OnceLock<Mutex<Cache>> = OnceLock::new();
    let key = match source {
        Source::Icc(bytes) => bytes.to_vec(),
        Source::Cicp { primaries, transfer, linear } => [b"cicp".as_slice(), &primaries.to_be_bytes(), &transfer.to_be_bytes(), &[linear as u8]].concat(),
        Source::AdobeRgb => b"exif-adobe-rgb".to_vec(),
    };
    let cache = CACHE.get_or_init(Default::default);
    if let Some(t) = cache.lock().unwrap_or_else(PoisonError::into_inner).get(&key) {
        return t.clone();
    }
    let t = build(source).map(Arc::new);
    let mut c = cache.lock().unwrap_or_else(PoisonError::into_inner);
    if c.len() >= 32 {
        c.clear();
    }
    c.insert(key, t.clone());
    t
}

fn build(source: Source) -> Option<Transform> {
    let profile = match source {
        Source::Icc(bytes) => {
            let p = Profile::parse(bytes).ok()?;
            match p.color_space {
                ColorSpace::Rgb => p,
                ColorSpace::Gray => p.gray_as_rgb()?,
                _ => return None,
            }
        }
        Source::Cicp { primaries, transfer, linear } => craft_cms::builtin::cicp_rgb(primaries, transfer, linear)?,
        Source::AdobeRgb => Builtin::AdobeRgbCompat.profile().clone(),
    };
    let srgb = Builtin::Srgb.profile();
    if profile.same_colors(srgb) {
        return None;
    }
    Transform::with_options(&profile, srgb, TransformOptions::default()).ok()
}

/// Turn an RGBA picture's colours into sRGB in place (alpha kept).
pub fn convert_rgba8(img: &mut RgbaImage, t: &Transform) {
    let src = img.as_raw().clone();
    // the buffer is whole RGBA pixels, so the transform can't refuse it
    let _ = t.convert_u8(&src, 4, img, 4, true);
}

/// `convert_rgba8` when the source asks for it.
pub fn rgba8_to_srgb(img: &mut RgbaImage, source: Option<Source>) {
    if let Some(t) = source.and_then(to_srgb) {
        convert_rgba8(img, &t);
    }
}

/// Turn interleaved 16-bit RGB or RGBA samples (`channels` 3 or 4) into sRGB in place.
pub fn rgb16_to_srgb(data: &mut [u16], channels: usize, source: Option<Source>) {
    if let Some(t) = source.and_then(to_srgb) {
        let src = data.to_vec();
        let _ = t.convert_u16(&src, channels, data, channels, true);
    }
}

/// Turn interleaved linear-light float RGBA samples (as AVIF decodes PQ and HLG photos) into
/// linear sRGB primaries in place. Values above 1 are kept, for the caller to clip.
pub fn linear_rgba_f32_to_srgb(data: &mut [f32], primaries: u16) {
    if primaries == 1 {
        return; // BT.709 primaries are sRGB's
    }
    let Some(src) = craft_cms::builtin::cicp_rgb(primaries, 8, true) else { return };
    let dst = Builtin::LinearSrgb.profile();
    if let Ok(t) = Transform::with_options(&src, dst, TransformOptions { bpc: false, ..Default::default() }) {
        let _ = t.apply(data, 4);
    }
}

/// What `set_display` made of a monitor profile.
#[derive(Debug, Clone, PartialEq)]
pub enum DisplayStatus {
    /// No profile: pictures are shown as sRGB.
    Srgb,
    /// The profile describes sRGB (or near enough): nothing to convert. Its description.
    SameAsSrgb(String),
    /// Pictures are converted to this profile. Its description.
    Converted(String),
    /// The profile can't be used (not a profile, not RGB, not usable as a destination): shown as sRGB.
    Unusable(String),
}

struct Display {
    transform: Option<Arc<Transform>>,
    /// Counts the changes of `transform`, so work started before one can be told apart.
    generation: u64,
}

fn display() -> &'static std::sync::RwLock<Display> {
    static DISPLAY: OnceLock<std::sync::RwLock<Display>> = OnceLock::new();
    DISPLAY.get_or_init(|| std::sync::RwLock::new(Display { transform: None, generation: 0 }))
}

/// Show pictures through this monitor profile (None: as sRGB): `display_rgba8` then turns sRGB
/// pixels into the monitor's colours. Relative colorimetric with black point compensation,
/// like the conversions on reading.
pub fn set_display(icc: Option<&[u8]>) -> DisplayStatus {
    let (transform, status) = match icc {
        None => (None, DisplayStatus::Srgb),
        Some(bytes) => match display_transform(bytes) {
            Ok((t, name)) => {
                let status = if t.is_some() { DisplayStatus::Converted(name) } else { DisplayStatus::SameAsSrgb(name) };
                (t.map(Arc::new), status)
            }
            Err(why) => (None, DisplayStatus::Unusable(why)),
        },
    };
    let mut d = display().write().unwrap_or_else(PoisonError::into_inner);
    let same = match (&d.transform, &transform) {
        (None, None) => true,
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        _ => false,
    };
    if !same {
        d.transform = transform;
        d.generation += 1;
    }
    status
}

/// What `set_display` would make of a profile (None: no profile), without using it.
pub fn display_status(icc: Option<&[u8]>) -> DisplayStatus {
    match icc.map(display_transform) {
        None => DisplayStatus::Srgb,
        Some(Ok((Some(_), name))) => DisplayStatus::Converted(name),
        Some(Ok((None, name))) => DisplayStatus::SameAsSrgb(name),
        Some(Err(why)) => DisplayStatus::Unusable(why),
    }
}

/// The transform from sRGB to a monitor profile (None: the profile is sRGB) and its description.
fn display_transform(bytes: &[u8]) -> Result<(Option<Transform>, String), String> {
    let p = Profile::parse(bytes).map_err(|e| format!("not a colour profile ({e})"))?;
    let name = if p.description.trim().is_empty() { "unnamed profile".to_string() } else { p.description.trim().to_string() };
    if p.color_space != ColorSpace::Rgb {
        return Err(format!("{name}: not an RGB profile"));
    }
    let srgb = Builtin::Srgb.profile();
    if p.same_colors(srgb) {
        return Ok((None, name));
    }
    let t = Transform::with_options(srgb, &p, TransformOptions::default()).map_err(|e| format!("{name}: {e}"))?;
    Ok((Some(t), name))
}

/// Changes of the monitor profile so far (see `set_display`).
pub fn display_generation() -> u64 {
    display().read().unwrap_or_else(PoisonError::into_inner).generation
}

/// Whether pictures are converted for the monitor at all.
pub fn display_converts() -> bool {
    display().read().unwrap_or_else(PoisonError::into_inner).transform.is_some()
}

/// Turn sRGB RGBA pixels (unmultiplied alpha, kept) into the monitor's colours in place; nothing
/// when no monitor profile is in use. About 6 ns a pixel: big pictures belong off the window's
/// thread.
pub fn display_rgba8(pixels: &mut [u8]) {
    let Some(t) = display().read().unwrap_or_else(PoisonError::into_inner).transform.clone() else { return };
    // in parts, through a small copy (the transform reads and writes different buffers)
    let mut src = vec![0u8; pixels.len().min(4 * 65536)];
    for part in pixels.chunks_mut(4 * 65536) {
        let src = &mut src[..part.len()];
        src.copy_from_slice(part);
        let _ = t.convert_u8(src, 4, part, 4, true);
    }
}

/// The sRGB profile in ICC version 2, for the PDFs AlbumCraft writes (PDF 1.4 reads only v2).
pub fn srgb_icc_v2() -> Vec<u8> {
    craft_cms::builtin::srgb_v2()
}

/// The sRGB profile, to tag the JPEGs AlbumCraft writes.
pub fn srgb_icc() -> Vec<u8> {
    Builtin::Srgb.profile().to_bytes().to_vec()
}

/// Reassemble an ICC profile from a JPEG's APP2 `ICC_PROFILE` segment bodies (each: the
/// signature, its 1-based sequence number, the count, then a slice of the profile). None when
/// chunks are missing, repeated or disagree on the count.
pub fn icc_from_jpeg_chunks(chunks: &[Vec<u8>]) -> Option<Vec<u8>> {
    const SIG: &[u8] = b"ICC_PROFILE\0";
    let mut parts: Vec<(u8, &[u8])> = vec![];
    let mut count = None;
    for c in chunks {
        let rest = c.strip_prefix(SIG)?;
        let (&[seq, n], data) = rest.split_first_chunk::<2>()?;
        if seq == 0 || n == 0 || *count.get_or_insert(n) != n {
            return None;
        }
        parts.push((seq, data));
    }
    let n = count? as usize;
    parts.sort_by_key(|p| p.0);
    if parts.len() != n || parts.iter().enumerate().any(|(i, p)| p.0 as usize != i + 1) {
        return None;
    }
    Some(parts.into_iter().flat_map(|p| p.1.iter().copied()).collect())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn p3() -> Vec<u8> {
        Builtin::DisplayP3.profile().to_bytes().to_vec()
    }

    #[test]
    fn srgb_and_unusable_profiles_are_left_alone() {
        assert!(to_srgb(Source::Icc(&srgb_icc())).is_none());
        assert!(to_srgb(Source::Icc(b"not a profile")).is_none());
        let cmyk = Builtin::CoatedCmyk.profile().to_bytes();
        assert!(to_srgb(Source::Icc(&cmyk)).is_none());
        assert!(to_srgb(Source::Cicp { primaries: 1, transfer: 13, linear: false }).is_none());
    }

    #[test]
    fn display_p3_red_is_turned_into_srgb() {
        // P3's pure red lies outside sRGB: clipped to sRGB red; a P3 mid gray stays gray
        let mut img = RgbaImage::from_raw(2, 1, vec![255, 0, 0, 255, 128, 128, 128, 7]).unwrap();
        rgba8_to_srgb(&mut img, Some(Source::Icc(&p3())));
        assert_eq!(&img.as_raw()[..4], &[255, 0, 0, 255]);
        let g = &img.as_raw()[4..];
        assert!(g[0].abs_diff(128) <= 1 && g[0] == g[1] && g[1] == g[2] && g[3] == 7, "{g:?}");
        // a P3 orange less saturated than sRGB's edge keeps its hue but gains red
        let mut o = RgbaImage::from_raw(1, 1, vec![200, 120, 60, 255]).unwrap();
        rgba8_to_srgb(&mut o, Some(Source::Cicp { primaries: 12, transfer: 13, linear: false }));
        let o = o.as_raw();
        assert!(o[0] > 210 && o[1] < 125 && o[2] < 60, "{o:?}");
    }

    #[test]
    fn sixteen_bit_samples_too() {
        let mut d = vec![0u16, 65535, 0];
        rgb16_to_srgb(&mut d, 3, Some(Source::Icc(&p3())));
        assert!(d[0] == 0 && d[1] == 65535 && d[2] == 0, "{d:?}");
        let mut d = vec![40000u16, 20000, 10000, 65535];
        rgb16_to_srgb(&mut d, 4, Some(Source::Icc(&p3())));
        assert!(d[0] > 42000 && d[3] == 65535, "{d:?}");
    }

    /// A little-endian EXIF block (TIFF data) as a camera set to Adobe RGB writes it: ColorSpace
    /// `color_space` in the Exif directory and, when `interop` is given, an interoperability
    /// directory with that InteropIndex.
    pub(crate) fn exif_marked(color_space: u16, interop: Option<&[u8; 4]>) -> Vec<u8> {
        let entry = |tag: u16, typ: u16, count: u32, value: [u8; 4]| [&tag.to_le_bytes()[..], &typ.to_le_bytes(), &count.to_le_bytes(), &value].concat();
        let mut b = b"II\x2a\0\x08\0\0\0".to_vec();
        // IFD0 at 8: the Exif directory's place (26)
        b.extend(1u16.to_le_bytes());
        b.extend(entry(0x8769, 4, 1, 26u32.to_le_bytes()));
        b.extend(0u32.to_le_bytes());
        // the Exif directory at 26: ColorSpace, then the interoperability directory's place (56)
        let n = 1 + interop.is_some() as u16;
        b.extend(n.to_le_bytes());
        let cs = color_space.to_le_bytes();
        b.extend(entry(0xA001, 3, 1, [cs[0], cs[1], 0, 0]));
        if interop.is_some() {
            b.extend(entry(0xA005, 4, 1, 56u32.to_le_bytes()));
        }
        b.extend(0u32.to_le_bytes());
        if let Some(index) = interop {
            assert_eq!(b.len(), 56);
            b.extend(1u16.to_le_bytes());
            b.extend(entry(0x0001, 2, 4, *index));
            b.extend(0u32.to_le_bytes());
        }
        b
    }

    #[test]
    fn adobe_rgb_is_read_from_the_exif_mark() {
        let adobe = exif_marked(0xFFFF, Some(b"R03\0"));
        assert!(exif_adobe_rgb(&adobe));
        assert!(exif_adobe_rgb(&[b"Exif\0\0".as_slice(), &adobe].concat()), "with the JPEG segment's prefix");
        assert!(!exif_adobe_rgb(&exif_marked(1, Some(b"R03\0"))), "ColorSpace sRGB");
        assert!(!exif_adobe_rgb(&exif_marked(0xFFFF, Some(b"R98\0"))), "sRGB's interoperability index");
        assert!(!exif_adobe_rgb(&exif_marked(0xFFFF, None)), "uncalibrated alone says nothing");
        assert!(!exif_adobe_rgb(b"II*\0"), "a cut block");
        // the embedded profile wins over the mark
        let p3 = p3();
        assert!(matches!(source_of(Some(&p3), true), Some(Source::Icc(_))));
        assert!(matches!(source_of(None, true), Some(Source::AdobeRgb)));
        assert!(source_of(None, false).is_none());
    }

    #[test]
    fn adobe_rgb_greens_are_turned_into_srgb() {
        // Adobe RGB's green is far beyond sRGB's: a mid green loses its red (below 0, clipped), gray stays gray
        let mut img = RgbaImage::from_raw(2, 1, vec![60, 180, 60, 255, 128, 128, 128, 255]).unwrap();
        rgba8_to_srgb(&mut img, Some(Source::AdobeRgb));
        let (g, gray) = (&img.as_raw()[..4], &img.as_raw()[4..]);
        assert!(g[0] < 10 && g[1].abs_diff(181) <= 2 && g[2].abs_diff(42) <= 3, "{g:?}");
        assert!(gray[0].abs_diff(128) <= 1 && gray[0] == gray[1] && gray[1] == gray[2], "{gray:?}");
    }

    #[test]
    fn pictures_are_shown_through_the_monitor_profile() {
        // one test for the whole process-wide setting, so tests don't race over it
        let px = || vec![255u8, 0, 0, 255, 128, 128, 128, 9, 0, 0, 0, 0];
        assert_eq!(set_display(None), DisplayStatus::Srgb);
        let mut a = px();
        display_rgba8(&mut a);
        assert_eq!(a, px(), "no profile: unchanged");

        let g0 = display_generation();
        assert!(matches!(set_display(Some(&p3())), DisplayStatus::Converted(_)));
        assert!(display_converts() && display_generation() > g0);
        let mut a = px();
        display_rgba8(&mut a);
        // sRGB red is inside P3: less red there, a little green; gray stays gray; alpha kept
        assert!(a[0] < 245 && a[0] > 200 && a[1] > 30 && a[3] == 255, "{a:?}");
        assert!(a[4].abs_diff(128) <= 1 && a[4] == a[5] && a[5] == a[6] && a[7] == 9, "{a:?}");
        assert_eq!(&a[8..], &[0, 0, 0, 0]);

        assert!(matches!(set_display(Some(&srgb_icc())), DisplayStatus::SameAsSrgb(_)));
        assert!(!display_converts());
        let cmyk = Builtin::CoatedCmyk.profile().to_bytes();
        assert!(matches!(set_display(Some(&cmyk)), DisplayStatus::Unusable(_)));
        assert!(matches!(set_display(Some(b"nonsense")), DisplayStatus::Unusable(_)));
        assert!(!display_converts());
        set_display(None);
    }

    #[test]
    fn colours_are_kept_only_when_they_can_travel() {
        let p3 = p3();
        let (t, kept) = keeping_colours(|| to_srgb(Source::Icc(&p3)));
        assert!(t.is_none() && kept.as_deref() == Some(p3.as_slice()), "P3: kept as it is");
        let (_, kept) = keeping_colours(|| to_srgb(Source::AdobeRgb));
        assert!(Profile::parse(&kept.unwrap()).unwrap().same_colors(Builtin::AdobeRgbCompat.profile()));
        let (_, kept) = keeping_colours(|| to_srgb(Source::Cicp { primaries: 12, transfer: 13, linear: false }));
        assert!(kept.is_some(), "HEIF / AVIF Display P3");
        // converted as usual: gray (an RGB picture can't carry it), sRGB, CMYK, HDR in linear light
        let gray = Builtin::GrayGamma22.profile().to_bytes();
        let (t, kept) = keeping_colours(|| to_srgb(Source::Icc(&gray)));
        assert!(kept.is_none() && t.is_some(), "gray: turned into sRGB");
        for s in [Source::Icc(&srgb_icc()), Source::Cicp { primaries: 9, transfer: 16, linear: true }] {
            assert!(keeping_colours(|| to_srgb(s)).1.is_none());
        }
        let cmyk = Builtin::CoatedCmyk.profile().to_bytes();
        assert!(keeping_colours(|| to_srgb(Source::Icc(&cmyk))).1.is_none());
        // only inside: afterwards pictures are turned into sRGB again
        assert!(to_srgb(Source::Icc(&p3)).is_some());
    }

    #[test]
    fn jpeg_icc_chunks_are_put_back_in_order() {
        let chunk = |seq: u8, n: u8, data: &[u8]| [b"ICC_PROFILE\0".as_slice(), &[seq, n], data].concat();
        let got = icc_from_jpeg_chunks(&[chunk(2, 2, b"world"), chunk(1, 2, b"hello ")]);
        assert_eq!(got.as_deref(), Some(b"hello world".as_slice()));
        assert!(icc_from_jpeg_chunks(&[chunk(1, 2, b"a")]).is_none());
        assert!(icc_from_jpeg_chunks(&[chunk(1, 1, b"a"), chunk(1, 1, b"a")]).is_none());
        assert!(icc_from_jpeg_chunks(&[]).is_none());
    }
}
