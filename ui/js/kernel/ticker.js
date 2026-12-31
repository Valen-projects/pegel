/*
 * Gemeinsamer Takt für alles, was sich bewegt (Lauftext, Spektrum).
 *
 * Pegel zeichnet in EIN durchsichtiges, bildschirmgroßes Fenster. Jede noch so
 * kleine Bewegung lässt das System dieses ganze Fenster neu zusammensetzen –
 * bei CSS-Animationen und requestAnimationFrame so oft, wie der Monitor Bilder
 * zeigt (60- bis 240-mal pro Sekunde). Deshalb bewegt sich hier alles
 * gemeinsam und höchstens 30-mal pro Sekunde. Bewegt sich nichts, steht der
 * Takt still und Pegel braucht so gut wie keine Leistung.
 *
 *   const stop = Pegel.ticker.add((now) => { … return false; });
 *
 * Gibt die Funktion `false` zurück, wird sie nicht mehr aufgerufen.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const INTERVAL_MS = 1000 / 30;
  const jobs = new Set();
  let timer = 0;

  function update() {
    const run = jobs.size > 0 && !document.hidden;
    if (run && !timer) timer = setInterval(tick, INTERVAL_MS);
    else if (!run && timer) {
      clearInterval(timer);
      timer = 0;
    }
  }

  function tick() {
    const now = performance.now();
    for (const job of [...jobs]) {
      let keep = false;
      try {
        keep = job(now) !== false;
      } catch (err) {
        console.error('[Pegel] Fehler im Takt:', err);
      }
      if (!keep) jobs.delete(job);
    }
    update();
  }

  function add(job) {
    jobs.add(job);
    update();
    return () => {
      jobs.delete(job);
      update();
    };
  }

  document.addEventListener('visibilitychange', update);

  Pegel.ticker = Object.freeze({ add });
})(window.Pegel);
