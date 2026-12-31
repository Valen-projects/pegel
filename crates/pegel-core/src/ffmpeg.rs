//! Formate über FFmpeg: Opus und WMA.
//!
//! Symphonia (der eingebaute Decoder) kann Opus und WMA nicht. Für diese
//! Formate nimmt Pegel das Programm FFmpeg (`ffmpeg`, `ffprobe`), das auf fast
//! jedem Linux installiert ist: `ffprobe` liefert Kanäle, Abtastrate, Länge
//! und Tags, `ffmpeg` entpackt die Datei und gibt die Samples (32-Bit-Float,
//! unverändert in Rate und Kanälen) über eine Pipe an Pegel. Spulen startet
//! FFmpeg an der neuen Stelle neu.
//!
//! Fehlt FFmpeg, meldet Pegel das verständlich, statt still zu scheitern.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::ffi::OsString;
use std::io::{BufReader, Read, Write};
use std::num::NonZero;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;
use std::process::{Child, ChildStdout, Command, Stdio};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, SampleRate, Source};
use serde::Deserialize;

use crate::tags::TrackInfo;

/// Diese Endungen spielt Pegel über FFmpeg ab.
pub const EXTENSIONS: &[&str] = &["opus", "wma"];

/// Hinweis, wenn FFmpeg fehlt.
pub const MISSING: &str = "Für dieses Format wird FFmpeg benötigt (Paket „ffmpeg“ installieren).";

/// FFmpeg-Programm (`ffmpeg` oder `ffprobe`) als Befehl.
///
/// Unter Windows liefert Pegel FFmpeg mit: Es liegt im Unterordner `ffmpeg`
/// neben `pegel.exe`. Fehlt es dort, wird es wie unter Linux im Suchpfad
/// gesucht. Unter Windows öffnet sich dabei kein schwarzes Konsolenfenster.
pub fn command(program: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let bundled = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|d| d.join("ffmpeg").join(format!("{program}.exe"))))
            .filter(|p| p.is_file());
        let mut cmd = match bundled {
            Some(p) => Command::new(p),
            None => Command::new(program),
        };
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd
    }
    #[cfg(not(windows))]
    {
        Command::new(program)
    }
}

/// Gehört die Datei zu den FFmpeg-Formaten?
pub fn handles(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_lowercase().as_str()))
}

// --- ffprobe ------------------------------------------------------------------

#[derive(Deserialize, Default)]
struct Probe {
    #[serde(default)]
    streams: Vec<ProbeStream>,
    #[serde(default)]
    format: ProbeFormat,
}

#[derive(Deserialize, Default)]
struct ProbeStream {
    sample_rate: Option<String>,
    channels: Option<u16>,
    bit_rate: Option<String>,
    duration: Option<String>,
    #[serde(default)]
    tags: std::collections::HashMap<String, String>,
}

#[derive(Deserialize, Default)]
struct ProbeFormat {
    duration: Option<String>,
    bit_rate: Option<String>,
    #[serde(default)]
    tags: std::collections::HashMap<String, String>,
}

/// Technische Daten der ersten Tonspur.
#[derive(Debug, Clone, PartialEq)]
pub struct StreamInfo {
    pub channels: u16,
    pub sample_rate: u32,
    pub duration: Option<f64>,
}

fn start_error(e: std::io::Error) -> String {
    if e.kind() == std::io::ErrorKind::NotFound { MISSING.to_string() } else { format!("FFmpeg nicht startbar ({e})") }
}

// --- Netzadressen -------------------------------------------------------------
//
// Eine Stream-Adresse enthält den Zugangsschlüssel des Servers. Stünde sie in
// der Befehlszeile, könnten andere Benutzer des Rechners sie in der
// Programm-Liste lesen. FFmpeg bekommt sie deshalb über die Standard-Eingabe,
// als kleine Abspielliste ("ffconcat") mit genau einem Eintrag.

const URL_INPUT: &[&str] = &["-protocol_whitelist", "pipe,fd,http,https,tcp,tls,crypto", "-f", "concat", "-safe", "0"];

/// Kennt dieses FFmpeg Optionen in der Abspielliste? (Ab Version 5. Ältere
/// spielen auch, überbrücken aber keine Netz-Aussetzer.)
fn supports_options() -> bool {
    static CACHE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *CACHE.get_or_init(|| {
        command("ffmpeg")
            .arg("-version")
            .stdin(Stdio::null())
            .output()
            .is_ok_and(|o| version_supports_options(&String::from_utf8_lossy(&o.stdout)))
    })
}

fn version_supports_options(text: &str) -> bool {
    // "ffmpeg version 4.4.2-0ubuntu…", "… n7.1", "… N-12345-g…" (Entwicklerfassung)
    let version = text.split_whitespace().nth(2).unwrap_or("");
    let digits: String = version.trim_start_matches('n').chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<u32>().map_or(true, |major| major >= 5)
}

fn url_list(url: &str, duration: Option<f64>, options: bool) -> Result<String, String> {
    if !(url.starts_with("http://") || url.starts_with("https://")) || url.chars().any(char::is_control) {
        return Err("Ungültige Server-Adresse.".into());
    }
    let mut list = format!("ffconcat version 1.0\nfile '{}'\n", url.replace('\'', "'\\''"));
    if options {
        // kurze Netz-Aussetzer überbrücken
        list.push_str("option reconnect 1\noption reconnect_on_network_error 1\noption reconnect_delay_max 5\n");
    }
    if let Some(d) = duration.filter(|d| d.is_finite() && *d > 0.0) {
        list.push_str(&format!("duration {d:.6}\n"));
    }
    Ok(list)
}

/// Abspielliste übergeben und die Eingabe schließen.
fn send_list(child: &mut Child, list: &str) {
    if let Some(mut stdin) = child.stdin.take() {
        // Ist FFmpeg schon beendet, zeigt sich das an der fehlenden Ausgabe.
        let _ = stdin.write_all(list.as_bytes());
    }
}

/// Lokale Musikdateien: Eine präparierte Datei könnte in Wahrheit eine
/// Abspielliste sein. Sie darf nichts aus dem Netz nachladen.
const FILE_INPUT: &[&str] = &["-protocol_whitelist", "file,crypto,data"];

const PROBE_ARGS: &[&str] = &["-v", "error", "-print_format", "json", "-show_format", "-show_streams", "-select_streams", "a:0"];

fn probe(path: &Path) -> Result<Probe, String> {
    let out = command("ffprobe").args(PROBE_ARGS).args(FILE_INPUT).arg("-i").arg(path).stdin(Stdio::null()).output().map_err(start_error)?;
    probe_result(out)
}

fn probe_url(url: &str, duration: Option<f64>) -> Result<Probe, String> {
    let list = url_list(url, duration, supports_options())?;
    let mut child = command("ffprobe")
        .args(PROBE_ARGS)
        .args(URL_INPUT)
        .args(["-i", "pipe:0"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        // Meldungen von FFmpeg können die Adresse samt Schlüssel enthalten.
        .stderr(Stdio::null())
        .spawn()
        .map_err(start_error)?;
    send_list(&mut child, &list);
    probe_result(child.wait_with_output().map_err(start_error)?)
}

fn probe_result(out: std::process::Output) -> Result<Probe, String> {
    if !out.status.success() {
        let msg = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Format nicht abspielbar ({})", msg.lines().next().unwrap_or("unbekannt").trim()));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("FFmpeg-Antwort unlesbar ({e})"))
}

fn num<T: std::str::FromStr>(s: &Option<String>) -> Option<T> {
    s.as_deref().and_then(|v| v.trim().parse().ok())
}

/// Kanäle, Abtastrate und Länge der ersten Tonspur.
pub fn stream_info(path: &Path) -> Result<StreamInfo, String> {
    stream_info_of(&probe(path)?)
}

fn stream_info_of(p: &Probe) -> Result<StreamInfo, String> {
    let s = p.streams.first().ok_or("Keine Tonspur gefunden")?;
    let channels = s.channels.filter(|c| *c > 0).ok_or("Kanalzahl unbekannt")?;
    let sample_rate = num::<u32>(&s.sample_rate).filter(|r| *r > 0).ok_or("Abtastrate unbekannt")?;
    let duration = num::<f64>(&s.duration).or(num(&p.format.duration)).filter(|d| d.is_finite() && *d > 0.0);
    Ok(StreamInfo { channels, sample_rate, duration })
}

/// Tags und technische Daten (für Bibliothek und Playlist), wenn lofty das Format nicht kennt.
pub fn read_info(path: &Path) -> Result<TrackInfo, String> {
    let p = probe(path)?;
    let s = p.streams.first();
    // Tags stehen je nach Format an der Datei oder an der Tonspur; Groß-/Kleinschreibung egal.
    let tag = |keys: &[&str]| -> Option<String> {
        let maps = [Some(&p.format.tags), s.map(|s| &s.tags)];
        for map in maps.into_iter().flatten() {
            for (k, v) in map {
                if keys.iter().any(|want| k.eq_ignore_ascii_case(want)) && !v.trim().is_empty() {
                    return Some(v.trim().to_string());
                }
            }
        }
        None
    };
    let leading_number = |v: Option<String>| -> Option<u32> {
        v.and_then(|t| t.split(['/', ' ']).next().and_then(|n| n.trim().parse().ok())).filter(|n| *n > 0)
    };
    let duration = s.and_then(|s| num::<f64>(&s.duration)).or(num(&p.format.duration)).filter(|d| d.is_finite() && *d > 0.0);
    let bitrate = s.and_then(|s| num::<u64>(&s.bit_rate)).or(num(&p.format.bit_rate)).map(|b| (b / 1000) as u32).filter(|b| *b > 0);
    Ok(TrackInfo {
        title: tag(&["title"]),
        artist: tag(&["artist", "author", "album_artist"]),
        album: tag(&["album", "WM/AlbumTitle"]),
        track_number: leading_number(tag(&["track", "WM/TrackNumber", "tracknumber"])),
        disc_number: leading_number(tag(&["disc", "WM/PartOfSet", "discnumber"])),
        genre: tag(&["genre", "WM/Genre"]),
        year: leading_number(tag(&["date", "year", "WM/Year"])).filter(|y| *y > 999),
        duration,
        bitrate_kbps: bitrate,
        sample_rate: s.and_then(|s| num(&s.sample_rate)),
        channels: s.and_then(|s| s.channels).and_then(|c| u8::try_from(c).ok()),
    })
}

// --- Abspielen ----------------------------------------------------------------

/// Tonquelle, die FFmpeg im Hintergrund entpacken lässt.
pub struct FfmpegSource {
    /// Datei oder Netzadresse
    input: OsString,
    is_url: bool,
    channels: ChannelCount,
    sample_rate: SampleRate,
    duration: Option<Duration>,
    child: Option<Child>,
    reader: Option<BufReader<ChildStdout>>,
}

impl FfmpegSource {
    pub fn open(path: &Path) -> Result<Self, String> {
        let info = stream_info(path)?;
        Self::open_input(path.as_os_str().to_owned(), false, info)
    }

    /// Netzadresse (z. B. Jellyfin) abspielen. Kanäle und Rate kommen vom
    /// Server; fehlen sie, fragt Pegel ffprobe. `duration` ist die Länge laut Server.
    pub fn open_url(url: &str, known: Option<StreamInfo>, duration: Option<f64>) -> Result<Self, String> {
        let info = match known {
            Some(i) => i,
            None => stream_info_of(&probe_url(url, duration)?)?,
        };
        Self::open_input(url.into(), true, info)
    }

    fn open_input(input: OsString, is_url: bool, info: StreamInfo) -> Result<Self, String> {
        let mut source = Self {
            input,
            is_url,
            channels: NonZero::new(info.channels).ok_or("Kanalzahl unbekannt")?,
            sample_rate: NonZero::new(info.sample_rate).ok_or("Abtastrate unbekannt")?,
            duration: info.duration.map(Duration::from_secs_f64),
            child: None,
            reader: None,
        };
        source.start(Duration::ZERO)?;
        Ok(source)
    }

    fn start(&mut self, at: Duration) -> Result<(), String> {
        self.stop();
        let mut cmd = command("ffmpeg");
        cmd.args(["-nostdin", "-v", "error"]);
        let list = if self.is_url {
            cmd.args(URL_INPUT);
            let url = self.input.to_str().ok_or("Ungültige Server-Adresse.")?;
            Some(url_list(url, self.duration.map(|d| d.as_secs_f64()), supports_options())?)
        } else {
            cmd.args(FILE_INPUT);
            None
        };
        if !at.is_zero() {
            cmd.args(["-ss", &format!("{:.6}", at.as_secs_f64())]);
        }
        cmd.arg("-i")
            .arg(if list.is_some() { "pipe:0".into() } else { self.input.clone() })
            .args(["-map", "0:a:0", "-vn", "-f", "f32le", "-acodec", "pcm_f32le"])
            .args(["-ac", &self.channels.to_string(), "-ar", &self.sample_rate.to_string()])
            .arg("-")
            .stdin(if list.is_some() { Stdio::piped() } else { Stdio::null() })
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        let mut child = cmd.spawn().map_err(start_error)?;
        if let Some(list) = list {
            send_list(&mut child, &list);
        }
        let stdout = child.stdout.take().ok_or("FFmpeg ohne Ausgabe")?;
        self.reader = Some(BufReader::with_capacity(64 * 1024, stdout));
        self.child = Some(child);
        Ok(())
    }

    fn stop(&mut self) {
        self.reader = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for FfmpegSource {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Iterator for FfmpegSource {
    type Item = rodio::Sample;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let reader = self.reader.as_mut()?;
        let mut b = [0u8; 4];
        match reader.read_exact(&mut b) {
            Ok(()) => Some(f32::from_le_bytes(b)),
            Err(_) => {
                self.stop(); // Ende (oder FFmpeg abgebrochen)
                None
            }
        }
    }
}

impl Source for FfmpegSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        self.channels
    }
    fn sample_rate(&self) -> SampleRate {
        self.sample_rate
    }
    fn total_duration(&self) -> Option<Duration> {
        self.duration
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.start(pos).map_err(|_| SeekError::NotSupported { underlying_source: "ffmpeg" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn have_ffmpeg() -> bool {
        Command::new("ffmpeg").arg("-version").stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok_and(|s| s.success())
    }

    /// Erzeugt eine Testdatei mit FFmpeg (1 kHz-Ton, Tags).
    fn make(dir: &Path, name: &str, codec: &[&str], rate: u32, secs: u32) -> PathBuf {
        let path = dir.join(name);
        let status = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "lavfi", "-i"])
            .arg(format!("sine=frequency=1000:sample_rate={rate}:duration={secs}"))
            .args(["-ac", "2"])
            .args(codec)
            .args(["-metadata", "title=Testlied", "-metadata", "artist=Pegel", "-metadata", "album=Probe", "-metadata", "track=3/9"])
            .arg(&path)
            .status()
            .unwrap();
        assert!(status.success(), "Testdatei {name}");
        path
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("pegel-ffmpeg-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn stream_list_is_escaped() {
        let l = url_list("https://h/a'b?api_key=x", Some(3.5), true).unwrap();
        assert!(l.contains("file 'https://h/a'\\''b?api_key=x'\n") && l.contains("duration 3.500000") && l.contains("option reconnect 1"));
        assert!(!url_list("http://h/", None, false).unwrap().contains("option"));
        assert!(url_list("http://h/\nfile '/etc/passwd'", None, true).is_err());
        assert!(url_list("file:///etc/passwd", None, true).is_err());
    }

    #[test]
    fn old_ffmpeg_is_detected() {
        assert!(!version_supports_options("ffmpeg version 4.4.2-0ubuntu0.22.04.1 Copyright"));
        assert!(version_supports_options("ffmpeg version 5.1.6-0+deb12u1 Copyright"));
        assert!(version_supports_options("ffmpeg version n8.1.2-1 Copyright"));
        assert!(version_supports_options("ffmpeg version N-117000-gabc Copyright"));
    }

    /// Kleiner Webserver für eine Datei (mit Teilabruf, wie Jellyfin).
    fn serve(data: Vec<u8>) -> String {
        use std::io::BufRead;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let data = std::sync::Arc::new(data);
        std::thread::spawn(move || {
            for conn in listener.incoming().flatten() {
                let data = data.clone();
                std::thread::spawn(move || {
                    let mut conn = conn;
                    let mut start = None;
                    for line in BufReader::new(conn.try_clone().unwrap()).lines().map_while(Result::ok) {
                        if line.is_empty() {
                            break;
                        }
                        if let Some(r) = line.to_lowercase().strip_prefix("range: bytes=") {
                            start = r.split('-').next().and_then(|n| n.parse::<usize>().ok());
                        }
                    }
                    let from = start.unwrap_or(0).min(data.len());
                    let status = if start.is_some() { "206 Partial Content" } else { "200 OK" };
                    let range = start.map(|_| format!("Content-Range: bytes {from}-{}/{}\r\n", data.len() - 1, data.len())).unwrap_or_default();
                    let _ = write!(conn, "HTTP/1.1 {status}\r\nAccept-Ranges: bytes\r\nContent-Length: {}\r\n{range}Connection: close\r\n\r\n", data.len() - from);
                    let _ = conn.write_all(&data[from..]);
                });
            }
        });
        format!("http://{address}/Audio/abc/stream?static=true&api_key=GEHEIM")
    }

    #[test]
    fn streams_without_showing_the_key() {
        if !have_ffmpeg() {
            return;
        }
        let dir = temp_dir("stream");
        let url = serve(std::fs::read(make(&dir, "a.flac", &["-c:a", "flac"], 44100, 20)).unwrap());
        // Kanäle und Rate unbekannt → ffprobe; Länge vom Server
        let mut s = FfmpegSource::open_url(&url, None, Some(20.0)).unwrap();
        assert_eq!((s.channels().get(), s.sample_rate().get()), (2, 44100));
        assert!(s.next().is_some());
        #[cfg(target_os = "linux")]
        {
            let pid = s.child.as_ref().unwrap().id();
            let line = String::from_utf8_lossy(&std::fs::read(format!("/proc/{pid}/cmdline")).unwrap()).into_owned();
            assert!(line.contains("pipe:0") && !line.contains("GEHEIM"), "{line}");
        }
        s.try_seek(Duration::from_secs(12)).unwrap();
        let rest = s.by_ref().count() as f64 / 88200.0;
        assert!((rest - 8.0).abs() < 0.05, "nach dem Spulen noch {rest} s");
        // Auch ohne bekannte Länge
        let info = StreamInfo { channels: 2, sample_rate: 44100, duration: None };
        let mut s = FfmpegSource::open_url(&url, Some(info), None).unwrap();
        s.try_seek(Duration::from_secs(15)).unwrap();
        let rest = s.by_ref().count() as f64 / 88200.0;
        assert!((rest - 5.0).abs() < 0.05, "ohne Länge: noch {rest} s");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn handles_only_its_extensions() {
        assert!(handles(Path::new("a/Lied.OPUS")));
        assert!(handles(Path::new("Lied.wma")));
        assert!(!handles(Path::new("Lied.flac")));
    }

    #[test]
    fn plays_and_reads_tags_of_opus_and_wma() {
        if !have_ffmpeg() {
            eprintln!("FFmpeg fehlt – Test übersprungen");
            return;
        }
        let dir = temp_dir("play");
        for (name, codec, rate) in [("t.opus", &["-c:a", "libopus"][..], 48_000), ("t.wma", &["-c:a", "wmav2"][..], 44_100)] {
            let path = make(&dir, name, codec, rate, 2);
            let info = read_info(&path).unwrap();
            assert_eq!(info.title.as_deref(), Some("Testlied"), "{name}");
            assert_eq!(info.artist.as_deref(), Some("Pegel"), "{name}");
            assert_eq!(info.album.as_deref(), Some("Probe"), "{name}");
            assert_eq!(info.track_number, Some(3), "{name}");
            assert!((info.duration.unwrap() - 2.0).abs() < 0.1, "{name}: {:?}", info.duration);

            let src = FfmpegSource::open(&path).unwrap();
            assert_eq!((src.channels().get(), src.sample_rate().get()), (2, rate), "{name}");
            let samples: Vec<f32> = src.collect();
            let secs = samples.len() as f64 / 2.0 / rate as f64;
            assert!((secs - 2.0).abs() < 0.1, "{name}: {secs} s");
            assert!(samples.iter().any(|s| s.abs() > 0.05), "{name}: nur Stille");

            // Spulen: ab 1,5 s bleibt etwa eine halbe Sekunde
            let mut src = FfmpegSource::open(&path).unwrap();
            src.try_seek(Duration::from_millis(1500)).unwrap();
            let rest = src.count() as f64 / 2.0 / rate as f64;
            assert!((rest - 0.5).abs() < 0.1, "{name}: nach Spulen {rest} s");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn broken_file_gives_message() {
        if !have_ffmpeg() {
            return;
        }
        let dir = temp_dir("broken");
        let path = dir.join("kaputt.wma");
        std::fs::write(&path, b"kein wma").unwrap();
        assert!(FfmpegSource::open(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
