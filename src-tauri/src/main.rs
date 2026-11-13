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
mod state;

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(state::AppState::default())
        .invoke_handler(tauri::generate_handler![
            commands::core_info,
            commands::choose_folder,
            commands::scan_folder,
            commands::readme_text,
            commands::open_link,
            commands::set_hit_regions,
            commands::quit,
        ])
        .run(tauri::generate_context!())
        .expect("Pegel konnte nicht gestartet werden");
}
