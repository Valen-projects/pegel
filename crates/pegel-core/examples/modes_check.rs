//! Checks shuffle and repeat silently. Usage: cargo run -p pegel-core --example modes_check --
//! <folder>
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::mpsc;
use std::time::Duration;

use pegel_core::{LocalFolder, MusicSource, Player, PlayerEvent, RepeatMode};

fn main() {
    let folder = std::env::args().nth(1).expect("folder missing");
    let report = LocalFolder::new(folder).load().expect("folder is readable");
    let (tx, rx) = mpsc::channel();
    let player = Player::spawn(move |ev| {
        let _ = tx.send(ev);
    });
    let wait_track = |label: &str| loop {
        match rx.recv_timeout(Duration::from_secs(8)) {
            Ok(PlayerEvent::TrackChanged { index, .. }) => {
                println!("{label}: track {index}");
                return index;
            }
            Ok(PlayerEvent::Modes { shuffle, repeat }) => println!("  Modes: shuffle={shuffle} repeat={repeat:?}"),
            Ok(PlayerEvent::TrackFailed { index, .. }) => println!("  skipped: {index}"),
            Ok(_) => {}
            Err(_) => {
                println!("{label}: (nothing left – stopped)");
                return u32::MAX;
            }
        }
    };
    player.set_volume(0.0);
    player.set_playlist(report.tracks);

    println!("--- Shuffle on, repeat all: 9× next");
    player.set_shuffle(true);
    player.set_repeat(RepeatMode::All);
    player.play_index(0);
    wait_track("Start");
    for i in 0..9 {
        player.next();
        wait_track(&format!("Vor {i}"));
    }
    println!("--- Previous");
    player.previous();
    wait_track("Previous");

    println!("--- Repeat one: let track 6 play to the end");
    player.set_shuffle(false);
    player.set_repeat(RepeatMode::One);
    player.play_index(6);
    wait_track("Start");
    player.seek(0.8);
    wait_track("nach Ende");

    println!("--- Repeat off, no shuffle: last track to the end");
    player.set_repeat(RepeatMode::Off);
    player.seek(0.8);
    wait_track("nach Ende");
}
