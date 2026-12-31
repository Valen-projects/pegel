//! Music from a Jellyfin server.
//!
//! - **Sign in** with server address, user name and password. Only the access
//!   key (token) issued by Jellyfin is stored – never the password.
//! - **Load tracks:** all music of the user, as [`Track`]s. Their `path` is a
//!   pseudo address `jellyfin://<id>` (see [`item_id`]).
//! - **Stream:** [`stream_url`] provides the **original file** (e.g. FLAC
//!   unchanged, not converted).
//! - **Download:** [`download`] saves the original file as
//!   `<folder>/<artist>/<album>/<no> - <title>.<extension>`.
//! - **Cover:** [`image`] fetches the album image.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::i18n::t;
use crate::tr;
use crate::track::Track;

/// Beginning of the pseudo paths for Jellyfin tracks.
pub const SCHEME: &str = "jellyfin://";
/// Number of entries per request.
const PAGE: usize = 1000;
const CLIENT: &str = "Pegel";

/// Signed-in connection.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// Base address without a trailing "/", e.g. `http://192.168.1.10:8096`
    pub server: String,
    pub server_name: String,
    pub user_id: String,
    pub user_name: String,
    pub token: String,
    /// Id of this device (stays the same, Jellyfin shows it under "Devices")
    pub device_id: String,
}

/// Additional data of a track that does not fit into [`Track`].
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Extra {
    pub item_id: String,
    pub album_id: Option<String>,
    /// Image for the cover: the track's own image, otherwise the one of the album
    pub image_item: Option<String>,
    /// File extension of the original (for the download)
    pub extension: String,
    /// Volume adjustment measured by the server (dB), if available
    pub normalization_gain: Option<f32>,
}

/// Errors when dealing with the server – with an understandable message.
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

/// Normalise the address: add the scheme, strip the trailing "/" and "/web/…".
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

/// Is the connection to a server outside the home network unencrypted (http://)? Then password
/// and access key could be read on the way.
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
    // Names in the home network: without a dot ("nas") or with a typical home network suffix
    let local = ["localhost", ".local", ".lan", ".home", ".internal", ".fritz.box", ".home.arpa"];
    !(!host.contains('.') || local.iter().any(|l| host == l.trim_start_matches('.') || host.ends_with(l)))
}

/// New random device id.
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

/// Sign in. Returns the connection (with token).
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

/// Sign out (invalidate the token on the server). Errors do not matter.
pub fn logout(session: &Session) {
    let _ = agent(Some(Duration::from_secs(5)))
        .post(format!("{}/Sessions/Logout", session.server))
        .header("Authorization", &auth_header(&session.device_id, Some(&session.token)))
        .send_empty();
}

/// Is the server reachable right now? (quick check, at most 3 seconds)
pub fn reachable(session: &Session) -> bool {
    agent(Some(Duration::from_secs(3))).get(format!("{}/System/Ping", session.server)).call().is_ok()
}

// --- Loading tracks ------------------------------------------------------------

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

/// File extension of the original (from the server path, otherwise from the container).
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
        // Letters and digits only: the extension comes from the server and becomes part of the
        // file name.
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

/// Does this look like a Jellyfin id? (Only letters, digits, "-".) Ids come from the server and
/// end up in addresses and file names – anything else is rejected.
pub fn valid_id(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

/// All music of the user. `progress(loaded, total)` is called for each page.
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

// --- Streaming, images, downloads ------------------------------------------------

/// Jellyfin id from a pseudo path `jellyfin://<id>`.
pub fn item_id(path: &Path) -> Option<&str> {
    path.to_str()?.strip_prefix(SCHEME).filter(|id| valid_id(id))
}

/// Address of the original file for playback.
pub fn stream_url(session: &Session, item_id: &str) -> String {
    format!("{}/Audio/{item_id}/stream?static=true&api_key={}", session.server, session.token)
}

/// Image of an entry (track or album), longest side `max`.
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

/// Replace characters that are unsuitable for file and folder names.
pub fn safe_name(s: &str) -> String {
    let mut out: String = s
        .chars()
        .map(|c| if matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control() { '_' } else { c })
        .collect();
    out = out.trim().trim_end_matches('.').trim().to_string();
    if out.is_empty() {
        out = "_".into();
    }
    // Defuse device names that are forbidden on Windows (CON, NUL, COM1 …)
    let stem = out.split('.').next().unwrap_or("").trim().to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT")) && stem.len() == 4 && stem.as_bytes()[3].is_ascii_digit());
    if reserved {
        out.insert(0, '_');
    }
    // Shorten very long names (file systems usually allow 255 bytes)
    while out.len() > 120 {
        out.pop();
    }
    out
}

/// Target file of a download: `<dir>/<artist>/<album>/<no> - <title>.<extension>`.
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

/// Find a free file name: `Title.flac`, otherwise `Title (2).flac`, `Title (3).flac` … This way
/// an existing file is never overwritten.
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

/// Download the original file. `progress(bytes, total)` during the download. First into a
/// temporary file, then rename – so there is never half a file.
pub fn download(session: &Session, item_id: &str, target: &Path, mut progress: impl FnMut(u64, Option<u64>)) -> Result<(), Error> {
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir).map_err(|e| Error(tr!("Ordner nicht anlegbar ({e}).", e = e)))?;
    }
    let a = agent(None);
    let auth = auth_header(&session.device_id, Some(&session.token));
    if !valid_id(item_id) {
        return Err(Error(tr!("Ungültige Kennung.")));
    }
    // If the server administrator has forbidden downloads for this user, we respect that (no
    // detour through the stream).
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
        // Choose the final name only now (existing files are left untouched).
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
