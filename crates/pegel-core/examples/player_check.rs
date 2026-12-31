//! Checks the player with a real audio device – at volume 0 (inaudible).
//!
//!     cargo run -p pegel-core --example player_check -- /path/to/folder
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::thread::sleep;
use std::time::{Duration, Instant};

use pegel_core::{LocalFolder, MusicSource, Player, PlayerEvent};

fn main() {
    let dir = std::env::args().nth(1).expect("Usage: player_check <folder>");
    let report = LocalFolder::new(&dir).load().expect("folder is readable");
    let start = Instant::now();

    let player = Player::spawn(move |event| {
        let t = start.elapsed().as_secs_f64();
        match event {
            PlayerEvent::Position { position, duration } => {
                println!("{t:5.2}s  Position {position:.2} / {duration:?}")
            }
            PlayerEvent::TrackChanged { index, track, .. } => {
                println!("{t:5.2}s  >>> track {index}: {} ({:?} s)", track.title, track.duration)
            }
            other => println!("{t:5.2}s  {other:?}"),
        }
    });

    player.set_volume(0.0); // inaudible
    player.set_playlist(report.tracks);

    println!("--- Play track 3 (M4A, 5 s), seek to 80 % after 1 s");
    player.play_index(3);
    sleep(Duration::from_millis(1000));
    player.seek(0.8);
    println!("--- Wait for the end: then 'kaputt' must be skipped");
    sleep(Duration::from_millis(2000));
    println!("--- Pause, then continue");
    player.pause();
    sleep(Duration::from_millis(600));
    player.pause();
    sleep(Duration::from_millis(400));
    println!("--- Previous (below 3 s → previous track; 'kaputt' is skipped backwards)");
    player.previous();
    sleep(Duration::from_millis(500));
    println!("--- Stop");
    player.stop();
    sleep(Duration::from_millis(300));
}
