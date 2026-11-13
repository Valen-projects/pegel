//! Spielt einen Titel lautlos und zeigt das Spektrum als Text-Balken.
//! Aufruf: cargo run -p pegel-core --example spectrum_check -- <Ordner> [Nummer]
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::mpsc;
use std::time::{Duration, Instant};

use pegel_core::{LocalFolder, MusicSource, Player, PlayerEvent};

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
    player.set_playlist(report.tracks);
    player.play_index(index);

    let start = Instant::now();
    let mut frames = 0;
    while start.elapsed() < Duration::from_secs(2) {
        if let Ok(PlayerEvent::Spectrum { bands }) = rx.recv_timeout(Duration::from_millis(100)) {
            frames += 1;
            if frames % 10 == 0 {
                let line: String = bands
                    .iter()
                    .map(|b| [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'][(b * 8.0).round() as usize])
                    .collect();
                println!("|{line}|");
            }
        }
    }
    println!("{frames} Spektrum-Bilder in 2 s");
    player.set_spectrum(false);
    player.stop();
    std::thread::sleep(Duration::from_millis(200));
}
