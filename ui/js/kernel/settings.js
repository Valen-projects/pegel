/*
 * Kernel: store settings (e.g. volume, shuffle, repeat).
 *
 * They are kept in localStorage. To store them elsewhere, e.g. in a configuration file,
 * only this file has to be replaced.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const prefix = Pegel.config.storageKey + ':';

  function get(key, fallback) {
    try {
      const raw = localStorage.getItem(prefix + key);
      return raw === null ? fallback : JSON.parse(raw);
    } catch {
      return fallback; // e.g. private mode: then simply use default values.
    }
  }

  function set(key, value) {
    try {
      localStorage.setItem(prefix + key, JSON.stringify(value));
    } catch {
      /* Saving is not possible – the player works anyway. */
    }
  }

  function remove(key) {
    try {
      localStorage.removeItem(prefix + key);
    } catch {
      /* does not matter */
    }
  }

  Pegel.settings = Object.freeze({ get, set, remove });
})(window.Pegel);
