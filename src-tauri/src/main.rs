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

use tauri::{Emitter, Manager};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Audio-Thread starten. Seine Meldungen gehen als Ereignis "player"
            // an die Oberfläche.
            let handle = app.handle().clone();
            let player = pegel_core::Player::spawn(move |event| {
                let _ = handle.emit("player", event);
            });
            app.manage(state::AppState::new(player));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::core_info,
            commands::choose_folder,
            commands::scan_folder,
            commands::player,
            commands::readme_text,
            commands::open_link,
            commands::set_hit_regions,
            commands::minimize_app,
            commands::quit,
        ])
        .run(tauri::generate_context!())
        .expect("Pegel konnte nicht gestartet werden");
}
