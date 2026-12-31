//! Checks whether all tracks in a folder can be decoded (does not play anything).
//!
//!     cargo run -p pegel-core --example decode_check -- /path/to/folder
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::player::probe_decodable;
use pegel_core::{LocalFolder, MusicSource};

fn main() {
    let dir = std::env::args().nth(1).expect("Usage: decode_check <folder>");
    let report = LocalFolder::new(&dir).load().expect("folder is readable");
    for t in &report.tracks {
        match probe_decodable(&t.path) {
            Ok(d) => println!("OK      {:<40} length according to decoder: {:?}", t.file_name, d),
            Err(e) => println!("ERROR   {:<40} {}", t.file_name, e),
        }
    }
}
