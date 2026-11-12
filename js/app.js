/*
 * Start der App.
 *
 * Setzt Name und Theme, baut den "ctx" (Werkzeugkasten für Module)
 * und startet alle angemeldeten Module.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { config, events, modules, settings, ui } = Pegel;

  // Name aus der zentralen Konfiguration übernehmen.
  document.title = config.appName;

  // Theme laden (Grundlage für das spätere Skin-System).
  const themeLink = document.getElementById('pg-theme');
  if (themeLink) themeLink.href = `css/themes/${config.theme}.css`;

  const ctx = {
    config,
    events,
    modules,
    settings,
    ui,
    platform: Pegel.platform || null, // Browser- bzw. später Desktop-Funktionen
    desktop: document.getElementById('pg-desktop'),
  };

  modules.startAll(ctx);
  events.emit('app:ready', ctx);
})(window.Pegel);
