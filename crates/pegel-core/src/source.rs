//! Interface "music source".
//!
//! Every source – local folder, later Jellyfin, Navidrome … – provides a list of tracks. This
//! way the user interface and the playback do not need to know where the music comes from.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;
use std::path::PathBuf;

use serde::Serialize;

use crate::track::Track;

/// A music source.
pub trait MusicSource: Send + Sync {
    /// Short name, e.g. "local"
    fn id(&self) -> &'static str;
    /// Display name, e.g. "Local folder"
    fn name(&self) -> &'static str;
    /// Reads all tracks of the source.
    fn load(&self) -> Result<SourceReport, SourceError>;
}

/// Result of reading a source.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceReport {
    /// Which source (e.g. "local")
    pub source: &'static str,
    /// Where (e.g. the folder path)
    pub location: String,
    /// The tracks found
    pub tracks: Vec<Track>,
    /// Number of files whose track information was not readable (they are still in the list,
    /// with names taken from the file name)
    pub unreadable: usize,
}

/// Errors when reading a source.
#[derive(Debug, Clone, PartialEq)]
pub enum SourceError {
    /// The folder does not exist (any more)
    NotFound(PathBuf),
    /// The path is not a folder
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
