//! Spielt Dateien unhörbar (Lautstärke 0) über das echte Audiogerät ab und
//! prüft, ob Position und Länge stimmen – auch wenn umgerechnet wird
//! (z. B. 44,1 kHz-Datei auf 48 kHz-Ausgabe). Spult einmal auf die Hälfte.
//!
//!     cargo run --release -p pegel-core --example resample_check -- <ordner>
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use pegel_core::{LocalFolder, MusicSource, PlaybackState, Player, PlayerEvent};

fn main() {
    let dir = std::env::args().nth(1).expect("Aufruf: resample_check <ordner>");
    let tracks = LocalFolder::new(&dir).load().expect("Ordner lesbar").tracks;
    let count = tracks.len();
    let start = Arc::new(Mutex::new(Instant::now()));
    let stopped = Arc::new(Mutex::new(false));
    let (s2, st2) = (start.clone(), stopped.clone());
    let player = Player::spawn(move |event| {
        let t = s2.lock().unwrap().elapsed().as_secs_f64();
        match event {
            PlayerEvent::TrackChanged { index, track, .. } => {
                *s2.lock().unwrap() = Instant::now();
                println!("  >>> Titel {index}: {} – {:?} Hz, Länge {:.2} s", track.file_name, track.sample_rate, track.duration.unwrap_or(0.0));
            }
            PlayerEvent::Position { position, .. } if (position * 10.0).round() as i64 % 10 == 0 => {
                println!("{t:6.2}s seit Titelstart  Position {position:.2}")
            }
            PlayerEvent::State { state: PlaybackState::Stopped, .. } => {
                println!("{t:6.2}s seit Titelstart  gestoppt (Ende der Liste)");
                *st2.lock().unwrap() = true;
            }
            PlayerEvent::Error { message } | PlayerEvent::TrackFailed { message, .. } => println!("FEHLER: {message}"),
            _ => {}
        }
    });
    player.set_volume(0.0);
    player.set_playlist(tracks);
    println!("{count} Titel");
    sleep(Duration::from_millis(300));
    *stopped.lock().unwrap() = false;
    player.play_index(0);
    sleep(Duration::from_millis(2000));
    println!("--- spule auf 50 %");
    player.seek(0.5);
    for _ in 0..600 {
        if *stopped.lock().unwrap() {
            break;
        }
        sleep(Duration::from_millis(100));
    }
}
