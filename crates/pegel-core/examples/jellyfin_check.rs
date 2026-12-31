//! Prüft die Jellyfin-Anbindung gegen einen echten Server.
//!
//!     cargo run -p pegel-core --example jellyfin_check -- <server> <benutzer> <passwort> <download-ordner>
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::jellyfin;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [server, user, pw, dir] = &a[..] else {
        eprintln!("Aufruf: jellyfin_check <server> <benutzer> <passwort> <download-ordner>");
        return;
    };
    let device = jellyfin::new_device_id();
    let wrong = jellyfin::login(server, user, "falsch", &device);
    println!("falsches Passwort: {:?}", wrong.err());
    let s = jellyfin::login(server, user, pw, &device).expect("Anmeldung");
    println!("angemeldet: {} als {}", s.server_name, s.user_name);
    let items = jellyfin::fetch_tracks(&s, |done, total| println!("  geladen {done}/{total}")).expect("Titel");
    for (t, e) in &items {
        println!("  {} – {} | {:?} | {} {:?} Hz | {:?} s | Bild: {:?}", t.artist.as_deref().unwrap_or("?"), t.title, t.album, t.format, t.sample_rate, t.duration, e.image_item);
    }
    let (t, e) = items.iter().find(|(_, e)| e.image_item.is_some()).expect("Titel mit Bild");
    let img = jellyfin::image(&s, e.image_item.as_deref().unwrap(), 320).expect("Bild");
    println!("Bild: {} Bytes", img.len());
    let target = jellyfin::download_target(std::path::Path::new(dir), t, e);
    jellyfin::download(&s, &e.item_id, &target, |_, _| {}).expect("Download");
    println!("heruntergeladen: {} ({} Bytes)", target.display(), std::fs::metadata(&target).unwrap().len());
    println!("Stream: {}", jellyfin::stream_url(&s, &e.item_id).replace(&s.token, "<token>"));
    // Stream öffnen, spulen, Rest zählen
    use rodio::Source;
    let mut src = pegel_core::ffmpeg::FfmpegSource::open_url(&jellyfin::stream_url(&s, &e.item_id), None, t.duration).expect("Stream");
    let rate = src.sample_rate().get() as f64 * src.channels().get() as f64;
    let total = src.total_duration().map(|d| d.as_secs_f64());
    src.try_seek(std::time::Duration::from_secs(12)).expect("Spulen");
    let rest = src.count() as f64 / rate;
    println!("Stream: Länge {total:?} s, nach Spulen auf 12 s noch {rest:.2} s");
    jellyfin::logout(&s);
}
