//! Befehle rund um die Bibliothek: Musikordner verwalten, einlesen (im
//! Hintergrund) und Titel daraus in die Playlist übernehmen.
//!
//! Meldungen an die Oberfläche kommen als Ereignis "library":
//! - `{ type: "progress", done, total }`   – Einlesen läuft
//! - `{ type: "scanned", version, total, added, updated, removed, unreadable, offline }`
//! - `{ type: "history", recent }`         – "Zuletzt gespielt" hat sich geändert
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use pegel_core::{library, tr, Track};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::playlist_cmds::PlaylistView;
use crate::state::AppState;

/// Die ganze Bibliothek für die Oberfläche.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryView {
    /// Ändert sich mit jeder neuen Titelliste (siehe `playlist_add_library`).
    pub version: u64,
    pub folders: Vec<String>,
    pub tracks: Vec<Track>,
    /// ids der zuletzt gespielten Titel, neueste zuerst
    pub recent: Vec<u32>,
    pub scanning: bool,
}

#[derive(Serialize, Clone)]
#[serde(tag = "type", rename_all = "camelCase")]
enum LibraryEvent {
    Progress { done: usize, total: usize },
    #[serde(rename_all = "camelCase")]
    Scanned { version: u64, total: usize, added: usize, updated: usize, removed: usize, unreadable: usize, offline: Vec<String> },
    History { recent: Vec<u32> },
}

fn path_string(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn view(state: &AppState) -> Result<LibraryView, String> {
    let lib = state.library.lock().map_err(|e| e.to_string())?;
    Ok(LibraryView {
        version: lib.version(),
        folders: lib.folders().iter().map(|p| path_string(p)).collect(),
        tracks: lib.tracks(),
        recent: lib.recent_ids(),
        scanning: state.scanning.load(Ordering::Acquire),
    })
}

/// Einlesen im Hintergrund starten. Läuft schon eins, wird es danach
/// einfach wiederholt (damit Änderungen an den Ordnern ankommen).
pub fn start_scan(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.scanning.swap(true, Ordering::AcqRel) {
        state.rescan.store(true, Ordering::Release);
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let state = app.state::<AppState>();
        loop {
            state.rescan.store(false, Ordering::Release);
            let snapshot = state.library.lock().map(|lib| (lib.folders().to_vec(), lib.entries().to_vec()));
            let Ok((folders, previous)) = snapshot else { break };

            let result = library::scan(&folders, &previous, |done, total| {
                let _ = app.emit("library", LibraryEvent::Progress { done, total });
            });
            let (added, updated, removed, unreadable) = (result.added, result.updated, result.removed, result.unreadable);
            let offline = result.offline.iter().map(|p| path_string(p)).collect();

            let Ok(mut lib) = state.library.lock() else { break };
            lib.set_entries(result.entries);
            lib.save_cache();
            let event = LibraryEvent::Scanned { version: lib.version(), total: lib.len(), added, updated, removed, unreadable, offline };
            drop(lib);

            if state.rescan.load(Ordering::Acquire) {
                continue; // Ordner haben sich inzwischen geändert
            }
            state.scanning.store(false, Ordering::Release);
            let _ = app.emit("library", event);
            // Kam genau jetzt noch ein Wunsch dazu? Dann weitermachen.
            if state.rescan.load(Ordering::Acquire) && !state.scanning.swap(true, Ordering::AcqRel) {
                continue;
            }
            break;
        }
        state.scanning.store(false, Ordering::Release);
    });
}

/// Nach jedem neuen Titel der Wiedergabe: in den Verlauf eintragen.
pub fn record_played(app: &AppHandle, path: &Path) {
    let Some(state) = app.try_state::<AppState>() else { return };
    let Ok(mut lib) = state.library.lock() else { return };
    lib.record_played(path, library::now_secs());
    let recent = lib.recent_ids();
    drop(lib);
    let _ = app.emit("library", LibraryEvent::History { recent });
}

#[tauri::command]
pub fn library_get(state: State<'_, AppState>) -> Result<LibraryView, String> {
    view(&state)
}

#[tauri::command]
pub fn library_add_folder(app: AppHandle, state: State<'_, AppState>, path: String) -> Result<LibraryView, String> {
    let added = state.library.lock().map_err(|e| e.to_string())?.add_folder(PathBuf::from(path));
    if added {
        start_scan(&app);
    }
    view(&state)
}

#[tauri::command]
pub fn library_remove_folder(app: AppHandle, state: State<'_, AppState>, path: String) -> Result<LibraryView, String> {
    state.library.lock().map_err(|e| e.to_string())?.remove_folder(Path::new(&path));
    if state.scanning.load(Ordering::Acquire) {
        start_scan(&app); // laufendes Einlesen danach wiederholen
    }
    view(&state)
}

#[tauri::command]
pub fn library_rescan(app: AppHandle, state: State<'_, AppState>) -> Result<LibraryView, String> {
    start_scan(&app);
    view(&state)
}

/// Titel der Bibliothek in die Playlist übernehmen. `version` muss zur
/// aktuellen Bibliothek passen (sonst zeigen die ids auf andere Titel).
#[tauri::command]
pub fn playlist_add_library(
    state: State<'_, AppState>,
    version: u64,
    ids: Vec<u32>,
    replace: bool,
    at: Option<usize>,
) -> Result<PlaylistView, String> {
    let tracks = {
        let lib = state.library.lock().map_err(|e| e.to_string())?;
        if lib.version() != version {
            return Err(tr!("Die Bibliothek wurde gerade neu eingelesen – bitte noch einmal versuchen."));
        }
        lib.tracks_by_ids(&ids)
    };
    let added = tracks.len();
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    let first_added = if replace {
        list.replace(tracks);
        0
    } else {
        list.insert(tracks, at)
    };
    let view = PlaylistView { added, first_added: (added > 0).then_some(first_added), ..Default::default() };
    Ok(state.commit(&list, replace, view))
}
