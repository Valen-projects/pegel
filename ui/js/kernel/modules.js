/*
 * Kernel: module management (plugin system).
 *
 * Every part of the player is a module and registers like this:
 *
 *   Pegel.modules.register({
 *     id:    'vis.spectrum',          // unique name
 *     type:  'vis',                   // kind of module (see TYPE_ORDER)
 *     name:  'Spectrum bars',         // display name
 *     start(ctx) { …; return api; },  // called at startup
 *   });
 *
 * ctx contains everything a module needs: config, events, modules, settings, ui,
 * platform and the element "desktop" for windows.
 *
 * Module types (start order):
 *   core     heart: audio engine, playlist
 *   meta     reads track information (tags)
 *   source   music sources: local folder, later Jellyfin, Navidrome …
 *   dsp      sound processing, e.g. an equalizer
 *   window   windows: main window, playlist, equalizer window …
 *   vis      visualisations
 *   general  other things: keyboard shortcuts etc.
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
      throw new Error('A module needs at least "id" and "start()".');
    }
    if (!TYPE_ORDER.includes(def.type)) {
      throw new Error(`Unknown module type "${def.type}" in module "${def.id}".`);
    }
    if (registry.some((d) => d.id === def.id)) {
      throw new Error(`Modul "${def.id}" is already registered.`);
    }
    registry.push(def);
  }

  /** Starts all registered modules in the order of their types. */
  function startAll(ctx) {
    const ordered = [...registry].sort(
      (a, b) => TYPE_ORDER.indexOf(a.type) - TYPE_ORDER.indexOf(b.type)
    );
    for (const def of ordered) {
      try {
        instances.set(def.id, def.start(ctx) || {});
      } catch (err) {
        // A broken module must not bring down the player.
        console.error(`[${Pegel.config.appName}] Modul "${def.id}" could not start and is skipped:`, err);
      }
    }
  }

  /** Returns the interface (api) of a running module or null. */
  function get(id) {
    return instances.get(id) || null;
  }

  /** Overview of all modules, optionally filtered by type. */
  function list(type) {
    return registry
      .filter((d) => !type || d.type === type)
      .map((d) => ({ id: d.id, type: d.type, name: d.name || d.id, running: instances.has(d.id) }));
  }

  Pegel.modules = Object.freeze({ TYPES: TYPE_ORDER.slice(), register, startAll, get, list });
})(window.Pegel);
