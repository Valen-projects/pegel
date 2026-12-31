//! Befehle, die die Oberfläche (JavaScript) beim Rust-Kern aufrufen kann.
//!
//! In JavaScript: `Pegel.platform.invoke('core_info')`.
//! Jeder neue Befehl wird hier definiert und in `main.rs` angemeldet.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::i18n::{self, Language};
use pegel_core::{tr, CoreInfo};
use serde::Deserialize;
use tauri::State;

use crate::overlay::{self, HitRect};
use crate::state::AppState;

/// Liefert Name und Version des Kerns – Lebenszeichen für die Oberfläche.
#[tauri::command]
pub fn core_info() -> CoreInfo {
    #[cfg(debug_assertions)]
    eprintln!("[pegel] Oberfläche hat sich mit dem Rust-Kern verbunden.");
    pegel_core::core_info()
}

/// Öffnet den Ordner-Dialog des Systems. Liefert den gewählten Pfad
/// oder nichts, wenn abgebrochen wurde.
#[tauri::command]
pub async fn choose_folder(app: tauri::AppHandle) -> Option<String> {
    use tauri_plugin_dialog::DialogExt;

    // Der Dialog wartet auf den Nutzer – deshalb in einem eigenen Thread.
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

/// Befehle an die Wiedergabe. In JavaScript z. B.:
/// `invoke('player', { action: { action: 'playIndex', index: 3 } })`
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

/// Sprache der Meldungen und Dialoge ("en", "de", "es", "fr").
/// Die Oberfläche meldet sie bei jedem Start als Erstes.
#[tauri::command]
pub fn set_language(id: String) {
    i18n::set_language(&id);
}

/// Die Anleitung (README) in der eingestellten Sprache – fest ins Programm
/// eingebaut. So bleibt sie im Info-Fenster erreichbar, auch wenn die Datei fehlt.
#[tauri::command]
pub fn readme_text() -> &'static str {
    match i18n::language() {
        Language::English => include_str!("../../README.md"),
        Language::German => include_str!("../../README.de.md"),
        Language::Spanish => include_str!("../../README.es.md"),
        Language::French => include_str!("../../README.fr.md"),
    }
}

/// Nach dem Neuladen der Oberfläche: Titel, Zustand und Stelle noch einmal melden.
#[tauri::command]
pub fn player_announce(state: State<'_, AppState>) {
    state.player.announce();
}

/// Öffnet einen Web-Link im normalen Browser.
/// Aus Sicherheitsgründen nur http- und https-Adressen.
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
    crate::freeze_before_exit(&app);
    app.exit(0);
}

/// Pegel samt aller Fenster in die Taskleiste schicken.
#[tauri::command]
pub fn minimize_app(window: tauri::WebviewWindow) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())
}
