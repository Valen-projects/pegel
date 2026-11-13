/*
 * Modul: Musikquelle "Lokaler Ordner".
 *
 * - "cmd:open-folder" → öffnet den Ordner-Dialog des Systems
 * - liest den Ordner im Rust-Kern ein (samt Unterordnern und Titel-Infos)
 * - merkt sich den Ordner und lädt ihn beim nächsten Start automatisch
 *
 * Meldungen an andere Module:
 *   source:loading   { source, location, name }
 *   playlist:loaded  { source, location, name, tracks, unreadable }
 *   source:error     { source, location, name, message }
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const SOURCE = 'local';
  const LAST_FOLDER_KEY = 'lastFolder';

  /** Letzter Teil eines Pfads, z. B. "/home/x/Musik/Rock" → "Rock". */
  function folderName(path) {
    const parts = String(path).split(/[\\/]+/).filter(Boolean);
    return parts.length ? parts[parts.length - 1] : String(path);
  }

  Pegel.modules.register({
    id: 'source.local',
    type: 'source',
    name: 'Lokaler Ordner',

    start(ctx) {
      const { platform, events, settings, config } = ctx;
      let loadToken = 0; // verhindert, dass ein älteres Ergebnis ein neueres überschreibt

      async function load(location) {
        if (!platform || !platform.available) return;
        const token = ++loadToken;
        const name = folderName(location);
        events.emit('source:loading', { source: SOURCE, location, name });

        try {
          const report = await platform.invoke('scan_folder', { path: location });
          if (token !== loadToken) return;
          settings.set(LAST_FOLDER_KEY, location);
          events.emit('playlist:loaded', {
            source: SOURCE,
            location,
            name,
            tracks: report.tracks,
            unreadable: report.unreadable,
          });
        } catch (err) {
          if (token !== loadToken) return;
          console.error(`[${config.appName}] Ordner konnte nicht gelesen werden:`, err);
          events.emit('source:error', { source: SOURCE, location, name, message: String(err) });
        }
      }

      async function chooseFolder() {
        if (!platform || !platform.available) {
          events.emit('source:error', {
            source: SOURCE,
            message: 'Ordner öffnen geht nur in der Pegel-App (nicht in der Browser-Vorschau).',
          });
          return;
        }
        try {
          const path = await platform.invoke('choose_folder');
          if (path) await load(path);
        } catch (err) {
          console.error(`[${config.appName}] Ordner-Dialog fehlgeschlagen:`, err);
        }
      }

      events.on('cmd:open-folder', chooseFolder);

      // Beim Start den zuletzt gewählten Ordner wieder laden.
      events.on('core:ready', () => {
        const last = settings.get(LAST_FOLDER_KEY, null);
        if (last) load(last);
      });

      return { load, chooseFolder };
    },
  });
})(window.Pegel);
