//! Cover-Bilder finden und verkleinern.
//!
//! Reihenfolge:
//! 1. ins Musikstück eingebettetes Bild (bevorzugt das Vorderseiten-Cover),
//! 2. ein Bild im selben Ordner: `cover`, `folder`, `front`, `album`,
//!    `albumart` … (.jpg, .jpeg, .png), sonst ein Bild mit "cover" oder "front"
//!    im Namen.
//!
//! [`thumbnail`] macht daraus ein kleines JPEG für die Anzeige.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Cursor;
use std::path::{Path, PathBuf};

use lofty::config::ParseOptions;
use lofty::picture::PictureType;
use lofty::prelude::*;
use lofty::probe::Probe;

/// Größer lesen wir kein Bild (schützt vor kaputten Dateien).
const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;
const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png"];
/// Übliche Namen für Cover-Dateien, in dieser Reihenfolge.
const NAMES: &[&str] = &["cover", "folder", "front", "album", "albumart", "albumartlarge", "thumb", "albumartsmall"];

/// Woher das Cover kommt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoverSource {
    /// Im Musikstück eingebettet
    Embedded(PathBuf),
    /// Bilddatei im Ordner
    File(PathBuf),
}

/// Cover zu einem Musikstück suchen: Quelle und Bilddaten.
pub fn find(track: &Path) -> Option<(CoverSource, Vec<u8>)> {
    if let Some(bytes) = embedded(track) {
        return Some((CoverSource::Embedded(track.to_path_buf()), bytes));
    }
    let file = folder_image(track.parent()?)?;
    let bytes = read_limited(&file)?;
    Some((CoverSource::File(file), bytes))
}

/// Eingebettetes Bild (Vorderseite bevorzugt, sonst das erste).
pub fn embedded(track: &Path) -> Option<Vec<u8>> {
    let tagged = Probe::open(track).ok()?.options(ParseOptions::new().read_cover_art(true)).read().ok()?;
    let pictures: Vec<_> = tagged.tags().iter().flat_map(|t| t.pictures()).collect();
    let pick = pictures
        .iter()
        .find(|p| p.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())?;
    let data = pick.data();
    (!data.is_empty()).then(|| data.to_vec())
}

/// Bilddatei im Ordner nach den üblichen Namen.
pub fn folder_image(dir: &Path) -> Option<PathBuf> {
    let mut images: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_file())
        .filter_map(|p| {
            let ext = p.extension()?.to_str()?.to_lowercase();
            if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
                return None;
            }
            let stem = p.file_stem()?.to_str()?.to_lowercase();
            Some((stem, p))
        })
        .collect();
    images.sort_by(|a, b| a.1.cmp(&b.1)); // feste Reihenfolge
    for name in NAMES {
        if let Some((_, p)) = images.iter().find(|(stem, _)| stem == name) {
            return Some(p.clone());
        }
    }
    images
        .into_iter()
        .find(|(stem, _)| stem.contains("cover") || stem.contains("front"))
        .map(|(_, p)| p)
}

/// Bild entpacken, aber nur bis zu einer festen Größe. Eine winzige Datei kann
/// sonst ein riesiges Bild enthalten und den Arbeitsspeicher füllen.
pub(crate) fn decode_limited(bytes: &[u8], max_side: u32, max_memory: u64) -> Option<image::DynamicImage> {
    let mut reader = image::ImageReader::new(Cursor::new(bytes)).with_guessed_format().ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(max_side);
    limits.max_image_height = Some(max_side);
    limits.max_alloc = Some(max_memory);
    reader.limits(limits);
    reader.decode().ok()
}

fn read_limited(path: &Path) -> Option<Vec<u8>> {
    let meta = std::fs::metadata(path).ok()?;
    if meta.len() > MAX_IMAGE_BYTES {
        return None;
    }
    std::fs::read(path).ok()
}

/// Verkleinertes Bild (längste Seite höchstens `max` Bildpunkte) als JPEG.
pub fn thumbnail(bytes: &[u8], max: u32) -> Option<Vec<u8>> {
    let img = decode_limited(bytes, 12_000, 256 * 1024 * 1024)?;
    let img = if img.width() > max || img.height() > max {
        img.resize(max, max, image::imageops::FilterType::Triangle)
    } else {
        img
    };
    let rgb = img.to_rgb8();
    let mut out = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(Cursor::new(&mut out), 85);
    rgb.write_with_encoder(encoder).ok()?;
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_pixel(w, h, image::Rgb([200, 40, 40]));
        let mut out = Vec::new();
        image::DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut out), image::ImageFormat::Png).unwrap();
        out
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pegel-cover-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn finds_folder_images_by_name() {
        let dir = temp_dir("names");
        std::fs::write(dir.join("back.jpg"), b"x").unwrap();
        std::fs::write(dir.join("Folder.JPG"), b"x").unwrap();
        std::fs::write(dir.join("cover.png"), b"x").unwrap();
        assert_eq!(folder_image(&dir).unwrap().file_name().unwrap(), "cover.png");
        std::fs::remove_file(dir.join("cover.png")).unwrap();
        assert_eq!(folder_image(&dir).unwrap().file_name().unwrap(), "Folder.JPG");
        std::fs::remove_file(dir.join("Folder.JPG")).unwrap();
        assert!(folder_image(&dir).is_none(), "back.jpg ist kein Cover");
        std::fs::write(dir.join("Album Front Scan.jpeg"), b"x").unwrap();
        assert_eq!(folder_image(&dir).unwrap().file_name().unwrap(), "Album Front Scan.jpeg");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn find_uses_folder_when_nothing_embedded() {
        let dir = temp_dir("find");
        let track = dir.join("lied.mp3");
        std::fs::write(&track, b"kein echtes mp3").unwrap();
        std::fs::write(dir.join("cover.png"), png(4, 4)).unwrap();
        let (source, bytes) = find(&track).unwrap();
        assert_eq!(source, CoverSource::File(dir.join("cover.png")));
        assert!(bytes.starts_with(b"\x89PNG"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn thumbnail_shrinks_and_encodes_jpeg() {
        let t = thumbnail(&png(600, 300), 200).unwrap();
        assert!(t.starts_with(&[0xFF, 0xD8]), "JPEG");
        let img = image::load_from_memory(&t).unwrap();
        assert_eq!((img.width(), img.height()), (200, 100));
        let small = thumbnail(&png(50, 50), 200).unwrap();
        assert_eq!(image::load_from_memory(&small).unwrap().width(), 50);
        assert!(thumbnail(b"kaputt", 200).is_none());
        assert!(decode_limited(&png(300, 10), 200, 1 << 20).is_none(), "zu breit");
    }
}
