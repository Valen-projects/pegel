//! Durchsichtiges Programmfenster ("Trägerfenster").
//!
//! Pegel öffnet ein randloses, durchsichtiges, bildschirmfüllendes Fenster.
//! Sichtbar sind darin nur die Pegel-Fenster (Player, Playlist …).
//! Damit man durch die leeren Stellen hindurch den Desktop und andere
//! Programme anklicken kann, bekommt das Fenster eine "Klick-Maske":
//! Nur die Bereiche der sichtbaren Pegel-Fenster nehmen Klicks an.
//!
//! Die Oberfläche meldet diese Bereiche nach jeder Änderung (siehe
//! `ui/js/modules/general/overlay.js`).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;

/// Ein Rechteck in Fenster-Koordinaten (logische Pixel).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HitRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Setzt die Klick-Maske: Nur innerhalb dieser Rechtecke nimmt das Fenster Klicks an.
/// Eine leere Liste bedeutet: Das Fenster lässt alle Klicks durch.
#[cfg(target_os = "linux")]
pub fn set_input_regions(window: &tauri::WebviewWindow, regions: &[HitRect]) -> Result<(), String> {
    let window = window.clone();
    let regions = regions.to_vec();

    // GTK darf nur im Haupt-Thread angefasst werden.
    window
        .clone()
        .run_on_main_thread(move || {
            use gtk::prelude::*;

            let Ok(gtk_window) = window.gtk_window() else { return };
            let Some(gdk_window) = gtk_window.window() else { return };

            let region = gtk::cairo::Region::create();
            for r in regions.iter().filter(|r| r.width > 0 && r.height > 0) {
                let rect = gtk::cairo::RectangleInt::new(r.x, r.y, r.width, r.height);
                let _ = region.union_rectangle(&rect);
            }
            gdk_window.input_shape_combine_region(&region, 0, 0);
        })
        .map_err(|e| e.to_string())
}

/// Windows: Das Fenster bekommt eine "Fensterform" (Region) aus den Rechtecken.
/// Außerhalb davon existiert das Fenster für Windows gar nicht – Klicks gehen
/// an das, was darunter liegt (Desktop, Taskleiste, andere Programme).
#[cfg(windows)]
pub fn set_input_regions(window: &tauri::WebviewWindow, regions: &[HitRect]) -> Result<(), String> {
    use windows_sys::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, RGN_OR};

    let hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
    // Die Oberfläche rechnet in logischen Pixeln, Windows in echten.
    let scale = window.scale_factor().unwrap_or(1.0);
    let rects: Vec<(i32, i32, i32, i32)> = regions
        .iter()
        .filter(|r| r.width > 0 && r.height > 0)
        .map(|r| {
            let f = |v: i32| (v as f64 * scale).round() as i32;
            (f(r.x), f(r.y), f(r.x + r.width), f(r.y + r.height))
        })
        .collect();
    window
        .run_on_main_thread(move || unsafe {
            let region = CreateRectRgn(0, 0, 0, 0);
            if region.is_null() {
                return;
            }
            for (l, t, r, b) in rects {
                let part = CreateRectRgn(l, t, r, b);
                if !part.is_null() {
                    CombineRgn(region, region, part, RGN_OR);
                    DeleteObject(part);
                }
            }
            // Windows übernimmt die Region (nicht selbst freigeben).
            SetWindowRgn(hwnd as _, region, 1);
        })
        .map_err(|e| e.to_string())
}

/// Auf anderen Systemen gibt es (noch) keine Klick-Maske.
#[cfg(not(any(target_os = "linux", windows)))]
pub fn set_input_regions(_window: &tauri::WebviewWindow, _regions: &[HitRect]) -> Result<(), String> {
    Ok(())
}
