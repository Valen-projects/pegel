//! Gemeinsamer Zustand der Desktop-App (z. B. die aktuell geladenen Titel).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Mutex;

use pegel_core::Track;

#[derive(Default)]
pub struct AppState {
    /// Die aktuell geladenen Titel (mit Dateipfaden – für die Wiedergabe).
    tracks: Mutex<Vec<Track>>,
}

impl AppState {
    pub fn set_tracks(&self, tracks: Vec<Track>) {
        *self.tracks.lock().unwrap_or_else(|e| e.into_inner()) = tracks;
    }

    /// Einen Titel über seine id holen (ab Schritt 3 für die Wiedergabe).
    #[allow(dead_code)]
    pub fn track(&self, id: u32) -> Option<Track> {
        self.tracks
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(id as usize)
            .cloned()
    }
}
