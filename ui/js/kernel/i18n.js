/*
 * Kernel: language of the user interface.
 *
 * The code contains the German text everywhere, wrapped in Pegel.t('…'). The
 * translations are in js/lang/<language>.js; the German text is the key there.
 * Placeholders are written as {name}:
 *
 *   Pegel.t('Lese „{name}“ …', { name })
 *
 * Plural: if the table contains [singular, plural], {n} decides. Same word, different
 * meaning: suffix after "|" – 'Titel|Anzahl'. (The suffix is never shown.)
 *
 * ./tools/check-translations.py reports anything that is missing. The messages of the
 * Rust core are translated by crates/pegel-core/src/i18n.rs.
 *
 * English is set at the very first start. The choice is stored in the settings
 * ("language") and is kept after an update.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const KEY = 'language';
  const DEFAULT = 'en';
  /** Every language under its own name – so you can always find it again. */
  const LANGUAGES = [
    { id: 'en', name: 'English' },
    { id: 'de', name: 'Deutsch' },
    { id: 'es', name: 'Español' },
    { id: 'fr', name: 'Français' },
  ];

  const known = (id) => LANGUAGES.some((l) => l.id === id);
  const saved = Pegel.settings.get(KEY, DEFAULT);
  const current = known(saved) ? saved : DEFAULT;
  const tables = Pegel.translations || {};
  const table = tables[current] || {};
  const plural = new Intl.PluralRules(current);
  document.documentElement.lang = current;

  function t(key, params) {
    let text = table[key];
    if (text === undefined && current !== 'de') text = (tables.en || {})[key];
    if (text === undefined) text = key.split('|')[0];
    if (Array.isArray(text)) text = text[plural.select(Number(params && params.n)) === 'one' ? 0 : 1];
    if (!params) return text;
    return text.replace(/\{(\w+)\}/g, (m, name) => (name in params ? String(params[name]) : m));
  }

  /**
   * Change the language: remember it and reload the user interface. The music keeps
   * playing (the Rust core is not affected).
   */
  function setLanguage(id) {
    if (!known(id) || id === current) return;
    Pegel.settings.set(KEY, id);
    Pegel.events.emit('language:changing', { from: current, to: id });
    window.location.reload();
  }

  Pegel.t = t;
  Pegel.i18n = Object.freeze({ t, languages: LANGUAGES, language: current, setLanguage });
})(window.Pegel);
