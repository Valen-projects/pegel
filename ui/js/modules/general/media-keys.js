/*
 * Modul: Medientasten der Tastatur (Play/Pause, Vor, Zurück, Stop).
 *
 * Der Rust-Kern meldet sich beim System als Medienspieler an
 * (src-tauri/src/media_keys.rs) und schickt gedrückte Tasten als Ereignis
 * "media". Hier werden sie zu denselben Befehlen wie die Knöpfe im Player.
 * Die Lautstärke-Tasten bleiben beim System.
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
  };

  Pegel.modules.register({
    id: 'general.media-keys',
    type: 'general',
    name: 'Medientasten',

    start(ctx) {
      const { platform, events } = ctx;
      if (!platform || !platform.available) return {};
      platform.listen('media', (action) => {
        const cmd = ACTIONS[action];
        if (cmd) events.emit(cmd);
      });
      return {};
    },
  });
})(window.Pegel);
