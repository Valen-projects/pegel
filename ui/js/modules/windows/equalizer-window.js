/*
 * Modul: Equalizer-Fenster (Platzhalter).
 *
 * Zeigt schon das Aussehen des Equalizers (Vorverstärkung + 10 Bänder),
 * die Regler sind aber noch ohne Funktion. Der eigentliche Klangfilter
 * kommt später als eigenes "dsp"-Modul, das sich in die Audio-Kette einklinkt.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  // Standard-Frequenzen nach ISO (Hz), wie bei vielen 10-Band-Equalizern.
  const BANDS = ['31', '62', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];

  Pegel.modules.register({
    id: 'window.equalizer',
    type: 'window',
    name: 'Equalizer-Fenster',

    start(ctx) {
      const { windows } = ctx;

      const win = windows.create({
        id: 'equalizer',
        title: 'Equalizer',
        className: 'pg-equalizer',
        resizable: true, // größer = längere Regler
        minWidth: 360,
        minHeight: 'auto',
      });

      const slider = (label, aria) => `
        <div class="pg-eq-band">
          <input class="pg-vrange" type="range" min="-12" max="12" step="0.5" value="0" disabled aria-label="${aria}">
          <span>${label}</span>
        </div>`;

      win.body.innerHTML = `
        <div class="pg-eq-top">
          <button class="pg-btn pg-btn-mini" type="button" disabled aria-pressed="false">AN</button>
          <button class="pg-btn pg-btn-mini" type="button" disabled>Voreinstellungen</button>
        </div>
        <div class="pg-eq-panel">
          ${slider('Vorv.', 'Vorverstärkung')}
          <div class="pg-eq-scale" aria-hidden="true"><span>+12</span><span>0 dB</span><span>−12</span></div>
          <div class="pg-eq-bands">
            ${BANDS.map((b) => slider(b, `${b} Hz`)).join('')}
          </div>
        </div>
        <p class="pg-soon">Der Equalizer folgt in einer späteren Version.</p>
      `;

      return {};
    },
  });
})(window.Pegel);
