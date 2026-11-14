//! Weiterspielen, wo man aufgehört hat.
//!
//! Während der Wiedergabe merkt sich Pegel den Titel (Dateipfad) und die
//! Stelle in `resume.json` im Datenordner – beim Pausieren und Titelwechsel
//! sofort, sonst alle paar Sekunden. Nach dem Start legt die Oberfläche
//! (nach dem Laden der Playlist) über `resume_last` diesen Titel pausiert an
//! der Stelle bereit. Play spielt dann dort weiter.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use pegel_core::{PlaybackState, PlayerEvent};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::state::AppState;

/// Wie oft während der Wiedergabe gespeichert wird.
const SAVE_EVERY: Duration = Duration::from_secs(5);
/// Kürzer als das lohnt sich das Fortsetzen nicht (dann eben von vorn).
const MIN_POSITION: f64 = 2.0;

#[derive(Serialize, Deserialize, Default, Clone, PartialEq)]
struct Point {
    path: Option<PathBuf>,
    position: f64,
}

pub struct Resume {
    file: PathBuf,
    /// Pegel wird beendet: nichts mehr ändern. Beim Herunterfahren schließt
    /// sich die Tonausgabe, der Titel scheint "zu Ende" und es ginge sonst mit
    /// dem nächsten Titel an Stelle 0 weiter – das darf nicht gespeichert werden.
    frozen: std::sync::atomic::AtomicBool,
    inner: Mutex<(Point, Option<Instant>, Point)>, // (aktuell, zuletzt gespeichert um, gespeicherter Stand)
}

pub type SharedResume = Arc<Resume>;

impl Resume {
    pub fn new(data_dir: &std::path::Path) -> SharedResume {
        Arc::new(Self {
            file: data_dir.join("resume.json"),
            frozen: std::sync::atomic::AtomicBool::new(false),
            inner: Mutex::new(Default::default()),
        })
    }

    /// Beim Beenden: aktuellen Stand sichern, danach nichts mehr ändern.
    pub fn freeze(&self) {
        if self.frozen.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Ok(mut g) = self.inner.lock() else { return };
        if g.0 != g.2 {
            g.2 = g.0.clone();
            let point = g.0.clone();
            drop(g);
            self.save(&point);
        }
    }

    pub fn on_player_event(&self, event: &PlayerEvent) {
        if self.frozen.load(std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let Ok(mut g) = self.inner.lock() else { return };
        let now = match event {
            PlayerEvent::TrackChanged { track, resumed, .. } => {
                g.0 = Point { path: Some(track.path.clone()), position: 0.0 };
                // Beim Fortsetzen steht die richtige Stelle schon in der Datei.
                if *resumed {
                    g.2 = g.0.clone();
                }
                !*resumed
            }
            PlayerEvent::Position { position, .. } if position.is_finite() => {
                g.0.position = position.max(0.0);
                g.1.is_none_or(|t| t.elapsed() >= SAVE_EVERY)
            }
            PlayerEvent::State { state, .. } => {
                if *state == PlaybackState::Stopped {
                    g.0.position = 0.0;
                }
                *state != PlaybackState::Playing
            }
            _ => false,
        };
        if now && g.0 != g.2 {
            g.1 = Some(Instant::now());
            g.2 = g.0.clone();
            let point = g.0.clone();
            drop(g);
            self.save(&point);
        }
    }

    fn save(&self, point: &Point) {
        let Ok(json) = serde_json::to_string(point) else { return };
        let tmp = self.file.with_extension("json.tmp");
        let result = std::fs::create_dir_all(self.file.parent().unwrap_or(std::path::Path::new(".")))
            .and_then(|_| std::fs::write(&tmp, json))
            .and_then(|_| std::fs::rename(&tmp, &self.file));
        if let Err(e) = result {
            eprintln!("[pegel] Stelle zum Fortsetzen nicht speicherbar: {e}");
        }
    }

    fn load(&self) -> Option<Point> {
        let text = std::fs::read_to_string(&self.file).ok()?;
        serde_json::from_str(&text).ok()
    }
}

/// Nach dem Laden der Playlist: zuletzt gespielten Titel pausiert bereitlegen.
/// Gibt zurück, ob etwas bereitgelegt wurde.
#[tauri::command]
pub fn resume_last(state: State<'_, AppState>, resume: State<'_, SharedResume>) -> bool {
    let Some(point) = resume.load() else { return false };
    let Some(path) = point.path else { return false };
    if !(point.position.is_finite() && point.position >= MIN_POSITION) {
        return false;
    }
    let index = state
        .playlist
        .lock()
        .ok()
        .and_then(|list| list.tracks().iter().position(|t| t.path == path));
    match index {
        Some(i) => {
            state.player.cue(i as u32, point.position);
            true
        }
        None => false,
    }
}
