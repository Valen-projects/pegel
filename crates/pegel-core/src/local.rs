//! Music source "local folder".
//!
//! Searches a folder and its subfolders for music files and reads their track information – on
//! all processor cores at once.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use rayon::prelude::*;
use walkdir::{DirEntry, WalkDir};

use crate::source::{MusicSource, SourceError, SourceReport};
use crate::tags;
use crate::track::Track;

/// File extensions recognised as music (lower case). Playable extensions: built in (Symphonia)
/// and through FFmpeg (see [`crate::ffmpeg`]).
pub const SUPPORTED_EXTENSIONS: &[&str] = &["mp3", "flac", "ogg", "oga", "m4a", "wav", "aif", "aiff", "opus", "wma"];

/// A local music folder.
pub struct LocalFolder {
    root: PathBuf,
}

impl LocalFolder {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// All music files in the folder, sorted by path (case-insensitive).
    pub fn find_files(&self) -> Result<Vec<PathBuf>, SourceError> {
        if !self.root.exists() {
            return Err(SourceError::NotFound(self.root.clone()));
        }
        if !self.root.is_dir() {
            return Err(SourceError::NotADirectory(self.root.clone()));
        }

        let mut files: Vec<PathBuf> = WalkDir::new(&self.root)
            .follow_links(true)
            .into_iter()
            .filter_entry(|e| e.depth() == 0 || !is_hidden(e))
            .filter_map(Result::ok) // skip unreadable folders
            .filter(|e| e.file_type().is_file() && is_supported(e.path()))
            .map(DirEntry::into_path)
            .collect();

        files.sort_by_cached_key(|p| p.to_string_lossy().to_lowercase());
        Ok(files)
    }
}

impl MusicSource for LocalFolder {
    fn id(&self) -> &'static str {
        "local"
    }

    fn name(&self) -> &'static str {
        "Lokaler Ordner"
    }

    fn load(&self) -> Result<SourceReport, SourceError> {
        let files = self.find_files()?;

        let results: Vec<(Track, bool)> = files
            .par_iter()
            .enumerate()
            .map(|(i, path)| build_track(i as u32, path))
            .collect();

        let unreadable = results.iter().filter(|(_, ok)| !ok).count();
        let tracks = results.into_iter().map(|(t, _)| t).collect();

        Ok(SourceReport {
            source: self.id(),
            location: self.root.display().to_string(),
            tracks,
            unreadable,
        })
    }
}

/// Result of [`load_paths`].
#[derive(Debug, Default)]
pub struct PathsReport {
    pub tracks: Vec<Track>,
    /// Files without readable track information (still included in `tracks`).
    pub unreadable: usize,
    /// Paths that do not exist (any more).
    pub missing: usize,
}

/// Reads arbitrary paths: music files directly, folders including subfolders. Other files are
/// skipped silently. The order is kept (folder contents sorted by path).
pub fn load_paths(paths: &[PathBuf]) -> PathsReport {
    let mut files = Vec::new();
    let mut missing = 0;
    for path in paths {
        if path.is_dir() {
            if let Ok(found) = LocalFolder::new(path.clone()).find_files() {
                files.extend(found);
            }
        } else if path.is_file() {
            if is_supported(path) {
                files.push(path.clone());
            }
        } else {
            missing += 1;
        }
    }
    let results: Vec<(Track, bool)> = files.par_iter().map(|p| build_track(0, p)).collect();
    let unreadable = results.iter().filter(|(_, ok)| !ok).count();
    PathsReport { tracks: results.into_iter().map(|(t, _)| t).collect(), unreadable, missing }
}

/// Builds a track from a file. The second value tells whether the tags were readable.
pub(crate) fn build_track(id: u32, path: &Path) -> (Track, bool) {
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| file_name.clone());

    let (info, ok) = match tags::read_info(path) {
        Ok(info) => (info, true),
        // Formats that lofty does not know (WMA): information through FFmpeg
        Err(_) if crate::ffmpeg::handles(path) => match crate::ffmpeg::read_info(path) {
            Ok(info) => (info, true),
            Err(_) => (tags::TrackInfo::default(), false),
        },
        Err(_) => (tags::TrackInfo::default(), false),
    };

    // Fill in missing tags from the file name.
    let (guessed_artist, guessed_title) = tags::guess_from_file_name(&stem);
    let title = info.title.clone().unwrap_or(guessed_title);
    let artist = info.artist.clone().or(if info.title.is_none() { guessed_artist } else { None });

    let track = Track {
        id,
        path: path.to_path_buf(),
        file_name,
        title,
        artist,
        album: info.album,
        track_number: info.track_number,
        disc_number: info.disc_number,
        genre: info.genre,
        year: info.year,
        duration: info.duration,
        format: format_name(path),
        bitrate_kbps: info.bitrate_kbps,
        sample_rate: info.sample_rate,
        channels: info.channels,
    };
    (track, ok)
}

fn extension(path: &Path) -> Option<String> {
    path.extension().map(|e| e.to_string_lossy().to_lowercase())
}

pub fn is_supported(path: &Path) -> bool {
    extension(path).is_some_and(|e| SUPPORTED_EXTENSIONS.contains(&e.as_str()))
}

/// Skip hidden folders/files (".git", ".Trash" …).
fn is_hidden(entry: &DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.')
}

fn format_name(path: &Path) -> String {
    match extension(path).as_deref() {
        Some("oga") => "OGG".into(),
        Some("aif") => "AIFF".into(),
        Some("opus") => "Opus".into(),
        Some(e) => e.to_uppercase(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_folder_is_reported() {
        let err = LocalFolder::new("/gibt/es/sicher/nicht").load().unwrap_err();
        assert!(matches!(err, SourceError::NotFound(_)));
    }

    #[test]
    fn supported_extensions_ignore_case() {
        assert!(is_supported(Path::new("a/b/Lied.FLAC")));
        assert!(is_supported(Path::new("Lied.m4a")));
        assert!(is_supported(Path::new("Lied.Opus")));
        assert!(is_supported(Path::new("Lied.wma")));
        assert!(is_supported(Path::new("Lied.aiff")));
        assert!(!is_supported(Path::new("cover.jpg")));
        assert!(!is_supported(Path::new("ohne_endung")));
    }

    #[test]
    fn format_names() {
        assert_eq!(format_name(Path::new("x.mp3")), "MP3");
        assert_eq!(format_name(Path::new("x.oga")), "OGG");
        assert_eq!(format_name(Path::new("x.aif")), "AIFF");
        assert_eq!(format_name(Path::new("x.wma")), "WMA");
    }
}
