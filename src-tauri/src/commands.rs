//! Befehle, die die Oberfläche (JavaScript) beim Rust-Kern aufrufen kann.
//!
//! In JavaScript: `Pegel.platform.invoke('core_info')`.
//! Jeder neue Befehl wird hier definiert und in `main.rs` angemeldet.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::CoreInfo;

/// Liefert Name und Version des Kerns – Lebenszeichen für die Oberfläche.
#[tauri::command]
pub fn core_info() -> CoreInfo {
    #[cfg(debug_assertions)]
    eprintln!("[pegel] Oberfläche hat sich mit dem Rust-Kern verbunden.");
    pegel_core::core_info()
}
