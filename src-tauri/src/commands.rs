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
