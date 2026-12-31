//! Gemeinsamer Zustand der Desktop-App.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use pegel_core::{Library, Player, Playlist};

pub struct AppState {
    /// Die Wiedergabe (eigener Audio-Thread im Rust-Kern).
    pub player: Player,
    /// Die Playlist – die Wiedergabe bekommt bei jeder Änderung eine Kopie.
    pub playlist: Mutex<Playlist>,
    /// Die Bibliothek (Musikordner, gelesene Titel, Verlauf).
    /// Reihenfolge beim Sperren: erst `library`, dann `playlist` – nie umgekehrt.
    pub library: Mutex<Library>,
    /// Läuft gerade ein Einlesen der Bibliothek?
    pub scanning: AtomicBool,
    /// Während des Einlesens geänderte Ordner → danach gleich noch einmal.
    pub rescan: AtomicBool,
    /// Playlist vom letzten Mal schon wiederhergestellt? (Nur einmal je Programmstart.)
    pub restored: AtomicBool,
    /// Datenordner von Pegel (dort liegen Playlist und Bibliothek).
    pub data_dir: PathBuf,
}

impl AppState {
    pub fn new(player: Player, data_dir: PathBuf) -> Self {
        Self {
            player,
            playlist: Mutex::new(Playlist::new()),
            library: Mutex::new(Library::open(&data_dir)),
            scanning: AtomicBool::new(false),
            rescan: AtomicBool::new(false),
            restored: AtomicBool::new(false),
            data_dir,
        }
    }
}
