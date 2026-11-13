//! Prüft den Equalizer lautlos über die Spektrum-Anzeige.
//! Aufruf: cargo run -p pegel-core --example eq_check -- <Ordner> [Nummer]
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::mpsc;
use std::time::{Duration, Instant};

use pegel_core::{EqSettings, LocalFolder, MusicSource, Player, PlayerEvent};

fn main() {
    let mut args = std::env::args().skip(1);
    let folder = args.next().expect("Ordner angeben");
    let index: u32 = args.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let report = LocalFolder::new(folder).load().expect("Ordner lesbar");
    let (tx, rx) = mpsc::channel();
    let player = Player::spawn(move |ev| {
        let _ = tx.send(ev);
    });
    player.set_volume(0.0);
    player.set_spectrum(true);
    player.set_repeat(pegel_core::RepeatMode::One);
    player.set_playlist(report.tracks);
    player.play_index(index);

    // Mittelwert der Balken über 0,6 s
    let measure = |label: &str| {
        while rx.try_recv().is_ok() {}
        std::thread::sleep(Duration::from_millis(150));
        while rx.try_recv().is_ok() {}
        let start = Instant::now();
        let mut sum = vec![0.0f32; 20];
        let mut n = 0;
        while start.elapsed() < Duration::from_millis(600) {
            if let Ok(PlayerEvent::Spectrum { bands }) = rx.recv_timeout(Duration::from_millis(100)) {
                sum.iter_mut().zip(&bands).for_each(|(s, b)| *s += b);
                n += 1;
            }
        }
        let avg: Vec<f32> = sum.iter().map(|s| s / n.max(1) as f32).collect();
        let (peak, val) = avg.iter().enumerate().fold((0, 0.0), |a, (i, &v)| if v > a.1 { (i, v) } else { a });
        println!("{label:<28} lautester Balken {peak:>2}: {val:.2}");
    };

    measure("EQ aus");
    let mut s = EqSettings { enabled: true, preamp: 0.0, bands: [0.0; 10] };
    s.bands[4] = 12.0; // 500 Hz (Nachbar des 440-Hz-Tons)
    player.set_equalizer(s);
    measure("500 Hz +12 dB");
    s.bands[4] = -12.0;
    player.set_equalizer(s);
    measure("500 Hz -12 dB");
    s.bands[4] = 0.0;
    s.preamp = -12.0;
    player.set_equalizer(s);
    measure("Vorverstärkung -12 dB");
    s.enabled = false;
    player.set_equalizer(s);
    measure("wieder aus");
    player.stop();
    std::thread::sleep(Duration::from_millis(200));
}
