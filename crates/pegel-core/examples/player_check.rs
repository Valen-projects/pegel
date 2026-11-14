//! Prüft den Player mit echtem Audiogerät – bei Lautstärke 0 (unhörbar).
//!
//!     cargo run -p pegel-core --example player_check -- /pfad/zum/ordner
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::thread::sleep;
use std::time::{Duration, Instant};

use pegel_core::{LocalFolder, MusicSource, Player, PlayerEvent};

fn main() {
    let dir = std::env::args().nth(1).expect("Aufruf: player_check <ordner>");
    let report = LocalFolder::new(&dir).load().expect("Ordner lesbar");
    let start = Instant::now();

    let player = Player::spawn(move |event| {
        let t = start.elapsed().as_secs_f64();
        match event {
            PlayerEvent::Position { position, duration } => {
                println!("{t:5.2}s  Position {position:.2} / {duration:?}")
            }
            PlayerEvent::TrackChanged { index, track, .. } => {
                println!("{t:5.2}s  >>> Titel {index}: {} ({:?} s)", track.title, track.duration)
            }
            other => println!("{t:5.2}s  {other:?}"),
        }
    });

    player.set_volume(0.0); // unhörbar
    player.set_playlist(report.tracks);

    println!("--- Titel 3 (M4A, 5 s) abspielen, nach 1 s auf 80 % spulen");
    player.play_index(3);
    sleep(Duration::from_millis(1000));
    player.seek(0.8);
    println!("--- Ende abwarten: danach muss 'kaputt' übersprungen werden");
    sleep(Duration::from_millis(2000));
    println!("--- Pause, dann weiter");
    player.pause();
    sleep(Duration::from_millis(600));
    player.pause();
    sleep(Duration::from_millis(400));
    println!("--- Zurück (unter 3 s → vorheriger Titel; 'kaputt' wird rückwärts übersprungen)");
    player.previous();
    sleep(Duration::from_millis(500));
    println!("--- Stop");
    player.stop();
    sleep(Duration::from_millis(300));
}
