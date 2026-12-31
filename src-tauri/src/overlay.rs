//! Transparent program window ("carrier window").
//!
//! Pegel opens a borderless, transparent window that fills the screen. Only the Pegel windows
//! (player, playlist …) are visible in it. So that the desktop and other programs can be
//! clicked through the empty areas, the window gets a "click mask": only the areas of the
//! visible Pegel windows accept clicks.
//!
//! The user interface reports these areas after every change (see
//! `ui/js/modules/general/overlay.js`).
//!
//! SPDX-License-Identifier: GPL-3.0-or-later

use serde::Deserialize;

/// A rectangle in window coordinates (logical pixels).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct HitRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Sets the click mask: the window only accepts clicks inside these rectangles. An empty list
/// means that the window lets all clicks through.
#[cfg(target_os = "linux")]
pub fn set_input_regions(window: &tauri::WebviewWindow, regions: &[HitRect]) -> Result<(), String> {
    let window = window.clone();
    let regions = regions.to_vec();

    // GTK may only be touched in the main thread.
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

/// Windows: the window gets a "window shape" (region) made of the rectangles. Outside of it,
/// the window does not exist for Windows at all – clicks go to whatever is below (desktop,
/// taskbar, other programs).
#[cfg(windows)]
pub fn set_input_regions(window: &tauri::WebviewWindow, regions: &[HitRect]) -> Result<(), String> {
    use windows_sys::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, RGN_OR};

    let hwnd = window.hwnd().map_err(|e| e.to_string())?.0 as isize;
    // The user interface uses logical pixels, Windows uses physical ones.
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
            // Windows takes ownership of the region (do not free it).
            SetWindowRgn(hwnd as _, region, 1);
        })
        .map_err(|e| e.to_string())
}

/// There is no click mask on other systems (yet).
#[cfg(not(any(target_os = "linux", windows)))]
pub fn set_input_regions(_window: &tauri::WebviewWindow, _regions: &[HitRect]) -> Result<(), String> {
    Ok(())
}
