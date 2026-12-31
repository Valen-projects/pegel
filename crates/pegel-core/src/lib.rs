//! # pegel-core – das Herz von Pegel
//!
//! Dieser Teil enthält alles, was mit Musik zu tun hat, aber nichts mit der
//! Oberfläche. So kann derselbe Code später in der Desktop-App **und** in der
//! Android-App laufen.
//!
//! Bausteine:
//! - [`track`]  – das Datenmodell "Titel"
//! - [`source`] – Schnittstelle "Musikquelle" (lokaler Ordner, später Jellyfin, Navidrome)
//! - [`local`]  – Quelle: lokaler Ordner
//! - [`tags`]   – Titel, Interpret, kbps, kHz, Mono/Stereo auslesen
//! - [`player`] – Wiedergabe in einem eigenen Audio-Thread
//! - [`spectrum`] – Frequenz-Analyse für die Visualisierung
//! - [`order`]  – Abspiel-Reihenfolge: Zufall und Wiederholen
//! - [`eq`]     – Equalizer (10 Bänder + Vorverstärkung)
//! - [`playlist`] – Playlist bearbeiten, M3U speichern/laden
//! - [`library`] – Bibliothek: Musikordner, Zwischenspeicher, Verlauf
//! - [`wsz`]    – klassische Skins (.wsz) lesen
//! - [`i18n`]   – Sprache der Meldungen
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

/// Name der App. Muss zum Namen in `ui/js/config.js` passen.
pub const APP_NAME: &str = "Pegel";

/// Version des Kerns (kommt automatisch aus Cargo.toml).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Grundinformationen über den Kern – die Oberfläche zeigt damit an,
/// dass die Verbindung zu Rust steht.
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
