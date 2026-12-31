//! Shared state of the desktop app.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use pegel_core::{Library, Player, Playlist};

pub struct AppState {
    /// The playback (its own audio thread in the Rust core).
    pub player: Player,
    /// The playlist – the playback gets a copy after every change.
    pub playlist: Mutex<Playlist>,
    /// The library (music folders, tracks read, history). Locking order: first `library`, then
    /// `playlist` – never the other way round.
    pub library: Mutex<Library>,
    /// Is a library scan running?
    pub scanning: AtomicBool,
    /// Folders changed during the scan → repeat it right afterwards.
    pub rescan: AtomicBool,
    /// Has the playlist from last time already been restored? (Only once per program start.)
    pub restored: AtomicBool,
    /// Pegel's data folder (contains playlist and library).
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
