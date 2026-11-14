/*
 * Modul: Medientasten der Tastatur (Play/Pause, Vor, Zurück, Stop).
 *
 * Der Rust-Kern meldet sich beim System als Medienspieler an
 * (src-tauri/src/media_keys.rs) und schickt gedrückte Tasten als Ereignis
 * "media". Hier werden sie zu denselben Befehlen wie die Knöpfe im Player.
 * Die Lautstärke-Tasten bleiben beim System.
 *
 * Außerdem: "Pausieren, wenn ein anderes Programm abspielt" (Rust:
 * auto_pause.rs) ein- und ausschalten. Gespeichert unter "autoPause".
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const ACTIONS = {
    play: 'cmd:play',
    pause: 'cmd:pause',
    toggle: 'cmd:toggle-pause',
    next: 'cmd:next',
    previous: 'cmd:prev',
    stop: 'cmd:stop',
    quit: 'cmd:quit', // "Beenden" aus dem Medien-Bedienfeld des Systems
  };

  Pegel.modules.register({
    id: 'general.media-keys',
    type: 'general',
    name: 'Medientasten',

    start(ctx) {
      const { platform, events, settings } = ctx;
      const available = Boolean(platform && platform.available);
      let autoPause = settings.get('autoPause', true) !== false;

      function sendAutoPause() {
        if (!available) return;
        platform.invoke('auto_pause_set', { enabled: autoPause }).catch((err) => console.error('[Pegel] Auto-Pause:', err));
      }

      if (available) {
        platform.listen('media', (action) => {
          const cmd = ACTIONS[action];
          if (cmd) events.emit(cmd);
        });
        events.on('core:ready', sendAutoPause);
      }

      return {
        available: () => available,
        autoPause: () => autoPause,
        setAutoPause(on) {
          autoPause = Boolean(on);
          settings.set('autoPause', autoPause);
          sendAutoPause();
        },
      };
    },
  });
})(window.Pegel);
