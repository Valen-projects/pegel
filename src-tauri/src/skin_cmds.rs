//! Your own skins: CSS files in Pegel's skin folder (on Linux
//! `~/.local/share/io.github.valen-projects.pegel/skins/`) and classic skins (`.wsz`) in the
//! subfolder `klassisch/`.
//!
//! A skin simply assigns other values to the colour variables from `ui/css/themes/default.css`.
//! The name is given in the file in a line `Name: My skin` (otherwise the file name is used).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use base64::Engine;
use pegel_core::i18n::{from_english, t};
use pegel_core::{tr, wsz};
use serde::Serialize;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use crate::state::AppState;

/// No sensible skin is larger than this (protects against choosing a wrong file by mistake).
const MAX_SKIN_BYTES: u64 = 512 * 1024;
/// The template has a different name in each language; only one is created.
const EXAMPLE_FILES: [&str; 4] = ["example.css", "beispiel.css", "ejemplo.css", "exemple.css"];

/// The basic design – starting point for the template.
const DEFAULT_THEME: &str = include_str!("../../ui/css/themes/default.css");

#[derive(Serialize)]
pub struct UserSkin {
    /// Unique: "eigen:<file name>" or "klassisch:<file name>"
    pub id: String,
    pub name: String,
    /// "css" (your own Pegel skin) or "classic" (.wsz)
    pub kind: &'static str,
    /// Only for "css"
    pub css: String,
}

/// Read a skin file – do not even load one that is too large.
fn read_skin(path: &Path) -> Result<Vec<u8>, String> {
    let size = std::fs::metadata(path).map_err(|e| tr!("Datei nicht lesbar ({e})", e = e))?.len();
    if size > wsz::MAX_ARCHIVE_BYTES {
        return Err(tr!("Die Skin-Datei ist zu groß."));
    }
    std::fs::read(path).map_err(|e| tr!("Datei nicht lesbar ({e})", e = e))
}

fn skin_dir(state: &AppState) -> PathBuf {
    state.data_dir.join("skins")
}

fn classic_dir(state: &AppState) -> PathBuf {
    skin_dir(state).join("klassisch")
}

/// Name from a line "Name: …" in the first lines, otherwise the file name.
fn skin_name(css: &str, path: &Path) -> String {
    css.lines()
        .take(30)
        .find_map(|line| {
            let rest = line.split_once("Name:")?.1;
            let name = rest.trim().trim_end_matches("*/").trim();
            (!name.is_empty()).then(|| name.chars().take(40).collect())
        })
        .unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default())
}

/// All of the user's own skins (alphabetical).
#[tauri::command]
pub fn skins_list(state: State<'_, AppState>) -> Vec<UserSkin> {
    let Ok(entries) = std::fs::read_dir(skin_dir(&state)) else {
        return Vec::new(); // The folder does not exist (yet)
    };
    let mut skins: Vec<UserSkin> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("css")))
        .filter(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() <= MAX_SKIN_BYTES))
        .filter_map(|p| {
            let css = std::fs::read_to_string(&p).ok()?;
            let file = p.file_name()?.to_string_lossy().into_owned();
            Some(UserSkin { id: format!("eigen:{file}"), name: skin_name(&css, &p), kind: "css", css })
        })
        .collect();
    skins.extend(classic_skins(&state));
    skins.sort_by_key(|s| s.name.to_lowercase());
    skins
}

/// Classic skins that have been added (names only – loaded on demand).
fn classic_skins(state: &AppState) -> Vec<UserSkin> {
    let Ok(entries) = std::fs::read_dir(classic_dir(state)) else { return Vec::new() };
    entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wsz")))
        .filter_map(|p| {
            let file = p.file_name()?.to_string_lossy().into_owned();
            let name = p.file_stem()?.to_string_lossy().replace('_', " ");
            Some(UserSkin { id: format!("klassisch:{file}"), name, kind: "classic", css: String::new() })
        })
        .collect()
}

/// Result of adding classic skins.
#[derive(Serialize, Default)]
pub struct ImportReport {
    /// ids of the added skins
    pub imported: Vec<String>,
    /// Error messages ("file: reason")
    pub errors: Vec<String>,
}

/// Add classic skins (.wsz). Without `paths` the file dialog opens. The files are checked and
/// copied to the skin folder.
#[tauri::command]
pub async fn skins_import_classic(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    paths: Option<Vec<String>>,
) -> Result<ImportReport, String> {
    let paths: Vec<PathBuf> = match paths {
        Some(p) => p.into_iter().map(PathBuf::from).collect(),
        None => {
            let picked = tauri::async_runtime::spawn_blocking(move || {
                app.dialog()
                    .file()
                    .set_title(tr!("Klassischen Skin einfügen"))
                    .add_filter(tr!("Klassischer Skin (.wsz, .zip)"), &["wsz", "zip"])
                    .blocking_pick_files()
            })
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
            picked.into_iter().filter_map(|f| f.into_path().ok()).collect()
        }
    };
    let dir = classic_dir(&state);
    tauri::async_runtime::spawn_blocking(move || {
        let mut report = ImportReport::default();
        for path in paths {
            let shown = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let result = read_skin(&path)
                .and_then(|bytes| wsz::read(&bytes).map(|_| bytes).map_err(|e| e.to_string()))
                .and_then(|bytes| {
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "Skin".into());
                    let file = format!("{}.wsz", safe_file_name(&stem));
                    std::fs::write(dir.join(&file), bytes).map_err(|e| e.to_string())?;
                    Ok(format!("klassisch:{file}"))
                });
            match result {
                Ok(id) => report.imported.push(id),
                Err(e) => report.errors.push(format!("{shown}: {e}")),
            }
        }
        report
    })
    .await
    .map_err(|e| e.to_string())
}

/// File name without characters that cause trouble in file systems.
fn safe_file_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() || " -_.()&+!".contains(c) { c } else { '_' })
        .take(80)
        .collect();
    let cleaned = cleaned.trim().trim_start_matches('.').to_string();
    if cleaned.is_empty() { "Skin".into() } else { cleaned }
}

#[derive(Serialize)]
pub struct ClassicImage {
    /// data:image/png;base64,…
    pub url: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClassicSkinView {
    pub id: String,
    pub images: BTreeMap<String, ClassicImage>,
    pub playlist_colors: Option<wsz::PlaylistColors>,
    pub vis_colors: Vec<[u8; 3]>,
}

/// Load a classic skin: images (as PNG data URLs) and colours.
#[tauri::command]
pub async fn skin_classic_load(state: State<'_, AppState>, id: String) -> Result<ClassicSkinView, String> {
    let file = id.strip_prefix("klassisch:").ok_or_else(|| tr!("Kein klassischer Skin."))?.to_string();
    if file.contains(['/', '\\']) || file.starts_with('.') {
        return Err(tr!("Ungültiger Skin-Name."));
    }
    let path = classic_dir(&state).join(&file);
    tauri::async_runtime::spawn_blocking(move || {
        let bytes = read_skin(&path)?;
        let skin = wsz::read(&bytes).map_err(|e| e.to_string())?;
        let b64 = base64::engine::general_purpose::STANDARD;
        let images = skin
            .images
            .into_iter()
            .map(|(name, img)| {
                let url = format!("data:image/png;base64,{}", b64.encode(&img.png));
                (name, ClassicImage { url, width: img.width, height: img.height })
            })
            .collect();
        Ok(ClassicSkinView { id, images, playlist_colors: skin.playlist_colors, vis_colors: skin.vis_colors })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Create the skin folder (with a commented template) and open it in the file manager.
#[tauri::command]
pub fn skins_open_folder(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;

    let dir = skin_dir(&state);
    std::fs::create_dir_all(&dir).map_err(|e| tr!("Skin-Ordner nicht anlegbar ({e})", e = e))?;
    if !EXAMPLE_FILES.iter().any(|name| dir.join(name).exists()) {
        std::fs::write(dir.join(t("beispiel.css")), example_skin()).map_err(|e| tr!("Vorlage nicht schreibbar ({e})", e = e))?;
    }
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Header of the template (translated in crates/pegel-core/src/i18n.rs).
const EXAMPLE_HEAD: &str = "/*
 * Name: Beispiel (Vorlage)
 *
 * So baust du einen eigenen Pegel-Skin:
 *
 * 1. Diese Datei kopieren und umbenennen, z. B. in \"mein-skin.css\".
 * 2. Oben bei \"Name:\" einen eigenen Namen eintragen.
 * 3. Farben ändern. Farben schreibt man z. B. als #ff8800 (Rot, Grün, Blau)
 *    oder rgba(255, 136, 0, 0.5) (mit Durchsichtigkeit).
 *    Zeilen, die du nicht brauchst, darfst du löschen – dann gilt das
 *    Standard-Design.
 * 4. In Pegel: Skin-Knopf im Player → \"Eigene Skins\" → \"Neu laden\",
 *    dann deinen Skin wählen.
 *
 * Bitte nur eigene Ideen verwenden, keine Grafiken oder Designs anderer Programme.
 */";

/// Template: explanation + all variables of the basic design, in the selected language.
fn example_skin() -> String {
    let vars = DEFAULT_THEME.split_once(":root").map_or(DEFAULT_THEME, |(_, rest)| rest);
    let mut out = format!("{}\n\n:root", t(EXAMPLE_HEAD));
    // Also translate the comments on the variables.
    let mut rest = vars;
    while let Some((before, comment, after)) = rest.split_once("/*").and_then(|(b, r)| r.split_once("*/").map(|(c, a)| (b, c, a))) {
        out.push_str(before);
        out.push_str(&format!("/* {} */", from_english(comment.trim())));
        rest = after;
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_comes_from_comment_or_file() {
        let p = Path::new("/x/mein-skin.css");
        assert_eq!(skin_name("/*\n * Name: Sonnenuntergang\n */", p), "Sonnenuntergang");
        assert_eq!(skin_name("/* Name: Kurz */", p), "Kurz");
        assert_eq!(skin_name(":root { --pg-text: red; }", p), "mein-skin");
    }

    #[test]
    fn safe_names() {
        assert_eq!(safe_file_name("Mein Skin (v2)"), "Mein Skin (v2)");
        assert_eq!(safe_file_name("../böse/Datei"), "_böse_Datei");
        assert_eq!(safe_file_name("..."), "Skin");
    }

    #[test]
    fn example_contains_all_variables() {
        let ex = example_skin();
        assert!(ex.contains("Name: Example (template)"));
        assert!(ex.contains("/* Buttons */")); // Comments are translated
        assert!(ex.contains(":root {"));
        assert!(ex.contains("--pg-display-text"));
        assert!(ex.contains("--pg-input-bg"));
        assert_eq!(skin_name(&ex, Path::new("example.css")), "Example (template)");
    }
}
