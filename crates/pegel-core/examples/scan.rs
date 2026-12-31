//! Helper program for testing: reads a folder and shows the result.
//!
//!     cargo run -p pegel-core --example scan -- /path/to/music/folder
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use std::time::Instant;

use pegel_core::local::LocalFolder;
use pegel_core::source::MusicSource;

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("Usage: scan <folder>");
        std::process::exit(2);
    };

    let start = Instant::now();
    match LocalFolder::new(&dir).load() {
        Ok(report) => {
            for t in &report.tracks {
                println!(
                    "{:>3}. {} – {} | Album: {} | no. {} | {} | {} | {} kbps | {} Hz | {} channels",
                    t.id + 1,
                    t.artist.as_deref().unwrap_or("?"),
                    t.title,
                    t.album.as_deref().unwrap_or("-"),
                    t.track_number.map(|n| n.to_string()).unwrap_or_else(|| "-".into()),
                    t.duration.map(|d| format!("{d:.1}s")).unwrap_or_else(|| "?".into()),
                    t.format,
                    t.bitrate_kbps.map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
                    t.sample_rate.map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
                    t.channels.map(|n| n.to_string()).unwrap_or_else(|| "?".into()),
                );
            }
            println!(
                "\n{} Titel, {} ohne lesbare Tags, in {:.0?}",
                report.tracks.len(),
                report.unreadable,
                start.elapsed()
            );
        }
        Err(e) => {
            eprintln!("Error: {e}");
            std::process::exit(1);
        }
    }
}
