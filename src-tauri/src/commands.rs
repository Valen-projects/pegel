//! Commands that the user interface (JavaScript) can call in the Rust core.
//!
//! In JavaScript: `Pegel.platform.invoke('core_info')`. Every new command is defined here and
//! registered in `main.rs`.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::i18n::{self, Language};
use pegel_core::{tr, CoreInfo};
use serde::Deserialize;
use tauri::State;

use crate::overlay::{self, HitRect};
use crate::state::AppState;

/// Returns name and version of the core – a sign of life for the user interface.
#[tauri::command]
pub fn core_info() -> CoreInfo {
    #[cfg(debug_assertions)]
    eprintln!("[pegel] The user interface has connected to the Rust core.");
    pegel_core::core_info()
}

/// Opens the folder dialog of the system. Returns the chosen path, or nothing if it was
/// cancelled.
#[tauri::command]
pub async fn choose_folder(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;

    // The dialog waits for the user – therefore in its own thread.
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(tr!("Musikordner wählen"))
            .blocking_pick_folder()
    })
    .await
    .ok()
    .flatten()?;

    picked
        .into_path()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
}

/// Commands for the playback. In JavaScript, for example: `invoke('player', { action: { action:
/// 'playIndex', index: 3 } })`
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum PlayerAction {
    PlayIndex { index: u32 },
    Play,
    Pause,
    TogglePause,
    Stop,
    Next,
    Previous,
    Seek { fraction: f64 },
    SeekBy { seconds: f64 },
    SetVolume { volume: f32 },
    SetSpectrum { enabled: bool },
    SetShuffle { enabled: bool },
    SetRepeat { mode: pegel_core::RepeatMode },
    SetEqualizer { settings: pegel_core::EqSettings },
    SetBalance { balance: f32 },
    SetReplayGain { mode: pegel_core::ReplayGainMode },
}

#[tauri::command]
pub fn player(state: State<'_, AppState>, action: PlayerAction) {
    let p = &state.player;
    match action {
        PlayerAction::PlayIndex { index } => p.play_index(index),
        PlayerAction::Play => p.play(),
        PlayerAction::Pause => p.pause(),
        PlayerAction::TogglePause => p.toggle_pause(),
        PlayerAction::Stop => p.stop(),
        PlayerAction::Next => p.next(),
        PlayerAction::Previous => p.previous(),
        PlayerAction::Seek { fraction } => p.seek(fraction),
        PlayerAction::SeekBy { seconds } => p.seek_by(seconds),
        PlayerAction::SetVolume { volume } => p.set_volume(volume),
        PlayerAction::SetSpectrum { enabled } => p.set_spectrum(enabled),
        PlayerAction::SetShuffle { enabled } => p.set_shuffle(enabled),
        PlayerAction::SetRepeat { mode } => p.set_repeat(mode),
        PlayerAction::SetEqualizer { settings } => p.set_equalizer(settings),
        PlayerAction::SetBalance { balance } => p.set_balance(balance),
        PlayerAction::SetReplayGain { mode } => p.set_replay_gain(mode),
    }
}

/// Language of the messages and dialogs ("en", "de", "es", "fr"). The user interface reports it
/// first thing at every start.
#[tauri::command]
pub fn set_language(id: String) {
    i18n::set_language(&id);
}

/// The manual (README) in the selected language – built into the program. This way it is
/// available in the info window even if the file is missing.
#[tauri::command]
pub fn readme_text() -> &'static str {
    match i18n::language() {
        Language::English => include_str!("../../README.md"),
        Language::German => include_str!("../../README.de.md"),
        Language::Spanish => include_str!("../../README.es.md"),
        Language::French => include_str!("../../README.fr.md"),
    }
}

/// After the user interface has reloaded: report track, state and position once more.
#[tauri::command]
pub fn player_announce(state: State<'_, AppState>) {
    state.player.announce();
}

/// Opens a web link in the normal browser. For security reasons only http and https addresses.
#[tauri::command]
pub fn open_link(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;

    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(tr!("Es werden nur Web-Links (http/https) geöffnet."));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| e.to_string())
}

/// Sets the click mask of the transparent program window (the areas of the visible Pegel
/// windows).
#[tauri::command]
pub fn set_hit_regions(window: tauri::WebviewWindow, regions: Vec<HitRect>) -> Result<(), String> {
    #[cfg(debug_assertions)]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static LOGGED: AtomicBool = AtomicBool::new(false);
        if !LOGGED.swap(true, Ordering::Relaxed) {
            eprintln!("[pegel] Click mask set: {regions:?}");
        }
    }
    overlay::set_input_regions(&window, &regions)
}

/// Quits Pegel.
#[tauri::command]
pub fn quit(app: tauri::AppHandle) {
    crate::freeze_before_exit(&app);
    app.exit(0);
}

/// Send Pegel with all its windows to the taskbar.
#[tauri::command]
pub fn minimize_app(window: tauri::WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}
