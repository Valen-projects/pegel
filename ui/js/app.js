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

  const { config, events, modules, settings, ui, windows } = Pegel;

  // Name aus der zentralen Konfiguration übernehmen.
  document.title = config.appName;

  // Theme laden (Grundlage für das spätere Skin-System).
  // Nur neu laden, wenn ein anderes Theme eingestellt ist – sonst würden die
  // Fenster kurz ohne Design vermessen.
  const themeLink = document.getElementById('pg-theme');
  const themeHref = `css/themes/${config.theme}.css`;
  if (themeLink && themeLink.getAttribute('href') !== themeHref) {
    themeLink.href = themeHref;
    themeLink.addEventListener('load', () => windows.applyLayout(), { once: true });
  }

  const desktop = document.getElementById('pg-desktop');
  windows.init(desktop);

  const ctx = {
    config,
    events,
    modules,
    settings,
    ui,
    windows, // Fenster-Manager: Fenster anlegen, zeigen, ausblenden
    platform: Pegel.platform || null, // Browser- bzw. später Desktop-Funktionen
    desktop,
  };

  function start() {
    modules.startAll(ctx);
    windows.applyLayout(); // Fenster an gespeicherte bzw. Standard-Positionen setzen
    events.emit('app:ready', ctx);
  }

  if (ctx.platform && ctx.platform.available) {
    // Dem Rust-Kern als Allererstes die Sprache mitteilen: Die Module holen sich
    // gleich beim Start Texte von ihm (z. B. die Anleitung im Info-Fenster).
    ctx.platform
      .invoke('set_language', { id: Pegel.i18n.language })
      .catch((err) => console.error(`[${config.appName}] Sprache nicht übernommen:`, err))
      .then(start)
      // Verbindung zum Rust-Kern prüfen und melden.
      .then(() => ctx.platform.invoke('core_info'))
      .then((info) => events.emit('core:ready', info))
      .catch((err) => {
        console.error(`[${config.appName}] Rust-Kern antwortet nicht:`, err);
        events.emit('core:missing', err);
      });
  } else {
    start();
    events.emit('core:missing', null);
  }
})(window.Pegel);
