//! Gemeinsamer Zustand der Desktop-App.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::Player;

pub struct AppState {
    /// Die Wiedergabe (eigener Audio-Thread im Rust-Kern).
    pub player: Player,
}

impl AppState {
    pub fn new(player: Player) -> Self {
        Self { player }
    }
}
