/*
 * Modul: Musikquelle "Lokale Dateien".
 *
 * Öffnet die Auswahl-Dialoge des Systems und gibt die gewählten Pfade an die
 * Playlist (cmd:playlist-add). Das Einlesen (samt Unterordnern und
 * Titel-Infos) erledigt der Rust-Kern.
 *
 *   cmd:open-folder  Ordner wählen – ersetzt die Playlist
 *   cmd:add-folder   Ordner wählen – ans Ende der Playlist
 *   cmd:add-files    Dateien wählen – ans Ende der Playlist
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  /** Letzter Teil eines Pfads, z. B. "/home/x/Musik/Rock" → "Rock". */
  function folderName(path) {
    const parts = String(path).split(/[\\/]+/).filter(Boolean);
    return parts.length ? parts[parts.length - 1] : String(path);
  }

  Pegel.modules.register({
    id: 'source.local',
    type: 'source',
    name: 'Lokale Dateien',

    start(ctx) {
      const { platform, events, config } = ctx;

      function needsApp() {
        if (platform && platform.available) return false;
        events.emit('source:error', {
          message: t('Musik öffnen geht nur in der Pegel-App (nicht in der Browser-Vorschau).'),
        });
        return true;
      }

      async function pickFolder(replace) {
        if (needsApp()) return;
        try {
          const path = await platform.invoke('choose_folder');
          if (path) events.emit('cmd:playlist-add', { paths: [path], replace, name: folderName(path) });
        } catch (err) {
          console.error(`[${config.appName}] Ordner-Dialog fehlgeschlagen:`, err);
        }
      }

      async function pickFiles() {
        if (needsApp()) return;
        try {
          const paths = await platform.invoke('choose_files');
          if (paths && paths.length) events.emit('cmd:playlist-add', { paths });
        } catch (err) {
          console.error(`[${config.appName}] Datei-Dialog fehlgeschlagen:`, err);
        }
      }

      events.on('cmd:open-folder', () => pickFolder(true));
      events.on('cmd:add-folder', () => pickFolder(false));
      events.on('cmd:add-files', pickFiles);

      return { pickFolder, pickFiles };
    },
  });
})(window.Pegel);
