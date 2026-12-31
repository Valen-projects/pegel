//! Reading classic skins in the `.wsz` format.
//!
//! A `.wsz` file is a ZIP archive with bitmaps (`main.bmp`, `cbuttons.bmp`, `numbers.bmp` …)
//! and a few text files (`pledit.txt` with the playlist colours, `viscolor.txt` with the
//! colours of the visualisation). Pegel itself does not include any such skins – anyone who
//! owns one can add it.
//!
//! The images are passed on as PNG so that the user interface can show them directly. Upper and
//! lower case in the file names does not matter, nor do subfolders in the archive.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use serde::Serialize;

/// Protection against broken or malicious archives.
const MAX_ENTRIES: usize = 1000;
const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
/// Largest skin file that is read at all.
pub const MAX_ARCHIVE_BYTES: u64 = 40 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 40 * 1024 * 1024;

/// An image from the skin, as PNG.
#[derive(Debug, Clone)]
pub struct SkinImage {
    pub png: Vec<u8>,
    pub width: u32,
    pub height: u32,
}

/// Colours of the playlist from `pledit.txt` (as "#rrggbb").
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistColors {
    pub normal: Option<String>,
    pub current: Option<String>,
    pub normal_bg: Option<String>,
    pub selected_bg: Option<String>,
    pub font: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ClassicSkin {
    /// Images by file name without extension, lower case ("main", "cbuttons" …)
    pub images: BTreeMap<String, SkinImage>,
    pub playlist_colors: Option<PlaylistColors>,
    /// Up to 24 colours of the visualisation (r, g, b)
    pub vis_colors: Vec<[u8; 3]>,
}

#[derive(Debug)]
pub enum WszError {
    NotAZip(String),
    TooLarge,
    /// No main.bmp – then it is not a classic skin.
    NoMainImage,
}

impl std::fmt::Display for WszError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WszError::NotAZip(e) => f.write_str(&crate::tr!("Die Datei ist kein gültiger Skin ({e}).", e = e)),
            WszError::TooLarge => f.write_str(&crate::tr!("Die Skin-Datei ist zu groß.")),
            WszError::NoMainImage => f.write_str(&crate::tr!("Die Datei enthält kein main.bmp – das ist kein klassischer Skin.")),
        }
    }
}

impl std::error::Error for WszError {}

/// Read a `.wsz` file (its content).
pub fn read(bytes: &[u8]) -> Result<ClassicSkin, WszError> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| WszError::NotAZip(e.to_string()))?;
    if archive.len() > MAX_ENTRIES {
        return Err(WszError::TooLarge);
    }

    let mut skin = ClassicSkin::default();
    let mut total = 0u64;
    for i in 0..archive.len() {
        let Ok(mut file) = archive.by_index(i) else { continue };
        if file.is_dir() || file.size() > MAX_FILE_BYTES {
            continue;
        }
        total += file.size();
        if total > MAX_TOTAL_BYTES {
            return Err(WszError::TooLarge);
        }
        // Only the file name counts (some skins are in a subfolder). Older skins have file
        // names in a Windows encoding – then the conversion is lossy.
        let full = String::from_utf8_lossy(file.name_raw()).into_owned();
        let name = full.rsplit(['/', '\\']).next().unwrap_or_default().to_lowercase();
        let Some((stem, ext)) = name.rsplit_once('.') else { continue };
        let mut data = Vec::new();
        if file.by_ref().take(MAX_FILE_BYTES).read_to_end(&mut data).is_err() {
            continue;
        }
        match ext {
            "bmp" | "png" => {
                if let Some(img) = to_png(&data) {
                    skin.images.insert(stem.to_string(), img);
                }
            }
            "txt" if stem == "pledit" => skin.playlist_colors = Some(parse_pledit(&String::from_utf8_lossy(&data))),
            "txt" if stem == "viscolor" => skin.vis_colors = parse_viscolor(&String::from_utf8_lossy(&data)),
            _ => {}
        }
    }
    if !skin.images.contains_key("main") {
        return Err(WszError::NoMainImage);
    }
    Ok(skin)
}

fn to_png(data: &[u8]) -> Option<SkinImage> {
    let img = crate::cover::decode_limited(data, 4096, 32 * 1024 * 1024)?.to_rgba8();
    let (width, height) = img.dimensions();
    let mut png = Vec::new();
    img.write_to(&mut Cursor::new(&mut png), image::ImageFormat::Png).ok()?;
    Some(SkinImage { png, width, height })
}

/// `pledit.txt`: section [Text] with Normal=#00FF00 etc.
pub fn parse_pledit(text: &str) -> PlaylistColors {
    let mut c = PlaylistColors::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else { continue };
        let value = value.trim().trim_end_matches(';').trim();
        let color = || normalize_color(value);
        match key.trim().to_lowercase().as_str() {
            "normal" => c.normal = color(),
            "current" => c.current = color(),
            "normalbg" => c.normal_bg = color(),
            "selectedbg" => c.selected_bg = color(),
            "font" if !value.is_empty() => c.font = Some(value.chars().take(60).collect()),
            _ => {}
        }
    }
    c
}

/// "#00ff00", "00FF00" or "#0f0" → "#00ff00".
fn normalize_color(value: &str) -> Option<String> {
    let hex: String = value.trim_start_matches('#').chars().take_while(|c| c.is_ascii_hexdigit()).collect();
    match hex.len() {
        6 => Some(format!("#{}", hex.to_lowercase())),
        3 => Some(format!("#{}", hex.chars().flat_map(|c| [c, c]).collect::<String>().to_lowercase())),
        _ => None,
    }
}

/// `viscolor.txt`: one "r,g,b, // comment" per line.
pub fn parse_viscolor(text: &str) -> Vec<[u8; 3]> {
    text.lines()
        .filter_map(|line| {
            let line = line.split("//").next().unwrap_or_default();
            let nums: Vec<u8> = line
                .split(|c: char| !c.is_ascii_digit())
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse::<u32>().ok().map(|v| v.min(255) as u8))
                .collect();
            (nums.len() >= 3).then(|| [nums[0], nums[1], nums[2]])
        })
        .take(24)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn bmp(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_pixel(w, h, image::Rgb([10, 200, 30]));
        let mut out = Vec::new();
        image::DynamicImage::ImageRgb8(img).write_to(&mut Cursor::new(&mut out), image::ImageFormat::Bmp).unwrap();
        out
    }

    fn wsz(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            for (name, data) in files {
                zip.start_file(*name, opts).unwrap();
                zip.write_all(data).unwrap();
            }
            zip.finish().unwrap();
        }
        buf
    }

    #[test]
    fn reads_images_and_colors_case_insensitive() {
        let data = wsz(&[
            ("MeinSkin/Main.BMP", bmp(275, 116)),
            ("MeinSkin/CBUTTONS.bmp", bmp(136, 36)),
            ("MeinSkin/PLEDIT.TXT", b"[Text]\r\nNormal=#00FF00\r\nCurrent=#FFFFFF\r\nNormalBG=#000000\r\nSelectedBG=#0000C6\r\nFont=Arial\r\n".to_vec()),
            ("MeinSkin/viscolor.txt", b"0,0,0, // Hintergrund\n24,33,41 // Punkte\n255, 255,255\n".to_vec()),
            ("MeinSkin/readme.txt", b"Hallo".to_vec()),
        ]);
        let skin = read(&data).unwrap();
        assert_eq!(skin.images["main"].width, 275);
        assert_eq!(skin.images["cbuttons"].height, 36);
        assert!(skin.images["main"].png.starts_with(b"\x89PNG"));
        let c = skin.playlist_colors.unwrap();
        assert_eq!(c.normal.as_deref(), Some("#00ff00"));
        assert_eq!(c.selected_bg.as_deref(), Some("#0000c6"));
        assert_eq!(c.font.as_deref(), Some("Arial"));
        assert_eq!(skin.vis_colors, vec![[0, 0, 0], [24, 33, 41], [255, 255, 255]]);
    }

    #[test]
    fn rejects_non_skins() {
        assert!(matches!(read(b"kein zip"), Err(WszError::NotAZip(_))));
        let data = wsz(&[("cbuttons.bmp", bmp(10, 10))]);
        assert!(matches!(read(&data), Err(WszError::NoMainImage)));
    }

    #[test]
    fn color_formats() {
        assert_eq!(normalize_color("#0f0"), Some("#00ff00".into()));
        assert_eq!(normalize_color("FFaa00"), Some("#ffaa00".into()));
        assert_eq!(normalize_color("blau"), None);
    }
}
