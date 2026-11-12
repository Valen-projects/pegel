/*
 * Kern: Modul-Verwaltung (Plugin-System).
 *
 * Jeder Teil des Players ist ein Modul und meldet sich so an:
 *
 *   Pegel.modules.register({
 *     id:    'vis.spectrum',          // eindeutiger Name
 *     type:  'vis',                   // Art des Moduls (siehe TYPE_ORDER)
 *     name:  'Spektrum-Balken',       // Anzeigename
 *     start(ctx) { …; return api; },  // wird beim Start aufgerufen
 *   });
 *
 * ctx enthält alles, was ein Modul braucht: config, events, modules,
 * settings, ui, platform und das Element "desktop" für Fenster.
 *
 * Modultypen (Startreihenfolge):
 *   core     Herzstück: Audio-Engine, Playlist
 *   meta     liest Titel-Informationen (Tags)
 *   source   Musikquellen: lokaler Ordner, später Jellyfin, Navidrome …
 *   dsp      Klangbearbeitung, später z. B. Equalizer
 *   window   Fenster: Hauptfenster, Playlist, später Equalizer-Fenster
 *   vis      Visualisierungen
 *   general  Sonstiges: Tastenkürzel usw.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const TYPE_ORDER = ['core', 'meta', 'source', 'dsp', 'window', 'vis', 'general'];
  const registry = [];
  const instances = new Map();

  function register(def) {
    if (!def || !def.id || typeof def.start !== 'function') {
      throw new Error('Ein Modul braucht mindestens "id" und "start()".');
    }
    if (!TYPE_ORDER.includes(def.type)) {
      throw new Error(`Unbekannter Modultyp "${def.type}" bei Modul "${def.id}".`);
    }
    if (registry.some((d) => d.id === def.id)) {
      throw new Error(`Modul "${def.id}" ist bereits angemeldet.`);
    }
    registry.push(def);
  }

  /** Startet alle angemeldeten Module in der Reihenfolge ihrer Typen. */
  function startAll(ctx) {
    const ordered = [...registry].sort(
      (a, b) => TYPE_ORDER.indexOf(a.type) - TYPE_ORDER.indexOf(b.type)
    );
    for (const def of ordered) {
      try {
        instances.set(def.id, def.start(ctx) || {});
      } catch (err) {
        // Ein defektes Modul darf den Player nicht lahmlegen.
        console.error(`[${Pegel.config.appName}] Modul "${def.id}" konnte nicht starten und wird übersprungen:`, err);
      }
    }
  }

  /** Liefert die Schnittstelle (api) eines laufenden Moduls oder null. */
  function get(id) {
    return instances.get(id) || null;
  }

  /** Übersicht aller Module, optional nach Typ gefiltert. */
  function list(type) {
    return registry
      .filter((d) => !type || d.type === type)
      .map((d) => ({ id: d.id, type: d.type, name: d.name || d.id, running: instances.has(d.id) }));
  }

  Pegel.modules = Object.freeze({ TYPES: TYPE_ORDER.slice(), register, startAll, get, list });
})(window.Pegel);
