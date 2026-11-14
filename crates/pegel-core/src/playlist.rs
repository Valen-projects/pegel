//! Die Playlist: Titel hinzufügen, entfernen, verschieben, sortieren –
//! und als M3U-Datei speichern bzw. laden.
//!
//! Jeder Titel bekommt eine eindeutige Nummer (`id`), die sich beim
//! Umsortieren nicht ändert. So weiß die Wiedergabe immer, welcher Titel
//! gerade läuft, auch wenn sich seine Position verschiebt.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::track::Track;

/// Wonach sortiert wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SortKey {
    /// Interpret, dann Album, dann Titelnummer
    Artist,
    Title,
    /// Album, dann Titelnummer
    Album,
    /// Dateipfad (also Ordner für Ordner)
    Path,
}

#[derive(Default)]
pub struct Playlist {
    tracks: Vec<Track>,
    next_id: u32,
}

impl Playlist {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    fn assign_ids(&mut self, tracks: &mut [Track]) {
        for t in tracks {
            t.id = self.next_id;
            self.next_id = self.next_id.wrapping_add(1);
        }
    }

    /// Ganze Liste ersetzen.
    pub fn replace(&mut self, mut tracks: Vec<Track>) {
        self.assign_ids(&mut tracks);
        self.tracks = tracks;
    }

    /// Titel einfügen – an Position `at` oder (None) am Ende.
    /// Liefert die Position des ersten eingefügten Titels.
    pub fn insert(&mut self, mut tracks: Vec<Track>, at: Option<usize>) -> usize {
        self.assign_ids(&mut tracks);
        let at = at.unwrap_or(self.tracks.len()).min(self.tracks.len());
        self.tracks.splice(at..at, tracks);
        at
    }

    /// Titel mit diesen ids entfernen. Liefert die Anzahl.
    pub fn remove(&mut self, ids: &[u32]) -> usize {
        let before = self.tracks.len();
        self.tracks.retain(|t| !ids.contains(&t.id));
        before - self.tracks.len()
    }

    /// Titel entfernen, auf die `pred` zutrifft.
    pub fn remove_where(&mut self, pred: impl Fn(&Track) -> bool) -> usize {
        let before = self.tracks.len();
        self.tracks.retain(|t| !pred(t));
        before - self.tracks.len()
    }

    pub fn clear(&mut self) {
        self.tracks.clear();
    }

    /// Titel (in ihrer bisherigen Reihenfolge) vor den Titel `before` schieben;
    /// `None` = ans Ende.
    pub fn move_ids(&mut self, ids: &[u32], before: Option<u32>) {
        if ids.is_empty() {
            return;
        }
        let (moving, mut rest): (Vec<Track>, Vec<Track>) =
            std::mem::take(&mut self.tracks).into_iter().partition(|t| ids.contains(&t.id));
        let at = before
            .and_then(|b| rest.iter().position(|t| t.id == b))
            .unwrap_or(rest.len());
        rest.splice(at..at, moving);
        self.tracks = rest;
    }

    pub fn sort(&mut self, key: SortKey) {
        let lower = |s: &Option<String>| s.as_deref().unwrap_or("").to_lowercase();
        match key {
            SortKey::Artist => self.tracks.sort_by_cached_key(|t| {
                (lower(&t.artist), lower(&t.album), t.track_number.unwrap_or(u32::MAX), t.title.to_lowercase())
            }),
            SortKey::Title => self.tracks.sort_by_cached_key(|t| t.title.to_lowercase()),
            SortKey::Album => self.tracks.sort_by_cached_key(|t| {
                (lower(&t.album), t.track_number.unwrap_or(u32::MAX), t.title.to_lowercase())
            }),
            SortKey::Path => self.tracks.sort_by_cached_key(|t| t.path.to_string_lossy().to_lowercase()),
        }
    }

    pub fn reverse(&mut self) {
        self.tracks.reverse();
    }
}

// ---------------------------------------------------------------------------
// M3U
// ---------------------------------------------------------------------------

/// Playlist als M3U-Text (UTF-8, absolute Pfade, mit Titel und Länge).
pub fn to_m3u(tracks: &[Track]) -> String {
    let mut out = String::from("#EXTM3U\n");
    for t in tracks {
        let secs = t.duration.map_or(-1, |d| d.round() as i64);
        let name = match &t.artist {
            Some(a) => format!("{a} - {}", t.title),
            None => t.title.clone(),
        };
        // Zeilenumbrüche im Namen würden die Datei zerstören.
        let name = name.replace(['\r', '\n'], " ");
        out.push_str(&format!("#EXTINF:{secs},{name}\n{}\n", t.path.display()));
    }
    out
}

/// Pfade aus einer M3U-Datei. Relative Pfade gelten ab dem Ordner der Datei.
/// Internet-Adressen (http …) werden übersprungen, `jellyfin://…` bleibt.
pub fn parse_m3u(text: &str, base_dir: &Path) -> Vec<PathBuf> {
    text.lines()
        .map(|l| l.trim().trim_start_matches('\u{feff}'))
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            if let Some(rest) = l.strip_prefix("file://") {
                return Some(PathBuf::from(percent_decode(rest)));
            }
            // Titel vom Jellyfin-Server bleiben als Kennung erhalten.
            if l.starts_with(crate::jellyfin::SCHEME) {
                return Some(PathBuf::from(l));
            }
            if l.contains("://") {
                return None;
            }
            // Windows-Trenner aus fremden Playlists vereinheitlichen.
            let p = PathBuf::from(if cfg!(windows) { l.to_string() } else { l.replace('\\', "/") });
            Some(if p.is_absolute() { p } else { base_dir.join(p) })
        })
        .collect()
}

/// "%20" → " " usw. (für file://-Adressen).
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Some(v) = std::str::from_utf8(&bytes[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(title: &str, artist: Option<&str>, path: &str) -> Track {
        Track {
            id: 0,
            path: PathBuf::from(path),
            file_name: path.rsplit('/').next().unwrap().into(),
            title: title.into(),
            artist: artist.map(Into::into),
            album: None,
            track_number: None,
            disc_number: None,
            genre: None,
            year: None,
            duration: Some(61.4),
            format: "MP3".into(),
            bitrate_kbps: None,
            sample_rate: None,
            channels: None,
        }
    }

    fn titles(p: &Playlist) -> Vec<&str> {
        p.tracks().iter().map(|t| t.title.as_str()).collect()
    }

    fn sample() -> Playlist {
        let mut p = Playlist::new();
        p.replace(vec![
            track("A", Some("Zed"), "/m/3.mp3"),
            track("B", Some("Abba"), "/m/1.mp3"),
            track("C", None, "/m/2.mp3"),
        ]);
        p
    }

    #[test]
    fn ids_are_unique_across_additions() {
        let mut p = sample();
        p.insert(vec![track("D", None, "/m/4.mp3")], Some(1));
        let mut ids: Vec<u32> = p.tracks().iter().map(|t| t.id).collect();
        assert_eq!(titles(&p), ["A", "D", "B", "C"]);
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 4);
    }

    #[test]
    fn move_remove_sort_reverse() {
        let mut p = sample();
        let id = |p: &Playlist, t: &str| p.tracks().iter().find(|x| x.title == t).unwrap().id;
        // A und C vor B schieben
        let (a, b, c) = (id(&p, "A"), id(&p, "B"), id(&p, "C"));
        p.move_ids(&[c, a], Some(b));
        assert_eq!(titles(&p), ["A", "C", "B"]);
        p.move_ids(&[a], None);
        assert_eq!(titles(&p), ["C", "B", "A"]);
        p.sort(SortKey::Artist);
        assert_eq!(titles(&p), ["C", "B", "A"]); // ohne Interpret zuerst, dann Abba, Zed
        p.sort(SortKey::Path);
        assert_eq!(titles(&p), ["B", "C", "A"]);
        p.reverse();
        assert_eq!(titles(&p), ["A", "C", "B"]);
        assert_eq!(p.remove(&[c, 999]), 1);
        assert_eq!(titles(&p), ["A", "B"]);
    }

    #[test]
    fn m3u_round_trip() {
        let p = sample();
        let text = to_m3u(p.tracks());
        assert!(text.starts_with("#EXTM3U\n#EXTINF:61,Zed - A\n/m/3.mp3\n"));
        let paths = parse_m3u(&text, Path::new("/irgendwo"));
        assert_eq!(paths, [PathBuf::from("/m/3.mp3"), PathBuf::from("/m/1.mp3"), PathBuf::from("/m/2.mp3")]);
    }

    #[test]
    fn m3u_relative_urls_and_comments() {
        let text = "\u{feff}#EXTM3U\r\n# Kommentar\r\nRock/Lied.mp3\r\nfile:///home/x/Mein%20Lied.flac\r\nhttp://radio.example/stream\r\n\r\n";
        let paths = parse_m3u(text, Path::new("/musik"));
        assert_eq!(paths, [PathBuf::from("/musik/Rock/Lied.mp3"), PathBuf::from("/home/x/Mein Lied.flac")]);
    }
}
