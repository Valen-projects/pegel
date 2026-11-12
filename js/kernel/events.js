/*
 * Kern: Nachrichtenbus.
 *
 * Module sprechen nicht direkt miteinander, sondern schicken Nachrichten
 * ("Ereignisse"). So kann man Module austauschen, ohne andere anzufassen.
 *
 * Namenskonvention:
 *   cmd:…      Befehle  (z. B. "cmd:play")           – "bitte tu etwas"
 *   engine:…   Meldungen der Audio-Engine            – "ist passiert"
 *   playlist:… Meldungen der Playlist
 *   source:…   Meldungen von Musikquellen
 *   app:…      Lebenszyklus der App
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const listeners = new Map();

  /** Auf ein Ereignis hören. Gibt eine Funktion zum Abmelden zurück. */
  function on(name, fn) {
    if (!listeners.has(name)) listeners.set(name, new Set());
    listeners.get(name).add(fn);
    return () => off(name, fn);
  }

  function off(name, fn) {
    const set = listeners.get(name);
    if (set) set.delete(fn);
  }

  /** Ereignis auslösen. Ein Fehler in einem Empfänger stoppt die anderen nicht. */
  function emit(name, payload) {
    const set = listeners.get(name);
    if (!set) return;
    for (const fn of [...set]) {
      try {
        fn(payload);
      } catch (err) {
        console.error(`[${Pegel.config.appName}] Fehler bei Ereignis "${name}":`, err);
      }
    }
  }

  Pegel.events = Object.freeze({ on, off, emit });
})(window.Pegel);
