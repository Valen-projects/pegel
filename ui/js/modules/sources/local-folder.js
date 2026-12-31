/*
 * Module: music source "local files".
 *
 * Opens the selection dialogs of the system and passes the chosen paths to the playlist
 * (cmd:playlist-add). The Rust core does the reading (including subfolders and track
 * information).
 *
 *   cmd:open-folder  choose a folder – replaces the playlist
 *   cmd:add-folder   choose a folder – to the end of the playlist
 *   cmd:add-files    choose files – to the end of the playlist
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  /** Last part of a path, e.g. "/home/x/Music/Rock" → "Rock". */
  function folderName(path) {
    const parts = String(path).split(/[\\/]+/).filter(Boolean);
    return parts.length ? parts[parts.length - 1] : String(path);
  }

  Pegel.modules.register({
    id: 'source.local',
    type: 'source',
    name: 'Local files',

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
          console.error(`[${config.appName}] Folder dialog failed:`, err);
        }
      }

      async function pickFiles() {
        if (needsApp()) return;
        try {
          const paths = await platform.invoke('choose_files');
          if (paths && paths.length) events.emit('cmd:playlist-add', { paths });
        } catch (err) {
          console.error(`[${config.appName}] File dialog failed:`, err);
        }
      }

      events.on('cmd:open-folder', () => pickFolder(true));
      events.on('cmd:add-folder', () => pickFolder(false));
      events.on('cmd:add-files', pickFiles);

      return { pickFolder, pickFiles };
    },
  });
})(window.Pegel);
