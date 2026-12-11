//! Camera raw files, shown through the JPEG preview the camera embeds in them.
//!
//! Nearly every raw format (CR2, CR3, NEF, ARW, DNG, ORF, RW2, PEF, RAF, SRW…) carries a JPEG
//! preview, usually at full or near-full size. Rather than parse each container, the file is
//! searched for embedded JPEG streams and the largest one that decodes is used; the turn to apply
//! comes from the raw file's own EXIF orientation (the preview is usually stored unturned).
//! Developing the raw sensor data itself is not supported.

use image::{DynamicImage, ImageDecoder, metadata::Orientation};
use std::io::Cursor;

pub const RAW_EXTENSIONS: [&str; 19] = [
    "cr2", "cr3", "crw", "nef", "nrw", "arw", "srf", "sr2", "dng", "orf", "rw2", "raw", "pef", "raf", "srw", "3fr", "erf", "kdc", "mrw",
];

/// Largest raw file read (a preview is never worth more memory than that).
const MAX_FILE: u64 = 400 << 20;
/// Most embedded JPEG candidates looked at per file.
const MAX_CANDIDATES: usize = 64;

pub fn is_raw(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| RAW_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// Embedded JPEG streams: (offset, width, height), largest first.
fn candidates(data: &[u8]) -> Vec<(usize, u32, u32)> {
    let mut found = vec![];
    let mut i = 0;
    while found.len() < MAX_CANDIDATES {
        let Some(off) = find_soi(data, i) else { break };
        i = off + 3;
        let Some(stream) = data.get(off..) else { break };
        // only the header: decoders copy the whole rest of the file
        let Some(head) = crate::imaging::jpeg_head_of(stream) else { continue };
        let (w, h) = (head.width, head.height);
        if w >= 16 && h >= 16 {
            found.push((off, w, h));
        }
    }
    found.sort_by_key(|&(_, w, h)| std::cmp::Reverse(u64::from(w) * u64::from(h)));
    found
}

/// The next JPEG start (FF D8 FF) at or after `from`.
fn find_soi(data: &[u8], from: usize) -> Option<usize> {
    let mut i = from;
    loop {
        // jumping from one 0xFF byte to the next is much faster than comparing every window
        let pos = i + data.get(i..)?.iter().position(|&b| b == 0xFF)?;
        if data.get(pos + 1) == Some(&0xD8) && data.get(pos + 2) == Some(&0xFF) {
            return Some(pos);
        }
        i = pos + 1;
    }
}

fn read_file(path: &str) -> Option<Vec<u8>> {
    let len = std::fs::metadata(path).ok()?.len();
    if len > MAX_FILE {
        return None;
    }
    std::fs::read(path).ok()
}

/// The raw file's own "this way up", if it records one (from the file already read).
fn raw_orientation(data: &[u8]) -> Option<Orientation> {
    let o = craft_metadata::try_read_exif(data).ok()?.orientation?;
    Orientation::from_exif(u8::try_from(o.to_exif()).ok()?)
}

/// The largest embedded preview, at most `max_dim` pixels, decoded at a reduced scale when it is
/// at least twice as big (much cheaper). None when that does not apply: see `preview`.
pub fn preview_scaled(path: &str, max_dim: u32) -> Option<image::RgbaImage> {
    let data = read_file(path)?;
    let &(off, _, _) = candidates(&data).first()?;
    let stream = data.get(off..)?;
    let mut head = crate::imaging::jpeg_head_of(stream)?;
    // a preview with no colour mark of its own is in the camera's colour space
    head.adobe_rgb |= head.icc.is_none() && crate::cms::exif_adobe_rgb(&data);
    let turn = raw_orientation(&data).map(orientation_number).unwrap_or(head.orientation);
    crate::imaging::decode_jpeg_scaled(stream, &head, max_dim, turn)
}

fn orientation_number(o: Orientation) -> u8 {
    match o {
        Orientation::NoTransforms => 1,
        Orientation::FlipHorizontal => 2,
        Orientation::Rotate180 => 3,
        Orientation::FlipVertical => 4,
        Orientation::Rotate90FlipH => 5,
        Orientation::Rotate90 => 6,
        Orientation::Rotate270FlipH => 7,
        Orientation::Rotate270 => 8,
    }
}

/// The largest embedded preview that decodes, turned the way the camera recorded.
pub fn preview(path: &str) -> Option<DynamicImage> {
    let data = read_file(path)?;
    let orientation = raw_orientation(&data);
    for (off, _, _) in candidates(&data) {
        let Some(stream) = data.get(off..) else { continue };
        let Ok(mut dec) = image::codecs::jpeg::JpegDecoder::new(Cursor::new(stream)) else { continue };
        let own = dec.orientation().unwrap_or(Orientation::NoTransforms);
        let icc = dec.icc_profile().ok().flatten();
        // a preview with no colour mark of its own is in the camera's colour space
        let adobe_rgb = icc.is_none()
            && (dec.exif_metadata().ok().flatten().is_some_and(|e| crate::cms::exif_adobe_rgb(&e)) || crate::cms::exif_adobe_rgb(&data));
        if let Ok(mut img) = DynamicImage::from_decoder(dec) {
            img.apply_orientation(orientation.unwrap_or(own));
            if let Some(t) = crate::cms::source_of(icc.as_deref(), adobe_rgb).and_then(crate::cms::to_srgb) {
                // some cameras write the preview in Adobe RGB, with its profile or only in the EXIF
                let mut rgba = img.to_rgba8();
                crate::cms::convert_rgba8(&mut rgba, &t);
                return Some(DynamicImage::ImageRgba8(rgba));
            }
            return Some(img);
        }
    }
    None
}

/// Size of the preview as shown (after the turn), without decoding it.
pub fn preview_dims(path: &str) -> Option<(u32, u32)> {
    let data = read_file(path)?;
    let &(_, w, h) = candidates(&data).first()?;
    let turned = matches!(
        raw_orientation(&data),
        Some(Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipH | Orientation::Rotate270FlipH)
    );
    Some(if turned { (h, w) } else { (w, h) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_pixel(w, h, image::Rgb([200, 30, 30]));
        let mut out = Vec::new();
        img.write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80)).unwrap();
        out
    }

    #[test]
    fn largest_embedded_preview_is_used() {
        // a fake raw: header bytes, a small thumbnail, a lossless-JPEG-like stream that won't decode,
        // the large preview, then "sensor data"
        let mut file = b"II*\0fake raw header".to_vec();
        file.extend(jpeg(32, 24));
        file.extend([0x00; 100]);
        file.extend([0xFF, 0xD8, 0xFF, 0xC3, 0x00, 0x0B, 0x08, 0x10, 0x00, 0x10, 0x00, 0x01, 0x01, 0x11, 0x00]);
        file.extend([0x5A; 300]);
        file.extend(jpeg(160, 120));
        file.extend([0xAB; 5000]);
        let path = std::env::temp_dir().join(format!("albumcraft-raw-{}.NEF", std::process::id()));
        std::fs::write(&path, file).unwrap();
        let key = path.to_string_lossy().to_string();
        let img = preview(&key).map(|i| (i.width(), i.height()));
        let dims = preview_dims(&key);
        let _ = std::fs::remove_file(&path);
        assert!(is_raw(&key) && !is_raw("a.jpg"));
        assert_eq!(img, Some((160, 120)));
        assert_eq!(dims, Some((160, 120)));
    }

    /// `ALBUMCRAFT_RAW_SAMPLE=/path/to/file.NEF cargo test real_raw_file -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn real_raw_file() {
        let path = std::env::var("ALBUMCRAFT_RAW_SAMPLE").expect("set ALBUMCRAFT_RAW_SAMPLE");
        let t = std::time::Instant::now();
        let img = preview(&path).expect("a preview");
        println!("preview {}x{} in {:?}; dims {:?}", img.width(), img.height(), t.elapsed(), preview_dims(&path));
        let out = std::env::temp_dir().join("albumcraft-raw-preview.jpg");
        img.to_rgb8().save(&out).unwrap();
        println!("saved {}", out.display());
    }

    #[test]
    fn no_preview_is_no_picture() {
        let path = std::env::temp_dir().join(format!("albumcraft-raw-empty-{}.cr2", std::process::id()));
        std::fs::write(&path, [0xFFu8, 0xD8, 0xFF, 0x00, 0x01, 0x02]).unwrap();
        let key = path.to_string_lossy().to_string();
        let r = preview(&key).is_none() && preview_dims(&key).is_none();
        let _ = std::fs::remove_file(&path);
        assert!(r);
    }
}
