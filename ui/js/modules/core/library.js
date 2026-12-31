/*
 * Modul: Bibliothek (Brücke zur Bibliothek im Rust-Kern).
 *
 * Der Rust-Kern kennt die Musikordner, liest sie im Hintergrund ein und
 * merkt sich die Titel-Infos. Dieses Modul hält eine Kopie für die
 * Oberfläche und übersetzt Befehle.
 *
 * Befehle:
 *   cmd:library-add-folder              Ordner-Dialog, dann hinzufügen
 *   cmd:library-remove-folder  path
 *   cmd:library-rescan
 *   cmd:library-play  { ids, replace?, start?, name? }
 *       Titel in die Playlist; replace = Liste ersetzen. start = Position
 *       innerhalb von ids, ab der gleich gespielt wird (oder weglassen).
 *
 * Meldungen:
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
    name: 'Bibliothek',

    start(ctx) {
      const { platform, events, config } = ctx;
      let lib = { version: 0, folders: [], tracks: [], recent: [], scanning: false };
      let ready = false;

      const available = () => platform && platform.available;

      function notice(message) {
        events.emit('library:notice', { message });
      }

      function fail(err) {
        console.error(`[${config.appName}] Bibliothek:`, err);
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
          refresh(); // z. B. wurde die Bibliothek gerade neu eingelesen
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
