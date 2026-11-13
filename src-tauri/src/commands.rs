//! Befehle, die die Oberfläche (JavaScript) beim Rust-Kern aufrufen kann.
//!
//! In JavaScript: `Pegel.platform.invoke('core_info')`.
//! Jeder neue Befehl wird hier definiert und in `main.rs` angemeldet.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::CoreInfo;

use crate::overlay::{self, HitRect};

/// Liefert Name und Version des Kerns – Lebenszeichen für die Oberfläche.
#[tauri::command]
pub fn core_info() -> CoreInfo {
    #[cfg(debug_assertions)]
    eprintln!("[pegel] Oberfläche hat sich mit dem Rust-Kern verbunden.");
    pegel_core::core_info()
}

/// Die README – beim Übersetzen fest ins Programm eingebaut.
/// So bleibt sie im Info-Fenster erreichbar, auch wenn die Datei fehlt.
const README: &str = include_str!("../../README.md");

/// Liefert den Text der README für das Info-Fenster.
#[tauri::command]
pub fn readme_text() -> &'static str {
    README
}

/// Öffnet einen Web-Link im normalen Browser.
/// Aus Sicherheitsgründen nur http- und https-Adressen.
#[tauri::command]
pub fn open_link(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;

    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Es werden nur Web-Links (http/https) geöffnet.".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Setzt die Klick-Maske des durchsichtigen Programmfensters
/// (die Bereiche der sichtbaren Pegel-Fenster).
#[tauri::command]
pub fn set_hit_regions(window: tauri::WebviewWindow, regions: Vec<HitRect>) -> Result<(), String> {
    #[cfg(debug_assertions)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static LOGGED: AtomicBool = AtomicBool::new(false);
        if !LOGGED.swap(true, Ordering::Relaxed) {
            eprintln!("[pegel] Klick-Maske gesetzt: {regions:?}");
        }
    }
    overlay::set_input_regions(&window, &regions)
}

/// Beendet Pegel.
#[tauri::command]
pub fn quit(app: tauri::AppHandle) {
    app.exit(0);
}
