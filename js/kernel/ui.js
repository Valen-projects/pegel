/*
 * Kern: kleine Helfer für die Oberfläche.
 *
 * - icon(name):        eigene, schlichte SVG-Symbole
 * - createWindow(...): baut ein Fenster mit Titelleiste (alle Fenster sehen gleich aus)
 * - refs(root):        sammelt alle Elemente mit data-ref="…"
 * - formatTime(sec):   123 → "02:03"
 * - setRangeFill(el):  färbt den gefüllten Teil eines Schiebereglers
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  // Eigene Symbole (24×24). "fill" = gefüllte Fläche, "stroke" = Linie.
  const ICONS = {
    play:    { fill: 'M7 5v14l12-7z' },
    pause:   { fill: 'M6 5h4v14H6zM14 5h4v14h-4z' },
    stop:    { fill: 'M6 6h12v12H6z' },
    prev:    { fill: 'M5 5h2.5v14H5zM8.5 12 19 5v14z' },
    next:    { fill: 'M16.5 5H19v14h-2.5zM15.5 12 5 19V5z' },
    folder:  { fill: 'M3 6a2 2 0 0 1 2-2h4.5l2 2.5H19a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z' },
    volume:  {
      fill: 'M3 9h4l5-4.5v15L7 15H3z',
      stroke: 'M15.5 8.5a5 5 0 0 1 0 7M18 6a8.5 8.5 0 0 1 0 12',
    },
    shuffle: {
      stroke: 'M3 7h3.5c2 0 3 1 4.2 2.7l2.6 4.6C14.5 16 15.5 17 17.5 17H21M3 17h3.5c1.4 0 2.3-.5 3.1-1.4M14.4 8.4c.8-.9 1.7-1.4 3.1-1.4H21M18 4l3 3-3 3M18 14l3 3-3 3',
    },
    repeat:  {
      stroke: 'M4 11V9a2 2 0 0 1 2-2h14M17 4l3 3-3 3M20 13v2a2 2 0 0 1-2 2H4M7 20l-3-3 3-3',
    },
  };

  function icon(name) {
    const def = ICONS[name];
    if (!def) return '';
    let paths = '';
    if (def.fill) paths += `<path d="${def.fill}" fill="currentColor"/>`;
    if (def.stroke) {
      paths += `<path d="${def.stroke}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>`;
    }
    return `<svg class="pg-icon" viewBox="0 0 24 24" aria-hidden="true" focusable="false">${paths}</svg>`;
  }

  /** Baut ein leeres Fenster: Titelleiste + Inhaltsbereich. */
  function createWindow({ id, title, className = '' }) {
    const root = document.createElement('section');
    root.className = `pg-window ${className}`.trim();
    root.id = `pg-win-${id}`;
    root.setAttribute('aria-label', title);

    const titlebar = document.createElement('header');
    titlebar.className = 'pg-titlebar';

    const label = document.createElement('span');
    label.className = 'pg-titlebar-label';
    label.textContent = title;

    const grip = document.createElement('span');
    grip.className = 'pg-titlebar-grip';
    grip.setAttribute('aria-hidden', 'true');

    titlebar.append(label, grip);

    const body = document.createElement('div');
    body.className = 'pg-window-body';

    root.append(titlebar, body);

    return {
      root,
      titlebar,
      body,
      setTitle(text) {
        label.textContent = text;
        root.setAttribute('aria-label', text);
      },
    };
  }

  function refs(root) {
    const out = {};
    root.querySelectorAll('[data-ref]').forEach((el) => {
      out[el.dataset.ref] = el;
    });
    return out;
  }

  function formatTime(seconds) {
    if (!Number.isFinite(seconds) || seconds < 0) return '--:--';
    const total = Math.floor(seconds);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    const pad = (n) => String(n).padStart(2, '0');
    return h ? `${h}:${pad(m)}:${pad(s)}` : `${pad(m)}:${pad(s)}`;
  }

  function setRangeFill(input) {
    const min = Number(input.min) || 0;
    const max = Number(input.max) || 100;
    const pct = ((Number(input.value) - min) / (max - min || 1)) * 100;
    input.style.setProperty('--pg-fill', `${pct}%`);
  }

  Pegel.ui = Object.freeze({ icon, createWindow, refs, formatTime, setRangeFill });
})(window.Pegel);
