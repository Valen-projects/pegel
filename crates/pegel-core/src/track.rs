//! Ein Titel ("Track") – so, wie ihn jede Musikquelle liefert.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Ein Musiktitel mit allen Infos, die die Oberfläche anzeigt.
///
/// Der Dateipfad bleibt im Kern (`#[serde(skip)]`) – die Oberfläche spricht
/// Titel nur über ihre `id` an.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Track {
    /// Position in der Liste (0, 1, 2 …)
    pub id: u32,
    /// Speicherort – nur für den Kern
    #[serde(skip)]
    pub path: PathBuf,
    /// Dateiname, z. B. "01 - Lied.flac"
    pub file_name: String,
    /// Titel (aus den Tags oder aus dem Dateinamen)
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub track_number: Option<u32>,
    /// CD-Nummer bei Alben mit mehreren CDs
    pub disc_number: Option<u32>,
    pub genre: Option<String>,
    /// Erscheinungsjahr
    pub year: Option<u32>,
    /// Länge in Sekunden
    pub duration: Option<f64>,
    /// Format, z. B. "MP3", "FLAC"
    pub format: String,
    /// Bitrate in kbit/s
    pub bitrate_kbps: Option<u32>,
    /// Abtastrate in Hz, z. B. 44100
    pub sample_rate: Option<u32>,
    /// 1 = Mono, 2 = Stereo …
    pub channels: Option<u8>,
}
