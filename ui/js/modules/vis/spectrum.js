/*
 * Modul: Spektrum-Anzeige (Visualisierung).
 *
 * Zeichnet die Frequenz-Balken, die der Rust-Kern berechnet (engine:spectrum),
 * in den Anzeige-Platz des Player-Fensters. Klick auf die Anzeige schaltet
 * zwischen Balken und aus um (wird gespeichert).
 *
 * Damit nichts unnötig rechnet, werden die Daten nur angefordert, wenn die
 * Anzeige an ist und das Player-Fenster nicht minimiert ist.
 *
 * Farben kommen aus dem Theme:
 *   --pg-vis-bar-low, --pg-vis-bar-high, --pg-vis-peak
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const MODE_KEY = 'visMode';
  const MODES = ['bars', 'off'];

  const FALL_PER_SEC = 2.4; // so schnell sinken die Balken (Anteil der Höhe pro Sekunde)
  const PEAK_HOLD_MS = 350; // so lange bleibt die Spitze oben stehen
  const PEAK_FALL_PER_SEC = 0.9;
  const SEGMENT = 2; // Höhe eines Leucht-Segments in Pixeln
  const SEGMENT_GAP = 1;
  const BAR_GAP = 1;

  Pegel.modules.register({
    id: 'vis.spectrum',
    type: 'vis',
    name: 'Spektrum-Balken',

    start(ctx) {
      const { events, modules, settings } = ctx;
      const main = modules.get('window.main');
      if (!main || !main.visSlot) return {};
      const slot = main.visSlot;

      const canvas = document.createElement('canvas');
      canvas.setAttribute('role', 'img');
      canvas.setAttribute('aria-label', Pegel.t('Spektrum-Anzeige'));
      slot.append(canvas);
      slot.title = Pegel.t('Spektrum-Anzeige – klicken zum Ein-/Ausschalten');
      slot.style.cursor = 'pointer';
      const g = canvas.getContext('2d');

      let mode = MODES.includes(settings.get(MODE_KEY)) ? settings.get(MODE_KEY) : 'bars';
      let minimized = false;
      let playing = false;
      let target = [];
      let levels = [];
      let peaks = [];
      let peakTime = [];
      let running = false;
      let drawn = ''; // zuletzt gezeichnetes Bild (als Zahlenfolge)
      let lastFrame = 0;
      let colors = null;
      let wanted = null;

      // Neuer Skin → Farben beim nächsten Zeichnen neu lesen.
      events.on('skin:changed', () => {
        colors = null;
        drawn = '';
      });

      function readColors() {
        const css = getComputedStyle(slot);
        colors = {
          low: css.getPropertyValue('--pg-vis-bar-low').trim() || '#2fc4a6',
          high: css.getPropertyValue('--pg-vis-bar-high').trim() || '#ffbf5e',
          peak: css.getPropertyValue('--pg-vis-peak').trim() || '#ffffff',
        };
      }

      /** Canvas an die echte Pixelgröße anpassen (scharf auch bei Skalierung). */
      function fitCanvas() {
        const dpr = window.devicePixelRatio || 1;
        const w = Math.max(1, Math.round(slot.clientWidth * dpr));
        const h = Math.max(1, Math.round(slot.clientHeight * dpr));
        if (canvas.width !== w || canvas.height !== h) {
          canvas.width = w;
          canvas.height = h;
          drawn = ''; // Größe geändert → Zeichenfläche ist leer
        }
        return dpr;
      }

      function updateWanted() {
        const want = mode !== 'off' && !minimized && !document.hidden;
        if (want === wanted) return;
        wanted = want;
        events.emit('cmd:spectrum', want);
        if (!want) target = target.map(() => 0);
        kick();
      }

      function kick() {
        if (!running) {
          running = true;
          lastFrame = performance.now();
          Pegel.ticker.add(frame);
        }
      }

      function frame(now) {
        const dt = Math.min(0.1, (now - lastFrame) / 1000);
        lastFrame = now;

        let active = false;
        for (let i = 0; i < target.length; i++) {
          // Steigen sofort, Fallen sanft.
          levels[i] = Math.max(target[i], (levels[i] || 0) - FALL_PER_SEC * dt);
          if (levels[i] >= (peaks[i] || 0)) {
            peaks[i] = levels[i];
            peakTime[i] = now;
          } else if (now - (peakTime[i] || 0) > PEAK_HOLD_MS) {
            peaks[i] = Math.max(levels[i], peaks[i] - PEAK_FALL_PER_SEC * dt);
          }
          if (levels[i] > 0 || peaks[i] > 0) active = true;
        }
        draw();
        // Weiterzeichnen, solange Musik läuft oder noch etwas herunterfällt.
        running = active || (playing && wanted === true);
        return running;
      }

      function draw() {
        const dpr = fitCanvas();
        const { width: w, height: h } = canvas;
        if (mode === 'off' || !target.length) {
          if (drawn !== 'leer') g.clearRect(0, 0, w, h);
          drawn = 'leer';
          return;
        }
        if (!colors) readColors();

        const n = target.length;
        const gap = Math.max(1, Math.round(BAR_GAP * dpr));
        const barW = Math.max(1, Math.floor((w - gap * (n - 1)) / n));
        const offsetX = Math.floor((w - (barW * n + gap * (n - 1))) / 2);
        const seg = Math.max(1, Math.round(SEGMENT * dpr));
        const segGap = Math.max(1, Math.round(SEGMENT_GAP * dpr));
        const step = seg + segGap;
        const segCount = Math.floor((h + segGap) / step);

        // Leuchten genau dieselben Segmente wie eben? Dann nichts neu zeichnen.
        const lit = levels.map((v) => Math.round(v * segCount));
        const tops = peaks.map((v) => Math.round(v * segCount));
        const picture = `${lit}|${tops}`;
        if (picture === drawn) return;
        drawn = picture;
        g.clearRect(0, 0, w, h);

        const grad = g.createLinearGradient(0, h, 0, 0);
        grad.addColorStop(0, colors.low);
        grad.addColorStop(0.55, colors.low);
        grad.addColorStop(1, colors.high);

        g.fillStyle = grad;
        for (let i = 0; i < n; i++) {
          const x = offsetX + i * (barW + gap);
          for (let s = 0; s < lit[i]; s++) g.fillRect(x, h - s * step - seg, barW, seg);
        }

        g.fillStyle = colors.peak;
        for (let i = 0; i < n; i++) {
          const p = tops[i];
          if (p <= 0) continue;
          const x = offsetX + i * (barW + gap);
          g.fillRect(x, h - (p - 1) * step - seg, barW, Math.max(1, Math.round(dpr)));
        }
      }

      // --- Meldungen -----------------------------------------------------
      events.on('engine:spectrum', (bands) => {
        if (!wanted || !Array.isArray(bands)) return;
        if (bands.length !== levels.length) {
          levels = new Array(bands.length).fill(0);
          peaks = new Array(bands.length).fill(0);
          peakTime = new Array(bands.length).fill(0);
        }
        target = bands;
        kick();
      });

      events.on('engine:state', ({ state }) => {
        playing = state === 'playing';
        if (!playing) target = target.map(() => 0); // Balken fallen herunter
        kick();
      });

      events.on('window:changed', ({ id, minimized: min }) => {
        if (id !== 'main') return;
        minimized = Boolean(min);
        updateWanted();
      });

      document.addEventListener('visibilitychange', updateWanted);

      slot.addEventListener('click', () => {
        mode = MODES[(MODES.indexOf(mode) + 1) % MODES.length];
        settings.set(MODE_KEY, mode);
        slot.dataset.visMode = mode;
        updateWanted();
        draw();
      });

      // Theme gewechselt → Farben neu lesen.
      events.on('app:theme', () => {
        colors = null;
        drawn = '';
        draw();
      });

      slot.dataset.visMode = mode;
      updateWanted();

      return {
        getMode: () => mode,
        setMode(next) {
          if (!MODES.includes(next)) return;
          mode = next;
          settings.set(MODE_KEY, mode);
          slot.dataset.visMode = mode;
          updateWanted();
          draw();
        },
      };
    },
  });
})(window.Pegel);
