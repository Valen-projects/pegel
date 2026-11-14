//! Liest einen klassischen Skin (.wsz) und zeigt, was darin steckt.
//!
//! `cargo run -p pegel-core --example wsz_check -- /pfad/zum/skin.wsz`
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

fn main() {
    let path = std::env::args().nth(1).expect("Skin-Datei angeben");
    let bytes = std::fs::read(&path).expect("Datei nicht lesbar");
    match pegel_core::wsz::read(&bytes) {
        Ok(skin) => {
            for (name, img) in &skin.images {
                println!("{name:10} {}×{}", img.width, img.height);
            }
            println!("Playlist-Farben: {:?}", skin.playlist_colors);
            println!("Visualisierung: {} Farben", skin.vis_colors.len());
        }
        Err(e) => println!("Fehler: {e}"),
    }
}
