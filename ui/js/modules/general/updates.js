/*
 * Modul: Updates (nur für das AppImage, siehe src-tauri/src/updater.rs).
 *
 * Kurz nach dem Start fragt Pegel nach, ob es eine neuere Version gibt. Wenn
 * ja: Hinweis in der Anzeige und oben im Menü "Update auf Version … installieren".
 * Wo Pegel sich nicht selbst aktualisieren kann (alles außer dem AppImage),
 * meldet der Kern nie etwas – dann zeigt dieses Modul auch nichts an.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  /** So lange nach dem Start warten (Pegel soll erst in Ruhe hochfahren). */
  const CHECK_DELAY_MS = 5000;

  Pegel.modules.register({
    id: 'general.updates',
    type: 'general',
    name: 'Updates',

    start(ctx) {
      const { platform, events, settings } = ctx;
      const available = Boolean(platform && platform.available);
      let update = null; // { version, currentVersion, notes }
      let installing = false;
      let supported = false;
      const searching = () => settings.get('updateCheck', true) !== false;

      const notice = (message) => events.emit('playlist:notice', { message });

      async function check() {
        if (!searching()) return;
        try {
          update = await platform.invoke('update_check');
        } catch (err) {
          console.warn('[Pegel] Nach Updates suchen fehlgeschlagen:', err);
          update = null;
        }
        if (update) notice(t('Neue Version {version} verfügbar – Menü → Update installieren', { version: update.version }));
      }

      async function install() {
        if (!update || installing) return;
        installing = true;
        notice(t('Update auf Version {version} wird geladen …', { version: update.version }));
        try {
          await platform.invoke('update_install'); // startet Pegel danach neu
        } catch (err) {
          installing = false;
          notice(t('Update fehlgeschlagen: {e}', { e: err }));
        }
      }

      if (available) {
        events.on('core:ready', () => {
          platform.invoke('update_supported').then((yes) => { supported = yes; }).catch(() => {});
          setTimeout(check, CHECK_DELAY_MS);
        });
      }

      return {
        /** Gefundenes Update oder null. */
        pending: () => (installing ? null : update),
        install,
        /** Kann sich dieses Paket selbst aktualisieren? (nur das AppImage) */
        supported: () => supported,
        /** Beim Start nach neuen Versionen suchen? */
        searching,
        setSearching(on) {
          settings.set('updateCheck', Boolean(on));
          if (on) check();
          else update = null;
        },
      };
    },
  });
})(window.Pegel);
