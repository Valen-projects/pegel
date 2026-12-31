//! Silent check: edit the playlist while music is playing. Usage: cargo run -p pegel-core
//! --example edit_check -- <folder>
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::sync::mpsc;
use std::time::Duration;

use pegel_core::{load_paths, Player, PlayerEvent, Playlist};

fn main() {
    let folder = std::env::args().nth(1).expect("folder missing");
    let report = load_paths(&[folder.into()]);
    let mut list = Playlist::new();
    list.replace(report.tracks);
    let titles = |l: &Playlist| l.tracks().iter().map(|t| t.title.clone()).collect::<Vec<_>>().join(" | ");
    println!("List: {}", titles(&list));

    let (tx, rx) = mpsc::channel();
    let player = Player::spawn(move |ev| {
        let _ = tx.send(ev);
    });
    let show = |label: &str| {
        std::thread::sleep(Duration::from_millis(300));
        let mut last = String::new();
        while let Ok(ev) = rx.try_recv() {
            match ev {
                PlayerEvent::State { state, index } => last = format!("{state:?} Index {index:?}"),
                PlayerEvent::TrackChanged { index, track, .. } => println!("  -> now playing {index}: {}", track.title),
                _ => {}
            }
        }
        println!("{label:<34} {last}");
    };
    player.set_volume(0.0);
    player.set_playlist(list.tracks().to_vec());
    player.play_index(1);
    show("Start bei Index 1");

    let playing_id = list.tracks()[1].id;
    let first_id = list.tracks()[0].id;
    list.move_ids(&[first_id], None); // first track to the end
    player.update_playlist(list.tracks().to_vec());
    show("Erster Titel ans Ende geschoben:");

    list.remove(&[playing_id]);
    player.update_playlist(list.tracks().to_vec());
    show("Laufenden Titel entfernt:");
    player.seek(0.95);
    std::thread::sleep(Duration::from_millis(1500));
    show("Nach dessen Ende:");
    println!("List: {}", titles(&list));
    player.stop();
    std::thread::sleep(Duration::from_millis(200));
}
