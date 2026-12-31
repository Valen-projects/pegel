//! Jellyfin in der App: Anmeldung merken, Titelliste laden und
//! zwischenspeichern, streamen, herunterladen, Cover.
//!
//! Dateien im Datenordner:
//! - `jellyfin.json` – Verbindung (Server, Benutzer, Token – kein Passwort),
//!   Download-Ordner, welche Titel heruntergeladen sind
//! - `jellyfin-cache.json` – zuletzt geladene Titelliste (damit sie sofort da
//!   ist – auch ohne Verbindung zum Server)
//!
//! Meldungen an die Oberfläche kommen als Ereignis "jellyfin":
//! - `{ type: "loading", done, total }`        – Titelliste wird geladen
//! - `{ type: "loaded", version, total }`
//! - `{ type: "error", message }`
//! - `{ type: "download", done, total, title }` – Download läuft (Titel `done`+1 von `total`)
//! - `{ type: "downloaded", ok, failed, message }`
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pegel_core::jellyfin::{self, Extra, Session};
use pegel_core::{tr, Location, Track};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::playlist_cmds::PlaylistView;
use crate::state::AppState;

const CONFIG_FILE: &str = "jellyfin.json";
const CACHE_FILE: &str = "jellyfin-cache.json";
const CACHE_FORMAT: u32 = 1;
/// So lange gilt das Ergebnis der Erreichbarkeits-Prüfung.
const REACHABLE_OK: Duration = Duration::from_secs(20);
const REACHABLE_FAIL: Duration = Duration::from_secs(10);

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct Config {
    session: Option<Session>,
    device_id: String,
    download_dir: Option<PathBuf>,
    /// Jellyfin-Kennung → heruntergeladene Datei
    downloads: HashMap<String, PathBuf>,
}

#[derive(Serialize, Deserialize)]
struct CacheFile {
    format: u32,
    server: String,
    user_id: String,
    tracks: Vec<Track>,
    extras: Vec<Extra>,
}

#[derive(Default)]
struct Inner {
    config: Config,
    tracks: Vec<Track>,
    extras: Vec<Extra>,
    by_item: HashMap<String, usize>,
    version: u64,
}

pub struct Jellyfin {
    data_dir: PathBuf,
    inner: Mutex<Inner>,
    loading: AtomicBool,
    queue: Mutex<VecDeque<String>>,
    downloading: AtomicBool,
    /// Letzte Erreichbarkeits-Prüfung (Zeitpunkt, erreichbar?)
    reachable: Mutex<Option<(Instant, bool)>>,
}

pub type SharedJellyfin = Arc<Jellyfin>;

/// Für die Oberfläche.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JellyfinView {
    connected: bool,
    server: Option<String>,
    server_name: Option<String>,
    user_name: Option<String>,
    download_dir: String,
    version: u64,
    tracks: Vec<Track>,
    /// ids der heruntergeladenen Titel
    downloaded: Vec<u32>,
    loading: bool,
    downloading: bool,
    /// Unverschlüsselt (http://) zu einem Server außerhalb des Heimnetzes
    insecure: bool,
}

#[derive(Serialize, Clone)]
#[serde(tag = "type", rename_all = "camelCase")]
enum JellyfinEvent {
    Loading { done: usize, total: usize },
    Loaded { version: u64, total: usize },
    Error { message: String },
    Download { done: usize, total: usize, title: String },
    Downloaded { ok: usize, failed: usize, message: Option<String> },
}

fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // Enthält den Zugangsschlüssel – von Anfang an nur für den eigenen Benutzer lesbar
        // (nicht erst anlegen und danach die Rechte ändern).
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    std::io::Write::write_all(&mut file, text.as_bytes())?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(&tmp, path)
}

impl Inner {
    fn set_tracks(&mut self, items: Vec<(Track, Extra)>) {
        self.tracks.clear();
        self.extras.clear();
        self.by_item.clear();
        for (i, (mut t, e)) in items.into_iter().enumerate() {
            t.id = i as u32;
            // Der Pfad wird nicht mitgespeichert – aus der Kennung neu bilden.
            t.path = PathBuf::from(format!("{}{}", jellyfin::SCHEME, e.item_id));
            self.by_item.insert(e.item_id.clone(), i);
            self.tracks.push(t);
            self.extras.push(e);
        }
        self.version += 1;
    }

    fn is_downloaded(&self, item_id: &str) -> bool {
        self.config.downloads.get(item_id).is_some_and(|p| p.is_file())
    }
}

impl Jellyfin {
    pub fn open(data_dir: &Path, default_download_dir: Option<PathBuf>) -> SharedJellyfin {
        let mut config: Config = std::fs::read_to_string(data_dir.join(CONFIG_FILE))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default();
        if config.device_id.is_empty() {
            config.device_id = jellyfin::new_device_id();
        }
        if config.download_dir.is_none() {
            config.download_dir = default_download_dir;
        }
        let mut inner = Inner { config, version: 1, ..Default::default() };
        // Zwischengespeicherte Titelliste – nur, wenn sie zur Anmeldung passt.
        if let Some(session) = inner.config.session.clone() {
            let cache: Option<CacheFile> = std::fs::read_to_string(data_dir.join(CACHE_FILE)).ok().and_then(|t| serde_json::from_str(&t).ok());
            if let Some(c) = cache.filter(|c| c.format == CACHE_FORMAT && c.server == session.server && c.user_id == session.user_id) {
                inner.set_tracks(c.tracks.into_iter().zip(c.extras).collect());
            }
        }
        Arc::new(Self {
            data_dir: data_dir.to_path_buf(),
            inner: Mutex::new(inner),
            loading: AtomicBool::new(false),
            queue: Mutex::new(VecDeque::new()),
            downloading: AtomicBool::new(false),
            reachable: Mutex::new(None),
        })
    }

    fn save_config(&self, inner: &Inner) {
        if let Ok(text) = serde_json::to_string_pretty(&inner.config) {
            if let Err(e) = write_private(&self.data_dir.join(CONFIG_FILE), &text) {
                eprintln!("[pegel] Jellyfin-Einstellungen nicht speicherbar: {e}");
            }
        }
    }

    fn save_cache(&self, inner: &Inner) {
        let Some(s) = &inner.config.session else {
            let _ = std::fs::remove_file(self.data_dir.join(CACHE_FILE));
            return;
        };
        let cache = CacheFile { format: CACHE_FORMAT, server: s.server.clone(), user_id: s.user_id.clone(), tracks: inner.tracks.clone(), extras: inner.extras.clone() };
        if let Ok(text) = serde_json::to_string(&cache) {
            let _ = write_private(&self.data_dir.join(CACHE_FILE), &text);
        }
    }

    pub fn has_session(&self) -> bool {
        self.inner.lock().is_ok_and(|i| i.config.session.is_some())
    }

    fn view(&self) -> Result<JellyfinView, String> {
        let i = self.inner.lock().map_err(|e| e.to_string())?;
        let s = i.config.session.as_ref();
        let downloaded = i.extras.iter().enumerate().filter(|(_, e)| i.is_downloaded(&e.item_id)).map(|(n, _)| n as u32).collect();
        Ok(JellyfinView {
            connected: s.is_some(),
            server: s.map(|s| s.server.clone()),
            server_name: s.map(|s| s.server_name.clone()),
            user_name: s.map(|s| s.user_name.clone()),
            download_dir: i.config.download_dir.as_ref().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default(),
            version: i.version,
            tracks: i.tracks.clone(),
            downloaded,
            loading: self.loading.load(Ordering::Acquire),
            downloading: self.downloading.load(Ordering::Acquire),
            insecure: s.is_some_and(|s| jellyfin::insecure(&s.server)),
        })
    }

    /// Titel zu einem Pseudo-Pfad (für das Wiederherstellen der Playlist).
    pub fn track_for(&self, path: &Path) -> Option<Track> {
        let id = jellyfin::item_id(path)?;
        let i = self.inner.lock().ok()?;
        i.by_item.get(id).map(|&n| i.tracks[n].clone())
    }

    /// Wo ein Jellyfin-Titel herkommt: heruntergeladene Datei oder Stream.
    pub fn resolve(&self, track: &Track) -> Result<Location, String> {
        let id = jellyfin::item_id(&track.path).ok_or_else(|| tr!("Unbekannte Quelle."))?;
        let i = self.inner.lock().map_err(|e| e.to_string())?;
        if let Some(file) = i.config.downloads.get(id).filter(|p| p.is_file()) {
            return Ok(Location::File(file.clone()));
        }
        let s = i.config.session.clone().ok_or_else(|| tr!("Nicht mit Jellyfin verbunden – offline spielen nur heruntergeladene Titel."))?;
        let gain = i.by_item.get(id).and_then(|&n| i.extras[n].normalization_gain);
        drop(i);
        // Ohne Verbindung sofort melden (der Player springt dann zum nächsten
        // spielbaren, z. B. heruntergeladenen Titel) statt lange still zu "spielen".
        if !self.is_reachable(&s) {
            return Err(tr!("Jellyfin-Server nicht erreichbar – ohne Verbindung spielen nur heruntergeladene Titel."));
        }
        Ok(Location::Stream { url: jellyfin::stream_url(&s, id), gain })
    }

    fn is_reachable(&self, session: &Session) -> bool {
        if let Some((at, ok)) = self.reachable.lock().ok().and_then(|r| *r) {
            if at.elapsed() < if ok { REACHABLE_OK } else { REACHABLE_FAIL } {
                return ok;
            }
        }
        let ok = jellyfin::reachable(session);
        if let Ok(mut r) = self.reachable.lock() {
            *r = Some((Instant::now(), ok));
        }
        ok
    }

    /// Bild zum Titel (Datei im Cover-Zwischenspeicher).
    pub fn cover_file(&self, path: &Path) -> Option<PathBuf> {
        let id = jellyfin::item_id(path)?;
        let (session, image_item, local) = {
            let i = self.inner.lock().ok()?;
            let local = i.config.downloads.get(id).filter(|p| p.is_file()).cloned();
            let image = i.by_item.get(id).and_then(|&n| i.extras[n].image_item.clone());
            (i.config.session.clone(), image, local)
        };
        // Heruntergeladen: Cover aus der Datei bzw. deren Ordner
        if let Some(file) = local.as_deref().and_then(|f| crate::cover_cmds::cover_file(&self.data_dir, f)) {
            return Some(file);
        }
        let image_item = image_item?;
        let dir = self.data_dir.join("covers");
        let file = dir.join(format!("jf-{}.jpg", jellyfin::safe_name(&image_item)));
        if file.exists() {
            return Some(file);
        }
        let bytes = jellyfin::image(&session?, &image_item, 320).ok()?;
        let jpeg = pegel_core::cover::thumbnail(&bytes, 320)?;
        let _ = std::fs::create_dir_all(&dir);
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, jpeg).and_then(|_| std::fs::rename(&tmp, &file)).ok()?;
        Some(file)
    }
}

/// Titelliste im Hintergrund (neu) laden.
pub fn start_fetch(app: &AppHandle) {
    let jf = app.state::<SharedJellyfin>().inner().clone();
    if jf.loading.swap(true, Ordering::AcqRel) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let session = jf.inner.lock().ok().and_then(|i| i.config.session.clone());
        let result = match session {
            Some(s) => jellyfin::fetch_tracks(&s, |done, total| {
                let _ = app.emit("jellyfin", JellyfinEvent::Loading { done, total });
            })
            .map(|items| (s, items)),
            None => Err(jellyfin::Error(tr!("Nicht angemeldet."))),
        };
        let event = match result {
            Ok((s, items)) => {
                let Ok(mut i) = jf.inner.lock() else { return };
                // Inzwischen abgemeldet oder anders angemeldet? Dann verwerfen.
                if i.config.session.as_ref() != Some(&s) {
                    None
                } else {
                    i.set_tracks(items);
                    jf.save_cache(&i);
                    Some(JellyfinEvent::Loaded { version: i.version, total: i.tracks.len() })
                }
            }
            Err(e) => Some(JellyfinEvent::Error { message: format!("Jellyfin: {e}") }),
        };
        jf.loading.store(false, Ordering::Release);
        if let Some(ev) = event {
            let _ = app.emit("jellyfin", ev);
        }
    });
}

#[tauri::command]
pub fn jellyfin_get(jf: State<'_, SharedJellyfin>) -> Result<JellyfinView, String> {
    jf.view()
}

#[tauri::command]
pub async fn jellyfin_login(app: AppHandle, jf: State<'_, SharedJellyfin>, server: String, user: String, password: String) -> Result<JellyfinView, String> {
    let device_id = jf.inner.lock().map_err(|e| e.to_string())?.config.device_id.clone();
    let session = tauri::async_runtime::spawn_blocking(move || jellyfin::login(&server, &user, &password, &device_id))
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    {
        let mut i = jf.inner.lock().map_err(|e| e.to_string())?;
        let same = i.config.session.as_ref().is_some_and(|s| s.server == session.server && s.user_id == session.user_id);
        i.config.session = Some(session);
        if !same {
            i.set_tracks(Vec::new());
        }
        jf.save_config(&i);
    }
    start_fetch(&app);
    jf.view()
}

#[tauri::command]
pub fn jellyfin_logout(jf: State<'_, SharedJellyfin>) -> Result<JellyfinView, String> {
    let session = {
        let mut i = jf.inner.lock().map_err(|e| e.to_string())?;
        let s = i.config.session.take();
        i.set_tracks(Vec::new());
        jf.save_config(&i);
        jf.save_cache(&i);
        s
    };
    if let Some(s) = session {
        std::thread::spawn(move || jellyfin::logout(&s));
    }
    jf.view()
}

#[tauri::command]
pub fn jellyfin_refresh(app: AppHandle, jf: State<'_, SharedJellyfin>) -> Result<JellyfinView, String> {
    start_fetch(&app);
    jf.view()
}

#[tauri::command]
pub fn jellyfin_set_download_dir(jf: State<'_, SharedJellyfin>, path: String) -> Result<JellyfinView, String> {
    {
        let mut i = jf.inner.lock().map_err(|e| e.to_string())?;
        i.config.download_dir = Some(PathBuf::from(path));
        jf.save_config(&i);
    }
    jf.view()
}

fn item_ids(i: &Inner, version: u64, ids: &[u32]) -> Result<Vec<String>, String> {
    if i.version != version {
        return Err(tr!("Die Jellyfin-Liste wurde gerade neu geladen – bitte noch einmal versuchen."));
    }
    Ok(ids.iter().filter_map(|&n| i.extras.get(n as usize)).map(|e| e.item_id.clone()).collect())
}

/// Titel herunterladen (in die Warteschlange; läuft im Hintergrund nacheinander).
#[tauri::command]
pub fn jellyfin_download(app: AppHandle, jf: State<'_, SharedJellyfin>, version: u64, ids: Vec<u32>) -> Result<JellyfinView, String> {
    {
        let i = jf.inner.lock().map_err(|e| e.to_string())?;
        if i.config.download_dir.is_none() {
            return Err(tr!("Bitte zuerst einen Download-Ordner festlegen."));
        }
        let wanted = item_ids(&i, version, &ids)?;
        let mut q = jf.queue.lock().map_err(|e| e.to_string())?;
        let queued: HashSet<String> = q.iter().cloned().collect();
        for id in wanted {
            if !i.is_downloaded(&id) && !queued.contains(&id) {
                q.push_back(id);
            }
        }
    }
    start_downloads(&app);
    jf.view()
}

fn start_downloads(app: &AppHandle) {
    let jf = app.state::<SharedJellyfin>().inner().clone();
    if jf.downloading.swap(true, Ordering::AcqRel) {
        return; // läuft schon – nimmt die neuen Titel mit
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let (mut ok, mut failed, mut done) = (0, 0, 0);
        let mut last_error = None;
        while let Some(id) = jf.queue.lock().ok().and_then(|mut q| q.pop_front()) {
            let remaining = jf.queue.lock().map(|q| q.len()).unwrap_or(0);
            let job = jf.inner.lock().ok().and_then(|i| {
                let n = *i.by_item.get(&id)?;
                Some((i.config.session.clone()?, i.tracks[n].clone(), i.extras[n].clone(), i.config.download_dir.clone()?))
            });
            let Some((session, track, extra, dir)) = job else {
                failed += 1;
                continue;
            };
            let _ = app.emit("jellyfin", JellyfinEvent::Download { done, total: done + remaining + 1, title: track.title.clone() });
            // Nie eine vorhandene Datei überschreiben (z. B. eigene Musik im selben Ordner)
            let target = jellyfin::free_target(&jellyfin::download_target(&dir, &track, &extra));
            match jellyfin::download(&session, &id, &target, |_, _| {}) {
                Ok(()) => {
                    ok += 1;
                    if let Ok(mut i) = jf.inner.lock() {
                        i.config.downloads.insert(id, target);
                        jf.save_config(&i);
                    }
                }
                Err(e) => {
                    failed += 1;
                    last_error = Some(tr!("„{title}“: {e}", title = track.title, e = e));
                }
            }
            done += 1;
        }
        jf.downloading.store(false, Ordering::Release);
        let _ = app.emit("jellyfin", JellyfinEvent::Downloaded { ok, failed, message: last_error });
        // Kam während der letzten Meldung noch etwas dazu?
        if jf.queue.lock().is_ok_and(|q| !q.is_empty()) {
            start_downloads(&app);
        }
    });
}

/// Heruntergeladene Dateien wieder löschen (leere Ordner verschwinden mit).
#[tauri::command]
pub fn jellyfin_delete_downloads(jf: State<'_, SharedJellyfin>, version: u64, ids: Vec<u32>) -> Result<JellyfinView, String> {
    {
        let mut i = jf.inner.lock().map_err(|e| e.to_string())?;
        let wanted = item_ids(&i, version, &ids)?;
        let root = i.config.download_dir.clone();
        for id in wanted {
            if let Some(file) = i.config.downloads.remove(&id) {
                // Nur Dateien im Download-Ordner anfassen
                if root.as_ref().is_some_and(|r| file.starts_with(r)) {
                    let _ = std::fs::remove_file(&file);
                    let mut dir = file.parent().map(Path::to_path_buf);
                    while let Some(d) = dir {
                        if root.as_ref().is_some_and(|r| d == *r) || std::fs::remove_dir(&d).is_err() {
                            break;
                        }
                        dir = d.parent().map(Path::to_path_buf);
                    }
                }
            }
        }
        jf.save_config(&i);
    }
    jf.view()
}

/// Jellyfin-Titel in die Playlist.
#[tauri::command]
pub fn playlist_add_jellyfin(
    state: State<'_, AppState>,
    jf: State<'_, SharedJellyfin>,
    version: u64,
    ids: Vec<u32>,
    replace: bool,
    at: Option<usize>,
) -> Result<PlaylistView, String> {
    let tracks: Vec<Track> = {
        let i = jf.inner.lock().map_err(|e| e.to_string())?;
        if i.version != version {
            return Err(tr!("Die Jellyfin-Liste wurde gerade neu geladen – bitte noch einmal versuchen."));
        }
        ids.iter().filter_map(|&n| i.tracks.get(n as usize).cloned()).collect()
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

/// Cover eines Jellyfin-Titels für die Bibliothek (data:-Adresse).
#[tauri::command]
pub async fn jellyfin_cover(jf: State<'_, SharedJellyfin>, version: u64, id: u32) -> Result<Option<String>, String> {
    let path = {
        let i = jf.inner.lock().map_err(|e| e.to_string())?;
        if i.version != version {
            return Ok(None);
        }
        i.tracks.get(id as usize).map(|t| t.path.clone())
    };
    let Some(path) = path else { return Ok(None) };
    let jf = jf.inner().clone();
    tauri::async_runtime::spawn_blocking(move || jf.cover_file(&path).and_then(|f| crate::cover_cmds::data_url(&f)))
        .await
        .map_err(|e| e.to_string())
}
