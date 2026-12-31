//! Checks the Jellyfin connection against a real server.
//!
//!     cargo run -p pegel-core --example jellyfin_check -- <server> <user> <password> <download folder>
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use pegel_core::jellyfin;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let [server, user, pw, dir] = &a[..] else {
        eprintln!("Usage: jellyfin_check <server> <user> <password> <download folder>");
        return;
    };
    let device = jellyfin::new_device_id();
    let wrong = jellyfin::login(server, user, "falsch", &device);
    println!("wrong password: {:?}", wrong.err());
    let s = jellyfin::login(server, user, pw, &device).expect("sign-in");
    println!("signed in: {} as {}", s.server_name, s.user_name);
    let items = jellyfin::fetch_tracks(&s, |done, total| println!("  loaded {done}/{total}")).expect("tracks");
    for (t, e) in &items {
        println!("  {} – {} | {:?} | {} {:?} Hz | {:?} s | image: {:?}", t.artist.as_deref().unwrap_or("?"), t.title, t.album, t.format, t.sample_rate, t.duration, e.image_item);
    }
    let (t, e) = items.iter().find(|(_, e)| e.image_item.is_some()).expect("track with image");
    let img = jellyfin::image(&s, e.image_item.as_deref().unwrap(), 320).expect("image");
    println!("Image: {} bytes", img.len());
    let target = jellyfin::download_target(std::path::Path::new(dir), t, e);
    jellyfin::download(&s, &e.item_id, &target, |_, _| {}).expect("download");
    println!("downloaded: {} ({} bytes)", target.display(), std::fs::metadata(&target).unwrap().len());
    println!("Stream: {}", jellyfin::stream_url(&s, &e.item_id).replace(&s.token, "<token>"));
    // Open the stream, seek, count the rest
    use rodio::Source;
    let mut src = pegel_core::ffmpeg::FfmpegSource::open_url(&jellyfin::stream_url(&s, &e.item_id), None, t.duration).expect("stream");
    let rate = src.sample_rate().get() as f64 * src.channels().get() as f64;
    let total = src.total_duration().map(|d| d.as_secs_f64());
    src.try_seek(std::time::Duration::from_secs(12)).expect("seeking");
    let rest = src.count() as f64 / rate;
    println!("Stream: length {total:?} s, after seeking to 12 s {rest:.2} s left");
    jellyfin::logout(&s);
}
