//! Reads the ReplayGain values from music files and shows the volume factor.
//!
//! cargo run -p pegel-core --example replaygain_check -- file.flac …
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::replaygain::{self, ReplayGainMode};

fn main() {
    for arg in std::env::args().skip(1) {
        let g = replaygain::read(std::path::Path::new(&arg));
        println!(
            "{arg}: {g:?} → Titel ×{:.3}, Album ×{:.3}",
            ReplayGainMode::Track.factor(&g, false),
            ReplayGainMode::Album.factor(&g, false)
        );
    }
}
