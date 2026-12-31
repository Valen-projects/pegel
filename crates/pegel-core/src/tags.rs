//! Reading track information from music files (with the library "lofty").
//!
//! Reads title, artist, album, track and disc number, genre, year as well as length, bitrate,
//! sample rate and channels. If the tags are missing, they are guessed from the file name.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::borrow::Cow;
use std::path::Path;

use lofty::config::ParseOptions;
use lofty::prelude::*;
use lofty::probe::Probe;

/// What could be read from a file.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct TrackInfo {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub genre: Option<String>,
    pub year: Option<u32>,
    pub duration: Option<f64>,
    pub bitrate_kbps: Option<u32>,
    pub sample_rate: Option<u32>,
    pub channels: Option<u8>,
}

/// Reads tags and technical data. Cover images are skipped (faster).
pub fn read_info(path: &Path) -> lofty::error::Result<TrackInfo> {
    let tagged = Probe::open(path)?
        .options(ParseOptions::new().read_cover_art(false))
        .read()?;

    let props = tagged.properties();
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    let clean = |value: Option<Cow<'_, str>>| {
        value
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };

    let duration = props.duration();

    Ok(TrackInfo {
        title: tag.and_then(|t| clean(t.title())),
        artist: tag.and_then(|t| clean(t.artist())),
        album: tag.and_then(|t| clean(t.album())),
        track_number: tag.and_then(|t| t.track()),
        disc_number: tag.and_then(|t| t.disk()),
        genre: tag.and_then(|t| clean(t.genre())),
        year: tag.and_then(|t| t.year()).filter(|y| *y > 0),
        duration: (!duration.is_zero()).then_some(duration.as_secs_f64()),
        bitrate_kbps: props
            .audio_bitrate()
            .or(props.overall_bitrate())
            .filter(|b| *b > 0),
        sample_rate: props.sample_rate().filter(|r| *r > 0),
        channels: props.channels().filter(|c| *c > 0),
    })
}

/// Guesses artist and title from a file name (without extension).
///
/// - "Artist - Title"       → (Artist, Title)
/// - "01 - Artist - Title"  → (Artist, Title)
/// - "03. Title"            → (–, Title)
pub fn guess_from_file_name(stem: &str) -> (Option<String>, String) {
    let trimmed = stem.trim();
    let rest = strip_leading_number(trimmed);

    if let Some((artist, title)) = rest.split_once(" - ") {
        let (artist, title) = (artist.trim(), title.trim());
        if !artist.is_empty() && !title.is_empty() {
            return (Some(artist.to_string()), title.to_string());
        }
    }

    let title = if rest.trim().is_empty() { trimmed } else { rest.trim() };
    (None, title.to_string())
}

/// Removes a leading track number such as "01 ", "03. ", "1 - ", "07_". Careful: "99
/// Luftballons" stays unchanged – a number only counts as a track number if it is followed by a
/// separator or starts with 0.
fn strip_leading_number(s: &str) -> &str {
    let digits = s.chars().take_while(|c| c.is_ascii_digit()).count();
    if digits == 0 || digits > 3 {
        return s;
    }
    let after_digits = &s[digits..]; // Digits are ASCII → 1 byte per character
    let has_separator = after_digits.starts_with(['.', '-', '_']) || after_digits.starts_with(" - ");
    let zero_padded = s.starts_with('0') && after_digits.starts_with(' ');
    if !(has_separator || zero_padded) {
        return s;
    }
    let rest = after_digits.trim_start_matches([' ', '.', '-', '_']);
    if rest.is_empty() { s } else { rest }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn artist_and_title() {
        assert_eq!(
            guess_from_file_name("Die Band - Mein Lied"),
            (Some("Die Band".into()), "Mein Lied".into())
        );
    }

    #[test]
    fn track_number_artist_title() {
        assert_eq!(
            guess_from_file_name("01 - Die Band - Mein Lied"),
            (Some("Die Band".into()), "Mein Lied".into())
        );
    }

    #[test]
    fn number_and_title_only() {
        assert_eq!(guess_from_file_name("03. Mein Lied"), (None, "Mein Lied".into()));
        assert_eq!(guess_from_file_name("07_Intro"), (None, "Intro".into()));
    }

    #[test]
    fn plain_title_and_number_like_names() {
        assert_eq!(guess_from_file_name("Intro"), (None, "Intro".into()));
        assert_eq!(guess_from_file_name("1999"), (None, "1999".into()));
        assert_eq!(guess_from_file_name("99 Luftballons"), (None, "99 Luftballons".into()));
        assert_eq!(guess_from_file_name("01 Mein Lied"), (None, "Mein Lied".into()));
        assert_eq!(guess_from_file_name("1 - Mein Lied"), (None, "Mein Lied".into()));
    }
}
