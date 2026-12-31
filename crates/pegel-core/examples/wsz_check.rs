//! Reads a classic skin (.wsz) and shows what it contains.
//!
//! `cargo run -p pegel-core --example wsz_check -- /path/to/skin.wsz`
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

fn main() {
    let path = std::env::args().nth(1).expect("skin file missing");
    let bytes = std::fs::read(&path).expect("file cannot be read");
    match pegel_core::wsz::read(&bytes) {
        Ok(skin) => {
            for (name, img) in &skin.images {
                println!("{name:10} {}×{}", img.width, img.height);
            }
            println!("Playlist colours: {:?}", skin.playlist_colors);
            println!("Visualisation: {} colours", skin.vis_colors.len());
        }
        Err(e) => println!("Error: {e}"),
    }
}
