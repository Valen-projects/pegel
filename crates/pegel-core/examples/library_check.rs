//! Prüft das Einlesen der Bibliothek: erst alles lesen, dann mit
//! Zwischenspeicher (sollte viel schneller sein).
//!
//! `cargo run --release -p pegel-core --example library_check -- /pfad/zur/musik`
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let folder = PathBuf::from(std::env::args().nth(1).expect("Ordner angeben"));
    let folders = [folder];

    let t = Instant::now();
    let first = pegel_core::library::scan(&folders, &[], |_, _| {});
    println!("Erstes Einlesen: {} Titel in {:.2?} ({} ohne Tags)", first.entries.len(), t.elapsed(), first.unreadable);

    let t = Instant::now();
    let second = pegel_core::library::scan(&folders, &first.entries, |_, _| {});
    println!("Mit Zwischenspeicher: {} Titel in {:.2?} (neu {}, geändert {})", second.entries.len(), t.elapsed(), second.added, second.updated);

    let genres = first.entries.iter().filter(|e| e.track.genre.is_some()).count();
    let years = first.entries.iter().filter(|e| e.track.year.is_some()).count();
    let discs = first.entries.iter().filter(|e| e.track.disc_number.is_some()).count();
    println!("Mit Genre: {genres}, mit Jahr: {years}, mit CD-Nummer: {discs}");
    for e in first.entries.iter().take(3) {
        let t = &e.track;
        println!("  {:?} – {} | {:?} | {:?} | {:?}", t.artist, t.title, t.album, t.genre, t.year);
    }
}
