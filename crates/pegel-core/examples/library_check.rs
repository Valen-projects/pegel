//! Checks reading the library: first read everything, then with the cache (should be much
//! faster).
//!
//! `cargo run --release -p pegel-core --example library_check -- /path/to/music`
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let folder = PathBuf::from(std::env::args().nth(1).expect("folder missing"));
    let folders = [folder];

    let t = Instant::now();
    let first = pegel_core::library::scan(&folders, &[], |_, _| {});
    println!("First scan: {} tracks in {:.2?} ({} without tags)", first.entries.len(), t.elapsed(), first.unreadable);

    let t = Instant::now();
    let second = pegel_core::library::scan(&folders, &first.entries, |_, _| {});
    println!("With cache: {} tracks in {:.2?} (new {}, changed {})", second.entries.len(), t.elapsed(), second.added, second.updated);

    let genres = first.entries.iter().filter(|e| e.track.genre.is_some()).count();
    let years = first.entries.iter().filter(|e| e.track.year.is_some()).count();
    let discs = first.entries.iter().filter(|e| e.track.disc_number.is_some()).count();
    println!("With genre: {genres}, with year: {years}, with disc number: {discs}");
    for e in first.entries.iter().take(3) {
        let t = &e.track;
        println!("  {:?} – {} | {:?} | {:?} | {:?}", t.artist, t.title, t.album, t.genre, t.year);
    }
}
