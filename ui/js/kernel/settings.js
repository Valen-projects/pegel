/*
 * Kern: Einstellungen speichern (z. B. Lautstärke, Zufall, Wiederholen).
 *
 * Im Browser landet das im localStorage. In einer späteren Desktop-App
 * wird nur diese Datei ausgetauscht, z. B. gegen eine Konfigurationsdatei.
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
      return fallback; // z. B. privater Modus: dann eben Standardwerte.
    }
  }

  function set(key, value) {
    try {
      localStorage.setItem(prefix + key, JSON.stringify(value));
    } catch {
      /* Speichern nicht möglich – der Player funktioniert trotzdem. */
    }
  }

  function remove(key) {
    try {
      localStorage.removeItem(prefix + key);
    } catch {
      /* egal */
    }
  }

  Pegel.settings = Object.freeze({ get, set, remove });
})(window.Pegel);
