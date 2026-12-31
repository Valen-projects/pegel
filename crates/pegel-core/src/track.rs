//! A track – as provided by every music source.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// A track with all the information shown by the user interface.
///
/// The file path stays in the core (`#[serde(skip)]`) – the user interface addresses tracks
/// only by their `id`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Track {
    /// Position in the list (0, 1, 2 …)
    pub id: u32,
    /// Location – only for the core
    #[serde(skip)]
    pub path: PathBuf,
    /// File name, e.g. "01 - Song.flac"
    pub file_name: String,
    /// Title (from the tags or from the file name)
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub track_number: Option<u32>,
    /// Disc number for albums with several discs
    pub disc_number: Option<u32>,
    pub genre: Option<String>,
    /// Release year
    pub year: Option<u32>,
    /// Length in seconds
    pub duration: Option<f64>,
    /// Format, e.g. "MP3", "FLAC"
    pub format: String,
    /// Bitrate in kbit/s
    pub bitrate_kbps: Option<u32>,
    /// Sample rate in Hz, e.g. 44100
    pub sample_rate: Option<u32>,
    /// 1 = mono, 2 = stereo …
    pub channels: Option<u8>,
}
