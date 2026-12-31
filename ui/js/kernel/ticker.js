/*
 * Shared ticker for everything that moves (scrolling title, spectrum).
 *
 * Pegel draws into ONE transparent, screen-sized window. Every movement, however small,
 * makes the system recompose this whole window – with CSS animations and
 * requestAnimationFrame as often as the monitor shows frames (60 to 240 times per
 * second). That is why everything moves together here, at most 30 times per second. If
 * nothing moves, the ticker stands still and Pegel needs next to no power.
 *
 *   const stop = Pegel.ticker.add((now) => { … return false; });
 *
 * If the function returns `false`, it is not called any more.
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
        console.error('[Pegel] Error in the ticker:', err);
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
