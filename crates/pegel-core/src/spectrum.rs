//! Spektrum-Analyse für die Visualisierung.
//!
//! Zwei Teile:
//! - [`Tap`] hängt sich zwischen Decoder und Ausgabe, mischt die Kanäle zu
//!   Mono und legt die letzten Samples in einem gemeinsamen Puffer ab.
//!   Der Ton selbst geht unverändert weiter.
//! - [`Analyzer`] macht daraus per FFT eine Handvoll Balken (0.0 … 1.0),
//!   logarithmisch verteilt von tiefen zu hohen Frequenzen.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, SampleRate, Source};
use rustfft::num_complex::Complex;
use rustfft::{Fft, FftPlanner};

/// Anzahl der Samples pro Analyse (≈ 46 ms bei 44,1 kHz).
pub const FFT_SIZE: usize = 2048;
/// Anzahl der Balken.
pub const BAND_COUNT: usize = 20;

/// Tiefste und höchste dargestellte Frequenz.
const MIN_FREQ: f32 = 40.0;
const MAX_FREQ: f32 = 16_000.0;
/// Lautstärke-Bereich der Balken in dB: unten = leer, oben = voll.
const FLOOR_DB: f32 = -66.0;
const CEIL_DB: f32 = -6.0;
/// Höhen werden etwas angehoben (dB pro Oktave über/unter 1 kHz),
/// sonst wirken die rechten Balken bei normaler Musik fast immer leer.
const TILT_DB_PER_OCTAVE: f32 = 3.0;

/// So viele Samples sammelt der Tap, bevor er den gemeinsamen Puffer sperrt.
const TAP_CHUNK: usize = 256;

// ---------------------------------------------------------------------------
// Gemeinsamer Puffer
// ---------------------------------------------------------------------------

/// Die zuletzt gespielten Mono-Samples (Ringpuffer).
pub struct TapBuffer {
    samples: Vec<f32>,
    /// Schreibposition im Ring.
    write: usize,
    /// Wie viele Samples insgesamt hineingeschrieben wurden (gekappt).
    filled: usize,
    sample_rate: u32,
}

impl TapBuffer {
    fn new() -> Self {
        Self { samples: vec![0.0; FFT_SIZE], write: 0, filled: 0, sample_rate: 44_100 }
    }

    fn push(&mut self, chunk: &[f32], sample_rate: u32) {
        self.sample_rate = sample_rate;
        for &s in chunk {
            self.samples[self.write] = s;
            self.write = (self.write + 1) % FFT_SIZE;
        }
        self.filled = (self.filled + chunk.len()).min(FFT_SIZE);
    }

    /// Puffer leeren (Titelwechsel, Spulen).
    pub fn clear(&mut self) {
        self.samples.fill(0.0);
        self.write = 0;
        self.filled = 0;
    }

    /// Kopiert die letzten FFT_SIZE Samples in zeitlicher Reihenfolge.
    fn snapshot(&self, out: &mut [f32]) -> bool {
        if self.filled < FFT_SIZE {
            return false;
        }
        let (newer, older) = self.samples.split_at(self.write);
        out[..older.len()].copy_from_slice(older);
        out[older.len()..].copy_from_slice(newer);
        true
    }
}

pub type SharedTap = Arc<Mutex<TapBuffer>>;

pub fn shared_tap() -> SharedTap {
    Arc::new(Mutex::new(TapBuffer::new()))
}

// ---------------------------------------------------------------------------
// Tap: Klangquelle, die mithört
// ---------------------------------------------------------------------------

pub struct Tap<S> {
    inner: S,
    shared: SharedTap,
    local: Vec<f32>,
    frame_sum: f32,
    frame_pos: u16,
}

impl<S: Source> Tap<S> {
    pub fn new(inner: S, shared: SharedTap) -> Self {
        Self { inner, shared, local: Vec::with_capacity(TAP_CHUNK * 4), frame_sum: 0.0, frame_pos: 0 }
    }

    fn flush(&mut self) {
        // Nie auf den Puffer warten – die Wiedergabe hat Vorrang.
        if let Ok(mut buf) = self.shared.try_lock() {
            buf.push(&self.local, self.inner.sample_rate().get());
            self.local.clear();
        } else if self.local.len() > FFT_SIZE {
            // Puffer lange gesperrt: älteste Samples verwerfen.
            self.local.drain(..self.local.len() - FFT_SIZE);
        }
    }
}

impl<S: Source> Iterator for Tap<S> {
    type Item = rodio::Sample;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.inner.next()?;
        let channels = self.inner.channels().get().max(1);
        self.frame_sum += sample;
        self.frame_pos += 1;
        if self.frame_pos >= channels {
            self.local.push(self.frame_sum / channels as f32);
            self.frame_sum = 0.0;
            self.frame_pos = 0;
            if self.local.len() >= TAP_CHUNK {
                self.flush();
            }
        }
        Some(sample)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<S: Source> Source for Tap<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }
    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }
    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.local.clear();
        self.frame_sum = 0.0;
        self.frame_pos = 0;
        if let Ok(mut buf) = self.shared.lock() {
            buf.clear();
        }
        self.inner.try_seek(pos)
    }
}

// ---------------------------------------------------------------------------
// Analyse
// ---------------------------------------------------------------------------

pub struct Analyzer {
    fft: Arc<dyn Fft<f32>>,
    window: Vec<f32>,
    window_sum: f32,
    samples: Vec<f32>,
    buffer: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer {
    pub fn new() -> Self {
        let fft = FftPlanner::new().plan_fft_forward(FFT_SIZE);
        // Hann-Fenster: verhindert "Verschmieren" zwischen den Frequenzen.
        let window: Vec<f32> = (0..FFT_SIZE)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos())
            .collect();
        let window_sum = window.iter().sum();
        let scratch = vec![Complex::default(); fft.get_inplace_scratch_len()];
        Self {
            fft,
            window,
            window_sum,
            samples: vec![0.0; FFT_SIZE],
            buffer: vec![Complex::default(); FFT_SIZE],
            scratch,
        }
    }

    /// Balken aus dem gemeinsamen Puffer. `None`, wenn noch zu wenig Ton da ist.
    pub fn analyze_tap(&mut self, tap: &SharedTap) -> Option<Vec<f32>> {
        let sample_rate = {
            let buf = tap.lock().ok()?;
            if !buf.snapshot(&mut self.samples) {
                return None;
            }
            buf.sample_rate
        };
        let samples = std::mem::take(&mut self.samples);
        let bands = self.analyze(&samples, sample_rate);
        self.samples = samples;
        Some(bands)
    }

    /// Balken (je 0.0 … 1.0) für genau FFT_SIZE Mono-Samples.
    pub fn analyze(&mut self, samples: &[f32], sample_rate: u32) -> Vec<f32> {
        assert_eq!(samples.len(), FFT_SIZE);
        for ((c, &s), &w) in self.buffer.iter_mut().zip(samples).zip(&self.window) {
            *c = Complex::new(s * w, 0.0);
        }
        self.fft.process_with_scratch(&mut self.buffer, &mut self.scratch);

        let bin_hz = sample_rate as f32 / FFT_SIZE as f32;
        let nyquist_bin = FFT_SIZE / 2;
        let max_freq = MAX_FREQ.min(sample_rate as f32 / 2.0);
        let ratio = (max_freq / MIN_FREQ).powf(1.0 / BAND_COUNT as f32);
        // Amplitude so normieren, dass ein voller Sinus ≈ 0 dB ergibt.
        let scale = 2.0 / self.window_sum;

        (0..BAND_COUNT)
            .map(|band| {
                let lo_hz = MIN_FREQ * ratio.powi(band as i32);
                let hi_hz = lo_hz * ratio;
                let lo = ((lo_hz / bin_hz).floor() as usize).clamp(1, nyquist_bin - 1);
                let hi = ((hi_hz / bin_hz).ceil() as usize).clamp(lo + 1, nyquist_bin);
                let peak = self.buffer[lo..hi].iter().map(|c| c.norm()).fold(0.0f32, f32::max);
                let center = (lo_hz * hi_hz).sqrt();
                let db = 20.0 * (peak * scale).max(1e-9).log10()
                    + TILT_DB_PER_OCTAVE * (center / 1000.0).log2();
                ((db - FLOOR_DB) / (CEIL_DB - FLOOR_DB)).clamp(0.0, 1.0)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(freq: f32, amp: f32, rate: u32) -> Vec<f32> {
        (0..FFT_SIZE)
            .map(|i| amp * (2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin())
            .collect()
    }

    fn loudest(bands: &[f32]) -> usize {
        bands.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap().0
    }

    #[test]
    fn silence_gives_empty_bars() {
        let bands = Analyzer::new().analyze(&vec![0.0; FFT_SIZE], 44_100);
        assert_eq!(bands.len(), BAND_COUNT);
        assert!(bands.iter().all(|&b| b == 0.0));
    }

    #[test]
    fn low_and_high_tones_land_left_and_right() {
        let mut a = Analyzer::new();
        let low = a.analyze(&sine(100.0, 0.5, 44_100), 44_100);
        let high = a.analyze(&sine(8_000.0, 0.5, 44_100), 44_100);
        assert!(loudest(&low) < 5, "100 Hz in Balken {}", loudest(&low));
        assert!(loudest(&high) > 15, "8 kHz in Balken {}", loudest(&high));
        assert!(low[loudest(&low)] > 0.6);
        // weit entfernte Balken bleiben leer
        assert!(low[BAND_COUNT - 1] < 0.1);
    }

    #[test]
    fn tap_mixes_to_mono_and_passes_sound_through() {
        // Stereo: links 1.0, rechts 0.0 → Mono 0.5
        let data: Vec<f32> = (0..FFT_SIZE * 2).map(|i| if i % 2 == 0 { 1.0 } else { 0.0 }).collect();
        let source = rodio::buffer::SamplesBuffer::new(
            ChannelCount::new(2).unwrap(),
            SampleRate::new(48_000).unwrap(),
            data.clone(),
        );
        let shared = shared_tap();
        let passed: Vec<f32> = Tap::new(source, shared.clone()).collect();
        assert_eq!(passed, data);
        let mut out = vec![0.0; FFT_SIZE];
        let buf = shared.lock().unwrap();
        assert!(buf.snapshot(&mut out));
        assert_eq!(buf.sample_rate, 48_000);
        assert!(out.iter().all(|&s| (s - 0.5).abs() < 1e-6));
    }
}
