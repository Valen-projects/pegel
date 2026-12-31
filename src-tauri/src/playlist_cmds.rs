//! Commands for the playlist: add, remove, move, sort, save/open M3U – and the file dialogs for
//! it.
//!
//! The playlist lives in the Rust core ([`pegel_core::Playlist`]). Every change goes to the
//! playback and is saved in `playlist.m3u8` in Pegel's data folder so that it is there again at
//! the next start. Every command returns the whole list ([`PlaylistView`]).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use pegel_core::{load_paths, playlist, tr, SortKey, Track};
use serde::Serialize;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use crate::jellyfin_cmds::SharedJellyfin;
use crate::state::AppState;

/// Music file extensions for the file dialogs.
const MUSIC_EXTENSIONS: &[&str] = pegel_core::local::SUPPORTED_EXTENSIONS;
const PLAYLIST_EXTENSIONS: &[&str] = &["m3u8", "m3u"];

/// Reply to the user interface: the list plus a small report.
#[derive(Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PlaylistView {
    pub tracks: Vec<Track>,
    /// Newly added tracks
    pub added: usize,
    /// Position of the first new track
    pub first_added: Option<usize>,
    pub removed: usize,
    /// Files without readable track information
    pub unreadable: usize,
    /// Paths that do not exist (any more)
    pub missing: usize,
    /// At startup: was a saved playlist found?
    pub restored: bool,
    /// Only the user interface was reloaded (language change, display crash). The playback
    /// continues as before.
    pub running: bool,
}

impl AppState {
    /// After every change: inform the playback, save, build the reply.
    pub(crate) fn commit(&self, list: &pegel_core::Playlist, replaced: bool, view: PlaylistView) -> PlaylistView {
        let tracks = list.tracks().to_vec();
        if replaced {
            self.player.set_playlist(tracks.clone());
        } else {
            self.player.update_playlist(tracks.clone());
        }
        self.save_session(&tracks);
        PlaylistView { tracks, ..view }
    }

    fn session_file(&self) -> PathBuf {
        self.data_dir.join("playlist.m3u8")
    }

    /// Save the playlist (through a temporary file so that there is never half a file).
    fn save_session(&self, tracks: &[Track]) {
        let file = self.session_file();
        let tmp = file.with_extension("m3u8.tmp");
        let result = std::fs::create_dir_all(&self.data_dir)
            .and_then(|_| std::fs::write(&tmp, playlist::to_m3u(tracks)))
            .and_then(|_| std::fs::rename(&tmp, &file));
        if let Err(e) = result {
            eprintln!("[pegel] Playlist could not be saved: {e}");
        }
    }
}

fn to_paths(paths: Vec<String>) -> Vec<PathBuf> {
    paths.into_iter().map(PathBuf::from).collect()
}

async fn load_in_background(paths: Vec<PathBuf>) -> Result<pegel_core::PathsReport, String> {
    tauri::async_runtime::spawn_blocking(move || load_paths(&paths))
        .await
        .map_err(|e| e.to_string())
}

/// Like `load_in_background`, but Jellyfin entries (`jellyfin://…`) are resolved through the
/// Jellyfin track list. The order is kept.
async fn load_mixed(paths: Vec<PathBuf>, jf: SharedJellyfin) -> Result<pegel_core::PathsReport, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut report = pegel_core::PathsReport::default();
        let mut local = Vec::new();
        let flush = |local: &mut Vec<PathBuf>, report: &mut pegel_core::PathsReport| {
            if !local.is_empty() {
                let r = load_paths(local);
                report.tracks.extend(r.tracks);
                report.unreadable += r.unreadable;
                report.missing += r.missing;
                local.clear();
            }
        };
        for p in paths {
            if pegel_core::jellyfin::item_id(&p).is_some() {
                flush(&mut local, &mut report);
                // Unknown (e.g. list not loaded yet): placeholder, plays anyway.
                let track = jf.track_for(&p).unwrap_or_else(|| Track {
                    title: tr!("Jellyfin-Titel"),
                    format: "Jellyfin".into(),
                    path: p.clone(),
                    ..Default::default()
                });
                report.tracks.push(track);
            } else {
                local.push(p);
            }
        }
        flush(&mut local, &mut report);
        report
    })
    .await
    .map_err(|e| e.to_string())
}

/// At startup: restore the playlist used last.
#[tauri::command]
pub async fn playlist_restore(state: State<'_, AppState>, jf: State<'_, SharedJellyfin>) -> Result<PlaylistView, String> {
    // The user interface has reloaded: the list is already there, and the music should not
    // stop.
    if state.restored.load(Ordering::Acquire) {
        let tracks = state.playlist.lock().map_err(|e| e.to_string())?.tracks().to_vec();
        return Ok(PlaylistView { restored: !tracks.is_empty(), running: true, tracks, ..Default::default() });
    }
    let file = state.session_file();
    let Ok(text) = std::fs::read_to_string(&file) else {
        state.restored.store(true, Ordering::Release);
        return Ok(PlaylistView::default()); // never saved before
    };
    let paths = playlist::parse_m3u(&text, file.parent().unwrap_or(Path::new("/")));
    let report = load_mixed(paths, jf.inner().clone()).await?;
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    list.replace(report.tracks);
    let view = PlaylistView {
        added: list.len(),
        unreadable: report.unreadable,
        missing: report.missing,
        restored: true,
        ..Default::default()
    };
    let view = state.commit(&list, true, view);
    state.restored.store(true, Ordering::Release);
    Ok(view)
}

/// Add files and/or folders. `replace`: replace the list (playback stops). Otherwise insert at
/// position `at` or at the end.
#[tauri::command]
pub async fn playlist_add(
    state: State<'_, AppState>,
    paths: Vec<String>,
    replace: bool,
    at: Option<usize>,
) -> Result<PlaylistView, String> {
    let report = load_in_background(to_paths(paths)).await?;
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    let added = report.tracks.len();
    let first_added = if replace {
        list.replace(report.tracks);
        Some(0)
    } else {
        Some(list.insert(report.tracks, at))
    };
    let view = PlaylistView {
        added,
        first_added: first_added.filter(|_| added > 0),
        unreadable: report.unreadable,
        missing: report.missing,
        ..Default::default()
    };
    Ok(state.commit(&list, replace, view))
}

/// Open a playlist file (M3U) – replaces the list.
#[tauri::command]
pub async fn playlist_open_file(state: State<'_, AppState>, jf: State<'_, SharedJellyfin>, path: String) -> Result<PlaylistView, String> {
    let path = PathBuf::from(path);
    let text = std::fs::read(&path).map_err(|e| tr!("Datei nicht lesbar ({e})", e = e))?;
    // Older .m3u files are sometimes not UTF-8 – then read them as well as possible.
    let text = String::from_utf8_lossy(&text);
    let entries = playlist::parse_m3u(&text, path.parent().unwrap_or(Path::new("/")));
    if entries.is_empty() {
        return Err(tr!("In der Datei stehen keine Titel."));
    }
    let report = load_mixed(entries, jf.inner().clone()).await?;
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    list.replace(report.tracks);
    let view = PlaylistView {
        added: list.len(),
        first_added: (!list.is_empty()).then_some(0),
        unreadable: report.unreadable,
        missing: report.missing,
        ..Default::default()
    };
    Ok(state.commit(&list, true, view))
}

/// Save the playlist as an M3U file.
#[tauri::command]
pub fn playlist_save_file(state: State<'_, AppState>, path: String) -> Result<(), String> {
    let mut path = PathBuf::from(path);
    if path.extension().is_none() {
        path.set_extension("m3u8");
    }
    let list = state.playlist.lock().map_err(|e| e.to_string())?;
    std::fs::write(&path, playlist::to_m3u(list.tracks())).map_err(|e| tr!("Speichern nicht möglich ({e})", e = e))
}

#[tauri::command]
pub fn playlist_remove(state: State<'_, AppState>, ids: Vec<u32>) -> Result<PlaylistView, String> {
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    let removed = list.remove(&ids);
    Ok(state.commit(&list, false, PlaylistView { removed, ..Default::default() }))
}

#[tauri::command]
pub fn playlist_clear(state: State<'_, AppState>) -> Result<PlaylistView, String> {
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    let removed = list.len();
    list.clear();
    Ok(state.commit(&list, true, PlaylistView { removed, ..Default::default() }))
}

/// Move tracks before the track `before` (None = to the end).
#[tauri::command]
pub fn playlist_move(state: State<'_, AppState>, ids: Vec<u32>, before: Option<u32>) -> Result<PlaylistView, String> {
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    list.move_ids(&ids, before);
    Ok(state.commit(&list, false, PlaylistView::default()))
}

#[tauri::command]
pub fn playlist_sort(state: State<'_, AppState>, key: SortKey) -> Result<PlaylistView, String> {
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    list.sort(key);
    Ok(state.commit(&list, false, PlaylistView::default()))
}

#[tauri::command]
pub fn playlist_reverse(state: State<'_, AppState>) -> Result<PlaylistView, String> {
    let mut list = state.playlist.lock().map_err(|e| e.to_string())?;
    list.reverse();
    Ok(state.commit(&list, false, PlaylistView::default()))
}

// ---------------------------------------------------------------------------
// File dialogs
// ---------------------------------------------------------------------------

/// Choose individual music files.
#[tauri::command]
pub async fn choose_files(app: tauri::AppHandle) -> Vec<String> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(tr!("Musikdateien hinzufügen"))
            .add_filter(tr!("Musik (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA)"), MUSIC_EXTENSIONS)
            .blocking_pick_files()
    })
    .await
    .ok()
    .flatten()
    .unwrap_or_default();
    picked
        .into_iter()
        .filter_map(|f| f.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Choose a playlist file to open.
#[tauri::command]
pub async fn choose_playlist_file(app: tauri::AppHandle) -> Option<String> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(tr!("Playlist öffnen"))
            .add_filter(tr!("Playlist (M3U)"), PLAYLIST_EXTENSIONS)
            .blocking_pick_file()
    })
    .await
    .ok()
    .flatten()?;
    picked.into_path().ok().map(|p| p.to_string_lossy().into_owned())
}

/// Choose where to save a playlist file.
#[tauri::command]
pub async fn choose_playlist_save(app: tauri::AppHandle) -> Option<String> {
    let picked = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .set_title(tr!("Playlist speichern"))
            .set_file_name("Playlist.m3u8")
            .add_filter(tr!("Playlist (M3U)"), PLAYLIST_EXTENSIONS)
            .blocking_save_file()
    })
    .await
    .ok()
    .flatten()?;
    picked.into_path().ok().map(|p| p.to_string_lossy().into_owned())
}
