//! Equalizer: 10 frequency bands plus preamp.
//!
//! Each band is a "bell filter" (peaking EQ after R. Bristow-Johnson, Audio EQ Cookbook), about
//! one octave wide. The filter sits as a sound source between decoder and output
//! ([`Equalizer`]); the settings arrive through [`SharedEq`] and take effect immediately, even
//! in the middle of a track.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, SampleRate, Source};
use serde::{Deserialize, Serialize};

/// Centre frequencies of the bands in Hz.
pub const BAND_FREQS: [f32; BAND_COUNT] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
pub const BAND_COUNT: usize = 10;
/// Control range in dB (for bands and preamp).
pub const MAX_DB: f32 = 12.0;
/// Q ≈ one octave of bandwidth.
const Q: f32 = 1.41;
/// More channels are not filtered (practically never happens with music files).
const MAX_CHANNELS: usize = 8;

/// Settings of the equalizer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EqSettings {
    pub enabled: bool,
    /// Preamp in dB.
    pub preamp: f32,
    /// Gain per band in dB, low → high.
    pub bands: [f32; BAND_COUNT],
}

impl Default for EqSettings {
    fn default() -> Self {
        Self { enabled: false, preamp: 0.0, bands: [0.0; BAND_COUNT] }
    }
}

impl EqSettings {
    /// Clamp the values to the allowed range.
    pub fn clamped(mut self) -> Self {
        let fix = |v: f32| if v.is_finite() { v.clamp(-MAX_DB, MAX_DB) } else { 0.0 };
        self.preamp = fix(self.preamp);
        for b in &mut self.bands {
            *b = fix(*b);
        }
        self
    }
}

// ---------------------------------------------------------------------------
// Shared settings
// ---------------------------------------------------------------------------

pub struct EqShared {
    settings: Mutex<EqSettings>,
    /// Incremented with every change – this tells the filter that it has to recalculate.
    version: AtomicU64,
    /// Balance left/right (-1 … 1) as f32 bits – also works while the EQ is off.
    balance: AtomicU32,
}

pub type SharedEq = Arc<EqShared>;

pub fn shared_eq() -> SharedEq {
    Arc::new(EqShared {
        settings: Mutex::new(EqSettings::default()),
        version: AtomicU64::new(1),
        balance: AtomicU32::new(0f32.to_bits()),
    })
}

impl EqShared {
    pub fn set(&self, settings: EqSettings) {
        if let Ok(mut s) = self.settings.lock() {
            *s = settings.clamped();
        }
        self.version.fetch_add(1, Ordering::Release);
    }

    /// Balance: -1 = left only, 0 = centre, 1 = right only.
    pub fn set_balance(&self, balance: f32) {
        let b = if balance.is_finite() { balance.clamp(-1.0, 1.0) } else { 0.0 };
        self.balance.store(b.to_bits(), Ordering::Relaxed);
    }

    pub fn balance(&self) -> f32 {
        f32::from_bits(self.balance.load(Ordering::Relaxed))
    }

    pub fn get(&self) -> EqSettings {
        self.settings.lock().map(|s| *s).unwrap_or_default()
    }
}

// ---------------------------------------------------------------------------
// Filter
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Biquad {
    /// Bell filter: raises/lowers by `gain_db` around `freq`.
    fn peaking(freq: f32, gain_db: f32, sample_rate: f32) -> Self {
        let a = 10f32.powf(gain_db / 40.0);
        let w0 = 2.0 * std::f32::consts::PI * freq / sample_rate;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * Q);
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: (-2.0 * cos) / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: (-2.0 * cos) / a0,
            a2: (1.0 - alpha / a) / a0,
        }
    }
}

/// State of one filter for one channel (transposed direct form II).
#[derive(Clone, Copy, Default)]
struct State {
    z1: f32,
    z2: f32,
}

impl State {
    #[inline]
    fn process(&mut self, f: &Biquad, x: f32) -> f32 {
        let y = f.b0 * x + self.z1;
        self.z1 = f.b1 * x - f.a1 * y + self.z2;
        self.z2 = f.b2 * x - f.a2 * y;
        y
    }
}

/// The actual calculation – independent of rodio so that it can be tested.
struct Processor {
    /// Fixed slot per band; `None` = band is at 0 dB (skipped).
    filters: [Option<Biquad>; BAND_COUNT],
    /// [channel][band]
    states: Vec<[State; BAND_COUNT]>,
    gain: f32,
    enabled: bool,
}

impl Processor {
    fn new() -> Self {
        Self { filters: [None; BAND_COUNT], states: Vec::new(), gain: 1.0, enabled: false }
    }

    fn configure(&mut self, settings: &EqSettings, sample_rate: u32) {
        let rate = sample_rate as f32;
        self.enabled = settings.enabled;
        self.gain = 10f32.powf(settings.preamp / 20.0);
        // Skip bands at 0 dB and frequencies too close to half the sample rate. The filter
        // state is kept – otherwise there would be clicks when moving a slider.
        for (i, (f, g)) in BAND_FREQS.iter().zip(settings.bands.iter()).enumerate() {
            let active = g.abs() > 0.01 && *f < rate * 0.45;
            self.filters[i] = active.then(|| Biquad::peaking(*f, *g, rate));
        }
    }

    fn reset(&mut self) {
        for ch in &mut self.states {
            ch.iter_mut().for_each(|s| *s = State::default());
        }
    }

    #[inline]
    fn process(&mut self, channel: usize, x: f32) -> f32 {
        if !self.enabled || channel >= MAX_CHANNELS {
            return x;
        }
        if channel >= self.states.len() {
            self.states.resize(channel + 1, [State::default(); BAND_COUNT]);
        }
        let states = &mut self.states[channel];
        let mut y = x * self.gain;
        for (f, s) in self.filters.iter().zip(states.iter_mut()) {
            match f {
                Some(f) => y = s.process(f, y),
                None => *s = State::default(),
            }
        }
        // Catch clipping (with strong boosts).
        y.clamp(-1.0, 1.0)
    }
}

/// Balance → gain [left, right]. The side you move towards stays equally loud, the other one
/// gets quieter.
fn pan_gains(balance: f32) -> [f32; 2] {
    [(1.0 - balance).min(1.0), (1.0 + balance).min(1.0)]
}

/// Sound source with equalizer.
pub struct Equalizer<S> {
    inner: S,
    shared: SharedEq,
    version: u64,
    sample_rate: u32,
    channel: usize,
    processor: Processor,
    /// Left/right gain from the balance (stereo only).
    pan: [f32; 2],
}

impl<S: Source> Equalizer<S> {
    pub fn new(inner: S, shared: SharedEq) -> Self {
        let sample_rate = inner.sample_rate().get();
        let mut processor = Processor::new();
        processor.configure(&shared.get(), sample_rate);
        let version = shared.version.load(Ordering::Acquire);
        let pan = pan_gains(shared.balance());
        Self { inner, shared, version, sample_rate, channel: 0, processor, pan }
    }

    /// At the start of each frame: apply new settings or a new sample rate.
    fn refresh(&mut self) {
        self.pan = pan_gains(self.shared.balance());
        let version = self.shared.version.load(Ordering::Acquire);
        let rate = self.inner.sample_rate().get();
        if version != self.version || rate != self.sample_rate {
            // Never wait for the settings – rather take them in the next frame.
            if let Ok(settings) = self.shared.settings.try_lock() {
                let settings = *settings;
                self.version = version;
                self.sample_rate = rate;
                self.processor.configure(&settings, rate);
            }
        }
    }
}

impl<S: Source> Iterator for Equalizer<S> {
    type Item = rodio::Sample;

    fn next(&mut self) -> Option<Self::Item> {
        if self.channel == 0 {
            self.refresh();
        }
        let x = self.inner.next()?;
        let mut y = self.processor.process(self.channel, x);
        let channels = self.inner.channels().get() as usize;
        if channels == 2 {
            y *= self.pan[self.channel];
        }
        self.channel = (self.channel + 1) % channels.max(1);
        Some(y)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.inner.size_hint()
    }
}

impl<S: Source> Source for Equalizer<S> {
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
        self.processor.reset();
        self.channel = 0;
        self.inner.try_seek(pos)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 44_100;

    /// Level (RMS) of a sine after the equalizer, once settled.
    fn level(freq: f32, settings: EqSettings) -> f32 {
        let mut p = Processor::new();
        p.configure(&settings, RATE);
        let n = RATE as usize; // 1 s
        let mut sum = 0.0;
        for i in 0..n {
            let x = 0.1 * (2.0 * std::f32::consts::PI * freq * i as f32 / RATE as f32).sin();
            let y = p.process(0, x);
            if i > n / 2 {
                sum += y * y;
            }
        }
        (sum / (n / 2) as f32).sqrt()
    }

    fn db(ratio: f32) -> f32 {
        20.0 * ratio.log10()
    }

    #[test]
    fn flat_or_off_changes_nothing() {
        let reference = level(1000.0, EqSettings::default());
        let flat_on = EqSettings { enabled: true, ..Default::default() };
        assert!((level(1000.0, flat_on) - reference).abs() < 1e-4);
        let boosted_but_off = EqSettings { enabled: false, preamp: 6.0, bands: [12.0; BAND_COUNT] };
        assert!((level(1000.0, boosted_but_off) - reference).abs() < 1e-4);
    }

    #[test]
    fn band_boost_hits_its_frequency_only() {
        let reference_1k = level(1000.0, EqSettings::default());
        let reference_100 = level(100.0, EqSettings::default());
        let mut bands = [0.0; BAND_COUNT];
        bands[5] = 12.0; // 1 kHz
        let s = EqSettings { enabled: true, preamp: 0.0, bands };
        let gain_1k = db(level(1000.0, s) / reference_1k);
        let gain_100 = db(level(100.0, s) / reference_100);
        assert!((gain_1k - 12.0).abs() < 0.5, "1 kHz: {gain_1k:.2} dB");
        assert!(gain_100.abs() < 1.0, "100 Hz: {gain_100:.2} dB");
    }

    #[test]
    fn preamp_scales_everything() {
        let reference = level(440.0, EqSettings::default());
        let s = EqSettings { enabled: true, preamp: -6.0, bands: [0.0; BAND_COUNT] };
        let gain = db(level(440.0, s) / reference);
        assert!((gain + 6.0).abs() < 0.1, "{gain:.2} dB");
    }

    #[test]
    fn source_passes_stereo_through_when_off() {
        let data: Vec<f32> = (0..2000).map(|i| ((i as f32) * 0.01).sin() * 0.5).collect();
        let src = rodio::buffer::SamplesBuffer::new(
            ChannelCount::new(2).unwrap(),
            SampleRate::new(RATE).unwrap(),
            data.clone(),
        );
        let out: Vec<f32> = Equalizer::new(src, shared_eq()).collect();
        assert_eq!(out, data);
    }

    #[test]
    fn balance_quiets_one_side() {
        let data: Vec<f32> = vec![0.5; 8];
        let src = || {
            rodio::buffer::SamplesBuffer::new(ChannelCount::new(2).unwrap(), SampleRate::new(RATE).unwrap(), data.clone())
        };
        let shared = shared_eq();
        shared.set_balance(-1.0);
        let out: Vec<f32> = Equalizer::new(src(), shared.clone()).collect();
        assert_eq!(out, vec![0.5, 0.0, 0.5, 0.0, 0.5, 0.0, 0.5, 0.0]);
        shared.set_balance(0.5);
        let out: Vec<f32> = Equalizer::new(src(), shared).collect();
        assert_eq!(&out[..2], &[0.25, 0.5]);
    }

    #[test]
    fn settings_are_clamped() {
        let s = EqSettings { enabled: true, preamp: 40.0, bands: [f32::NAN; BAND_COUNT] }.clamped();
        assert_eq!(s.preamp, MAX_DB);
        assert!(s.bands.iter().all(|&b| b == 0.0));
    }
}
