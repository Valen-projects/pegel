//! Playback.
//!
//! A dedicated audio thread plays the tracks of the playlist. It receives commands from outside
//! (play, pause, next, seek …) and reports events back (state, position, track change, errors).
//!
//! Decoding:   Symphonia (MP3, FLAC, OGG/Vorbis, M4A/AAC/ALAC, WAV, AIFF) – through Rodio;
//!             Opus and WMA through FFmpeg (see ffmpeg.rs).
//! Resampling: rubato (FFT), if file and output device have different sample rates.
//! Output:     Rodio/cpal (on Linux through ALSA or PipeWire).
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

/// "Previous" jumps to the beginning of the track once this many seconds have been played.
const RESTART_THRESHOLD: f64 = 3.0;
/// How often the current position is reported.
const POSITION_INTERVAL: Duration = Duration::from_millis(200);
/// How often the audio thread checks (end of track, position, spectrum).
const TICK: Duration = Duration::from_millis(15);
/// How often the spectrum is reported (≈ 30 frames per second).
const SPECTRUM_INTERVAL: Duration = Duration::from_millis(30);

/// State of the playback.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaybackState {
    Playing,
    Paused,
    Stopped,
}

/// Messages of the audio thread.
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum PlayerEvent {
    /// The state has changed.
    State { state: PlaybackState, index: Option<u32> },
    /// A new track is playing – or has been loaded paused when resuming (`resumed`).
    TrackChanged { index: u32, track: Box<Track>, resumed: bool },
    /// Current position (seconds) and length of the track.
    Position { position: f64, duration: Option<f64> },
    /// A track could not be played (it is skipped).
    TrackFailed { index: u32, message: String },
    /// General error, e.g. no audio device.
    Error { message: String },
    /// Spectrum for the visualisation: bar heights 0.0 … 1.0, low → high.
    Spectrum { bands: Vec<f32> },
    /// Shuffle/repeat have changed.
    Modes { shuffle: bool, repeat: RepeatMode },
}

/// Where a track that does not exist as a file (e.g. `jellyfin://…`) really comes from.
pub enum Location {
    /// Local file (e.g. downloaded)
    File(std::path::PathBuf),
    /// Network address of the original file; `gain`: volume adjustment of the server (dB)
    Stream { url: String, gain: Option<f32> },
}

/// Finds the real source for a track with a pseudo path.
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

/// Controls the playback. Cheap to use – every call only sends a command to the audio thread.
pub struct Player {
    tx: Sender<Command>,
}

impl Player {
    /// Starts the audio thread. `on_event` is called for every message.
    pub fn spawn(on_event: impl Fn(PlayerEvent) + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("pegel-audio".into())
            .spawn(move || AudioThread::new(Box::new(on_event)).run(rx))
            .expect("audio thread could not be started");
        Self { tx }
    }

    fn send(&self, command: Command) {
        let _ = self.tx.send(command);
    }

    /// New playlist. A running playback is stopped.
    pub fn set_playlist(&self, tracks: Vec<Track>) {
        self.send(Command::SetPlaylist(tracks));
    }
    /// Edited playlist (reordered, extended, tracks removed). The playback continues; the
    /// current track is recognised by its `id`.
    pub fn update_playlist(&self, tracks: Vec<Track>) {
        self.send(Command::UpdatePlaylist(tracks));
    }
    /// Play track no. `index` (unplayable ones are skipped).
    pub fn play_index(&self, index: u32) {
        self.send(Command::PlayIndex(index));
    }
    /// Play: resume, restart or play the first track.
    pub fn play(&self) {
        self.send(Command::Play);
    }
    /// Pause (press again = continue).
    pub fn pause(&self) {
        self.send(Command::Pause);
    }
    /// Toggle play/pause (e.g. space bar).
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
    /// Seek to a fraction of the track (0.0 … 1.0).
    pub fn seek(&self, fraction: f64) {
        self.send(Command::Seek(fraction));
    }
    /// Seek forward (positive) or back (negative) by some seconds.
    pub fn seek_by(&self, seconds: f64) {
        self.send(Command::SeekBy(seconds));
    }
    /// Volume 0.0 … 1.0.
    pub fn set_volume(&self, volume: f32) {
        self.send(Command::SetVolume(volume));
    }
    /// Switch spectrum messages on or off (off = saves computing time, e.g. when the display is
    /// not visible). Default: off.
    pub fn set_spectrum(&self, enabled: bool) {
        self.send(Command::SetSpectrum(enabled));
    }
    /// Shuffle on/off.
    pub fn set_shuffle(&self, enabled: bool) {
        self.send(Command::SetShuffle(enabled));
    }
    /// Repeat: off, whole playlist or one track.
    pub fn set_repeat(&self, mode: RepeatMode) {
        self.send(Command::SetRepeat(mode));
    }
    /// Set the equalizer – takes effect immediately, also on the current track.
    pub fn set_equalizer(&self, settings: EqSettings) {
        self.send(Command::SetEqualizer(settings));
    }
    /// Balance left/right (-1 … 1).
    pub fn set_balance(&self, balance: f32) {
        self.send(Command::SetBalance(balance));
    }
    /// Source for tracks that are not files (Jellyfin …).
    pub fn set_resolver(&self, resolver: Resolver) {
        self.send(Command::SetResolver(resolver));
    }
    /// Even volume (ReplayGain) – takes effect immediately, also on the current track.
    pub fn set_replay_gain(&self, mode: ReplayGainMode) {
        self.send(Command::SetReplayGain(mode));
    }
    /// Prepare track `index` paused at `position` (seconds) – for resuming after startup. Play
    /// then continues from there.
    pub fn cue(&self, index: u32, position: f64) {
        self.send(Command::Cue(index, position));
    }
    /// Report track, state and position once more – for a user interface that has reloaded. The
    /// playback itself does not change.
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
// Audio thread
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Direction {
    Forward,
    Backward,
}

struct AudioThread {
    on_event: Box<dyn Fn(PlayerEvent) + Send>,
    /// Output device – only opened when something is played for the first time.
    device: Option<rodio::MixerDeviceSink>,
    /// The track currently playing.
    sink: Option<rodio::Player>,
    tracks: Vec<Track>,
    order: PlayOrder,
    repeat: RepeatMode,
    current: Option<usize>,
    /// If the current track was removed from the list, playback continues here.
    resume_at: Option<usize>,
    /// Length of the current track (also valid if it was removed from the list).
    playing_duration: Option<f64>,
    /// Start position when resuming: the decoder starts there, the output counts from 0.
    pos_offset: f64,
    state: PlaybackState,
    volume: f32,
    last_position: Instant,
    /// Listening buffer for the spectrum display.
    tap: SharedTap,
    /// Equalizer settings (apply to every track).
    eq: SharedEq,
    analyzer: Option<Analyzer>,
    last_spectrum: Instant,
    /// Even volume: setting and values of the current track.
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
            // If nothing is playing, the thread sleeps until a command arrives.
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
                // As in the classic players: play during playback starts over.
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
                // The analyzer is only needed once somebody is watching.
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
                self.apply_volume(); // "Automatic" depends on shuffle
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
                    // "resumed": the same track as before, no new history entry
                    self.emit(PlayerEvent::TrackChanged { index: index as u32, track: Box::new(track), resumed: true });
                }
                self.emit_state();
                self.emit_position();
            }
            Command::Shutdown => {}
        }
    }

    /// Regularly: detect the end of the track, report the position.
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
            // The track had been removed from the list: continue at its place.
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
            None => self.stop(), // End of the playlist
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
            // The current track was removed: it plays to the end, then playback continues with
            // the track that is now in its place.
            self.resume_at = old_index.map(|i| i.min(len.saturating_sub(1))).filter(|_| len > 0);
        } else if self.current.is_some() {
            self.resume_at = None;
        }
        self.emit_state();
    }

    fn take_resume(&mut self) -> Option<usize> {
        self.resume_at.take().filter(|&i| i < self.tracks.len())
    }

    /// Continue at the end/beginning of the playlist? (next/previous by hand)
    fn wraps(&self) -> bool {
        self.repeat != RepeatMode::Off
    }

    /// Play while stopped: the current track, otherwise the first one of the order.
    fn play_start(&mut self) {
        if let Some(start) = self.current.or_else(|| self.order.first()) {
            self.play_from(start, Direction::Forward);
        }
    }

    fn emit_modes(&self) {
        self.emit(PlayerEvent::Modes { shuffle: self.order.shuffle(), repeat: self.repeat });
    }

    /// Plays from `start`; unplayable tracks are skipped in `direction`.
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
            // Unplayable → try the next one in the same direction.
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

    /// Start a track. `start`: from this position (seconds), `paused`: only prepare it.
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

        // If the tags have no length, use the one from the decoder.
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
        // Resuming: move the decoder to the position (if that fails, simply start from the
        // beginning).
        self.pos_offset = 0.0;
        if let Some(at) = start.filter(|s| s.is_finite() && *s > 0.0) {
            let at = track.duration.map_or(at, |d| at.min((d - 1.0).max(0.0)));
            if source.try_seek(Duration::from_secs_f64(at)).is_ok() {
                self.pos_offset = at;
            }
        }

        let device = self.device.as_ref().expect("output device is open");
        let sink = rodio::Player::connect_new(device.mixer());
        sink.set_volume(self.output_volume());
        if let Ok(mut buf) = self.tap.lock() {
            buf.clear();
        }
        // Decoder → high-quality resampling to the rate of the output device → equalizer → tap
        // for the spectrum → output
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

    /// Audio source and ReplayGain values of a track – file, downloaded or stream.
    fn open_track(&self, track: &Track) -> Result<(TrackSource, Gains), String> {
        // Normal file – everything else has a scheme such as "jellyfin://"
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

    /// Volume slider × adjustment (ReplayGain) of the current track.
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
            self.pos_offset = 0.0; // Seeking sets the output to the real position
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
    /// No output device – no point in trying further.
    Output,
    /// File cannot be played – try the next track.
    Decode,
}

/// Audio source of a track (built-in decoder or FFmpeg).
type TrackSource = Box<dyn Source + Send>;

/// Opens a music file for playback (with seeking support).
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

/// Slider position (0 … 1) → gain. Quadratic, so that the slider feels more even (the ear hears
/// logarithmically).
fn loudness(volume: f32) -> f32 {
    volume * volume
}

/// Checks whether a file can be decoded and returns its length. (Helper for tests and example
/// programs – does not play anything.)
pub fn probe_decodable(path: &Path) -> Result<Option<f64>, String> {
    let decoder = open_source(path)?;
    Ok(decoder.total_duration().map(|d| d.as_secs_f64()))
}
