/*
 * Plattform: Brücke zum Rust-Kern (über Tauri).
 *
 * Alles, was die Oberfläche vom Kern braucht, läuft über dieses Objekt:
 *   Pegel.platform.invoke('befehl', { … })  → Antwort als Promise
 *   Pegel.platform.listen('meldung', fn)    → Meldungen vom Kern empfangen
 *
 * Wird die Oberfläche ohne Tauri geöffnet (z. B. index.html im Browser),
 * ist available = false: Die Fenster funktionieren, aber es gibt keine Musik.
 * Für Android gibt es später eine eigene Datei mit derselben Schnittstelle.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const tauri = window.__TAURI__;
  const available = Boolean(tauri && tauri.core && tauri.event);

  function invoke(command, args) {
    if (!available) {
      return Promise.reject(new Error(`Kein Rust-Kern verfügbar (Befehl "${command}").`));
    }
    return tauri.core.invoke(command, args);
  }

  /** Meldung vom Kern abonnieren. Gibt (als Promise) eine Abmelde-Funktion zurück. */
  function listen(event, handler) {
    if (!available) return Promise.resolve(() => {});
    return tauri.event.listen(event, (e) => handler(e.payload));
  }

  Pegel.platform = Object.freeze({
    kind: available ? 'tauri' : 'browser',
    available,
    invoke,
    listen,
  });
})(window.Pegel);
