//! Prüft, ob sich alle Titel eines Ordners decodieren lassen (spielt nichts ab).
//!
//!     cargo run -p pegel-core --example decode_check -- /pfad/zum/ordner
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::player::probe_decodable;
use pegel_core::{LocalFolder, MusicSource};

fn main() {
    let dir = std::env::args().nth(1).expect("Aufruf: decode_check <ordner>");
    let report = LocalFolder::new(&dir).load().expect("Ordner lesbar");
    for t in &report.tracks {
        match probe_decodable(&t.path) {
            Ok(d) => println!("OK      {:<40} Länge laut Decoder: {:?}", t.file_name, d),
            Err(e) => println!("FEHLER  {:<40} {}", t.file_name, e),
        }
    }
}
