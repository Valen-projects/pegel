/*
 * Module: media keys of the keyboard (play/pause, next, previous, stop).
 *
 * The Rust core registers with the system as a media player
 * (src-tauri/src/media_keys.rs) and sends pressed keys as the event "media". Here they
 * become the same commands as the buttons in the player. The volume keys stay with the
 * system.
 *
 * Also: switch "Pause when another program is playing" (Rust: auto_pause.rs) on and
 * off. Stored under "autoPause".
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
    quit: 'cmd:quit', // "Quit" from the media controls of the system
  };

  Pegel.modules.register({
    id: 'general.media-keys',
    type: 'general',
    name: 'Media keys',

    start(ctx) {
      const { platform, events, settings } = ctx;
      const available = Boolean(platform && platform.available);
      let autoPause = settings.get('autoPause', true) !== false;

      function sendAutoPause() {
        if (!available) return;
        platform.invoke('auto_pause_set', { enabled: autoPause }).catch((err) => console.error('[Pegel] Auto pause:', err));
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
