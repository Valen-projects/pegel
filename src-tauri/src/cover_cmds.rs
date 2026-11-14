//! Cover-Bilder für die Oberfläche und das Medien-Bedienfeld des Systems.
//!
//! Die verkleinerten Bilder liegen im Zwischenspeicher `covers/` im
//! Datenordner (je Musikstück eine Datei; "kein Cover" wird auch vermerkt).
//! Der Name hängt von Datei, Änderungszeit und Ordner ab – legt man später
//! ein `cover.jpg` in den Ordner, wird neu gesucht.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use base64::Engine;
use pegel_core::cover;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::jellyfin_cmds::SharedJellyfin;
use crate::media_keys::MediaKeys;
use crate::state::AppState;

/// Längste Seite der gespeicherten Bilder.
const SIZE: u32 = 320;

fn modified(path: &Path) -> Option<(u128, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let ns = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
    Some((ns, meta.len()))
}

fn cache_key(track: &Path) -> Option<String> {
    let mut h = DefaultHasher::new();
    track.hash(&mut h);
    modified(track)?.hash(&mut h);
    // Ordner mit: ein neues cover.jpg ändert seine Änderungszeit.
    track.parent().and_then(modified).hash(&mut h);
    Some(format!("{:016x}", h.finish()))
}

/// Verkleinertes Cover zu einem Musikstück (aus dem Zwischenspeicher oder neu erzeugt).
pub fn cover_file(data_dir: &Path, track: &Path) -> Option<PathBuf> {
    let dir = data_dir.join("covers");
    let key = cache_key(track)?;
    let file = dir.join(format!("{key}.jpg"));
    let none = dir.join(format!("{key}.none"));
    if file.exists() {
        return Some(file);
    }
    if none.exists() {
        return None;
    }
    let _ = std::fs::create_dir_all(&dir);
    match cover::find(track).and_then(|(_, bytes)| cover::thumbnail(&bytes, SIZE)) {
        Some(jpeg) => {
            let tmp = dir.join(format!("{key}.tmp"));
            std::fs::write(&tmp, jpeg).and_then(|_| std::fs::rename(&tmp, &file)).ok()?;
            Some(file)
        }
        None => {
            let _ = std::fs::write(&none, b"");
            None
        }
    }
}

pub fn data_url(file: &Path) -> Option<String> {
    let bytes = std::fs::read(file).ok()?;
    Some(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
}

/// Cover eines Titels der Bibliothek (als data:-Adresse, `None` = keins).
#[tauri::command]
pub async fn library_cover(state: State<'_, AppState>, version: u64, id: u32) -> Result<Option<String>, String> {
    let path = {
        let lib = state.library.lock().map_err(|e| e.to_string())?;
        if lib.version() != version {
            return Ok(None); // Bibliothek hat sich inzwischen geändert
        }
        lib.tracks_by_ids(&[id]).into_iter().next().map(|t| t.path)
    };
    let Some(path) = path else { return Ok(None) };
    let data_dir = state.data_dir.clone();
    tauri::async_runtime::spawn_blocking(move || cover_file(&data_dir, &path).and_then(|f| data_url(&f)))
        .await
        .map_err(|e| e.to_string())
}

#[derive(Serialize, Clone)]
struct CoverEvent {
    index: u32,
    url: Option<String>,
}

/// Neuer Titel: Cover im Hintergrund suchen, an die Oberfläche ("cover")
/// und ans Medien-Bedienfeld des Systems geben.
pub fn on_track_changed(app: &AppHandle, media: &Arc<MediaKeys>, index: u32, track: &Path) {
    let (app, media, track) = (app.clone(), media.clone(), track.to_path_buf());
    std::thread::spawn(move || {
        let file = if pegel_core::jellyfin::item_id(&track).is_some() {
            // Jellyfin: heruntergeladene Datei oder Bild vom Server
            let Some(jf) = app.try_state::<SharedJellyfin>() else { return };
            jf.cover_file(&track)
        } else {
            let Some(state) = app.try_state::<AppState>() else { return };
            cover_file(&state.data_dir, &track)
        };
        let url = file.as_deref().and_then(data_url);
        let _ = app.emit("cover", CoverEvent { index, url });
        media.set_cover(&track, file.as_deref());
    });
}
