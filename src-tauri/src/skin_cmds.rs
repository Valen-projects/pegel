//! Eigene Skins: CSS-Dateien im Skin-Ordner von Pegel
//! (unter Linux `~/.local/share/org.pegel.player/skins/`).
//!
//! Ein Skin belegt einfach die Farb-Variablen aus `ui/css/themes/default.css`
//! mit anderen Werten. Der Name steht in der Datei in einer Zeile
//! `Name: Mein Skin` (sonst gilt der Dateiname).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::State;

use crate::state::AppState;

/// Größer ist kein vernünftiger Skin (schützt vor versehentlich falschen Dateien).
const MAX_SKIN_BYTES: u64 = 512 * 1024;
const EXAMPLE_FILE: &str = "beispiel.css";

/// Das Grund-Design – Ausgangspunkt für die Vorlage.
const DEFAULT_THEME: &str = include_str!("../../ui/css/themes/default.css");

#[derive(Serialize)]
pub struct UserSkin {
    /// Eindeutig: "eigen:<dateiname>"
    pub id: String,
    pub name: String,
    pub css: String,
}

fn skin_dir(state: &AppState) -> PathBuf {
    state.data_dir.join("skins")
}

/// Name aus einer Zeile "Name: …" in den ersten Zeilen, sonst der Dateiname.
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

/// Alle eigenen Skins (alphabetisch).
#[tauri::command]
pub fn skins_list(state: State<'_, AppState>) -> Vec<UserSkin> {
    let Ok(entries) = std::fs::read_dir(skin_dir(&state)) else {
        return Vec::new(); // Ordner gibt es (noch) nicht
    };
    let mut skins: Vec<UserSkin> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("css")))
        .filter(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() <= MAX_SKIN_BYTES))
        .filter_map(|p| {
            let css = std::fs::read_to_string(&p).ok()?;
            let file = p.file_name()?.to_string_lossy().into_owned();
            Some(UserSkin { id: format!("eigen:{file}"), name: skin_name(&css, &p), css })
        })
        .collect();
    skins.sort_by_key(|s| s.name.to_lowercase());
    skins
}

/// Skin-Ordner anlegen (mit kommentierter Vorlage) und im Dateimanager öffnen.
#[tauri::command]
pub fn skins_open_folder(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;

    let dir = skin_dir(&state);
    std::fs::create_dir_all(&dir).map_err(|e| format!("Skin-Ordner nicht anlegbar ({e})"))?;
    let example = dir.join(EXAMPLE_FILE);
    if !example.exists() {
        std::fs::write(&example, example_skin()).map_err(|e| format!("Vorlage nicht schreibbar ({e})"))?;
    }
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| e.to_string())
}

/// Vorlage: Erklärung + alle Variablen des Grund-Designs.
fn example_skin() -> String {
    let vars = DEFAULT_THEME
        .split_once(":root")
        .map(|(_, rest)| format!(":root{rest}"))
        .unwrap_or_else(|| DEFAULT_THEME.to_string());
    format!(
        "/*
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
 * 4. In Pegel: Skin-Knopf im Player → \"Neu laden\" → deinen Skin wählen.
 *
 * Bitte nur eigene Ideen verwenden, keine Grafiken oder Designs anderer Programme.
 */

{vars}"
    )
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
    fn example_contains_all_variables() {
        let ex = example_skin();
        assert!(ex.contains("Name: Beispiel (Vorlage)"));
        assert!(ex.contains(":root {"));
        assert!(ex.contains("--pg-display-text"));
        assert!(ex.contains("--pg-input-bg"));
        assert_eq!(skin_name(&ex, Path::new("beispiel.css")), "Beispiel (Vorlage)");
    }
}
