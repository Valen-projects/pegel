/*
 * Kernel: message bus.
 *
 * Modules do not talk to each other directly but send messages ("events"). This way
 * modules can be replaced without touching others.
 *
 * Naming convention:
 *   cmd:…      commands (e.g. "cmd:play")             – "please do something"
 *   engine:…   messages of the audio engine           – "has happened"
 *   playlist:… messages of the playlist
 *   source:…   messages of music sources
 *   app:…      life cycle of the app
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const listeners = new Map();

  /** Listen to an event. Returns a function to unsubscribe. */
  function on(name, fn) {
    if (!listeners.has(name)) listeners.set(name, new Set());
    listeners.get(name).add(fn);
    return () => off(name, fn);
  }

  function off(name, fn) {
    const set = listeners.get(name);
    if (set) set.delete(fn);
  }

  /** Trigger an event. An error in one receiver does not stop the others. */
  function emit(name, payload) {
    const set = listeners.get(name);
    if (!set) return;
    for (const fn of [...set]) {
      try {
        fn(payload);
      } catch (err) {
        console.error(`[${Pegel.config.appName}] Error in event "${name}":`, err);
      }
    }
  }

  Pegel.events = Object.freeze({ on, off, emit });
})(window.Pegel);
