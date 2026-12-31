//! Musik von einem Jellyfin-Server.
//!
//! - **Anmelden** mit Server-Adresse, Benutzername und Passwort. Gemerkt wird
//!   nur der Zugangsschlüssel (Token), den Jellyfin dafür ausstellt – nie das
//!   Passwort.
//! - **Titel laden:** alle Musikstücke des Benutzers, als [`Track`]s. Ihr
//!   `path` ist eine Pseudo-Adresse `jellyfin://<id>` (siehe [`item_id`]).
//! - **Streamen:** [`stream_url`] liefert die **Originaldatei** (z. B. FLAC
//!   unverändert, nicht umgewandelt).
//! - **Herunterladen:** [`download`] speichert die Originaldatei als
//!   `<Ordner>/<Interpret>/<Album>/<Nr> - <Titel>.<endung>`.
//! - **Cover:** [`image`] holt das Albumbild.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::i18n::t;
use crate::tr;
use crate::track::Track;

/// Anfang der Pseudo-Pfade für Jellyfin-Titel.
pub const SCHEME: &str = "jellyfin://";
/// So viele Einträge je Anfrage.
const PAGE: usize = 1000;
const CLIENT: &str = "Pegel";

/// Angemeldete Verbindung.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// Basis-Adresse ohne "/" am Ende, z. B. `http://192.168.1.10:8096`
    pub server: String,
    pub server_name: String,
    pub user_id: String,
    pub user_name: String,
    pub token: String,
    /// Kennung dieses Geräts (bleibt gleich, Jellyfin zeigt sie unter "Geräte")
    pub device_id: String,
}

/// Zusatzangaben eines Titels, die nicht in [`Track`] passen.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Extra {
    pub item_id: String,
    pub album_id: Option<String>,
    /// Bild für das Cover: eigenes Bild des Titels, sonst das des Albums
    pub image_item: Option<String>,
    /// Dateiendung des Originals (für den Download)
    pub extension: String,
    /// Vom Server gemessene Lautstärke-Angleichung (dB), falls vorhanden
    pub normalization_gain: Option<f32>,
}

/// Fehler im Umgang mit dem Server – mit verständlicher Meldung.
#[derive(Debug, Clone, PartialEq)]
pub struct Error(pub String);

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

fn http_error(e: ureq::Error) -> Error {
    match e {
        ureq::Error::StatusCode(401) => Error(tr!("Anmeldung abgelehnt (Benutzername oder Passwort falsch, oder der Zugang ist abgelaufen).")),
        ureq::Error::StatusCode(403) => Error(tr!("Der Server erlaubt das für diesen Benutzer nicht.")),
        ureq::Error::StatusCode(404) => Error(tr!("Nicht gefunden – ist die Adresse ein Jellyfin-Server?")),
        ureq::Error::StatusCode(code) => Error(tr!("Der Server antwortet mit Fehler {code}.", code = code)),
        ureq::Error::Timeout(_) => Error(tr!("Der Server antwortet nicht (Zeitüberschreitung).")),
        ureq::Error::Io(e) => Error(tr!("Server nicht erreichbar ({e}).", e = e)),
        ureq::Error::HostNotFound => Error(tr!("Server-Adresse nicht gefunden.")),
        ureq::Error::ConnectionFailed => Error(tr!("Keine Verbindung zum Server.")),
        other => Error(tr!("Verbindungsfehler: {e}", e = other)),
    }
}

fn agent(timeout: Option<Duration>) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(8)))
        .timeout_global(timeout)
        .user_agent(format!("{CLIENT}/{}", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn auth_header(device_id: &str, token: Option<&str>) -> String {
    let device = std::env::var("HOSTNAME").ok().filter(|h| !h.is_empty()).or_else(|| std::env::var("COMPUTERNAME").ok().filter(|h| !h.is_empty())).unwrap_or_else(|| "Desktop".into());
    let mut h = format!(
        "MediaBrowser Client=\"{CLIENT}\", Device=\"{}\", DeviceId=\"{device_id}\", Version=\"{}\"",
        device.replace('"', ""),
        env!("CARGO_PKG_VERSION")
    );
    if let Some(t) = token {
        h.push_str(&format!(", Token=\"{t}\""));
    }
    h
}

/// Adresse vereinheitlichen: Schema ergänzen, "/" am Ende weg, "/web/…" weg.
pub fn normalize_server(input: &str) -> Result<String, Error> {
    let mut s = input.trim().to_string();
    if s.is_empty() {
        return Err(Error(tr!("Bitte die Adresse des Servers angeben.")));
    }
    if !s.contains("://") {
        s = format!("http://{s}");
    }
    if let Some(i) = s.find("/web") {
        s.truncate(i);
    }
    while s.ends_with('/') {
        s.pop();
    }
    Ok(s)
}

/// Läuft die Verbindung unverschlüsselt (http://) zu einem Server außerhalb des
/// Heimnetzes? Dann könnten Passwort und Zugangsschlüssel unterwegs mitgelesen werden.
pub fn insecure(server: &str) -> bool {
    let Some(rest) = server.strip_prefix("http://") else { return false };
    let host_port = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host_port = host_port.rsplit('@').next().unwrap_or("");
    let host = if let Some(v6) = host_port.strip_prefix('[') {
        v6.split(']').next().unwrap_or("").to_string()
    } else {
        host_port.split(':').next().unwrap_or("").to_string()
    }
    .to_ascii_lowercase();
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => !(v4.is_private() || v4.is_loopback() || v4.is_link_local() || (v4.octets()[0] == 100 && (64..128).contains(&v4.octets()[1]))),
            std::net::IpAddr::V6(v6) => !(v6.is_loopback() || (v6.segments()[0] & 0xfe00) == 0xfc00 || (v6.segments()[0] & 0xffc0) == 0xfe80),
        };
    }
    // Namen im Heimnetz: ohne Punkt ("nas") oder mit typischer Heimnetz-Endung
    let local = ["localhost", ".local", ".lan", ".home", ".internal", ".fritz.box", ".home.arpa"];
    !(!host.contains('.') || local.iter().any(|l| host == l.trim_start_matches('.') || host.ends_with(l)))
}

/// Neue zufällige Gerätekennung.
pub fn new_device_id() -> String {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut a = RandomState::new().build_hasher();
    a.write_u128(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let mut b = RandomState::new().build_hasher();
    b.write_u32(std::process::id());
    format!("pegel-{:016x}{:016x}", a.finish(), b.finish())
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct AuthResponse {
    access_token: String,
    user: AuthUser,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct AuthUser {
    id: String,
    name: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct PublicInfo {
    #[serde(default)]
    server_name: String,
}

/// Anmelden. Liefert die Verbindung (mit Token).
pub fn login(server: &str, user: &str, password: &str, device_id: &str) -> Result<Session, Error> {
    let server = normalize_server(server)?;
    let a = agent(Some(Duration::from_secs(20)));
    let info: PublicInfo = a
        .get(format!("{server}/System/Info/Public"))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(404) => Error(tr!("Unter dieser Adresse antwortet kein Jellyfin-Server.")),
            other => http_error(other),
        })?
        .body_mut()
        .read_json()
        .map_err(|_| Error(tr!("Unter dieser Adresse antwortet kein Jellyfin-Server.")))?;
    let auth: AuthResponse = a
        .post(format!("{server}/Users/AuthenticateByName"))
        .header("Authorization", &auth_header(device_id, None))
        .send_json(serde_json::json!({ "Username": user, "Pw": password }))
        .map_err(http_error)?
        .body_mut()
        .read_json()
        .map_err(|e| Error(tr!("Unerwartete Antwort beim Anmelden ({e}).", e = e)))?;
    Ok(Session {
        server,
        server_name: info.server_name,
        user_id: auth.user.id,
        user_name: auth.user.name,
        token: auth.access_token,
        device_id: device_id.to_string(),
    })
}

/// Abmelden (Token beim Server ungültig machen). Fehler sind egal.
pub fn logout(session: &Session) {
    let _ = agent(Some(Duration::from_secs(5)))
        .post(format!("{}/Sessions/Logout", session.server))
        .header("Authorization", &auth_header(&session.device_id, Some(&session.token)))
        .send_empty();
}

/// Ist der Server gerade erreichbar? (kurze Prüfung, höchstens 3 Sekunden)
pub fn reachable(session: &Session) -> bool {
    agent(Some(Duration::from_secs(3))).get(format!("{}/System/Ping", session.server)).call().is_ok()
}

// --- Titel laden ---------------------------------------------------------------

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct ItemsPage {
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    total_record_count: usize,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct Item {
    id: String,
    name: String,
    album: Option<String>,
    album_id: Option<String>,
    album_artist: Option<String>,
    artists: Vec<String>,
    index_number: Option<u32>,
    parent_index_number: Option<u32>,
    production_year: Option<u32>,
    run_time_ticks: Option<u64>,
    genres: Vec<String>,
    container: Option<String>,
    image_tags: std::collections::HashMap<String, String>,
    album_primary_image_tag: Option<String>,
    normalization_gain: Option<f32>,
    media_sources: Vec<MediaSource>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct MediaSource {
    container: Option<String>,
    bitrate: Option<u64>,
    path: Option<String>,
    media_streams: Vec<MediaStream>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "PascalCase", default)]
struct MediaStream {
    #[serde(rename = "Type")]
    kind: Option<String>,
    sample_rate: Option<u32>,
    channels: Option<u8>,
    bit_rate: Option<u64>,
}

fn clean(s: Option<String>) -> Option<String> {
    s.map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

/// Dateiendung des Originals (aus dem Server-Pfad, sonst aus dem Container).
fn extension_of(item: &Item) -> String {
    let source = item.media_sources.first();
    let from_path = source
        .and_then(|s| s.path.as_deref())
        .and_then(|p| Path::new(p).extension())
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());
    from_path
        .or_else(|| {
            source.and_then(|s| s.container.clone()).or_else(|| item.container.clone()).map(|c| {
                // "mov,mp4,m4a,…" → m4a
                let c = c.to_lowercase();
                if c.contains("m4a") { "m4a".into() } else { c.split(',').next().unwrap_or("").to_string() }
            })
        })
        // Nur Buchstaben und Ziffern: Die Endung kommt vom Server und wird Teil des Dateinamens.
        .filter(|e| !e.is_empty() && e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_else(|| "audio".into())
}

fn to_track(item: Item) -> (Track, Extra) {
    let extension = extension_of(&item);
    let source = item.media_sources.first();
    let stream = source.and_then(|s| s.media_streams.iter().find(|m| m.kind.as_deref() == Some("Audio")));
    let artist = clean(item.artists.first().cloned()).or_else(|| clean(item.album_artist.clone()));
    let bitrate = stream.and_then(|s| s.bit_rate).or(source.and_then(|s| s.bitrate)).map(|b| (b / 1000) as u32).filter(|b| *b > 0);
    let image_item = if item.image_tags.contains_key("Primary") {
        Some(item.id.clone())
    } else if item.album_primary_image_tag.is_some() {
        item.album_id.clone()
    } else {
        None
    };
    let track = Track {
        id: 0,
        path: PathBuf::from(format!("{SCHEME}{}", item.id)),
        file_name: format!("{}.{extension}", item.name),
        title: item.name.clone(),
        artist,
        album: clean(item.album.clone()),
        track_number: item.index_number.filter(|n| *n > 0),
        disc_number: item.parent_index_number.filter(|n| *n > 0),
        genre: clean(item.genres.first().cloned()),
        year: item.production_year.filter(|y| *y > 0),
        duration: item.run_time_ticks.map(|t| t as f64 / 10_000_000.0).filter(|d| *d > 0.0),
        format: if extension == "oga" { "OGG".into() } else if extension == "opus" { "Opus".into() } else { extension.to_uppercase() },
        bitrate_kbps: bitrate,
        sample_rate: stream.and_then(|s| s.sample_rate).filter(|r| *r > 0),
        channels: stream.and_then(|s| s.channels).filter(|c| *c > 0),
    };
    let extra = Extra { item_id: item.id, album_id: item.album_id, image_item, extension, normalization_gain: item.normalization_gain };
    (track, extra)
}

/// Sieht aus wie eine Jellyfin-Kennung? (Nur Buchstaben, Ziffern, "-".)
/// Kennungen kommen vom Server und landen in Adressen und Dateinamen –
/// alles andere wird abgelehnt.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// Alle Musikstücke des Benutzers. `progress(geladen, gesamt)` wird je Seite aufgerufen.
pub fn fetch_tracks(session: &Session, mut progress: impl FnMut(usize, usize)) -> Result<Vec<(Track, Extra)>, Error> {
    let a = agent(Some(Duration::from_secs(120)));
    let mut out = Vec::new();
    let mut start = 0;
    loop {
        let page: ItemsPage = a
            .get(format!("{}/Items", session.server))
            .header("Authorization", &auth_header(&session.device_id, Some(&session.token)))
            .query("userId", &session.user_id)
            .query("IncludeItemTypes", "Audio")
            .query("Recursive", "true")
            .query("Fields", "MediaSources,Genres")
            .query("SortBy", "AlbumArtist,Album,ParentIndexNumber,IndexNumber,SortName")
            .query("StartIndex", start.to_string())
            .query("Limit", PAGE.to_string())
            .call()
            .map_err(http_error)?
            .body_mut()
            .with_config()
            .limit(256 * 1024 * 1024)
            .read_json()
            .map_err(|e| Error(tr!("Unerwartete Antwort des Servers ({e}).", e = e)))?;
        let n = page.items.len();
        out.extend(page.items.into_iter().filter(|i| valid_id(&i.id)).map(|mut i| {
            i.album_id = i.album_id.filter(|a| valid_id(a));
            to_track(i)
        }));
        start += n;
        progress(out.len(), page.total_record_count.max(out.len()));
        if n == 0 || start >= page.total_record_count {
            break;
        }
    }
    Ok(out)
}

// --- Streamen, Bilder, Herunterladen ---------------------------------------------

/// Jellyfin-Kennung aus einem Pseudo-Pfad `jellyfin://<id>`.
pub fn item_id(path: &Path) -> Option<&str> {
    path.to_str()?.strip_prefix(SCHEME).filter(|id| valid_id(id))
}

/// Adresse der Originaldatei zum Abspielen.
pub fn stream_url(session: &Session, item_id: &str) -> String {
    format!("{}/Audio/{item_id}/stream?static=true&api_key={}", session.server, session.token)
}

/// Bild eines Eintrags (Titel oder Album), längste Seite `max`.
pub fn image(session: &Session, item_id: &str, max: u32) -> Result<Vec<u8>, Error> {
    if !valid_id(item_id) {
        return Err(Error(tr!("Ungültige Kennung.")));
    }
    let mut body = agent(Some(Duration::from_secs(20)))
        .get(format!("{}/Items/{item_id}/Images/Primary", session.server))
        .header("Authorization", &auth_header(&session.device_id, Some(&session.token)))
        .query("maxWidth", max.to_string())
        .query("maxHeight", max.to_string())
        .query("quality", "90")
        .call()
        .map_err(http_error)?;
    body.body_mut().with_config().limit(20 * 1024 * 1024).read_to_vec().map_err(|e| Error(e.to_string()))
}

/// Für Datei- und Ordnernamen ungeeignete Zeichen ersetzen.
pub fn safe_name(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '_' } else { c })
        .collect();
    out = out.trim().trim_end_matches('.').trim().to_string();
    if out.is_empty() {
        out = "_".into();
    }
    // Unter Windows verbotene Gerätenamen (CON, NUL, COM1 …) entschärfen
    let stem = out.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        out.insert(0, '_');
    }
    // Sehr lange Namen kürzen (Dateisysteme erlauben meist 255 Byte)
    while out.len() > 120 {
        out.pop();
    }
    out
}

/// Ziel-Datei eines Downloads: `<dir>/<Interpret>/<Album>/<Nr> - <Titel>.<endung>`.
pub fn download_target(dir: &Path, track: &Track, extra: &Extra) -> PathBuf {
    let artist = safe_name(track.artist.as_deref().unwrap_or(t("Unbekannter Interpret")));
    let album = safe_name(track.album.as_deref().unwrap_or(t("Ohne Album")));
    let number = match (track.disc_number, track.track_number) {
        (Some(d), Some(n)) if d > 1 => format!("{d}-{n:02} - "),
        (_, Some(n)) => format!("{n:02} - "),
        _ => String::new(),
    };
    dir.join(artist).join(album).join(format!("{number}{}.{}", safe_name(&track.title), extra.extension))
}

/// Freien Dateinamen finden: `Titel.flac`, sonst `Titel (2).flac`, `Titel (3).flac` …
/// So wird nie eine vorhandene Datei überschrieben.
pub fn free_target(target: &Path) -> PathBuf {
    if !target.exists() {
        return target.to_path_buf();
    }
    let stem = target.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = target.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    (2..)
        .map(|n| target.with_file_name(format!("{stem} ({n}){ext}")))
        .find(|p| !p.exists())
        .unwrap_or_else(|| target.to_path_buf())
}

/// Originaldatei herunterladen. `progress(bytes, gesamt)` während des Ladens.
/// Erst in eine Zwischendatei, dann umbenennen – so entsteht nie eine halbe Datei.
pub fn download(session: &Session, item_id: &str, target: &Path, mut progress: impl FnMut(u64, Option<u64>)) -> Result<(), Error> {
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error(tr!("Ordner nicht anlegbar ({e}).", e = e)))?;
    }
    let a = agent(None);
    let auth = auth_header(&session.device_id, Some(&session.token));
    if !valid_id(item_id) {
        return Err(Error(tr!("Ungültige Kennung.")));
    }
    // Hat der Server-Verwalter Downloads für diesen Benutzer verboten, halten wir uns daran
    // (kein Umweg über den Stream).
    let response = match a.get(format!("{}/Items/{item_id}/Download", session.server)).header("Authorization", &auth).call() {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(403)) => {
            return Err(Error(tr!("Der Server erlaubt diesem Benutzer keine Downloads (Einstellung in Jellyfin: „Herunterladen von Medien erlauben“).")))
        }
        Err(e) => return Err(http_error(e)),
    };
    let total = response.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok());
    let mut reader = response.into_body().into_reader();
    let tmp = target.with_extension("pegel-part");
    let result = (|| -> Result<(), Error> {
        let mut file = std::fs::File::create(&tmp).map_err(|e| Error(tr!("Datei nicht anlegbar ({e}).", e = e)))?;
        let mut buf = vec![0u8; 256 * 1024];
        let mut done = 0u64;
        loop {
            let n = reader.read(&mut buf).map_err(|e| Error(tr!("Download abgebrochen ({e}).", e = e)))?;
            if n == 0 {
                break;
            }
            std::io::Write::write_all(&mut file, &buf[..n]).map_err(|e| Error(tr!("Schreiben fehlgeschlagen ({e}).", e = e)))?;
            done += n as u64;
            progress(done, total);
        }
        if total.is_some_and(|t| t != done) {
            return Err(Error(tr!("Download unvollständig.")));
        }
        file.sync_all().ok();
        // Erst jetzt den endgültigen Namen wählen (vorhandene Dateien bleiben unangetastet).
        if target.exists() {
            return Err(Error(tr!("Datei existiert schon.")));
        }
        std::fs::rename(&tmp, target).map_err(|e| Error(tr!("Umbenennen fehlgeschlagen ({e}).", e = e)))
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_addresses_are_normalized() {
        assert_eq!(normalize_server("192.168.1.5:8096").unwrap(), "http://192.168.1.5:8096");
        assert_eq!(normalize_server(" https://jf.example.org/ ").unwrap(), "https://jf.example.org");
        assert_eq!(normalize_server("http://host:8096/web/#/home.html").unwrap(), "http://host:8096");
        assert!(normalize_server("  ").is_err());
    }

    #[test]
    fn insecure_connections_are_detected() {
        assert!(!insecure("http://192.168.1.5:8096"));
        assert!(!insecure("http://10.0.0.2"));
        assert!(!insecure("http://localhost:8096"));
        assert!(!insecure("http://nas:8096"));
        assert!(!insecure("http://jellyfin.fritz.box:8096"));
        assert!(!insecure("http://100.101.1.2:8096")); // Tailscale
        assert!(!insecure("https://jf.example.org"));
        assert!(insecure("http://jf.example.org"));
        assert!(insecure("http://85.10.20.30:8096"));
        assert!(insecure("http://192.168.1.5.evil.example"));
    }

    #[test]
    fn extensions_from_server_are_safe() {
        let item = |path: &str, container: &str| Item {
            media_sources: vec![MediaSource { path: Some(path.into()), container: Some(container.into()), ..Default::default() }],
            ..Default::default()
        };
        assert_eq!(extension_of(&item("/m/a.FLAC", "flac")), "flac");
        assert_eq!(extension_of(&item("/m/a.f\\c", "x")), "audio");
        assert_eq!(extension_of(&item("/m/a", "../x")), "audio");
    }

    #[test]
    fn existing_files_are_not_overwritten() {
        let dir = std::env::temp_dir().join(format!("pegel-free-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let t = dir.join("Lied.flac");
        assert_eq!(free_target(&t), t);
        std::fs::write(&t, b"x").unwrap();
        assert_eq!(free_target(&t), dir.join("Lied (2).flac"));
        std::fs::write(dir.join("Lied (2).flac"), b"x").unwrap();
        assert_eq!(free_target(&t), dir.join("Lied (3).flac"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn item_ids_from_paths() {
        assert_eq!(item_id(Path::new("jellyfin://3b75311c1ffba86267abcc9a6e521877")), Some("3b75311c1ffba86267abcc9a6e521877"));
        assert_eq!(item_id(Path::new("/musik/lied.flac")), None);
        assert_eq!(item_id(Path::new("jellyfin://../etc")), None);
        assert_eq!(item_id(Path::new("jellyfin://")), None);
    }

    #[test]
    fn download_targets_are_safe() {
        let track = Track {
            title: "Wer? Wie: Was/Warum".into(),
            artist: Some("AC/DC".into()),
            album: Some("Live...".into()),
            track_number: Some(3),
            disc_number: Some(2),
            ..Default::default()
        };
        let extra = Extra { extension: "flac".into(), ..Default::default() };
        let t = download_target(Path::new("/dl"), &track, &extra);
        assert_eq!(t, PathBuf::from("/dl/AC_DC/Live/2-03 - Wer_ Wie_ Was_Warum.flac"));
        assert_eq!(safe_name("con"), "_con");
        assert_eq!(safe_name("COM3.txt"), "_COM3.txt");
        assert_eq!(safe_name("Concrete"), "Concrete");
        assert_eq!(safe_name(".."), "_");
    }

    #[test]
    fn items_become_tracks() {
        let json = r#"{"Items":[{"Id":"abc","Name":"Anfang","Album":"Erstes Album","AlbumId":"alb","AlbumArtist":"Testband",
            "Artists":["Testband"],"IndexNumber":1,"ProductionYear":2001,"RunTimeTicks":200000000,"Genres":["Pop"],
            "Container":"flac","ImageTags":{},"AlbumPrimaryImageTag":"t1",
            "MediaSources":[{"Container":"flac","Bitrate":900000,"Path":"/music/a/01 - Anfang.flac",
              "MediaStreams":[{"Type":"Audio","Codec":"flac","SampleRate":96000,"Channels":2,"BitRate":900000}]}]}],
            "TotalRecordCount":1}"#;
        let page: ItemsPage = serde_json::from_str(json).unwrap();
        let (t, e) = to_track(page.items.into_iter().next().unwrap());
        assert_eq!(t.path, PathBuf::from("jellyfin://abc"));
        assert_eq!((t.title.as_str(), t.artist.as_deref(), t.album.as_deref()), ("Anfang", Some("Testband"), Some("Erstes Album")));
        assert_eq!((t.track_number, t.year, t.sample_rate, t.channels, t.bitrate_kbps), (Some(1), Some(2001), Some(96000), Some(2), Some(900)));
        assert_eq!(t.duration, Some(20.0));
        assert_eq!(t.format, "FLAC");
        assert_eq!(e.image_item.as_deref(), Some("alb"));
        assert_eq!(e.extension, "flac");
    }
}
