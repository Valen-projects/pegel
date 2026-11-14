//! Gleiche Lautstärke (ReplayGain).
//!
//! Viele Musikdateien tragen Angaben, wie viel lauter oder leiser sie gespielt
//! werden müssen, damit alle Titel etwa gleich laut klingen
//! (`REPLAYGAIN_TRACK_GAIN`, `REPLAYGAIN_ALBUM_GAIN` und die Spitzenwerte
//! `…_PEAK`; bei Opus `R128_TRACK_GAIN`/`R128_ALBUM_GAIN`). Solche Angaben
//! schreiben z. B. Ripping- und Tagging-Programme.
//!
//! - **Titel:** jeder Titel für sich gleich laut.
//! - **Album:** ein Album als Ganzes gleich laut – leise Stücke bleiben
//!   innerhalb des Albums leise.
//! - **Automatisch:** Album, außer bei Zufallswiedergabe (dann Titel).
//!
//! Der Spitzenwert verhindert Übersteuern: lauter als bis zur Spitze wird nie
//! gemacht. Titel ohne Angaben bleiben unverändert.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::Path;

use lofty::config::ParseOptions;
use lofty::prelude::*;
use lofty::probe::Probe;
use lofty::tag::{ItemKey, Tag};
use serde::{Deserialize, Serialize};

/// Wie die Lautstärke angeglichen wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplayGainMode {
    Off,
    Track,
    Album,
    #[default]
    Auto,
}

/// Angaben aus einer Datei (Verstärkung in dB, Spitze als Faktor, 1.0 = Vollaussteuerung).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Gains {
    pub track_gain: Option<f32>,
    pub track_peak: Option<f32>,
    pub album_gain: Option<f32>,
    pub album_peak: Option<f32>,
}

impl Gains {
    /// Gibt es überhaupt eine Angabe?
    pub fn is_empty(&self) -> bool {
        self.track_gain.is_none() && self.album_gain.is_none()
    }

    /// Faktor für die Lautstärke (1.0 = unverändert). `album` wählt die
    /// Album-Angabe (sonst die des Titels); fehlt die gewählte, gilt die andere.
    pub fn factor(&self, album: bool) -> f32 {
        let track = self.track_gain.map(|g| (g, self.track_peak));
        let albm = self.album_gain.map(|g| (g, self.album_peak));
        let pick = if album { albm.or(track) } else { track.or(albm) };
        let Some((gain, peak)) = pick else { return 1.0 };
        let mut factor = 10f32.powf(gain / 20.0);
        if let Some(peak) = peak.filter(|p| *p > 0.0) {
            factor = factor.min(1.0 / peak);
        }
        if factor.is_finite() && factor > 0.0 { factor } else { 1.0 }
    }
}

impl ReplayGainMode {
    /// Faktor für einen Titel. `shuffle`: Zufallswiedergabe ist an (für Automatisch).
    pub fn factor(self, gains: &Gains, shuffle: bool) -> f32 {
        match self {
            Self::Off => 1.0,
            Self::Track => gains.factor(false),
            Self::Album => gains.factor(true),
            Self::Auto => gains.factor(!shuffle),
        }
    }
}

/// Angaben aus einer Musikdatei lesen (leer, wenn es keine gibt).
pub fn read(path: &Path) -> Gains {
    let Ok(probe) = Probe::open(path) else { return Gains::default() };
    let Ok(tagged) = probe.options(ParseOptions::new().read_cover_art(false)).read() else {
        return Gains::default();
    };
    let mut gains = Gains::default();
    for tag in tagged.tags() {
        let found = from_tag(tag);
        gains.track_gain = gains.track_gain.or(found.track_gain);
        gains.track_peak = gains.track_peak.or(found.track_peak);
        gains.album_gain = gains.album_gain.or(found.album_gain);
        gains.album_peak = gains.album_peak.or(found.album_peak);
    }
    gains
}

fn from_tag(tag: &Tag) -> Gains {
    let text = |key: &ItemKey| tag.get_string(key).map(str::to_string);
    let unknown = |name: &str| {
        tag.items()
            .find(|i| matches!(i.key(), ItemKey::Unknown(k) if k.eq_ignore_ascii_case(name)))
            .and_then(|i| i.value().text().map(str::to_string))
    };
    let mut g = Gains {
        track_gain: text(&ItemKey::ReplayGainTrackGain).as_deref().and_then(parse_db),
        track_peak: text(&ItemKey::ReplayGainTrackPeak).as_deref().and_then(parse_peak),
        album_gain: text(&ItemKey::ReplayGainAlbumGain).as_deref().and_then(parse_db),
        album_peak: text(&ItemKey::ReplayGainAlbumPeak).as_deref().and_then(parse_peak),
    };
    // Opus: R128-Angaben (Q7.8-Zahl, bezogen auf −23 LUFS; ReplayGain rechnet mit −18 → +5 dB)
    if g.track_gain.is_none() {
        g.track_gain = unknown("R128_TRACK_GAIN").as_deref().and_then(parse_r128);
    }
    if g.album_gain.is_none() {
        g.album_gain = unknown("R128_ALBUM_GAIN").as_deref().and_then(parse_r128);
    }
    g
}

/// "-6.54 dB", "+1,2 dB", "-6.54" → dB
fn parse_db(text: &str) -> Option<f32> {
    let t = text.trim();
    let t = t.strip_suffix("dB").or_else(|| t.strip_suffix("db")).or_else(|| t.strip_suffix("DB")).unwrap_or(t);
    let v: f32 = t.trim().replace(',', ".").parse().ok()?;
    (v.is_finite() && v.abs() <= 60.0).then_some(v)
}

fn parse_peak(text: &str) -> Option<f32> {
    let v: f32 = text.trim().replace(',', ".").parse().ok()?;
    (v.is_finite() && v > 0.0 && v < 100.0).then_some(v)
}

fn parse_r128(text: &str) -> Option<f32> {
    let v: i32 = text.trim().parse().ok()?;
    let db = v as f32 / 256.0 + 5.0;
    (db.abs() <= 60.0).then_some(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_values() {
        assert_eq!(parse_db("-6.54 dB"), Some(-6.54));
        assert_eq!(parse_db("+1,5 dB"), Some(1.5));
        assert_eq!(parse_db(" -3 "), Some(-3.0));
        assert_eq!(parse_db("laut"), None);
        assert_eq!(parse_peak("0.988"), Some(0.988));
        assert_eq!(parse_peak("0"), None);
        assert_eq!(parse_r128("-512"), Some(3.0)); // −2 dB + 5 dB
    }

    #[test]
    fn factor_uses_mode_and_peak() {
        let g = Gains { track_gain: Some(-6.0), track_peak: Some(0.9), album_gain: Some(-3.0), album_peak: Some(0.95) };
        let t = ReplayGainMode::Track.factor(&g, false);
        assert!((t - 0.501).abs() < 0.01, "{t}");
        let a = ReplayGainMode::Album.factor(&g, false);
        assert!((a - 0.708).abs() < 0.01, "{a}");
        assert_eq!(ReplayGainMode::Auto.factor(&g, false), a);
        assert_eq!(ReplayGainMode::Auto.factor(&g, true), t);
        assert_eq!(ReplayGainMode::Off.factor(&g, false), 1.0);

        // Lauter machen nur bis zur Spitze
        let quiet = Gains { track_gain: Some(6.0), track_peak: Some(0.8), ..Default::default() };
        assert!((quiet.factor(false) - 1.25).abs() < 0.001);
        // Album fehlt → Titel
        assert!((quiet.factor(true) - 1.25).abs() < 0.001);
        assert_eq!(Gains::default().factor(true), 1.0);
    }
}
