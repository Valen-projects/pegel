/*
 * Module: keyboard shortcuts.
 *
 *   Space bar   play / pause
 *   ← →         seek back / forward (config.seekStep seconds)
 *   ↑ ↓         louder / quieter (config.volumeStep)
 *   Z X C V B   previous, play, pause, stop, next (classic layout;
 *               on a German keyboard Y also works for "previous")
 *   S           shuffle on/off
 *   R           repeat: off → all → one
 *
 * Shortcuts have no effect while typing into an input field or holding Ctrl/Alt. If a
 * slider has the focus, the arrow keys control that slider.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  Pegel.modules.register({
    id: 'general.keyboard',
    type: 'general',
    name: 'Keyboard shortcuts',

    start(ctx) {
      const { events, config, modules } = ctx;

      function currentVolume() {
        const player = modules.get('core.player');
        return player && player.getVolume ? player.getVolume() : config.defaultVolume;
      }

      function changeVolume(delta) {
        const next = Math.min(1, Math.max(0, Math.round((currentVolume() + delta) * 100) / 100));
        events.emit('cmd:volume', next);
      }

      // Key → action. Letters by e.code (position on the keyboard): this way previous…next are
      // next to each other in the bottom row. The key labelled Z on QWERTZ (e.code "KeyY") is
      // also recognised as "previous".
      const KEYS = {
        Space: () => events.emit('cmd:toggle-pause'),
        ArrowLeft: () => events.emit('cmd:seek-by', -config.seekStep),
        ArrowRight: () => events.emit('cmd:seek-by', config.seekStep),
        ArrowUp: () => changeVolume(config.volumeStep),
        ArrowDown: () => changeVolume(-config.volumeStep),
        KeyZ: () => events.emit('cmd:prev'),
        KeyX: () => events.emit('cmd:play'),
        KeyC: () => events.emit('cmd:pause'),
        KeyV: () => events.emit('cmd:stop'),
        KeyB: () => events.emit('cmd:next'),
        KeyS: () => events.emit('cmd:toggle-shuffle'),
        KeyR: () => events.emit('cmd:toggle-repeat'),
      };

      function isTyping(el) {
        if (!el) return false;
        if (el.isContentEditable) return true;
        if (el.tagName === 'TEXTAREA' || el.tagName === 'SELECT') return true;
        return el.tagName === 'INPUT' && el.type !== 'range' && el.type !== 'button' && el.type !== 'checkbox';
      }

      document.addEventListener('keydown', (e) => {
        if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey) return;
        const target = e.target;
        if (isTyping(target)) return;
        // Slider focused: the arrow keys belong to the slider.
        if (target && target.tagName === 'INPUT' && target.type === 'range' && e.key.startsWith('Arrow')) return;

        const code = e.code === 'KeyY' && e.key.toLowerCase() === 'z' ? 'KeyZ' : e.code;
        const action = KEYS[code];
        if (!action) return;
        e.preventDefault(); // e.g. the space bar should not press a focused button / scroll
        action();
      });

      // Mouse click on buttons/sliders: do not keep the keyboard focus afterwards. Otherwise
      // the focus ring would appear around the last clicked button at the next key press, and
      // the arrow keys would move a slider instead of seeking. Everything stays reachable with
      // the Tab key.
      document.addEventListener('mousedown', (e) => {
        if (e.button !== 0) return;
        const btn = e.target.closest('button');
        if (btn) e.preventDefault(); // the button does not get the focus in the first place
      });
      document.addEventListener('pointerup', (e) => {
        const el = document.activeElement;
        if (e.pointerType !== 'touch' && el && el.tagName === 'INPUT' && el.type === 'range' && el.contains(e.target)) {
          el.blur();
        }
      });

      // On buttons, the space bar only triggers a click when it is released – this prevents the
      // space bar from pressing the last clicked button a second time after a mouse click.
      document.addEventListener('keyup', (e) => {
        if (e.code === 'Space' && !isTyping(e.target) && !e.ctrlKey && !e.altKey && !e.metaKey) e.preventDefault();
      });

      return { keys: Object.keys(KEYS) };
    },
  });
})(window.Pegel);
