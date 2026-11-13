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
    linux_workarounds();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::core_info,
            commands::set_hit_regions,
            commands::quit,
        ])
        .run(tauri::generate_context!())
        .expect("Pegel konnte nicht gestartet werden");
}

/// Bekanntes Problem unter Linux: Mit NVIDIA-Grafik unter Wayland bleibt das
/// Fenster der Linux-Webansicht (WebKitGTK) manchmal leer. Diese Einstellung
/// verhindert das. Wer es anders möchte, kann die Variable vorher selbst setzen.
fn linux_workarounds() {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
}
