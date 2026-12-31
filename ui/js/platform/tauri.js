/*
 * Platform: bridge to the Rust core (through Tauri).
 *
 * Everything the user interface needs from the core goes through this object:
 *   Pegel.platform.invoke('command', { … })  → reply as a promise
 *   Pegel.platform.listen('message', fn)     → receive messages from the core
 *
 * If the user interface is opened without Tauri (e.g. index.html in the browser),
 * available = false: the windows work, but there is no music. Android will later get
 * its own file with the same interface.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const tauri = window.__TAURI__;
  const available = Boolean(tauri && tauri.core && tauri.event);

  function invoke(command, args) {
    if (!available) {
      return Promise.reject(new Error(`No Rust core available (command "${command}").`));
    }
    return tauri.core.invoke(command, args);
  }

  /** Subscribe to a message from the core. Returns (as a promise) a function to unsubscribe. */
  function listen(event, handler) {
    if (!available) return Promise.resolve(() => {});
    return tauri.event.listen(event, (e) => handler(e.payload));
  }

  Pegel.platform = Object.freeze({
    kind: available ? 'tauri' : 'browser',
    available,
    invoke,
    listen,
  });
})(window.Pegel);
