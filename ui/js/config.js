/*
 * Pegel – central configuration.
 *
 * This file contains EVERYTHING that should be changeable in one place: name of the
 * app, version, author, supported formats, default values. Other files read these
 * values instead of hard-coding them.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function () {
  'use strict';

  // Name of the app for the user interface. When renaming it, also change:
  // src-tauri/tauri.conf.json (productName, title) and APP_NAME in
  // crates/pegel-core/src/lib.rs.
  const appName = 'Pegel';

  window.Pegel = window.Pegel || {};

  window.Pegel.config = Object.freeze({
    appName,
    version: '0.2.0',
    author: 'Valen-Projects',
    license: 'GPL-3.0-or-later',

    // Official, free source of Pegel (shown at the very top of the info window).
    officialSource: 'https://github.com/Valen-projects/pegel',

    // Key for the settings stored in the browser. Careful: if the name is changed, the settings
    // start from scratch.
    storageKey: appName.toLowerCase(),

    // Theme file from css/themes/ (without .css). Basis of the skin system.
    theme: 'default',

    // The Rust core defines which file formats are recognised (crates/pegel-core/src/local.rs,
    // SUPPORTED_EXTENSIONS).

    // Default values for the controls.
    defaultVolume: 0.8, // 0 … 1
    seekStep: 5,        // Seconds per arrow key ← →
    volumeStep: 0.05,   // Volume step per arrow key ↑ ↓
  });
})();
