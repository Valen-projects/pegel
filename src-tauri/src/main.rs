//! Pegel – Desktop-App.
//!
//! Startet das Programmfenster mit der Oberfläche aus `ui/` und stellt ihr
//! "Befehle" zur Verfügung, die den Rust-Kern (`pegel-core`) aufrufen.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

// Unter Windows kein zusätzliches Konsolenfenster öffnen.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod auto_pause;
mod commands;
mod cover_cmds;
mod jellyfin_cmds;
mod library_cmds;
mod media_keys;
mod overlay;
mod playlist_cmds;
mod resume;
mod skin_cmds;
mod state;
mod updater;

use tauri::{Emitter, Manager};

/// Stürzt der Anzeige-Prozess (WebKit) ab, bliebe das Fenster leer. Dann die
/// Oberfläche neu laden – höchstens dreimal, falls es sofort wieder passiert.
#[cfg(target_os = "linux")]
fn recover_from_crashes(app: &tauri::App) {
    use webkit2gtk::WebViewExt;

    let Some(window) = app.get_webview_window("main") else { return };
    let _ = window.with_webview(|webview| {
        let reloads = std::cell::Cell::new(0);
        webview.inner().connect_web_process_terminated(move |view, reason| {
            eprintln!("[pegel] Anzeige abgestürzt ({reason:?}).");
            if reloads.get() < 3 {
                reloads.set(reloads.get() + 1);
                view.reload();
            }
        });
    });
}


fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            recover_from_crashes(app);
            // Audio-Thread starten. Seine Meldungen gehen als Ereignis "player"
            // an die Oberfläche.
            let handle = app.handle().clone();
            // Medientasten und Anzeige im System (MPRIS unter Linux)
            let media = std::sync::Arc::new(media_keys::MediaKeys::start(app.handle()));
            // Pausieren, wenn ein anderes Programm abspielt (z. B. ein Video)
            let auto = auto_pause::AutoPause::new();
            let auto_events = auto.clone();
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::env::temp_dir().join("pegel"));
            // Titel und Stelle merken (Weiterspielen nach dem Start)
            let resume = resume::Resume::new(&data_dir);
            let resume_events = resume.clone();
            let player = pegel_core::Player::spawn(move |event| {
                let _ = handle.emit("player", &event);
                media.update(&event);
                auto_events.on_player_event(&event);
                resume_events.on_player_event(&event);
                // Neuer Titel → Verlauf "Zuletzt gespielt"
                if let pegel_core::PlayerEvent::TrackChanged { index, track, resumed } = &event {
                    if !resumed {
                        library_cmds::record_played(&handle, &track.path);
                    }
                    // Cover im Hintergrund suchen
                    cover_cmds::on_track_changed(&handle, &media, *index, &track.path);
                }
            });
            // Jellyfin: Titel vom Server streamen bzw. heruntergeladene Datei spielen
            let download_dir = app.path().audio_dir().or_else(|_| app.path().home_dir()).ok().map(|d| d.join("Jellyfin"));
            let jellyfin = jellyfin_cmds::Jellyfin::open(&data_dir, download_dir);
            let resolver_jf = jellyfin.clone();
            player.set_resolver(std::sync::Arc::new(move |track| resolver_jf.resolve(track)));
            let jellyfin_connected = jellyfin.has_session();
            app.manage(jellyfin);
            app.manage(state::AppState::new(player, data_dir));
            app.manage(resume);
            app.manage(auto.clone());
            auto_pause::start(app.handle(), auto);
            updater::start(app.handle());
            // Bibliothek beim Start auffrischen (nur geänderte Dateien werden gelesen).
            let has_folders = app
                .state::<state::AppState>()
                .library
                .lock()
                .is_ok_and(|lib| !lib.folders().is_empty());
            if has_folders {
                library_cmds::start_scan(app.handle());
            }
            // Jellyfin-Liste beim Start auffrischen (die alte ist sofort da).
            if jellyfin_connected {
                jellyfin_cmds::start_fetch(app.handle());
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::core_info,
            commands::set_language,
            commands::player_announce,
            commands::choose_folder,
            playlist_cmds::playlist_restore,
            playlist_cmds::playlist_add,
            playlist_cmds::playlist_open_file,
            playlist_cmds::playlist_save_file,
            playlist_cmds::playlist_remove,
            playlist_cmds::playlist_clear,
            playlist_cmds::playlist_move,
            playlist_cmds::playlist_sort,
            playlist_cmds::playlist_reverse,
            playlist_cmds::choose_files,
            library_cmds::library_get,
            library_cmds::library_add_folder,
            library_cmds::library_remove_folder,
            library_cmds::library_rescan,
            library_cmds::playlist_add_library,
            cover_cmds::library_cover,
            jellyfin_cmds::jellyfin_get,
            jellyfin_cmds::jellyfin_login,
            jellyfin_cmds::jellyfin_logout,
            jellyfin_cmds::jellyfin_refresh,
            jellyfin_cmds::jellyfin_set_download_dir,
            jellyfin_cmds::jellyfin_download,
            jellyfin_cmds::jellyfin_delete_downloads,
            jellyfin_cmds::playlist_add_jellyfin,
            jellyfin_cmds::jellyfin_cover,
            skin_cmds::skins_list,
            skin_cmds::skins_open_folder,
            skin_cmds::skins_import_classic,
            skin_cmds::skin_classic_load,
            playlist_cmds::choose_playlist_file,
            playlist_cmds::choose_playlist_save,
            commands::player,
            auto_pause::auto_pause_set,
            resume::resume_last,
            updater::update_supported,
            updater::update_check,
            updater::update_install,
            commands::readme_text,
            commands::open_link,
            commands::set_hit_regions,
            commands::minimize_app,
            commands::quit,
        ])
        .build(tauri::generate_context!())
        .expect("Pegel konnte nicht gestartet werden")
        .run(|app, event| {
            // Auch beim Beenden von außen (Abmelden, Fenster schließen) die Stelle sichern.
            if let tauri::RunEvent::ExitRequested { .. } | tauri::RunEvent::Exit = event {
                freeze_before_exit(app);
            }
        });
}

/// Vor dem Beenden: Stelle zum Fortsetzen sichern und einfrieren.
pub(crate) fn freeze_before_exit(app: &tauri::AppHandle) {
    if let Some(resume) = app.try_state::<resume::SharedResume>() {
        resume.freeze();
    }
}
