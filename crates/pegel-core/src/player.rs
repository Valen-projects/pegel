//! Wiedergabe.
//!
//! Ein eigener Audio-Thread spielt die Titel der Playlist ab. Von außen
//! bekommt er Befehle (Play, Pause, Vor, Spulen …) und meldet Ereignisse
//! zurück (Zustand, Position, Titelwechsel, Fehler).
//!
//! Decodieren: Symphonia (MP3, FLAC, OGG/Vorbis, M4A/AAC/ALAC, WAV, AIFF) – über Rodio;
//!             Opus und WMA über FFmpeg (siehe ffmpeg.rs).
//! Umrechnen: rubato (FFT), falls Datei und Ausgabegerät verschiedene Abtastraten haben.
//! Ausgabe:    Rodio/cpal (unter Linux über ALSA bzw. PipeWire).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

use rodio::{Decoder, Source};
use serde::Serialize;

use crate::eq::{self, EqSettings, Equalizer, SharedEq};
use crate::order::{PlayOrder, RepeatMode};
use crate::replaygain::{self, Gains, ReplayGainMode};
use crate::resample::Resample;
use crate::spectrum::{self, Analyzer, SharedTap, Tap};
use crate::tr;
use crate::track::Track;

/// "Zurück" springt an den Titelanfang, wenn schon so viele Sekunden gespielt wurden.
const RESTART_THRESHOLD: f64 = 3.0;
/// Wie oft die aktuelle Position gemeldet wird.
const POSITION_INTERVAL: Duration = Duration::from_millis(200);
/// Wie oft der Audio-Thread nachschaut (Titelende, Position, Spektrum).
const TICK: Duration = Duration::from_millis(15);
/// Wie oft das Spektrum gemeldet wird (≈ 30 Bilder pro Sekunde).
const SPECTRUM_INTERVAL: Duration = Duration::from_millis(30);

/// Zustand der Wiedergabe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaybackState {
    Playing,
    Paused,
    Stopped,
}

/// Meldungen des Audio-Threads.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PlayerEvent {
    /// Zustand hat sich geändert.
    State { state: PlaybackState, index: Option<u32> },
    /// Ein neuer Titel läuft – oder ist beim Fortsetzen pausiert geladen (`resumed`).
    TrackChanged { index: u32, track: Box<Track>, resumed: bool },
    /// Aktuelle Position (Sekunden) und Länge des Titels.
    Position { position: f64, duration: Option<f64> },
    /// Ein Titel ließ sich nicht abspielen (wird übersprungen).
    TrackFailed { index: u32, message: String },
    /// Allgemeiner Fehler, z. B. kein Audiogerät.
    Error { message: String },
    /// Spektrum für die Visualisierung: Balkenhöhen 0.0 … 1.0, tief → hoch.
    Spectrum { bands: Vec<f32> },
    /// Zufall/Wiederholen wurden geändert.
    Modes { shuffle: bool, repeat: RepeatMode },
}

/// Wo ein Titel, der nicht als Datei vorliegt (z. B. `jellyfin://…`), tatsächlich herkommt.
pub enum Location {
    /// Lokale Datei (z. B. heruntergeladen)
    File(std::path::PathBuf),
    /// Netzadresse der Originaldatei; `gain`: Lautstärke-Angleichung des Servers (dB)
    Stream { url: String, gain: Option<f32> },
}

/// Findet zu einem Titel mit Pseudo-Pfad die tatsächliche Quelle.
pub type Resolver = std::sync::Arc<dyn Fn(&Track) -> Result<Location, String> + Send + Sync>;

enum Command {
    SetResolver(Resolver),
    SetPlaylist(Vec<Track>),
    UpdatePlaylist(Vec<Track>),
    PlayIndex(u32),
    Play,
    Pause,
    TogglePause,
    Stop,
    Next,
    Previous,
    Seek(f64),
    SeekBy(f64),
    SetVolume(f32),
    SetSpectrum(bool),
    SetShuffle(bool),
    SetRepeat(RepeatMode),
    SetEqualizer(EqSettings),
    SetBalance(f32),
    SetReplayGain(ReplayGainMode),
    Cue(u32, f64),
    Announce,
    Shutdown,
}

/// Steuerung der Wiedergabe. Billig zu benutzen – jeder Aufruf schickt
/// nur einen Befehl an den Audio-Thread.
pub struct Player {
    tx: Sender<Command>,
}

impl Player {
    /// Startet den Audio-Thread. `on_event` wird für jede Meldung aufgerufen.
    pub fn spawn(on_event: impl Fn(PlayerEvent) + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("pegel-audio".into())
            .spawn(move || AudioThread::new(Box::new(on_event)).run(rx))
            .expect("Audio-Thread konnte nicht gestartet werden");
        Self { tx }
    }

    fn send(&self, command: Command) {
        let _ = self.tx.send(command);
    }

    /// Neue Playlist. Eine laufende Wiedergabe wird angehalten.
    pub fn set_playlist(&self, tracks: Vec<Track>) {
        self.send(Command::SetPlaylist(tracks));
    }
    /// Bearbeitete Playlist (umsortiert, ergänzt, Titel entfernt). Die
    /// Wiedergabe läuft weiter; der laufende Titel wird an seiner `id` erkannt.
    pub fn update_playlist(&self, tracks: Vec<Track>) {
        self.send(Command::UpdatePlaylist(tracks));
    }
    /// Titel Nr. `index` abspielen (unspielbare werden übersprungen).
    pub fn play_index(&self, index: u32) {
        self.send(Command::PlayIndex(index));
    }
    /// Play: fortsetzen, neu starten oder ersten Titel spielen.
    pub fn play(&self) {
        self.send(Command::Play);
    }
    /// Pause (nochmal drücken = weiter).
    pub fn pause(&self) {
        self.send(Command::Pause);
    }
    /// Play/Pause umschalten (z. B. Leertaste).
    pub fn toggle_pause(&self) {
        self.send(Command::TogglePause);
    }
    pub fn stop(&self) {
        self.send(Command::Stop);
    }
    pub fn next(&self) {
        self.send(Command::Next);
    }
    pub fn previous(&self) {
        self.send(Command::Previous);
    }
    /// Spulen auf einen Anteil des Titels (0.0 … 1.0).
    pub fn seek(&self, fraction: f64) {
        self.send(Command::Seek(fraction));
    }
    /// Um einige Sekunden vor (positiv) oder zurück (negativ) spulen.
    pub fn seek_by(&self, seconds: f64) {
        self.send(Command::SeekBy(seconds));
    }
    /// Lautstärke 0.0 … 1.0.
    pub fn set_volume(&self, volume: f32) {
        self.send(Command::SetVolume(volume));
    }
    /// Spektrum-Meldungen ein- oder ausschalten (aus = spart Rechenzeit,
    /// z. B. wenn die Anzeige nicht sichtbar ist). Standard: aus.
    pub fn set_spectrum(&self, enabled: bool) {
        self.send(Command::SetSpectrum(enabled));
    }
    /// Zufallswiedergabe ein/aus.
    pub fn set_shuffle(&self, enabled: bool) {
        self.send(Command::SetShuffle(enabled));
    }
    /// Wiederholen: aus, ganze Playlist oder ein Titel.
    pub fn set_repeat(&self, mode: RepeatMode) {
        self.send(Command::SetRepeat(mode));
    }
    /// Equalizer einstellen – wirkt sofort, auch auf den laufenden Titel.
    pub fn set_equalizer(&self, settings: EqSettings) {
        self.send(Command::SetEqualizer(settings));
    }
    /// Balance links/rechts (-1 … 1).
    pub fn set_balance(&self, balance: f32) {
        self.send(Command::SetBalance(balance));
    }
    /// Quelle für Titel, die keine Dateien sind (Jellyfin …).
    pub fn set_resolver(&self, resolver: Resolver) {
        self.send(Command::SetResolver(resolver));
    }
    /// Gleiche Lautstärke (ReplayGain) – wirkt sofort, auch auf den laufenden Titel.
    pub fn set_replay_gain(&self, mode: ReplayGainMode) {
        self.send(Command::SetReplayGain(mode));
    }
    /// Titel `index` pausiert an Stelle `position` (Sekunden) bereitlegen –
    /// zum Fortsetzen nach dem Start. Play spielt dann von dort weiter.
    pub fn cue(&self, index: u32, position: f64) {
        self.send(Command::Cue(index, position));
    }
    /// Titel, Zustand und Stelle noch einmal melden – für eine Oberfläche, die
    /// sich neu geladen hat. An der Wiedergabe ändert sich nichts.
    pub fn announce(&self) {
        self.send(Command::Announce);
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.send(Command::Shutdown);
    }
}

// ---------------------------------------------------------------------------
// Audio-Thread
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Direction {
    Forward,
    Backward,
}

struct AudioThread {
    on_event: Box<dyn Fn(PlayerEvent) + Send>,
    /// Ausgabegerät – wird erst beim ersten Abspielen geöffnet.
    device: Option<rodio::MixerDeviceSink>,
    /// Der aktuell spielende Titel.
    sink: Option<rodio::Player>,
    tracks: Vec<Track>,
    order: PlayOrder,
    repeat: RepeatMode,
    current: Option<usize>,
    /// Wurde der laufende Titel aus der Liste entfernt, geht es hier weiter.
    resume_at: Option<usize>,
    /// Länge des laufenden Titels (gilt auch, wenn er aus der Liste entfernt wurde).
    playing_duration: Option<f64>,
    /// Startstelle beim Fortsetzen: Der Decoder beginnt dort, die Ausgabe zählt ab 0.
    pos_offset: f64,
    state: PlaybackState,
    volume: f32,
    last_position: Instant,
    /// Mithör-Puffer für die Spektrum-Anzeige.
    tap: SharedTap,
    /// Equalizer-Einstellungen (gelten für jeden Titel).
    eq: SharedEq,
    analyzer: Option<Analyzer>,
    last_spectrum: Instant,
    /// Gleiche Lautstärke: Einstellung und Angaben des laufenden Titels.
    rg_mode: ReplayGainMode,
    rg_gains: Gains,
    resolver: Option<Resolver>,
}

impl AudioThread {
    fn new(on_event: Box<dyn Fn(PlayerEvent) + Send>) -> Self {
        Self {
            on_event,
            device: None,
            sink: None,
            tracks: Vec::new(),
            order: PlayOrder::new(),
            repeat: RepeatMode::Off,
            current: None,
            resume_at: None,
            playing_duration: None,
            pos_offset: 0.0,
            state: PlaybackState::Stopped,
            volume: 0.8,
            last_position: Instant::now(),
            tap: spectrum::shared_tap(),
            eq: eq::shared_eq(),
            analyzer: None,
            last_spectrum: Instant::now(),
            rg_mode: ReplayGainMode::default(),
            rg_gains: Gains::default(),
            resolver: None,
        }
    }

    fn run(mut self, rx: Receiver<Command>) {
        loop {
            // Läuft nichts, schläft der Thread, bis ein Befehl kommt.
            let received = if self.state == PlaybackState::Playing {
                rx.recv_timeout(TICK)
            } else {
                rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
            };
            match received {
                Ok(Command::Shutdown) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(command) => self.handle(command),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.tick();
        }
        self.stop_sink();
    }

    fn emit(&self, event: PlayerEvent) {
        (self.on_event)(event);
    }

    fn handle(&mut self, command: Command) {
        match command {
            Command::SetResolver(r) => self.resolver = Some(r),
            Command::SetPlaylist(tracks) => {
                self.stop();
                self.order.reset(tracks.len());
                self.tracks = tracks;
                self.current = None;
                self.resume_at = None;
                self.emit_state();
            }
            Command::UpdatePlaylist(tracks) => self.update_playlist(tracks),
            Command::PlayIndex(index) => {
                self.order.chosen(index as usize);
                self.play_from(index as usize, Direction::Forward);
            }
            Command::Play => match self.state {
                PlaybackState::Paused => self.resume(),
                // Wie bei den klassischen Playern: Play während der Wiedergabe startet neu.
                PlaybackState::Playing => self.seek_to(0.0),
                PlaybackState::Stopped => self.play_start(),
            },
            Command::Pause => match self.state {
                PlaybackState::Playing => self.pause(),
                PlaybackState::Paused => self.resume(),
                PlaybackState::Stopped => {}
            },
            Command::TogglePause => match self.state {
                PlaybackState::Playing => self.pause(),
                PlaybackState::Paused => self.resume(),
                PlaybackState::Stopped => self.play_start(),
            },
            Command::Stop => self.stop(),
            Command::Next => match self.current {
                Some(cur) => {
                    if let Some(next) = self.order.next(cur, self.wraps()) {
                        self.play_from(next, Direction::Forward);
                    }
                }
                None => match self.take_resume() {
                    Some(i) => self.play_from(i, Direction::Forward),
                    None => self.play_start(),
                },
            },
            Command::Previous => {
                if self.position() > RESTART_THRESHOLD && self.state != PlaybackState::Stopped {
                    self.seek_to(0.0);
                } else if let Some(prev) = self.current.and_then(|i| self.order.previous(i, self.wraps())) {
                    self.play_from(prev, Direction::Backward);
                } else if self.current.is_some() {
                    self.seek_to(0.0);
                }
            }
            Command::Seek(fraction) => {
                if let Some(duration) = self.current_duration() {
                    self.seek_to(fraction.clamp(0.0, 1.0) * duration);
                }
            }
            Command::SeekBy(seconds) => {
                if self.sink.is_some() {
                    let target = (self.position() + seconds).max(0.0);
                    let target = match self.current_duration() {
                        Some(d) => target.min((d - 0.5).max(0.0)),
                        None => target,
                    };
                    self.seek_to(target);
                }
            }
            Command::SetVolume(volume) => {
                self.volume = volume.clamp(0.0, 1.0);
                self.apply_volume();
            }
            Command::SetSpectrum(enabled) => {
                // Der Analyzer wird erst gebraucht, wenn jemand zuschaut.
                if enabled && self.analyzer.is_none() {
                    self.analyzer = Some(Analyzer::new());
                } else if !enabled {
                    self.analyzer = None;
                }
            }
            Command::SetShuffle(on) => {
                if on != self.order.shuffle() {
                    self.order.set_shuffle(on, self.current);
                }
                self.apply_volume(); // "Automatisch" hängt vom Zufall ab
                self.emit_modes();
            }
            Command::SetRepeat(mode) => {
                self.repeat = mode;
                self.emit_modes();
            }
            Command::SetEqualizer(settings) => self.eq.set(settings),
            Command::SetBalance(balance) => self.eq.set_balance(balance),
            Command::SetReplayGain(mode) => {
                self.rg_mode = mode;
                self.apply_volume();
            }
            Command::Cue(index, position) => {
                let index = index as usize;
                if index < self.tracks.len() && self.state == PlaybackState::Stopped {
                    let _ = self.start_track_at(index, Some(position), true);
                }
            }
            Command::Announce => {
                let playing = self.sink.is_some().then_some(self.current).flatten();
                if let Some((index, track)) = playing.and_then(|i| Some((i, self.tracks.get(i)?.clone()))) {
                    // "resumed": derselbe Titel wie zuvor, kein neuer Eintrag im Verlauf
                    self.emit(PlayerEvent::TrackChanged { index: index as u32, track: Box::new(track), resumed: true });
                }
                self.emit_state();
                self.emit_position();
            }
            Command::Shutdown => {}
        }
    }

    /// Regelmäßig: Titelende erkennen, Position melden.
    fn tick(&mut self) {
        if self.state != PlaybackState::Playing {
            return;
        }
        let finished = self.sink.as_ref().is_some_and(|s| s.empty());
        if finished {
            self.on_track_finished();
        } else if self.last_position.elapsed() >= POSITION_INTERVAL {
            self.emit_position();
        }
        if self.state == PlaybackState::Playing && self.last_spectrum.elapsed() >= SPECTRUM_INTERVAL {
            self.emit_spectrum();
        }
    }

    fn emit_spectrum(&mut self) {
        self.last_spectrum = Instant::now();
        let Some(analyzer) = self.analyzer.as_mut() else { return };
        if let Some(bands) = analyzer.analyze_tap(&self.tap) {
            self.emit(PlayerEvent::Spectrum { bands });
        }
    }

    fn on_track_finished(&mut self) {
        let Some(cur) = self.current else {
            // Der Titel war aus der Liste entfernt worden: an seiner Stelle weiter.
            match self.take_resume() {
                Some(i) => self.play_from(i, Direction::Forward),
                None if self.repeat == RepeatMode::All && !self.tracks.is_empty() => self.play_start(),
                None => self.stop(),
            }
            return;
        };
        if self.repeat == RepeatMode::One {
            self.play_from(cur, Direction::Forward);
            return;
        }
        match self.order.next(cur, self.repeat == RepeatMode::All) {
            Some(next) => self.play_from(next, Direction::Forward),
            None => self.stop(), // Ende der Playlist
        }
    }

    fn update_playlist(&mut self, tracks: Vec<Track>) {
        let current_id = self.current.and_then(|i| self.tracks.get(i)).map(|t| t.id);
        let old_index = self.current;
        let old_ids: Vec<u32> = self.tracks.iter().map(|t| t.id).collect();
        self.tracks = tracks;
        let new_pos = |id: u32| self.tracks.iter().position(|t| t.id == id);
        self.current = current_id.and_then(new_pos);
        let mapping: Vec<Option<usize>> = old_ids.iter().map(|&id| new_pos(id)).collect();
        let len = self.tracks.len();
        self.order.remap(|i| mapping.get(i).copied().flatten(), len, self.current);
        if self.current.is_none() && self.sink.is_some() {
            // Laufender Titel wurde entfernt: Er spielt zu Ende, danach geht es
            // mit dem Titel weiter, der jetzt an seiner Stelle steht.
            self.resume_at = old_index.map(|i| i.min(len.saturating_sub(1))).filter(|_| len > 0);
        } else if self.current.is_some() {
            self.resume_at = None;
        }
        self.emit_state();
    }

    fn take_resume(&mut self) -> Option<usize> {
        self.resume_at.take().filter(|&i| i < self.tracks.len())
    }

    /// Am Ende/Anfang der Playlist weitermachen? (Vor/Zurück per Hand)
    fn wraps(&self) -> bool {
        self.repeat != RepeatMode::Off
    }

    /// Play im gestoppten Zustand: aktuellen Titel, sonst den ersten der Reihenfolge.
    fn play_start(&mut self) {
        if let Some(start) = self.current.or_else(|| self.order.first()) {
            self.play_from(start, Direction::Forward);
        }
    }

    fn emit_modes(&self) {
        self.emit(PlayerEvent::Modes { shuffle: self.order.shuffle(), repeat: self.repeat });
    }

    /// Spielt ab `start`; unspielbare Titel werden in `direction` übersprungen.
    fn play_from(&mut self, start: usize, direction: Direction) {
        let count = self.tracks.len();
        if count == 0 || start >= count {
            return;
        }
        let mut index = start;
        for _ in 0..count {
            match self.start_track_at(index, None, false) {
                Ok(()) => return,
                Err(TrackError::Output) => return,
                Err(TrackError::Decode) => {}
            }
            // Unspielbar → in derselben Richtung den nächsten probieren.
            let wrap = self.wraps();
            let step = match direction {
                Direction::Forward => self.order.next(index, wrap),
                Direction::Backward => self.order.previous(index, wrap),
            };
            match step {
                Some(i) => index = i,
                None => break,
            }
        }
        self.stop();
    }

    /// Titel starten. `start`: ab dieser Stelle (Sekunden), `paused`: nur bereitlegen.
    fn start_track_at(&mut self, index: usize, start: Option<f64>, paused: bool) -> Result<(), TrackError> {
        self.ensure_output().map_err(|_| TrackError::Output)?;
        self.stop_sink();

        let mut track = self.tracks[index].clone();
        let opened = self.open_track(&track);
        let mut source = match opened {
            Ok((source, gains)) => {
                self.rg_gains = gains;
                source
            }
            Err(message) => {
                self.current = Some(index);
                self.emit(PlayerEvent::TrackFailed { index: index as u32, message });
                return Err(TrackError::Decode);
            }
        };

        // Fehlt die Länge aus den Tags, die des Decoders nehmen.
        if track.duration.is_none() {
            track.duration = source.total_duration().map(|d| d.as_secs_f64());
            self.tracks[index].duration = track.duration;
        }
        if track.channels.is_none() {
            track.channels = u8::try_from(source.channels().get()).ok();
        }
        if track.sample_rate.is_none() {
            track.sample_rate = Some(source.sample_rate().get());
        }
        self.tracks[index].channels = track.channels;
        self.tracks[index].sample_rate = track.sample_rate;
        // Fortsetzen: Decoder an die Stelle setzen (klappt das nicht, eben von vorn).
        self.pos_offset = 0.0;
        if let Some(at) = start.filter(|s| s.is_finite() && *s > 0.0) {
            let at = track.duration.map_or(at, |d| at.min((d - 1.0).max(0.0)));
            if source.try_seek(Duration::from_secs_f64(at)).is_ok() {
                self.pos_offset = at;
            }
        }

        let device = self.device.as_ref().expect("Ausgabegerät ist geöffnet");
        let sink = rodio::Player::connect_new(device.mixer());
        sink.set_volume(self.output_volume());
        if let Ok(mut buf) = self.tap.lock() {
            buf.clear();
        }
        // Decoder → hochwertige Umrechnung auf die Rate des Ausgabegeräts → Equalizer
        // → Mithören fürs Spektrum → Ausgabe
        let resampled = Resample::new(source, device.config().sample_rate());
        let equalized = Equalizer::new(resampled, self.eq.clone());
        sink.append(Tap::new(equalized, self.tap.clone()));
        if paused {
            sink.pause();
        } else {
            sink.play();
        }

        self.sink = Some(sink);
        self.playing_duration = track.duration;
        self.current = Some(index);
        self.emit(PlayerEvent::TrackChanged { index: index as u32, track: Box::new(track), resumed: paused });
        self.set_state(if paused { PlaybackState::Paused } else { PlaybackState::Playing });
        self.emit_position();
        Ok(())
    }

    /// Tonquelle und ReplayGain-Angaben eines Titels – Datei, heruntergeladen oder Stream.
    fn open_track(&self, track: &Track) -> Result<(TrackSource, Gains), String> {
        // Normale Datei – alles andere hat ein Schema wie "jellyfin://"
        if !track.path.to_string_lossy().contains("://") {
            return Ok((open_source(&track.path)?, replaygain::read(&track.path)));
        }
        let resolver = self.resolver.as_ref().ok_or_else(|| tr!("Diese Quelle ist nicht verbunden."))?;
        match resolver(track)? {
            Location::File(path) => Ok((open_source(&path)?, replaygain::read(&path))),
            Location::Stream { url, gain } => {
                let known = match (track.channels, track.sample_rate) {
                    (Some(c), Some(r)) => Some(crate::ffmpeg::StreamInfo { channels: c as u16, sample_rate: r, duration: track.duration }),
                    _ => None,
                };
                let gains = Gains { track_gain: gain, ..Default::default() };
                Ok((Box::new(crate::ffmpeg::FfmpegSource::open_url(&url, known, track.duration)?), gains))
            }
        }
    }

    /// Lautstärke-Regler × Angleichung (ReplayGain) des laufenden Titels.
    fn output_volume(&self) -> f32 {
        loudness(self.volume) * self.rg_mode.factor(&self.rg_gains, self.order.shuffle())
    }

    fn apply_volume(&self) {
        if let Some(sink) = &self.sink {
            sink.set_volume(self.output_volume());
        }
    }

    fn ensure_output(&mut self) -> Result<(), ()> {
        if self.device.is_some() {
            return Ok(());
        }
        match rodio::DeviceSinkBuilder::open_default_sink() {
            Ok(mut device) => {
                device.log_on_drop(false);
                self.device = Some(device);
                Ok(())
            }
            Err(e) => {
                self.emit(PlayerEvent::Error {
                    message: tr!("Kein Audio-Ausgabegerät gefunden ({e}).", e = e),
                });
                self.set_state(PlaybackState::Stopped);
                Err(())
            }
        }
    }

    fn pause(&mut self) {
        if let Some(sink) = &self.sink {
            sink.pause();
            self.set_state(PlaybackState::Paused);
            self.emit_position();
        }
    }

    fn resume(&mut self) {
        if let Some(sink) = &self.sink {
            sink.play();
            self.set_state(PlaybackState::Playing);
        }
    }

    fn stop(&mut self) {
        self.stop_sink();
        if self.state != PlaybackState::Stopped {
            self.set_state(PlaybackState::Stopped);
        }
        self.emit(PlayerEvent::Position { position: 0.0, duration: self.current_duration() });
    }

    fn stop_sink(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
    }

    fn seek_to(&mut self, seconds: f64) {
        if let Some(sink) = &self.sink {
            self.pos_offset = 0.0; // Spulen setzt die Ausgabe auf die echte Stelle
            if let Err(e) = sink.try_seek(Duration::from_secs_f64(seconds.max(0.0))) {
                self.emit(PlayerEvent::Error { message: tr!("Spulen nicht möglich ({e}).", e = e) });
            }
            self.emit_position();
        }
    }

    fn position(&self) -> f64 {
        self.sink.as_ref().map_or(0.0, |s| self.pos_offset + s.get_pos().as_secs_f64())
    }

    fn current_duration(&self) -> Option<f64> {
        if self.sink.is_some() {
            return self.playing_duration;
        }
        self.current.and_then(|i| self.tracks.get(i)).and_then(|t| t.duration)
    }

    fn set_state(&mut self, state: PlaybackState) {
        self.state = state;
        self.emit_state();
    }

    fn emit_state(&self) {
        self.emit(PlayerEvent::State {
            state: self.state,
            index: self.current.map(|i| i as u32),
        });
    }

    fn emit_position(&mut self) {
        self.last_position = Instant::now();
        self.emit(PlayerEvent::Position {
            position: self.position(),
            duration: self.current_duration(),
        });
    }
}

enum TrackError {
    /// Kein Ausgabegerät – Weiterprobieren sinnlos.
    Output,
    /// Datei nicht abspielbar – nächsten Titel versuchen.
    Decode,
}

/// Tonquelle eines Titels (eingebauter Decoder oder FFmpeg).
type TrackSource = Box<dyn Source + Send>;

/// Öffnet eine Musikdatei zum Abspielen (mit Spul-Unterstützung).
fn open_source(path: &Path) -> Result<TrackSource, String> {
    if crate::ffmpeg::handles(path) {
        return Ok(Box::new(crate::ffmpeg::FfmpegSource::open(path)?));
    }
    Ok(Box::new(open_decoder(path)?))
}

fn open_decoder(path: &Path) -> Result<Decoder<BufReader<File>>, String> {
    let file = File::open(path).map_err(|e| tr!("Datei nicht lesbar ({e})", e = e))?;
    let len = file.metadata().map_err(|e| e.to_string())?.len();
    let mut builder = Decoder::builder()
        .with_data(BufReader::new(file))
        .with_byte_len(len)
        .with_seekable(true);
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        builder = builder.with_hint(&ext.to_lowercase());
    }
    builder.build().map_err(|e| tr!("Format nicht abspielbar ({e})", e = e))
}

/// Regler-Stellung (0 … 1) → Verstärkung. Quadratisch, damit sich der Regler
/// gleichmäßiger anfühlt (das Ohr hört logarithmisch).
fn loudness(volume: f32) -> f32 {
    volume * volume
}

/// Prüft, ob sich eine Datei decodieren lässt, und liefert ihre Länge.
/// (Hilfe für Tests und Beispielprogramme – spielt nichts ab.)
pub fn probe_decodable(path: &Path) -> Result<Option<f64>, String> {
    let decoder = open_source(path)?;
    Ok(decoder.total_duration().map(|d| d.as_secs_f64()))
}
