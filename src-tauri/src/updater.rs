//! Updates for the AppImage.
//!
//! At startup, Pegel asks whether there is a newer version (file `latest.json` in the releases
//! on GitHub). If there is one, the user interface shows a notice; a click downloads it, checks
//! the digital signature (public key in `tauri.conf.json`) and replaces the AppImage file. Then
//! Pegel restarts.
//!
//! For testing, the environment variable `PEGEL_UPDATE_ENDPOINT=<address of latest.json>` sets
//! a different address – the signature is checked in that case as well.
//!
//! Updates are only available for the AppImage. Other installations (e.g. through
//! `tools/install.sh` or later Flatpak/AUR) are updated in their own way.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::tr;
use serde::Serialize;
use tauri::{AppHandle, Url};
use tauri_plugin_updater::UpdaterExt;

/// Switch updates off completely: set to `false`.
pub const ENABLED: bool = true;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    pub notes: Option<String>,
}

/// Is Pegel running as an AppImage? (Only that can replace itself.)
fn is_appimage() -> bool {
    std::env::var_os("APPIMAGE").is_some()
}

/// For testing: custom address for latest.json.
fn test_endpoint() -> Option<Url> {
    std::env::var("PEGEL_UPDATE_ENDPOINT").ok().and_then(|s| Url::parse(&s).ok())
}

/// Are updates possible and switched on here?
pub fn active() -> bool {
    (ENABLED || test_endpoint().is_some()) && is_appimage()
}

fn updater(app: &AppHandle) -> Result<tauri_plugin_updater::Updater, String> {
    let mut builder = app.updater_builder();
    if let Some(url) = test_endpoint() {
        builder = builder.endpoints(vec![url]).map_err(|e| e.to_string())?;
    }
    builder.build().map_err(|e| e.to_string())
}

/// Only for testing without the user interface: with `PEGEL_UPDATE_ENDPOINT` and
/// `PEGEL_UPDATE_AUTOINSTALL=1` Pegel installs an update it finds immediately.
pub fn start(app: &AppHandle) {
    if !(active() && test_endpoint().is_some() && std::env::var_os("PEGEL_UPDATE_AUTOINSTALL").is_some()) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(std::time::Duration::from_secs(3))).await;
        if let Err(e) = update_install(app).await {
            eprintln!("[pegel] Update test: {e}");
        }
    });
}

/// Can Pegel update itself here? (Then the menu shows the switch.)
#[tauri::command]
pub fn update_supported() -> bool {
    active()
}

/// Is there a newer version? (`None` if not – or if updates are off.)
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    if !active() {
        return Ok(None);
    }
    let update = updater(&app)?.check().await.map_err(|e| e.to_string())?;
    Ok(update.map(|u| UpdateInfo { version: u.version, current_version: u.current_version, notes: u.body }))
}

/// Download the new version, check the signature, put it in place and restart Pegel.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    if !active() {
        return Err(tr!("Updates sind ausgeschaltet."));
    }
    let Some(update) = updater(&app)?.check().await.map_err(|e| e.to_string())? else {
        return Err(tr!("Keine neuere Version gefunden."));
    };
    update.download_and_install(|_, _| {}, || {}).await.map_err(|e| e.to_string())?;
    crate::freeze_before_exit(&app);
    app.restart();
}
