/*
 * Kern: Sprache der Oberfläche.
 *
 * Im Code steht überall der deutsche Text, eingepackt in Pegel.t('…').
 * Die Übersetzungen liegen in js/lang/<sprache>.js; der deutsche Text ist
 * dort der Schlüssel. Platzhalter schreibt man als {name}:
 *
 *   Pegel.t('Lese „{name}“ …', { name })
 *
 * Mehrzahl: Steht in der Tabelle [Einzahl, Mehrzahl], entscheidet {n}.
 * Gleiches Wort, andere Bedeutung: Zusatz hinter "|" – 'Titel|Anzahl'.
 * (Der Zusatz wird nie angezeigt.)
 *
 * Fehlt etwas, meldet es ./werkzeuge/uebersetzungen-pruefen.py.
 * Die Meldungen des Rust-Kerns übersetzt crates/pegel-core/src/i18n.rs.
 *
 * Beim allerersten Start ist Englisch eingestellt. Die Wahl steht in den
 * Einstellungen ("language") und bleibt auch nach einem Update erhalten.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const KEY = 'language';
  const DEFAULT = 'en';
  /** Jede Sprache unter ihrem eigenen Namen – so findet man sie immer wieder. */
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
   * Sprache wechseln: merken und die Oberfläche neu laden. Die Musik läuft
   * dabei weiter (der Rust-Kern ist davon nicht betroffen).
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
