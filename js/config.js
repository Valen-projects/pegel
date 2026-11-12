/*
 * Pegel – zentrale Konfiguration.
 *
 * Hier steht ALLES, was sich an einer Stelle ändern lassen soll:
 * Name der App, Version, Urheber, unterstützte Formate, Standardwerte.
 * Andere Dateien lesen diese Werte, statt sie selbst festzuschreiben.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function () {
  'use strict';

  const appName = 'Pegel'; // Name der App – nur hier ändern.

  window.Pegel = window.Pegel || {};

  window.Pegel.config = Object.freeze({
    appName,
    version: '0.1.0',
    author: 'Die Pegel-Autoren', // Platzhalter, bis der Name feststeht.
    license: 'GPL-3.0-or-later',

    // Schlüssel für gespeicherte Einstellungen im Browser.
    // Achtung: Wird der Name geändert, beginnen die Einstellungen von vorn.
    storageKey: appName.toLowerCase(),

    // Theme-Datei aus css/themes/ (ohne .css). Grundlage für das spätere Skin-System.
    theme: 'default',

    // Dateiendungen, die als Musik erkannt werden.
    audioExtensions: ['mp3', 'flac', 'ogg', 'oga', 'm4a'],

    // Standardwerte für die Bedienung.
    defaultVolume: 0.8, // 0 … 1
    seekStep: 5,        // Sekunden pro Pfeiltaste ← →
    volumeStep: 0.05,   // Lautstärke-Schritt pro Pfeiltaste ↑ ↓
  });
})();
