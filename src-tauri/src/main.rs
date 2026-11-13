//! Pegel – Desktop-App.
//!
//! Startet das Programmfenster mit der Oberfläche aus `ui/` und stellt ihr
//! "Befehle" zur Verfügung, die den Rust-Kern (`pegel-core`) aufrufen.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

// Unter Windows kein zusätzliches Konsolenfenster öffnen.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod overlay;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::core_info,
            commands::set_hit_regions,
            commands::quit,
        ])
        .run(tauri::generate_context!())
        .expect("Pegel konnte nicht gestartet werden");
}
