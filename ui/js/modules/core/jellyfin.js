/*
 * Modul: Jellyfin (Brücke zur Jellyfin-Anbindung im Rust-Kern).
 *
 * Der Rust-Kern meldet sich beim Server an, lädt die Titelliste (und merkt
 * sie sich für den nächsten Start), streamt Titel und lädt sie auf Wunsch
 * herunter. Heruntergeladene Titel spielen auch ohne Verbindung.
 *
 * Befehle:
 *   cmd:jellyfin-login     { server, user, password }
 *   cmd:jellyfin-logout
 *   cmd:jellyfin-refresh
 *   cmd:jellyfin-choose-dir                 Ordner-Dialog für Downloads
 *   cmd:jellyfin-download  ids
 *   cmd:jellyfin-delete    ids              heruntergeladene Dateien löschen
 *   cmd:jellyfin-play      { ids, replace?, start?, name? }   wie cmd:library-play
 *
 * Meldungen:
 *   jellyfin:changed   { connected, server, serverName, userName, downloadDir,
 *                        version, tracks, downloaded, loading, downloading }
 *   jellyfin:progress  { done, total }          Titelliste wird geladen
 *   jellyfin:download  { done, total, title }   oder null (fertig)
 *   jellyfin:login     { ok, error? }
 *   jellyfin:notice    { message }
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  Pegel.modules.register({
    id: 'core.jellyfin',
    type: 'core',
    name: 'Jellyfin',

    start(ctx) {
      const { platform, events, config, settings } = ctx;
      let jf = { connected: false, version: 0, tracks: [], downloaded: [], loading: false, downloading: false, downloadDir: '' };
      let ready = false;

      const available = () => platform && platform.available;

      function notice(message) {
        events.emit('jellyfin:notice', { message });
      }

      function fail(err) {
        console.error(`[${config.appName}] Jellyfin:`, err);
        notice(String(err));
      }

      function apply(view) {
        jf = view;
        events.emit('jellyfin:changed', jf);
      }

      async function refresh() {
        if (!available()) return;
        try {
          apply(await platform.invoke('jellyfin_get'));
        } catch (err) {
          fail(err);
        }
      }

      async function call(command, args) {
        if (!available()) {
          notice(t('Jellyfin gibt es nur in der Pegel-App (nicht in der Browser-Vorschau).'));
          return false;
        }
        try {
          apply(await platform.invoke(command, args || {}));
          return true;
        } catch (err) {
          fail(err);
          return false;
        }
      }

      events.on('cmd:jellyfin-login', async ({ server, user, password }) => {
        if (!available()) {
          events.emit('jellyfin:login', { ok: false, error: t('Jellyfin gibt es nur in der Pegel-App.') });
          return;
        }
        try {
          apply(await platform.invoke('jellyfin_login', { server, user, password }));
          // Adresse und Name fürs nächste Mal vorschlagen (kein Passwort!)
          settings.set('jellyfinLogin', { server, user });
          events.emit('jellyfin:login', { ok: true });
        } catch (err) {
          events.emit('jellyfin:login', { ok: false, error: String(err) });
        }
      });
      events.on('cmd:jellyfin-logout', () => call('jellyfin_logout'));
      events.on('cmd:jellyfin-refresh', () => call('jellyfin_refresh'));
      events.on('cmd:jellyfin-choose-dir', async () => {
        if (!available()) return;
        try {
          const path = await platform.invoke('choose_folder');
          if (path) await call('jellyfin_set_download_dir', { path });
        } catch (err) {
          fail(err);
        }
      });
      events.on('cmd:jellyfin-download', async (ids) => {
        if (!Array.isArray(ids) || !ids.length) return;
        const left = ids.filter((id) => !jf.downloaded.includes(id));
        if (!left.length) {
          notice(t('Schon heruntergeladen.'));
          return;
        }
        if (await call('jellyfin_download', { version: jf.version, ids: left })) {
          notice(t('{n} Titel zum Herunterladen vorgemerkt.', { n: left.length }));
        } else refresh();
      });
      events.on('cmd:jellyfin-delete', async (ids) => {
        if (!Array.isArray(ids) || !ids.length) return;
        if (await call('jellyfin_delete_downloads', { version: jf.version, ids })) {
          notice(t('{n} Downloads gelöscht (die Titel bleiben auf dem Server).', { n: ids.length }));
        } else refresh();
      });

      events.on('cmd:jellyfin-play', async ({ ids, replace = false, start = null, name = 'Jellyfin' }) => {
        if (!available() || !Array.isArray(ids) || !ids.length) return;
        try {
          const view = await platform.invoke('playlist_add_jellyfin', { version: jf.version, ids, replace, at: null });
          events.emit('playlist:external', { view, replace, name });
          if (start != null && view.firstAdded != null) events.emit('cmd:play-index', view.firstAdded + start);
          if (!replace && start == null) notice(t('{n} Titel an die Playlist angehängt.', { n: view.added }));
        } catch (err) {
          fail(err);
          refresh(); // z. B. wurde die Liste gerade neu geladen
        }
      });

      if (available()) {
        platform.listen('jellyfin', (ev) => {
          if (!ev) return;
          switch (ev.type) {
            case 'loading':
              jf.loading = true;
              events.emit('jellyfin:progress', { done: ev.done, total: ev.total });
              break;
            case 'loaded':
              refresh();
              break;
            case 'error':
              jf.loading = false;
              events.emit('jellyfin:progress', null);
              notice(ev.message);
              break;
            case 'download':
              events.emit('jellyfin:download', { done: ev.done, total: ev.total, title: ev.title });
              break;
            case 'downloaded': {
              events.emit('jellyfin:download', null);
              let text = t('{n} Titel heruntergeladen.', { n: ev.ok });
              if (ev.failed) text += ` ${t('{n} fehlgeschlagen', { n: ev.failed })}${ev.message ? ` – ${ev.message}` : '.'}`;
              notice(text);
              refresh();
              break;
            }
            default:
              break;
          }
        });
      }

      events.on('core:ready', () => {
        if (ready) return;
        ready = true;
        refresh();
      });

      return {
        get: () => jf,
        refresh,
      };
    },
  });
})(window.Pegel);
