//! Medientasten (Play/Pause, Vor, Zurück, Stop) und Anzeige im System.
//!
//! Unter Linux meldet sich Pegel über die Standard-Schnittstelle für
//! Medienspieler (MPRIS) beim System an. Die Arbeitsfläche leitet dann die
//! Medientasten der Tastatur an Pegel weiter und zeigt den laufenden Titel
//! im eigenen Medien-Bedienfeld an.
//!
//! Die Lautstärke regelt Pegel bewusst nicht über die Tasten – die bleiben
//! für die Lautstärke des Computers.
//!
//! Die Tasten gehen als Ereignis "media" an die Oberfläche (dort wie ein
//! Klick auf den jeweiligen Knopf), damit sie sich genauso verhalten.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::Mutex;
use std::time::{Duration, Instant};

use pegel_core::{PlaybackState, PlayerEvent};
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};
use tauri::{AppHandle, Emitter};

pub struct MediaKeys {
    controls: Mutex<Option<MediaControls>>,
    /// Zuletzt gemeldeter Zustand und Position (Zeitpunkt, Sekunden).
    last: Mutex<(PlaybackState, Option<(Instant, f64)>)>,
}

impl MediaKeys {
    /// Beim System anmelden. Klappt das nicht (z. B. kein D-Bus), läuft Pegel
    /// einfach ohne Medientasten weiter.
    pub fn start(app: &AppHandle) -> Self {
        let controls = create(app)
            .map_err(|e| eprintln!("[pegel] Medientasten nicht verfügbar: {e}"))
            .ok();
        Self { controls: Mutex::new(controls), last: Mutex::new((PlaybackState::Stopped, None)) }
    }

    /// Ereignisse des Players ans System weitergeben.
    pub fn update(&self, event: &PlayerEvent) {
        let Ok(mut guard) = self.controls.lock() else { return };
        let Some(controls) = guard.as_mut() else { return };
        match event {
            PlayerEvent::TrackChanged { track, .. } => {
                let title = if track.title.is_empty() { track.file_name.as_str() } else { track.title.as_str() };
                let _ = controls.set_metadata(MediaMetadata {
                    title: Some(title),
                    artist: track.artist.as_deref(),
                    album: track.album.as_deref(),
                    duration: track.duration.filter(|d| d.is_finite() && *d > 0.0).map(Duration::from_secs_f64),
                    cover_url: None,
                });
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
                // Das System rechnet die Position selbst weiter. Nur melden,
                // wenn sie springt (Spulen, neuer Titel) – sonst nur merken.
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

fn playback(state: PlaybackState, progress: Option<MediaPosition>) -> MediaPlayback {
    match state {
        PlaybackState::Playing => MediaPlayback::Playing { progress },
        PlaybackState::Paused => MediaPlayback::Paused { progress },
        PlaybackState::Stopped => MediaPlayback::Stopped,
    }
}

fn create(app: &AppHandle) -> Result<MediaControls, String> {
    let config = PlatformConfig { display_name: "Pegel", dbus_name: "pegel", hwnd: None };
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
                _ => return, // Lautstärke, Spulen usw. bleiben beim System bzw. in Pegel
            };
            let _ = handle.emit("media", action);
        })
        .map_err(|e| format!("{e:?}"))?;
    Ok(controls)
}
