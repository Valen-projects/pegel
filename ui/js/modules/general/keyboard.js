/*
 * Modul: Tastenkürzel.
 *
 *   Leertaste   Play / Pause
 *   ← →         zurück- / vorspulen (config.seekStep Sekunden)
 *   ↑ ↓         lauter / leiser (config.volumeStep)
 *   Z X C V B   Zurück, Play, Pause, Stop, Vor (klassische Belegung;
 *               auf deutscher Tastatur geht für "Zurück" auch Y)
 *   S           Zufall an/aus
 *   R           Wiederholen: aus → alle → einer
 *
 * Kürzel wirken nicht, solange man in ein Eingabefeld tippt oder Strg/Alt
 * gedrückt hält. Steht der Fokus auf einem Schieberegler, steuern die
 * Pfeiltasten diesen Regler.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  Pegel.modules.register({
    id: 'general.keyboard',
    type: 'general',
    name: 'Tastenkürzel',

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

      // Taste → Aktion. Buchstaben über e.code (Lage auf der Tastatur): so liegen
      // Zurück…Vor nebeneinander in der unteren Reihe. Die beschriftete Z-Taste
      // auf QWERTZ (e.code "KeyY") wird zusätzlich als "Zurück" erkannt.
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
        // Schieberegler im Fokus: Pfeiltasten gehören dem Regler.
        if (target && target.tagName === 'INPUT' && target.type === 'range' && e.key.startsWith('Arrow')) return;

        const code = e.code === 'KeyY' && e.key.toLowerCase() === 'z' ? 'KeyZ' : e.code;
        const action = KEYS[code];
        if (!action) return;
        e.preventDefault(); // z. B. Leertaste soll keinen fokussierten Knopf drücken / nicht scrollen
        action();
      });

      // Mausklick auf Knöpfe/Regler: danach keinen Tastatur-Fokus behalten.
      // Sonst erscheint beim nächsten Tastendruck der Fokus-Rahmen um den
      // zuletzt geklickten Knopf, und Pfeiltasten würden einen Regler
      // verstellen statt zu spulen. Mit der Tab-Taste bleibt alles erreichbar.
      document.addEventListener('mousedown', (e) => {
        if (e.button !== 0) return;
        const btn = e.target.closest('button');
        if (btn) e.preventDefault(); // Knopf bekommt gar nicht erst den Fokus
      });
      document.addEventListener('pointerup', (e) => {
        const el = document.activeElement;
        if (e.pointerType !== 'touch' && el && el.tagName === 'INPUT' && el.type === 'range' && el.contains(e.target)) {
          el.blur();
        }
      });

      // Leertaste löst bei Knöpfen erst beim Loslassen einen Klick aus –
      // das hier verhindert, dass nach einem Mausklick die Leertaste den
      // zuletzt geklickten Knopf ein zweites Mal drückt.
      document.addEventListener('keyup', (e) => {
        if (e.code === 'Space' && !isTyping(e.target) && !e.ctrlKey && !e.altKey && !e.metaKey) e.preventDefault();
      });

      return { keys: Object.keys(KEYS) };
    },
  });
})(window.Pegel);
