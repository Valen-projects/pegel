//! Hochwertige Umrechnung der Abtastrate.
//!
//! Die meisten Musikdateien haben 44 100 Hz, Soundkarten und das System
//! (PipeWire, Windows) laufen oft fest mit 48 000 Hz. Rodio würde dann selbst
//! umrechnen – aber nur mit einfacher linearer Interpolation, die die Höhen
//! dämpft und feine Störanteile (Aliasing) erzeugt.
//!
//! Dieser Baustein rechnet stattdessen mit einem FFT-Resampler (Bibliothek
//! "rubato", MIT/Apache-2.0) um: steilflankiges Anti-Aliasing-Filter, sauber
//! bis knapp unter die halbe Abtastrate. Haben Datei und Ausgabe dieselbe
//! Rate, werden die Samples unverändert durchgereicht (bit-genau).
//!
//! Die Verzögerung des Resamplers wird abgeschnitten und das Ende passend
//! gekürzt – so stimmen Position, Länge und Spulen genau.
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, SampleRate, Source};
use rubato::audioadapter_buffers::direct::InterleavedSlice;
use rubato::{Fft, FixedSync, Indexing, Resampler};

/// Eingangsblock in Frames (ein Frame = ein Sample je Kanal).
const CHUNK: usize = 1024;

pub struct Resample<S: Source> {
    inner: S,
    channels: usize,
    rate_out: SampleRate,
    /// `None`: gleiche Rate (oder Umrechnung unmöglich) → durchreichen.
    fft: Option<Fft<f32>>,
    input: Vec<f32>,
    output: Vec<f32>,
    /// Gültige Samples in `output` und Leseposition.
    out_len: usize,
    out_pos: usize,
    /// So viele Ausgabe-Frames noch verwerfen (Verzögerung des Resamplers).
    skip: usize,
    /// Gelesene Eingabe-Frames, ausgegebene Frames (nach dem Verwerfen).
    frames_in: u64,
    frames_out: u64,
    /// Eingang ist zu Ende (es wird noch nachgespült).
    ended: bool,
}

impl<S: Source> Resample<S> {
    /// `source` auf die Abtastrate `rate_out` bringen.
    pub fn new(inner: S, rate_out: SampleRate) -> Self {
        let channels = inner.channels().get() as usize;
        let rate_in = inner.sample_rate();
        let fft = (rate_in != rate_out)
            .then(|| Fft::<f32>::new(rate_in.get() as usize, rate_out.get() as usize, CHUNK, channels, FixedSync::Input).ok())
            .flatten();
        let (input, output, skip) = match &fft {
            Some(f) => (
                vec![0.0; f.input_frames_max() * channels],
                vec![0.0; f.output_frames_max() * channels],
                f.output_delay(),
            ),
            None => (Vec::new(), Vec::new(), 0),
        };
        let rate_out = if fft.is_some() { rate_out } else { rate_in };
        Self { inner, channels, rate_out, fft, input, output, out_len: 0, out_pos: 0, skip, frames_in: 0, frames_out: 0, ended: false }
    }

    /// Wird umgerechnet? (Sonst wird durchgereicht.)
    pub fn is_converting(&self) -> bool {
        self.fft.is_some()
    }

    /// Nächsten Block umrechnen. `false`, wenn nichts mehr kommt.
    fn refill(&mut self) -> bool {
        let ch = self.channels;
        let (rate_in, rate_out) = (self.inner.sample_rate().get() as u64, self.rate_out.get() as u64);
        // So viele Frames gehören insgesamt in die Ausgabe (bekannt, sobald der Eingang zu Ende ist).
        let target = |frames_in: u64| (frames_in * rate_out).div_ceil(rate_in.max(1));
        let Some(fft) = self.fft.as_mut() else { return false };
        loop {
            if self.ended && self.frames_out >= target(self.frames_in) {
                return false;
            }
            let need = fft.input_frames_next();
            let mut got = 0;
            if !self.ended {
                while got < need {
                    let mut frame_ok = true;
                    for c in 0..ch {
                        match self.inner.next() {
                            Some(s) => self.input[got * ch + c] = s,
                            None => {
                                frame_ok = false;
                                // angefangenen Frame mit Stille auffüllen
                                for rest in c..ch {
                                    self.input[got * ch + rest] = 0.0;
                                }
                                if c > 0 {
                                    got += 1;
                                }
                                break;
                            }
                        }
                    }
                    if !frame_ok {
                        self.ended = true;
                        break;
                    }
                    got += 1;
                }
                self.frames_in += got as u64;
            }
            let frames_in_buf = self.input.len() / ch;
            let frames_out_buf = self.output.len() / ch;
            let (Ok(input), Ok(mut output)) = (
                InterleavedSlice::new(&self.input[..], ch, frames_in_buf),
                InterleavedSlice::new_mut(&mut self.output[..], ch, frames_out_buf),
            ) else {
                return false;
            };
            let indexing = Indexing::new().partial_len(got);
            let indexing = if got < need { Some(&indexing) } else { None };
            let Ok((_, produced)) = fft.process_into_buffer(&input, &mut output, indexing) else {
                return false;
            };
            // Verzögerung vorn verwerfen
            let drop = self.skip.min(produced);
            self.skip -= drop;
            let mut usable = produced - drop;
            // Ende: nicht mehr ausgeben als dem Eingang entspricht
            if self.ended {
                let left = target(self.frames_in).saturating_sub(self.frames_out);
                usable = usable.min(left as usize);
            }
            if usable > 0 {
                self.out_pos = drop * ch;
                self.out_len = (drop + usable) * ch;
                self.frames_out += usable as u64;
                return true;
            }
            if self.ended && self.frames_out >= target(self.frames_in) {
                return false;
            }
        }
    }
}

impl<S: Source> Iterator for Resample<S> {
    type Item = rodio::Sample;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.fft.is_none() {
            return self.inner.next();
        }
        if self.out_pos >= self.out_len && !self.refill() {
            return None;
        }
        let s = self.output[self.out_pos];
        self.out_pos += 1;
        Some(s)
    }
}

impl<S: Source> Source for Resample<S> {
    fn current_span_len(&self) -> Option<usize> {
        if self.fft.is_none() { self.inner.current_span_len() } else { None }
    }
    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }
    fn sample_rate(&self) -> SampleRate {
        self.rate_out
    }
    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(pos)?;
        if let Some(fft) = self.fft.as_mut() {
            fft.reset();
            self.skip = fft.output_delay();
        }
        self.out_len = 0;
        self.out_pos = 0;
        self.frames_in = 0;
        self.frames_out = 0;
        self.ended = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;
    use std::f64::consts::TAU;
    use std::num::NonZero;

    fn sine(freq: f32, rate: u32, channels: u16, frames: usize) -> SamplesBuffer {
        let mut data = Vec::with_capacity(frames * channels as usize);
        for n in 0..frames {
            let v = (0.5 * (TAU * freq as f64 * n as f64 / rate as f64).sin()) as f32;
            for _ in 0..channels {
                data.push(v);
            }
        }
        SamplesBuffer::new(NonZero::new(channels).unwrap(), NonZero::new(rate).unwrap(), data)
    }

    /// Größte Abweichung vom idealen Sinus bei der Zielrate (Mitte, ohne Ränder).
    fn max_error(freq: f32, rate_in: u32, rate_out: u32) -> (f32, usize, usize) {
        let frames = rate_in as usize; // 1 Sekunde
        let out: Vec<f32> = Resample::new(sine(freq, rate_in, 2, frames), NonZero::new(rate_out).unwrap()).collect();
        let out_frames = out.len() / 2;
        let mut err = 0f32;
        for m in out_frames / 10..out_frames * 9 / 10 {
            let ideal = (0.5 * (TAU * freq as f64 * m as f64 / rate_out as f64).sin()) as f32;
            err = err.max((out[m * 2] - ideal).abs()).max((out[m * 2 + 1] - ideal).abs());
        }
        let expected = (frames as u64 * rate_out as u64).div_ceil(rate_in as u64) as usize;
        (err, out_frames, expected)
    }

    #[test]
    fn same_rate_is_bit_exact() {
        let original: Vec<f32> = sine(1000.0, 48_000, 2, 4800).collect();
        let r = Resample::new(sine(1000.0, 48_000, 2, 4800), NonZero::new(48_000).unwrap());
        assert!(!r.is_converting());
        assert_eq!(r.collect::<Vec<_>>(), original);
    }

    #[test]
    fn converts_44k_to_48k_cleanly() {
        for freq in [1000.0, 10_000.0, 18_000.0] {
            let (err, got, expected) = max_error(freq, 44_100, 48_000);
            assert_eq!(got, expected, "Länge bei {freq} Hz");
            // Lineare Interpolation läge bei 18 kHz um ein Vielfaches darüber.
            assert!(err < 0.002, "{freq} Hz: Abweichung {err}");
        }
    }

    #[test]
    fn converts_96k_down_and_keeps_length() {
        let (err, got, expected) = max_error(5000.0, 96_000, 48_000);
        assert_eq!(got, expected);
        assert!(err < 0.002, "Abweichung {err}");
    }

    #[test]
    fn linear_interpolation_would_be_worse() {
        // Vergleich: so groß wäre der Fehler mit einfacher linearer Interpolation bei 18 kHz.
        let (freq, rate_in, rate_out) = (18_000.0f32, 44_100u32, 48_000u32);
        let input: Vec<f32> = (0..rate_in).map(|n| (0.5 * (TAU * freq as f64 * n as f64 / rate_in as f64).sin()) as f32).collect();
        let mut err = 0f32;
        for m in 4800..43_200usize {
            let t = m as f64 * rate_in as f64 / rate_out as f64;
            let i = t.floor() as usize;
            let frac = (t - i as f64) as f32;
            let lin = input[i] * (1.0 - frac) + input[i + 1] * frac;
            let ideal = (0.5 * (TAU * freq as f64 * m as f64 / rate_out as f64).sin()) as f32;
            err = err.max((lin - ideal).abs());
        }
        let (ours, _, _) = max_error(freq, rate_in, rate_out);
        eprintln!("18 kHz, 44,1 → 48 kHz: linear {err:.5}, Pegel {ours:e}");
        assert!(err > 20.0 * ours, "linear {err} vs. Pegel {ours}");
    }

    #[test]
    fn seeking_restarts_cleanly() {
        let mut r = Resample::new(sine(1000.0, 44_100, 2, 44_100), NonZero::new(48_000).unwrap());
        let _: Vec<f32> = r.by_ref().take(20_000).collect();
        r.try_seek(Duration::from_millis(500)).unwrap();
        let rest: Vec<f32> = r.collect();
        // Ab 0,5 s bleiben 0,5 s → 24 000 Frames
        assert_eq!(rest.len() / 2, 24_000);
    }
}
