/*
 * Module: library (bridge to the library in the Rust core).
 *
 * The Rust core knows the music folders, scans them in the background and remembers the
 * track information. This module keeps a copy for the user interface and translates
 * commands.
 *
 * Commands:
 *   cmd:library-add-folder              folder dialog, then add
 *   cmd:library-remove-folder  path
 *   cmd:library-rescan
 *   cmd:library-play  { ids, replace?, start?, name? }
 *       Tracks into the playlist; replace = replace the list. start = position
 *       within ids from which to play immediately (or leave it out).
 *
 * Messages:
 *   library:changed   { version, folders, tracks, recent, scanning }
 *   library:progress  { done, total }
 *   library:scanned   { total, added, updated, removed, unreadable, offline }
 *   library:recent    [ids]
 *   library:notice    { message }
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  Pegel.modules.register({
    id: 'core.library',
    type: 'core',
    name: 'Library',

    start(ctx) {
      const { platform, events, config } = ctx;
      let lib = { version: 0, folders: [], tracks: [], recent: [], scanning: false };
      let ready = false;

      const available = () => platform && platform.available;

      function notice(message) {
        events.emit('library:notice', { message });
      }

      function fail(err) {
        console.error(`[${config.appName}] Library:`, err);
        notice(String(err));
      }

      function apply(view) {
        lib = view;
        events.emit('library:changed', lib);
      }

      async function refresh() {
        if (!available()) return;
        try {
          apply(await platform.invoke('library_get'));
        } catch (err) {
          fail(err);
        }
      }

      async function call(command, args) {
        if (!available()) {
          notice(t('Die Bibliothek gibt es nur in der Pegel-App (nicht in der Browser-Vorschau).'));
          return;
        }
        try {
          apply(await platform.invoke(command, args || {}));
        } catch (err) {
          fail(err);
        }
      }

      events.on('cmd:library-add-folder', async () => {
        if (!available()) return call('library_get');
        try {
          const path = await platform.invoke('choose_folder');
          if (!path) return;
          if (lib.folders.includes(path)) {
            notice(t('Dieser Ordner ist schon in der Bibliothek.'));
            return;
          }
          await call('library_add_folder', { path });
        } catch (err) {
          fail(err);
        }
      });
      events.on('cmd:library-remove-folder', (path) => call('library_remove_folder', { path }));
      events.on('cmd:library-rescan', () => call('library_rescan'));

      events.on('cmd:library-play', async ({ ids, replace = false, start = null, name = t('Bibliothek') }) => {
        if (!available() || !Array.isArray(ids) || !ids.length) return;
        try {
          const view = await platform.invoke('playlist_add_library', {
            version: lib.version,
            ids,
            replace,
            at: null,
          });
          events.emit('playlist:external', { view, replace, name });
          if (start != null && view.firstAdded != null) events.emit('cmd:play-index', view.firstAdded + start);
          if (!replace && start == null) notice(t('{n} Titel an die Playlist angehängt.', { n: view.added }));
        } catch (err) {
          fail(err);
          refresh(); // e.g. the library has just been rescanned
        }
      });

      if (available()) {
        platform.listen('library', (ev) => {
          if (!ev) return;
          if (ev.type === 'progress') {
            lib.scanning = true;
            events.emit('library:progress', { done: ev.done, total: ev.total });
          } else if (ev.type === 'scanned') {
            events.emit('library:scanned', ev);
            refresh();
          } else if (ev.type === 'history') {
            lib.recent = ev.recent || [];
            events.emit('library:recent', lib.recent);
          }
        });
      }

      events.on('core:ready', () => {
        if (ready) return;
        ready = true;
        refresh();
      });

      return {
        get: () => lib,
        refresh,
      };
    },
  });
})(window.Pegel);
