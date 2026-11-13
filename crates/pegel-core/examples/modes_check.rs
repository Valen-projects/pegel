//! Prüft Zufall und Wiederholen lautlos.
//! Aufruf: cargo run -p pegel-core --example modes_check -- <Ordner>
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::mpsc;
use std::time::Duration;

use pegel_core::{LocalFolder, MusicSource, Player, PlayerEvent, RepeatMode};

fn main() {
    let folder = std::env::args().nth(1).expect("Ordner angeben");
    let report = LocalFolder::new(folder).load().expect("Ordner lesbar");
    let (tx, rx) = mpsc::channel();
    let player = Player::spawn(move |ev| {
        let _ = tx.send(ev);
    });
    let wait_track = |label: &str| loop {
        match rx.recv_timeout(Duration::from_secs(8)) {
            Ok(PlayerEvent::TrackChanged { index, .. }) => {
                println!("{label}: Titel {index}");
                return index;
            }
            Ok(PlayerEvent::Modes { shuffle, repeat }) => println!("  Modi: shuffle={shuffle} repeat={repeat:?}"),
            Ok(PlayerEvent::TrackFailed { index, .. }) => println!("  übersprungen: {index}"),
            Ok(_) => {}
            Err(_) => {
                println!("{label}: (nichts mehr – gestoppt)");
                return u32::MAX;
            }
        }
    };
    player.set_volume(0.0);
    player.set_playlist(report.tracks);

    println!("--- Zufall an, Wiederholen alle: 9× Vor");
    player.set_shuffle(true);
    player.set_repeat(RepeatMode::All);
    player.play_index(0);
    wait_track("Start");
    for i in 0..9 {
        player.next();
        wait_track(&format!("Vor {i}"));
    }
    println!("--- Zurück");
    player.previous();
    wait_track("Zurück");

    println!("--- Wiederholen einer: Titel 6 bis zum Ende laufen lassen");
    player.set_shuffle(false);
    player.set_repeat(RepeatMode::One);
    player.play_index(6);
    wait_track("Start");
    player.seek(0.8);
    wait_track("nach Ende");

    println!("--- Wiederholen aus, kein Zufall: letzter Titel bis zum Ende");
    player.set_repeat(RepeatMode::Off);
    player.seek(0.8);
    wait_track("nach Ende");
}
