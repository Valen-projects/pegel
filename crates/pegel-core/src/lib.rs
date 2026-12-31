//! # pegel-core – the heart of Pegel
//!
//! This part contains everything that deals with music, but nothing that deals with the user
//! interface. This way the same code can later run in the desktop app **and** in the Android
//! app.
//!
//! Modules:
//! - [`track`]  – the data model "track"
//! - [`source`] – interface "music source" (local folder, later Jellyfin, Navidrome)
//! - [`local`]  – source: local folder
//! - [`tags`]   – read title, artist, kbps, kHz, mono/stereo
//! - [`player`] – playback in its own audio thread
//! - [`spectrum`] – frequency analysis for the visualisation
//! - [`order`]  – play order: shuffle and repeat
//! - [`eq`]     – equalizer (10 bands + preamp)
//! - [`playlist`] – edit the playlist, save/load M3U
//! - [`library`] – library: music folders, cache, history
//! - [`wsz`]    – read classic skins (.wsz)
//! - [`i18n`]   – language of the messages
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

pub mod cover;
pub mod eq;
pub mod ffmpeg;
pub mod i18n;
pub mod jellyfin;
pub mod library;
pub mod local;
pub mod order;
pub mod playlist;
pub mod player;
pub mod replaygain;
pub mod resample;
pub mod source;
pub mod spectrum;
pub mod tags;
pub mod track;
pub mod wsz;

pub use eq::EqSettings;
pub use library::{Library, ScanResult};
pub use local::{load_paths, LocalFolder, PathsReport};
pub use playlist::{Playlist, SortKey};
pub use order::RepeatMode;
pub use player::{Location, PlaybackState, Player, PlayerEvent, Resolver};
pub use replaygain::ReplayGainMode;
pub use source::{MusicSource, SourceError, SourceReport};
pub use track::Track;

use serde::Serialize;

/// Name of the app. Must match the name in `ui/js/config.js`.
pub const APP_NAME: &str = "Pegel";

/// Version of the core (comes automatically from Cargo.toml).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Basic information about the core – the user interface uses it to show that the connection to
/// Rust works.
#[derive(Debug, Clone, Serialize)]
pub struct CoreInfo {
    pub name: &'static str,
    pub version: &'static str,
}

pub fn core_info() -> CoreInfo {
    CoreInfo {
        name: APP_NAME,
        version: VERSION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_info_has_name_and_version() {
        let info = core_info();
        assert_eq!(info.name, "Pegel");
        assert!(!info.version.is_empty());
    }
}
