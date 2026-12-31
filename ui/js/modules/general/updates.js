/*
 * Module: updates (only for the AppImage, see src-tauri/src/updater.rs).
 *
 * Shortly after startup, Pegel asks whether there is a newer version. If so: a notice
 * in the display and "Install update to version …" at the top of the menu. Where Pegel
 * cannot update itself (everything except the AppImage), the core never reports
 * anything – then this module does not show anything either.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  /** Wait this long after startup (Pegel should start up undisturbed first). */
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
          console.warn('[Pegel] Checking for updates failed:', err);
          update = null;
        }
        if (update) notice(t('Neue Version {version} verfügbar – Menü → Update installieren', { version: update.version }));
      }

      async function install() {
        if (!update || installing) return;
        installing = true;
        notice(t('Update auf Version {version} wird geladen …', { version: update.version }));
        try {
          await platform.invoke('update_install'); // restarts Pegel afterwards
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
        /** Update that was found, or null. */
        pending: () => (installing ? null : update),
        install,
        /** Can this package update itself? (only the AppImage) */
        supported: () => supported,
        /** Check for new versions at startup? */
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
