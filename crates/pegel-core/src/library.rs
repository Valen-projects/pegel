//! The library: all tracks from the music folders chosen by the user – independent of the
//! playlist.
//!
//! So that large collections are available quickly, Pegel keeps the track information it has
//! read in a cache (`library-cache.json`). When scanning ([`scan`]), only new or changed files
//! (different modification time or size) are actually opened.
//!
//! The library also keeps the "Recently played" history.
//!
//! Files in the data folder:
//! - `library.json`       – the music folders
//! - `library-cache.json` – track information that has been read
//! - `history.json`       – recently played tracks
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::local::{build_track, LocalFolder};
use crate::track::Track;

/// Number of entries kept in the history.
pub const HISTORY_LIMIT: usize = 200;
/// Version of the cache format. If it changes, everything is read again.
const CACHE_FORMAT: u32 = 1;

const FOLDERS_FILE: &str = "library.json";
const CACHE_FILE: &str = "library-cache.json";
const HISTORY_FILE: &str = "history.json";

/// A track in the cache – with the state of the file when it was read.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CacheEntry {
    pub path: PathBuf,
    /// Modification time of the file (nanoseconds since 1970)
    pub modified: u64,
    pub size: u64,
    /// Were the tags readable?
    pub readable: bool,
    pub track: Track,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub path: PathBuf,
    /// Seconds since 1970
    pub played_at: u64,
}

#[derive(Serialize, Deserialize, Default)]
struct FoldersFile {
    folders: Vec<PathBuf>,
}

#[derive(Serialize, Deserialize)]
struct CacheFile {
    format: u32,
    entries: Vec<CacheEntry>,
}

/// Result of [`scan`].
#[derive(Debug, Default)]
pub struct ScanResult {
    pub entries: Vec<CacheEntry>,
    /// Newly found files
    pub added: usize,
    /// Changed files (read again)
    pub updated: usize,
    /// Files that have disappeared
    pub removed: usize,
    /// Newly read files without readable tags
    pub unreadable: usize,
    /// Music folders that are not reachable right now (e.g. drive not connected). Their tracks
    /// are kept.
    pub offline: Vec<PathBuf>,
}

#[derive(Default)]
pub struct Library {
    data_dir: Option<PathBuf>,
    folders: Vec<PathBuf>,
    entries: Vec<CacheEntry>,
    history: Vec<HistoryEntry>,
    /// Incremented whenever the tracks change. The user interface addresses tracks by their
    /// position; the version tells it whether that is still valid.
    version: u64,
}

impl Library {
    /// Empty library without a data folder (e.g. for tests).
    pub fn new() -> Self {
        Self::default()
    }

    /// Load the library from the data folder. Missing or broken files simply result in an empty
    /// library.
    pub fn open(data_dir: &Path) -> Self {
        let folders: FoldersFile = read_json(&data_dir.join(FOLDERS_FILE)).unwrap_or_default();
        let entries = read_json::<CacheFile>(&data_dir.join(CACHE_FILE))
            .filter(|c| c.format == CACHE_FORMAT)
            .map(|c| c.entries)
            .unwrap_or_default();
        let history: Vec<HistoryEntry> = read_json(&data_dir.join(HISTORY_FILE)).unwrap_or_default();
        let mut lib = Self { data_dir: Some(data_dir.to_path_buf()), folders: folders.folders, history, ..Self::default() };
        lib.set_entries(entries);
        lib
    }

    pub fn folders(&self) -> &[PathBuf] {
        &self.folders
    }

    pub fn entries(&self) -> &[CacheEntry] {
        &self.entries
    }

    pub fn version(&self) -> u64 {
        self.version
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Add a music folder. `false` if it is already there.
    pub fn add_folder(&mut self, folder: PathBuf) -> bool {
        if self.folders.contains(&folder) {
            return false;
        }
        self.folders.push(folder);
        self.save_folders();
        true
    }

    /// Remove a music folder – including its tracks (unless another folder contains them as
    /// well). `false` if it did not exist.
    pub fn remove_folder(&mut self, folder: &Path) -> bool {
        let before = self.folders.len();
        self.folders.retain(|f| f != folder);
        if self.folders.len() == before {
            return false;
        }
        self.save_folders();
        let entries = std::mem::take(&mut self.entries);
        self.set_entries(entries);
        self.save_cache();
        true
    }

    /// Take over new tracks (after a [`scan`]). Tracks outside the music folders are sorted
    /// out.
    pub fn set_entries(&mut self, mut entries: Vec<CacheEntry>) {
        entries.retain(|e| self.folders.iter().any(|f| e.path.starts_with(f)));
        entries.sort_by_cached_key(|e| e.path.to_string_lossy().to_lowercase());
        entries.dedup_by(|a, b| a.path == b.path);
        self.entries = entries;
        self.version += 1;
    }

    /// All tracks; `id` = position in the library.
    pub fn tracks(&self) -> Vec<Track> {
        self.entries.iter().enumerate().map(|(i, e)| track_of(i, e)).collect()
    }

    /// Tracks for these ids (in this order). Unknown ids are left out.
    pub fn tracks_by_ids(&self, ids: &[u32]) -> Vec<Track> {
        ids.iter()
            .filter_map(|&id| self.entries.get(id as usize).map(|e| track_of(id as usize, e)))
            .collect()
    }

    /// Track was played: move it to the front of the history.
    pub fn record_played(&mut self, path: &Path, played_at: u64) {
        self.history.retain(|h| h.path != path);
        self.history.insert(0, HistoryEntry { path: path.to_path_buf(), played_at });
        self.history.truncate(HISTORY_LIMIT);
        self.save_history();
    }

    /// Recently played tracks of the library (ids, newest first).
    pub fn recent_ids(&self) -> Vec<u32> {
        let index: HashMap<&Path, u32> =
            self.entries.iter().enumerate().map(|(i, e)| (e.path.as_path(), i as u32)).collect();
        self.history.iter().filter_map(|h| index.get(h.path.as_path()).copied()).collect()
    }

    // --- Saving ------------------------------------------------------------

    fn save_folders(&self) {
        if let Some(dir) = &self.data_dir {
            write_json(&dir.join(FOLDERS_FILE), &FoldersFile { folders: self.folders.clone() });
        }
    }

    /// Save the cache (after scanning).
    pub fn save_cache(&self) {
        if let Some(dir) = &self.data_dir {
            // Paths that are not valid UTF-8 cannot be saved as JSON – they are simply read
            // again next time.
            let entries: Vec<CacheEntry> = self.entries.iter().filter(|e| e.path.to_str().is_some()).cloned().collect();
            write_json(&dir.join(CACHE_FILE), &CacheFile { format: CACHE_FORMAT, entries });
        }
    }

    fn save_history(&self) {
        if let Some(dir) = &self.data_dir {
            let history: Vec<&HistoryEntry> = self.history.iter().filter(|h| h.path.to_str().is_some()).collect();
            write_json(&dir.join(HISTORY_FILE), &history);
        }
    }
}

fn track_of(index: usize, entry: &CacheEntry) -> Track {
    Track { id: index as u32, path: entry.path.clone(), ..entry.track.clone() }
}

/// Now, in seconds since 1970.
pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

// ---------------------------------------------------------------------------
// Scanning
// ---------------------------------------------------------------------------

/// Search the music folders. Unchanged files come from `previous`, all others are read.
/// `progress(done, total)` reports the progress (from several threads, about every 1 %).
pub fn scan(folders: &[PathBuf], previous: &[CacheEntry], progress: impl Fn(usize, usize) + Sync) -> ScanResult {
    let mut files: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut offline = Vec::new();
    for folder in folders {
        match LocalFolder::new(folder.clone()).find_files() {
            Ok(found) => files.extend(found.into_iter().filter(|p| seen.insert(p.clone()))),
            Err(_) => offline.push(folder.clone()),
        }
    }

    let old: HashMap<&Path, &CacheEntry> = previous.iter().map(|e| (e.path.as_path(), e)).collect();
    let total = files.len();
    let done = AtomicUsize::new(0);
    let step = (total / 100).max(25);
    progress(0, total);

    // (entry, state) – state: 0 = unchanged, 1 = new, 2 = changed
    let results: Vec<(CacheEntry, u8)> = files
        .par_iter()
        .filter_map(|path| {
            let meta = std::fs::metadata(path).ok()?;
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_nanos() as u64);
            let size = meta.len();
            let result = match old.get(path.as_path()) {
                Some(e) if e.modified == modified && e.size == size => ((*e).clone(), 0),
                known => {
                    let (track, readable) = build_track(0, path);
                    let state = if known.is_some() { 2 } else { 1 };
                    (CacheEntry { path: path.clone(), modified, size, readable, track }, state)
                }
            };
            let n = done.fetch_add(1, Ordering::Relaxed) + 1;
            if n.is_multiple_of(step) {
                progress(n, total);
            }
            Some(result)
        })
        .collect();
    progress(total, total);

    let added = results.iter().filter(|(_, s)| *s == 1).count();
    let updated = results.iter().filter(|(_, s)| *s == 2).count();
    let unreadable = results.iter().filter(|(e, s)| *s != 0 && !e.readable).count();
    let mut entries: Vec<CacheEntry> = results.into_iter().map(|(e, _)| e).collect();

    // Keep tracks from folders that are not reachable.
    let kept: Vec<CacheEntry> = previous
        .iter()
        .filter(|e| offline.iter().any(|f| e.path.starts_with(f)) && !seen.contains(&e.path))
        .cloned()
        .collect();
    entries.extend(kept);

    let present: HashSet<&Path> = entries.iter().map(|e| e.path.as_path()).collect();
    let removed = previous
        .iter()
        .filter(|e| folders.iter().any(|f| e.path.starts_with(f)) && !present.contains(e.path.as_path()))
        .count();

    ScanResult { entries, added, updated, removed, unreadable, offline }
}

// ---------------------------------------------------------------------------
// JSON files
// ---------------------------------------------------------------------------

fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Option<T> {
    let text = std::fs::read(path).ok()?;
    match serde_json::from_slice(&text) {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("[pegel] {} cannot be read ({e}) – it will be created again.", path.display());
            None
        }
    }
}

/// Write through a temporary file so that there is never half a file.
fn write_json<T: Serialize>(path: &Path, value: &T) {
    let tmp = path.with_extension("json.tmp");
    let result = serde_json::to_vec(value)
        .map_err(std::io::Error::other)
        .and_then(|data| {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&tmp, data)
        })
        .and_then(|_| std::fs::rename(&tmp, path));
    if let Err(e) = result {
        eprintln!("[pegel] {} could not be saved: {e}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Separate empty test folder.
    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pegel-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// "Music file" without real content – the tags are unreadable then and the title comes
    /// from the file name. That is enough for the library.
    fn touch(path: &Path, content: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    #[test]
    fn scan_reuses_unchanged_files() {
        let dir = temp_dir("scan");
        let music = dir.join("Musik");
        touch(&music.join("A - Eins.mp3"), "x");
        touch(&music.join("Rock/B - Zwei.flac"), "x");
        touch(&music.join("cover.jpg"), "x");

        let first = scan(std::slice::from_ref(&music), &[], |_, _| {});
        assert_eq!((first.added, first.updated, first.removed), (2, 0, 0));
        assert_eq!(first.unreadable, 2);

        // Change one file, delete one, add one.
        touch(&music.join("A - Eins.mp3"), "länger");
        std::fs::remove_file(music.join("Rock/B - Zwei.flac")).unwrap();
        touch(&music.join("C - Drei.ogg"), "x");
        let second = scan(std::slice::from_ref(&music), &first.entries, |_, _| {});
        assert_eq!((second.added, second.updated, second.removed), (1, 1, 1));
        assert_eq!(second.entries.len(), 2);

        // Nothing changed: nothing is read again.
        let third = scan(std::slice::from_ref(&music), &second.entries, |_, _| {});
        assert_eq!((third.added, third.updated, third.removed, third.unreadable), (0, 0, 0, 0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn offline_folder_keeps_its_tracks() {
        let dir = temp_dir("offline");
        let music = dir.join("Platte");
        touch(&music.join("A - Eins.mp3"), "x");
        let first = scan(std::slice::from_ref(&music), &[], |_, _| {});
        std::fs::remove_dir_all(&music).unwrap(); // "Drive unplugged"
        let second = scan(std::slice::from_ref(&music), &first.entries, |_, _| {});
        assert_eq!(second.offline, std::slice::from_ref(&music));
        assert_eq!(second.entries.len(), 1);
        assert_eq!(second.removed, 0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn saved_library_comes_back_with_history() {
        let dir = temp_dir("persist");
        let music = dir.join("Musik");
        touch(&music.join("A - Eins.mp3"), "x");
        touch(&music.join("B - Zwei.mp3"), "x");
        let data = dir.join("daten");

        let mut lib = Library::open(&data);
        assert!(lib.add_folder(music.clone()));
        assert!(!lib.add_folder(music.clone()));
        let result = scan(lib.folders(), lib.entries(), |_, _| {});
        lib.set_entries(result.entries);
        lib.save_cache();
        let second = lib.tracks()[1].clone();
        assert_eq!(second.title, "Zwei");
        assert_eq!(second.artist.as_deref(), Some("B"));
        lib.record_played(&second.path, 10);
        lib.record_played(&lib.tracks()[0].path.clone(), 20);
        lib.record_played(&second.path, 30);

        let again = Library::open(&data);
        assert_eq!(again.folders(), std::slice::from_ref(&music));
        assert_eq!(again.len(), 2);
        assert_eq!(again.recent_ids(), [1, 0]);
        assert_eq!(again.tracks_by_ids(&[1, 99])[0].path, second.path);

        let mut again = again;
        assert!(again.remove_folder(&music));
        assert!(again.is_empty());
        assert!(again.recent_ids().is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }
}
