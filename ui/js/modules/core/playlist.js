/*
 * Modul: Playlist (Brücke zur Playlist im Rust-Kern).
 *
 * Die Liste selbst verwaltet der Rust-Kern: Er sichert sie bei jeder Änderung
 * und gibt sie an die Wiedergabe weiter. Dieses Modul übersetzt Befehle der
 * Oberfläche und verteilt das Ergebnis.
 *
 * Befehle:
 *   cmd:playlist-add     { paths, replace?, at?, name?, play? }
 *   cmd:playlist-remove  [ids]
 *   cmd:playlist-clear
 *   cmd:playlist-move    { ids, before }   (before = id oder null = ans Ende)
 *   cmd:playlist-sort    'artist' | 'title' | 'album' | 'path'
 *   cmd:playlist-reverse
 *   cmd:playlist-open-file   (Dialog: M3U öffnen, ersetzt die Liste)
 *   cmd:playlist-save-file   (Dialog: als M3U speichern)
 *
 * Meldungen:
 *   source:loading   { name }                     Liste wird ersetzt
 *   playlist:loaded  { tracks, name, unreadable, missing }   neue Liste
 *   playlist:changed { tracks, added, firstAdded, removed, unreadable, missing }
 *   playlist:notice  { message }                  kurzer Hinweis
 *   source:error     { message }
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  Pegel.modules.register({
    id: 'core.playlist',
    type: 'core',
    name: 'Playlist',

    start(ctx) {
      const { platform, events, settings, config } = ctx;
      let tracks = [];
      let replaceToken = 0; // ein älteres "Ersetzen" darf ein neueres nicht überschreiben

      const available = () => platform && platform.available;

      function fail(err) {
        console.error(`[${config.appName}] Playlist:`, err);
        events.emit('source:error', { message: String(err) });
      }

      function loaded(view, name) {
        tracks = view.tracks;
        events.emit('playlist:loaded', {
          tracks,
          name,
          unreadable: view.unreadable,
          missing: view.missing,
        });
      }

      function changed(view) {
        tracks = view.tracks;
        events.emit('playlist:changed', {
          tracks,
          added: view.added,
          firstAdded: view.firstAdded ?? null,
          removed: view.removed,
          unreadable: view.unreadable,
          missing: view.missing,
        });
      }

      async function add({ paths, replace = false, at = null, name = '', play = false }) {
        if (!available() || !Array.isArray(paths) || !paths.length) return;
        const token = replace ? ++replaceToken : replaceToken;
        if (replace) events.emit('source:loading', { name });
        else events.emit('playlist:notice', { message: t('Füge hinzu …') });
        try {
          const view = await platform.invoke('playlist_add', { paths, replace, at });
          if (replace && token !== replaceToken) return;
          if (replace) loaded(view, name);
          else changed(view);
          if (!view.added) {
            events.emit('playlist:notice', { message: t('Keine Musik gefunden (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA).') });
          }
          if (play && view.firstAdded != null) events.emit('cmd:play-index', view.firstAdded);
          return view;
        } catch (err) {
          fail(err);
        }
      }

      async function edit(command, args) {
        if (!available()) return;
        try {
          changed(await platform.invoke(command, args || {}));
        } catch (err) {
          fail(err);
        }
      }

      events.on('cmd:playlist-add', add);
      events.on('cmd:playlist-remove', (ids) => {
        if (Array.isArray(ids) && ids.length) edit('playlist_remove', { ids });
      });
      events.on('cmd:playlist-clear', () => edit('playlist_clear'));
      events.on('cmd:playlist-move', ({ ids, before }) => {
        if (Array.isArray(ids) && ids.length) edit('playlist_move', { ids, before: before ?? null });
      });
      // Andere Module (z. B. die Bibliothek) haben die Liste im Kern geändert.
      events.on('playlist:external', ({ view, replace, name }) => {
        if (replace) {
          ++replaceToken;
          loaded(view, name);
        } else {
          changed(view);
        }
      });
      events.on('cmd:playlist-sort', (key) => edit('playlist_sort', { key }));
      events.on('cmd:playlist-reverse', () => edit('playlist_reverse'));

      events.on('cmd:playlist-open-file', async () => {
        if (!available()) return;
        try {
          const path = await platform.invoke('choose_playlist_file');
          if (!path) return;
          const name = String(path).split(/[\\/]/).pop();
          const token = ++replaceToken;
          events.emit('source:loading', { name });
          const view = await platform.invoke('playlist_open_file', { path });
          if (token === replaceToken) loaded(view, name);
        } catch (err) {
          fail(err);
        }
      });

      events.on('cmd:playlist-save-file', async () => {
        if (!available()) return;
        if (!tracks.length) {
          events.emit('playlist:notice', { message: t('Die Playlist ist leer – nichts zu speichern.') });
          return;
        }
        try {
          const path = await platform.invoke('choose_playlist_save');
          if (!path) return;
          await platform.invoke('playlist_save_file', { path });
          events.emit('playlist:notice', { message: t('Playlist gespeichert: {name}', { name: String(path).split(/[\\/]/).pop() }) });
        } catch (err) {
          fail(err);
        }
      });

      // Beim Start: letzte Playlist wiederherstellen. Gibt es noch keine
      // (erster Start mit dieser Version), den früher gemerkten Ordner laden.
      events.on('core:ready', async () => {
        try {
          const view = await platform.invoke('playlist_restore');
          if (view.running) {
            // Nur die Oberfläche ist neu (z. B. andere Sprache): Die Musik läuft
            // weiter, der Kern meldet noch einmal, was gerade spielt.
            if (view.restored) loaded(view, t('Letzte Playlist'));
            await platform.invoke('player_announce');
            return;
          }
          if (view.restored) {
            loaded(view, t('Letzte Playlist'));
            settings.remove('lastFolder');
            // Zuletzt gespielten Titel an der alten Stelle pausiert bereitlegen.
            if (settings.get('resumeOnStart', true) !== false) await platform.invoke('resume_last');
            return;
          }
          const lastFolder = settings.get('lastFolder', null);
          if (lastFolder) {
            const name = String(lastFolder).split(/[\\/]+/).filter(Boolean).pop() || lastFolder;
            const result = await add({ paths: [lastFolder], replace: true, name });
            if (result) settings.remove('lastFolder');
          }
        } catch (err) {
          fail(err);
        }
      });

      return {
        getTracks: () => tracks,
        add,
        /** Beim Start an der letzten Stelle fortsetzen? */
        resumeOnStart: () => settings.get('resumeOnStart', true) !== false,
        setResumeOnStart: (on) => settings.set('resumeOnStart', Boolean(on)),
      };
    },
  });
})(window.Pegel);
