//! Media keys (play/pause, next, previous, stop) and display in the system.
//!
//! On Linux, Pegel registers with the system through the standard interface for media players
//! (MPRIS). The desktop then forwards the media keys of the keyboard to Pegel and shows the
//! current track in its own media controls.
//!
//! Pegel deliberately does not control the volume with the keys – they remain reserved for the
//! volume of the computer.
//!
//! The keys go to the user interface as the event "media" (treated there like a click on the
//! respective button) so that they behave exactly the same.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Mutex;
use std::time::{Duration, Instant};

use std::path::Path;

use pegel_core::{PlaybackState, PlayerEvent, Track};
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};
use tauri::{AppHandle, Emitter};

pub struct MediaKeys {
    controls: Mutex<Option<MediaControls>>,
    /// Current track (for the cover, which arrives later)
    track: Mutex<Option<Track>>,
    /// State and position reported last (time, seconds).
    last: Mutex<(PlaybackState, Option<(Instant, f64)>)>,
}

impl MediaKeys {
    /// Register with the system. If that fails (e.g. no D-Bus), Pegel simply runs without media
    /// keys.
    pub fn start(app: &AppHandle) -> Self {
        let controls = create(app)
            .map_err(|e| eprintln!("[pegel] Media keys not available: {e}"))
            .ok();
        Self { controls: Mutex::new(controls), track: Mutex::new(None), last: Mutex::new((PlaybackState::Stopped, None)) }
    }

    /// Pass events of the player on to the system.
    pub fn update(&self, event: &PlayerEvent) {
        let Ok(mut guard) = self.controls.lock() else { return };
        let Some(controls) = guard.as_mut() else { return };
        match event {
            PlayerEvent::TrackChanged { track, .. } => {
                let _ = controls.set_metadata(metadata(track, None));
                if let Ok(mut t) = self.track.lock() {
                    *t = Some((**track).clone());
                }
            }
            PlayerEvent::State { state, .. } => {
                let Ok(mut last) = self.last.lock() else { return };
                let progress = last.1.map(|(at, pos)| if last.0 == PlaybackState::Playing { pos + at.elapsed().as_secs_f64() } else { pos });
                *last = (*state, progress.map(|p| (Instant::now(), p)));
                let progress = progress.filter(|_| *state != PlaybackState::Stopped);
                let _ = controls.set_playback(playback(*state, progress.map(|p| MediaPosition(Duration::from_secs_f64(p.max(0.0))))));
            }
            PlayerEvent::Position { position, .. } => {
                if !position.is_finite() || *position < 0.0 {
                    return;
                }
                let Ok(mut last) = self.last.lock() else { return };
                let state = last.0;
                // The system advances the position by itself. Only report it when it jumps
                // (seeking, new track) – otherwise just remember it.
                let expected = last.1.map(|(at, pos)| pos + at.elapsed().as_secs_f64());
                last.1 = Some((Instant::now(), *position));
                let jumped = expected.is_none_or(|e| (e - position).abs() > 1.5);
                if jumped && state != PlaybackState::Stopped {
                    let _ = controls.set_playback(playback(state, Some(MediaPosition(Duration::from_secs_f64(*position)))));
                }
            }
            _ => {}
        }
    }
}

impl MediaKeys {
    /// Add the cover later (it is searched in the background) – only if the track is still
    /// playing.
    pub fn set_cover(&self, track_path: &Path, cover: Option<&Path>) {
        let Some(cover) = cover else { return };
        let Ok(t) = self.track.lock() else { return };
        let Some(track) = t.as_ref().filter(|t| t.path == track_path) else { return };
        let url = file_url(cover);
        let Ok(mut guard) = self.controls.lock() else { return };
        if let Some(controls) = guard.as_mut() {
            let _ = controls.set_metadata(metadata(track, Some(&url)));
        }
    }
}

fn metadata<'a>(track: &'a Track, cover_url: Option<&'a str>) -> MediaMetadata<'a> {
    let title = if track.title.is_empty() { track.file_name.as_str() } else { track.title.as_str() };
    MediaMetadata {
        title: Some(title),
        artist: track.artist.as_deref(),
        album: track.album.as_deref(),
        duration: track.duration.filter(|d| d.is_finite() && *d > 0.0).map(Duration::from_secs_f64),
        cover_url,
    }
}

/// file:// address (special characters such as spaces encoded).
fn file_url(path: &Path) -> String {
    let mut out = String::from("file://");
    for b in path.to_string_lossy().bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

fn playback(state: PlaybackState, progress: Option<MediaPosition>) -> MediaPlayback {
    match state {
        PlaybackState::Playing => MediaPlayback::Playing { progress },
        PlaybackState::Paused => MediaPlayback::Paused { progress },
        PlaybackState::Stopped => MediaPlayback::Stopped,
    }
}

fn create(app: &AppHandle) -> Result<MediaControls, String> {
    // Windows needs the program window to register with the system.
    #[cfg(windows)]
    let hwnd = {
        use tauri::Manager;
        app.get_webview_window("main").and_then(|w| w.hwnd().ok()).map(|h| h.0 as *mut std::ffi::c_void)
    };
    #[cfg(not(windows))]
    let hwnd = None;
    let config = PlatformConfig { display_name: "Pegel", dbus_name: "pegel", hwnd };
    let mut controls = MediaControls::new(config).map_err(|e| format!("{e:?}"))?;
    let handle = app.clone();
    controls
        .attach(move |event| {
            let action = match event {
                MediaControlEvent::Play => "play",
                MediaControlEvent::Pause => "pause",
                MediaControlEvent::Toggle => "toggle",
                MediaControlEvent::Next => "next",
                MediaControlEvent::Previous => "previous",
                MediaControlEvent::Stop => "stop",
                MediaControlEvent::Quit => "quit",
                _ => return, // Volume, seeking etc. stay with the system or in Pegel
            };
            let _ = handle.emit("media", action);
        })
        .map_err(|e| format!("{e:?}"))?;
    Ok(controls)
}
