//! Gemeinsamer Zustand der Desktop-App.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::sync::Mutex;

use pegel_core::{Player, Playlist};

pub struct AppState {
    /// Die Wiedergabe (eigener Audio-Thread im Rust-Kern).
    pub player: Player,
    /// Die Playlist – die Wiedergabe bekommt bei jeder Änderung eine Kopie.
    pub playlist: Mutex<Playlist>,
    /// Datenordner von Pegel (dort liegt die gesicherte Playlist).
    pub data_dir: PathBuf,
}

impl AppState {
    pub fn new(player: Player, data_dir: PathBuf) -> Self {
        Self { player, playlist: Mutex::new(Playlist::new()), data_dir }
    }
}
