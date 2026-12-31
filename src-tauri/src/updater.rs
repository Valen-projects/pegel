//! Updates für das AppImage.
//!
//! Pegel fragt beim Start nach, ob es eine neuere Version gibt (Datei
//! `latest.json` bei den Veröffentlichungen auf GitHub). Gibt es eine, zeigt
//! die Oberfläche einen Hinweis; ein Klick lädt sie, prüft die digitale
//! Unterschrift (öffentlicher Schlüssel in `tauri.conf.json`) und ersetzt die
//! AppImage-Datei. Danach startet Pegel neu.
//!
//! Zum Ausprobieren lässt sich mit der Umgebungsvariable
//! `PEGEL_UPDATE_ENDPOINT=<Adresse von latest.json>` eine andere Adresse
//! angeben – die Unterschrift wird auch dann geprüft.
//!
//! Updates gibt es nur für das AppImage. Andere Installationen (z. B. über
//! `werkzeuge/installieren.sh` oder später Flatpak/AUR) aktualisiert man
//! auf ihrem eigenen Weg.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::tr;
use serde::Serialize;
use tauri::{AppHandle, Url};
use tauri_plugin_updater::UpdaterExt;

/// Updates ganz abschalten: auf `false` stellen.
pub const ENABLED: bool = true;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub current_version: String,
    pub notes: Option<String>,
}

/// Läuft Pegel als AppImage? (Nur das lässt sich selbst ersetzen.)
fn is_appimage() -> bool {
    std::env::var_os("APPIMAGE").is_some()
}

/// Zum Ausprobieren: eigene Adresse für latest.json.
fn test_endpoint() -> Option<Url> {
    std::env::var("PEGEL_UPDATE_ENDPOINT").ok().and_then(|s| Url::parse(&s).ok())
}

/// Sind Updates hier möglich und eingeschaltet?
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

/// Nur zum Ausprobieren ohne Oberfläche: Mit `PEGEL_UPDATE_ENDPOINT` und
/// `PEGEL_UPDATE_AUTOINSTALL=1` installiert Pegel ein gefundenes Update sofort.
pub fn start(app: &AppHandle) {
    if !(active() && test_endpoint().is_some() && std::env::var_os("PEGEL_UPDATE_AUTOINSTALL").is_some()) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let _ = tauri::async_runtime::spawn_blocking(|| std::thread::sleep(std::time::Duration::from_secs(3))).await;
        if let Err(e) = update_install(app).await {
            eprintln!("[pegel] Update-Test: {e}");
        }
    });
}

/// Kann Pegel sich hier selbst aktualisieren? (Dann zeigt das Menü den Schalter.)
#[tauri::command]
pub fn update_supported() -> bool {
    active()
}

/// Gibt es eine neuere Version? (`None`, wenn nicht – oder Updates aus sind.)
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<Option<UpdateInfo>, String> {
    if !active() {
        return Ok(None);
    }
    let update = updater(&app)?.check().await.map_err(|e| e.to_string())?;
    Ok(update.map(|u| UpdateInfo { version: u.version, current_version: u.current_version, notes: u.body }))
}

/// Neue Version laden, Unterschrift prüfen, einsetzen und Pegel neu starten.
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
