//! Schnittstelle "Musikquelle".
//!
//! Jede Quelle – lokaler Ordner, später Jellyfin, Navidrome … – liefert eine
//! Liste von Titeln. Die Oberfläche und die Wiedergabe müssen dadurch nicht
//! wissen, woher die Musik kommt.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;
use std::path::PathBuf;

use serde::Serialize;

use crate::track::Track;

/// Eine Musikquelle.
pub trait MusicSource: Send + Sync {
    /// Kurzname, z. B. "local"
    fn id(&self) -> &'static str;
    /// Anzeigename, z. B. "Lokaler Ordner"
    fn name(&self) -> &'static str;
    /// Liest alle Titel der Quelle.
    fn load(&self) -> Result<SourceReport, SourceError>;
}

/// Ergebnis des Einlesens einer Quelle.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceReport {
    /// Welche Quelle (z. B. "local")
    pub source: &'static str,
    /// Wo (z. B. der Ordnerpfad)
    pub location: String,
    /// Die gefundenen Titel
    pub tracks: Vec<Track>,
    /// Anzahl Dateien, deren Titel-Infos nicht lesbar waren
    /// (sie stehen trotzdem in der Liste, mit Namen aus dem Dateinamen)
    pub unreadable: usize,
}

/// Fehler beim Einlesen einer Quelle.
#[derive(Debug, Clone, PartialEq)]
pub enum SourceError {
    /// Ordner gibt es nicht (mehr)
    NotFound(PathBuf),
    /// Pfad ist kein Ordner
    NotADirectory(PathBuf),
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SourceError::NotFound(p) => f.write_str(&crate::tr!("Ordner nicht gefunden: {path}", path = p.display())),
            SourceError::NotADirectory(p) => f.write_str(&crate::tr!("Kein Ordner: {path}", path = p.display())),
        }
    }
}

impl std::error::Error for SourceError {}
