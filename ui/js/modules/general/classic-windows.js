/*
 * Modul: Klassische Skins (.wsz) – Equalizer, Playlist, Bibliothek und Info.
 *
 * Ergänzt general.classic-skin (das den Player zeichnet):
 *  - Equalizer: komplett aus eqmain.bmp (275 × 116): Regler, AN, Kurve, PRESETS.
 *    Die Werte gehen über das Equalizer-Fenster (window.equalizer), so bleibt
 *    alles an einer Stelle gespeichert.
 *  - Playlist, Bibliothek, Info: Rahmen aus pledit.bmp (Ecken, Kanten,
 *    Titelleiste). Die Playlist bekommt die untere Leiste mit ihren Knöpfen
 *    (+, −, SEL, MISC und LIST öffnen die Aufklapp-Menüs der Playlist).
 *    Der Inhalt bleibt der von Pegel – nur in den Farben aus pledit.txt.
 *
 * Für Rahmen mit wiederholten Kacheln werden die Teile einmal aus den
 * Skin-Bildern ausgeschnitten (Canvas) und als eigene Bilder benutzt.
 *
 * Hört auf: classic:render, classic:clear (von general.classic-skin)
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t: tr } = Pegel;

  const W = 275;
  const EQ_TITLE_H = 14;
  const EQ_BODY_H = 102;
  const FRAMED = ['playlist', 'library', 'info'];
  const MAX_DB = 12;
  // Regler im Equalizer: Vorverstärkung bei x 21, Bänder ab x 78 im Abstand 18 (y 38)
  const EQ_SLIDER_H = 63;
  const EQ_THUMB = 11;

  function loadImage(url) {
    return new Promise((resolve, reject) => {
      const i = new Image();
      i.onload = () => resolve(i);
      i.onerror = reject;
      i.src = url;
    });
  }

  Pegel.modules.register({
    id: 'general.classic-windows',
    type: 'general',
    name: 'Klassische Skins: weitere Fenster',

    start(ctx) {
      const { events, windows, modules } = ctx;
      const cl = () => modules.get('general.classic-skin');
      const eqApi = () => modules.get('window.equalizer');

      const styleEl = document.createElement('style');
      styleEl.id = 'pg-classic-windows';
      document.head.append(styleEl);

      let active = false;
      let generation = 0; // verhindert, dass ein altes (langsames) Zeichnen ein neues überschreibt
      let parts = null; // ausgeschnittene Teile: { name: url }
      let lineColors = []; // Farben der EQ-Kurve (von oben nach unten)
      let titleColor = '#000';
      let eqEl = null;
      let plBar = null;
      const titles = new Map(); // Fenster-id → Titel-Element

      // --- Ausschneiden ---------------------------------------------------------------
      async function cut(skin) {
        const out = {};
        const sheets = {};
        for (const name of ['pledit', 'eqmain']) {
          const i = skin.images[name];
          if (i) sheets[name] = await loadImage(i.url);
        }
        const canvas = document.createElement('canvas');
        const c2 = canvas.getContext('2d', { willReadFrequently: true });
        const crop = (key, sheet, x, y, w, h) => {
          const im = sheets[sheet];
          if (!im || x + w > im.width || y + h > im.height) return;
          canvas.width = w;
          canvas.height = h;
          c2.clearRect(0, 0, w, h);
          c2.drawImage(im, x, y, w, h, 0, 0, w, h);
          out[key] = canvas.toDataURL('image/png');
        };
        // pledit.bmp: oben aktiv (y 0) / inaktiv (y 21)
        [['', 21], ['A', 0]].forEach(([suffix, y]) => {
          crop('tl' + suffix, 'pledit', 0, y, 25, 20);
          crop('title' + suffix, 'pledit', 26, y, 100, 20);
          crop('top' + suffix, 'pledit', 127, y, 25, 20);
          crop('tr' + suffix, 'pledit', 153, y, 25, 20);
        });
        crop('left', 'pledit', 0, 42, 12, 29);
        crop('right', 'pledit', 31, 42, 20, 29);
        crop('bottom', 'pledit', 179, 0, 25, 38);
        crop('bottomThin', 'pledit', 179, 30, 25, 8);
        crop('bl', 'pledit', 0, 72, 125, 38);
        crop('br', 'pledit', 126, 72, 150, 38);

        // Farbe hinter dem Titeltext (Bibliothek, Info): Mitte links im Titelbild
        titleColor = '#000';
        lineColors = [];
        if (sheets.pledit) {
          canvas.width = sheets.pledit.width;
          canvas.height = sheets.pledit.height;
          c2.drawImage(sheets.pledit, 0, 0);
          const d = c2.getImageData(28, 10, 1, 1).data;
          titleColor = `rgb(${d[0]},${d[1]},${d[2]})`;
        }
        if (sheets.eqmain && sheets.eqmain.height >= 313) {
          canvas.width = sheets.eqmain.width;
          canvas.height = sheets.eqmain.height;
          c2.drawImage(sheets.eqmain, 0, 0);
          const d = c2.getImageData(115, 294, 1, 19).data;
          for (let k = 0; k < 19; k++) lineColors.push(`rgb(${d[k * 4]},${d[k * 4 + 1]},${d[k * 4 + 2]})`);
        }
        return out;
      }

      // --- CSS --------------------------------------------------------------------------
      function buildCss(skin) {
        const { bg, px, box } = cl();
        const c = [];
        const has = (n) => Boolean(skin.images[n]);

        // ===== Equalizer =====
        if (has('eqmain')) {
          const E = '.pg-classic #pg-win-equalizer';
          c.push(`${E} { width:${px(W)} !important; height:auto !important; min-width:0 !important; padding:0 !important; border:0 !important; background:none !important; box-shadow:none !important; }`);
          c.push(`${E} > .pg-resize { display:none !important; }`);
          c.push(`${E} .pg-titlebar { position:relative; display:block; height:${px(EQ_TITLE_H)}; min-height:0; margin:0; padding:0; border:0; ${bg('eqmain', 0, 149)} image-rendering:pixelated; }`);
          c.push(`${E}.is-active .pg-titlebar { ${bg('eqmain', 0, 134)} }`);
          c.push(`${E} .pg-titlebar > :not(.pg-titlebar-buttons) { display:none !important; }`);
          c.push(`${E} .pg-titlebar-buttons { position:absolute; inset:0; display:block; }`);
          c.push(`${E} .pg-tb-btn { position:absolute; top:${px(3)}; width:${px(9)}; height:${px(9)}; min-width:0; padding:0; border:0; background:transparent; }`);
          c.push(`${E} .pg-tb-btn > * { visibility:hidden; }`);
          c.push(`${E} .pg-tb-btn:first-child:not(:last-child) { left:${px(254)}; }`);
          c.push(`${E} .pg-tb-btn:last-child { left:${px(264)}; }`);
          c.push(`${E} .pg-tb-btn:last-child:active { ${bg('eqmain', 0, 125)} }`);
          c.push(`${E} .pg-window-body { padding:0 !important; margin:0; gap:0; }`);
          c.push(`${E} .pg-window-body > :not(.pg-cl-eqmain) { display:none !important; }`);
          c.push(`.pg-cl-eqmain { position:relative; display:block; width:${px(W)}; height:${px(EQ_BODY_H)}; overflow:hidden; ${bg('eqmain', 0, EQ_TITLE_H)} image-rendering:pixelated; }`);
          c.push(`.pg-cl-eqmain > * { position:absolute; display:block; margin:0; padding:0; border:0; min-width:0; image-rendering:pixelated; background-color:transparent; }`);
          const y = (v) => v - EQ_TITLE_H; // Lage im Bild → Lage im Fensterinhalt
          // AN (eqmain y 119: aus 10, gedrückt 128; an 69, gedrückt 187)
          c.push(`.pg-cl-eq-on { ${box(14, y(18), 26, 12)} ${bg('eqmain', 10, 119)} }`);
          c.push(`.pg-cl-eq-on:active { ${bg('eqmain', 128, 119)} }`);
          c.push(`.pg-cl-eq-on[aria-pressed="true"] { ${bg('eqmain', 69, 119)} }`);
          c.push(`.pg-cl-eq-on[aria-pressed="true"]:active { ${bg('eqmain', 187, 119)} }`);
          // AUTO gibt es in Pegel nicht – bleibt als Bild stehen.
          c.push(`.pg-cl-eq-auto { ${box(40, y(18), 32, 12)} ${bg('eqmain', 36, 119)} }`);
          c.push(`.pg-cl-eq-graph { ${box(86, y(17), 113, 19)} }`);
          c.push(`.pg-cl-eq-presets { ${box(217, y(18), 44, 12)} ${bg('eqmain', 224, 164)} }`);
          c.push(`.pg-cl-eq-presets:active, .pg-cl-eq-presets.is-menu-open { ${bg('eqmain', 224, 176)} }`);
          c.push(`.pg-cl-eq-slider { top:${px(y(38))}; width:${px(14)}; height:${px(EQ_SLIDER_H)}; touch-action:none; }`);
          c.push(`.pg-cl-eq-thumb { position:absolute; left:${px(1)}; width:${px(EQ_THUMB)}; height:${px(EQ_THUMB)}; ${bg('eqmain', 0, 164)} }`);
          c.push(`.pg-cl-eq-slider.is-dragging .pg-cl-eq-thumb { ${bg('eqmain', 0, 176)} }`);
        }

        // ===== Rahmen für Playlist, Bibliothek, Info =====
        if (has('pledit') && parts) {
          const P = parts;
          const url = (k) => (P[k] ? `url("${P[k]}")` : 'none');
          const F = '.pg-classic .pg-window.pg-cl-framed';
          const pc = skin.playlistColors || {};
          const bgCol = pc.normalBg || '#000';
          const fg = pc.normal || '#0f0';
          const layers = (active, playlist) => {
            const a = active ? 'A' : '';
            const list = [
              [url('tl' + a), 'left top', 'no-repeat', `${px(25)} ${px(20)}`],
              [url('tr' + a), 'right top', 'no-repeat', `${px(25)} ${px(20)}`],
              playlist ? [url('title' + a), 'center top', 'no-repeat', `${px(100)} ${px(20)}`] : null,
              [url('top' + a), 'left top', 'repeat-x', `${px(25)} ${px(20)}`],
              playlist ? [url('bl'), 'left bottom', 'no-repeat', `${px(125)} ${px(38)}`] : null,
              playlist ? [url('br'), 'right bottom', 'no-repeat', `${px(150)} ${px(38)}`] : null,
              playlist ? [url('bottom'), 'left bottom', 'repeat-x', `${px(25)} ${px(38)}`] : [url('bottomThin'), 'left bottom', 'repeat-x', `${px(25)} ${px(8)}`],
              [url('left'), 'left top', 'repeat-y', `${px(12)} ${px(29)}`],
              [url('right'), 'right top', 'repeat-y', `${px(20)} ${px(29)}`],
            ].filter(Boolean);
            return `background-color:${bgCol}; background-image:${list.map((l) => l[0]).join(',')}; background-position:${list.map((l) => l[1]).join(',')}; background-repeat:${list.map((l) => l[2]).join(',')}; background-size:${list.map((l) => l[3]).join(',')};`;
          };
          c.push(`${F} { padding:${px(20)} ${px(20)} ${px(8)} ${px(12)} !important; border:0 !important; box-shadow:none !important; image-rendering:pixelated; ${layers(false, false)} }`);
          c.push(`${F}.is-active { ${layers(true, false)} }`);
          c.push(`.pg-classic #pg-win-playlist.pg-cl-framed { padding-bottom:${px(38)} !important; min-width:${px(W)} !important; ${layers(false, true)} }`);
          c.push(`.pg-classic #pg-win-playlist.pg-cl-framed.is-active { ${layers(true, true)} }`);
          // Eingeklappt: nur die Titelleiste
          c.push(`${F}.is-minimized { padding:${px(20)} 0 0 0 !important; height:${px(20)} !important; background-image:${url('tl')},${url('tr')},${url('top')}; background-position:left top,right top,left top; background-repeat:no-repeat,no-repeat,repeat-x; background-size:${px(25)} ${px(20)},${px(25)} ${px(20)},${px(25)} ${px(20)}; }`);
          c.push(`${F}.is-minimized.is-active { background-image:${url('tlA')},${url('trA')},${url('topA')}; }`);
          // Titelleiste
          c.push(`${F} > .pg-titlebar { position:absolute; left:0; right:0; top:0; height:${px(20)}; padding:0; margin:0; border:0; background:none; }`);
          c.push(`${F} > .pg-titlebar > :not(.pg-titlebar-buttons):not(.pg-cl-title) { display:none !important; }`);
          c.push(`${F} .pg-titlebar-buttons { position:absolute; inset:0; display:block; pointer-events:none; }`);
          c.push(`${F} .pg-tb-btn { position:absolute; top:${px(3)}; width:${px(9)}; height:${px(9)}; min-width:0; padding:0; border:0; background:transparent; pointer-events:auto; }`);
          c.push(`${F} .pg-tb-btn > * { visibility:hidden; }`);
          c.push(`${F} .pg-tb-btn:last-child { right:${px(2)}; }`);
          c.push(`${F} .pg-tb-btn:last-child:active { ${bg('pledit', 52, 42)} }`);
          c.push(`${F} .pg-tb-btn:first-child:not(:last-child) { right:${px(11)}; }`);
          c.push(`${F} .pg-tb-btn:first-child:not(:last-child):active { ${bg('pledit', 62, 42)} }`);
          c.push(`.pg-cl-title { position:absolute; top:${px(7)}; left:50%; transform:translateX(-50%); height:${px(6)}; padding:0 ${px(3)}; box-sizing:content-box; background:${titleColor}; overflow:hidden; }`);
          c.push(`.pg-cl-title > .pg-cl-strip { left:${px(3)}; }`);
          c.push(`.pg-classic #pg-win-playlist .pg-cl-title { display:none; }`);
          // Inhalt in den Skin-Farben
          const dim = cl().mix(fg, bgCol, 0.4);
          const btnBg = cl().mix(bgCol, fg, 0.14);
          c.push(`${F} {
            --pg-text: ${fg}; --pg-text-dim: ${dim}; --pg-text-strong: ${pc.current || fg};
            --pg-accent: ${pc.current || fg}; --pg-focus: ${pc.current || fg};
            --pg-button-bg: ${btnBg}; --pg-button-bg-hover: ${cl().mix(bgCol, fg, 0.24)}; --pg-button-bg-active: ${bgCol};
            --pg-button-text: ${fg}; --pg-bevel-light: ${cl().mix(bgCol, fg, 0.3)}; --pg-bevel-dark: ${cl().mix(bgCol, '#000000', 0.5)};
            --pg-display-text: ${pc.current || fg}; --pg-display-dim: ${dim}; --pg-display-bg: ${bgCol}; --pg-display-inset: ${bgCol};
            --pg-display-glow: transparent; --pg-window-bg: ${bgCol};
          }`);
          c.push(`${F} > .pg-window-body { padding:${px(1)} ${px(2)} ${px(2)} 0 !important; background:${bgCol}; }`);
          c.push(`${F} > .pg-resize { right:0; bottom:0; width:${px(20)}; height:${px(20)}; background:none !important; border:0; opacity:0; }`);
          if (pc.font) {
            const font = pc.font.replace(/["';{}<>\\]/g, '').trim();
            if (font) c.push(`.pg-classic #pg-win-playlist .pg-tracklist { font-family:"${font}", var(--pg-font-ui); }`);
          }
          // Playlist: Pegels Fußleiste weicht der Leiste aus dem Skin
          const PL = '.pg-classic #pg-win-playlist.pg-cl-framed';
          c.push(`${PL} > .pg-window-body { position:static !important; }`);
          c.push(`${PL} .pg-playlist-footer { display:none !important; }`);
          c.push(`${PL}.is-minimized .pg-cl-plbar { display:none; }`);
          c.push(`.pg-cl-plbar { position:absolute; left:0; right:0; bottom:0; height:${px(38)}; pointer-events:none; }`);
          c.push(`.pg-cl-plbar > * { position:absolute; display:block; margin:0; padding:0; border:0; min-width:0; background:transparent; pointer-events:auto; overflow:hidden; }`);
          c.push(`.pg-cl-plbar > button:active, .pg-cl-plbar > button.is-menu-open { background:rgba(0,0,0,0.35); }`);
          const L = (x, yy, w, h) => `left:${px(x)};top:${px(yy)};width:${px(w)};height:${px(h)};`;
          const R = (x, yy, w, h) => `left:calc(100% - ${px(150 - x)});top:${px(yy)};width:${px(w)};height:${px(h)};`;
          c.push(`.pg-cl-pl-add { ${L(14, 8, 22, 18)} }`);
          c.push(`.pg-cl-pl-rem { ${L(43, 8, 22, 18)} }`);
          c.push(`.pg-cl-pl-sel { ${L(72, 8, 22, 18)} }`);
          c.push(`.pg-cl-pl-misc { ${L(101, 8, 22, 18)} }`);
          c.push(`.pg-cl-pl-list { ${R(104, 8, 22, 18)} }`);
          c.push(`.pg-cl-pl-info { ${R(7, 10, 90, 6)} pointer-events:none; }`);
          c.push(`.pg-cl-pl-time { ${R(66, 23, 25, 6)} pointer-events:none; }`);
          [['prev', 4, 9], ['play', 13, 10], ['pause', 23, 9], ['stop', 32, 9], ['next', 41, 9], ['eject', 51, 10]].forEach(([n, x, w]) => {
            c.push(`.pg-cl-pl-${n} { ${R(x, 22, w, 9)} }`);
          });
        }
        return c.join('\n');
      }

      // --- Equalizer --------------------------------------------------------------------
      function buildEq() {
        const { px } = cl();
        const el = document.createElement('div');
        el.className = 'pg-cl-eqmain';
        const slider = (key, left, label) =>
          `<span class="pg-cl-eq-slider" data-key="${key}" style="left:${px(left)}" title="${label} (${tr('ziehen, Mausrad, Doppelklick = 0 dB')})"><span class="pg-cl-eq-thumb"></span></span>`;
        el.innerHTML = `
          <button type="button" class="pg-cl-eq-on" aria-pressed="false" title="${tr('Equalizer ein-/ausschalten')}"></button>
          <span class="pg-cl-eq-auto" aria-hidden="true"></span>
          <canvas class="pg-cl-eq-graph" width="113" height="19" aria-hidden="true"></canvas>
          <button type="button" class="pg-cl-eq-presets" aria-haspopup="menu" title="${tr('Voreinstellungen')}"></button>
          ${slider('pre', 21, tr('Vorverstärkung'))}
          ${['31 Hz', '62 Hz', '125 Hz', '250 Hz', '500 Hz', '1 kHz', '2 kHz', '4 kHz', '8 kHz', '16 kHz'].map((n, i) => slider(i, 78 + i * 18, n)).join('')}
        `;
        el.querySelector('.pg-cl-eq-on').addEventListener('click', () => eqApi() && eqApi().togglePower());
        const presets = el.querySelector('.pg-cl-eq-presets');
        presets.addEventListener('click', () => eqApi() && eqApi().togglePresets(presets));
        el.querySelectorAll('.pg-cl-eq-slider').forEach(setupEqSlider);
        return el;
      }

      const dbToFrac = (db) => (MAX_DB - db) / (2 * MAX_DB); // 0 = oben (+12), 1 = unten (−12)

      function setupEqSlider(s) {
        const key = s.dataset.key === 'pre' ? 'pre' : Number(s.dataset.key);
        let dragging = false;
        const value = (e) => {
          const r = s.getBoundingClientRect();
          const S = cl().scale();
          const f = Math.max(0, Math.min(1, (e.clientY - r.top - (EQ_THUMB * S) / 2) / (r.height - EQ_THUMB * S)));
          let db = MAX_DB - f * 2 * MAX_DB;
          if (Math.abs(db) < 1) db = 0; // Mitte rastet ein
          return Math.round(db * 2) / 2;
        };
        const set = (db) => eqApi() && eqApi().setBand(key, db);
        s.addEventListener('pointerdown', (e) => {
          if (e.button !== 0) return;
          dragging = true;
          s.classList.add('is-dragging');
          try {
            s.setPointerCapture(e.pointerId);
          } catch {
            /* egal */
          }
          set(value(e));
        });
        s.addEventListener('pointermove', (e) => dragging && set(value(e)));
        const end = () => {
          dragging = false;
          s.classList.remove('is-dragging');
        };
        s.addEventListener('pointerup', end);
        s.addEventListener('pointercancel', end);
        s.addEventListener('dblclick', () => set(0));
        s.addEventListener(
          'wheel',
          (e) => {
            e.preventDefault();
            const cur = current();
            const now = key === 'pre' ? cur.preamp : cur.bands[key];
            set(now + (e.deltaY < 0 ? 1 : -1));
          },
          { passive: false }
        );
      }

      function current() {
        const api = eqApi();
        return api ? api.getSettings() : { enabled: false, preamp: 0, bands: new Array(10).fill(0) };
      }

      function renderEq(settings) {
        if (!eqEl) return;
        const { bg, px } = cl();
        const st = settings || current();
        eqEl.querySelector('.pg-cl-eq-on').setAttribute('aria-pressed', String(Boolean(st.enabled)));
        eqEl.querySelectorAll('.pg-cl-eq-slider').forEach((s) => {
          const db = s.dataset.key === 'pre' ? st.preamp : st.bands[Number(s.dataset.key)];
          const f = dbToFrac(db);
          // 28 Bilder für den Reglerhintergrund, 14 je Reihe (ab x 13, y 164)
          const n = Math.round((1 - f) * 27);
          s.style.cssText = `left:${s.style.left};` + bg('eqmain', 13 + (n % 14) * 15, 164 + Math.floor(n / 14) * 65);
          s.firstElementChild.style.top = px(Math.round(f * (EQ_SLIDER_H - EQ_THUMB)));
        });
        drawGraph(st);
      }

      function drawGraph(st) {
        const canvas = eqEl && eqEl.querySelector('.pg-cl-eq-graph');
        const skin = cl().skin();
        if (!canvas || !skin || !skin.images.eqmain) return;
        const g = canvas.getContext('2d');
        const sheet = graphSheet;
        g.clearRect(0, 0, 113, 19);
        if (sheet) g.drawImage(sheet, 0, 294, 113, 19, 0, 0, 113, 19);
        const yOf = (db) => Math.max(0, Math.min(18, Math.round(dbToFrac(db) * 18)));
        // Vorverstärkung als waagrechte Linie (eqmain y 314)
        if (sheet && sheet.height >= 315) g.drawImage(sheet, 0, 314, 113, 1, 0, yOf(st.preamp), 113, 1);
        if (!lineColors.length) return;
        // Weiche Kurve durch die 10 Bänder (Catmull-Rom)
        const pts = st.bands.map((db, i) => [(i * 112) / 9, dbToFrac(db) * 18]);
        const at = (x) => {
          const seg = Math.min(8, Math.floor((x * 9) / 112));
          const t = (x - pts[seg][0]) / (pts[seg + 1][0] - pts[seg][0]);
          const p0 = pts[Math.max(0, seg - 1)][1];
          const p1 = pts[seg][1];
          const p2 = pts[seg + 1][1];
          const p3 = pts[Math.min(9, seg + 2)][1];
          return 0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t * t * t);
        };
        let prev = null;
        for (let x = 0; x < 113; x++) {
          const yy = Math.max(0, Math.min(18, Math.round(at(x))));
          const from = prev === null ? yy : prev;
          for (let k = Math.min(from, yy); k <= Math.max(from, yy); k++) {
            g.fillStyle = lineColors[k] || lineColors[0];
            g.fillRect(x, k, 1, 1);
          }
          prev = yy;
        }
      }
      let graphSheet = null;

      // --- Playlist-Leiste & Titel --------------------------------------------------------
      function buildPlBar() {
        const bar = document.createElement('div');
        bar.className = 'pg-cl-plbar';
        bar.innerHTML = `
          <button type="button" class="pg-cl-pl-add" data-menu="add" aria-haspopup="menu" aria-expanded="false" title="${tr('Musik hinzufügen')}"></button>
          <button type="button" class="pg-cl-pl-rem" data-menu="remove" aria-haspopup="menu" aria-expanded="false" title="${tr('Titel entfernen')}"></button>
          <button type="button" class="pg-cl-pl-sel" data-menu="select" aria-haspopup="menu" aria-expanded="false" title="${tr('Auswahl')}"></button>
          <button type="button" class="pg-cl-pl-misc" data-menu="sort" aria-haspopup="menu" aria-expanded="false" title="${tr('Sortieren')}"></button>
          <button type="button" class="pg-cl-pl-list" data-menu="list" aria-haspopup="menu" aria-expanded="false" title="${tr('Speichern, öffnen, sortieren')}"></button>
          <span class="pg-cl-pl-info"></span>
          <span class="pg-cl-pl-time"></span>
          <button type="button" class="pg-cl-pl-prev" data-cmd="prev" aria-label="${tr('Zurück')}"></button>
          <button type="button" class="pg-cl-pl-play" data-cmd="play" aria-label="Play"></button>
          <button type="button" class="pg-cl-pl-pause" data-cmd="pause" aria-label="Pause"></button>
          <button type="button" class="pg-cl-pl-stop" data-cmd="stop" aria-label="Stop"></button>
          <button type="button" class="pg-cl-pl-next" data-cmd="next" aria-label="${tr('Vor')}"></button>
          <button type="button" class="pg-cl-pl-eject" data-cmd="open-folder" aria-label="${tr('Musikordner öffnen')}" title="${tr('Musikordner öffnen')}"></button>
        `;
        return bar;
      }

      function setStrip(target, text, chars) {
        if (!target) return;
        const { textStrip, fontChars } = cl();
        const t = String(text);
        target.replaceChildren(textStrip(fontChars(chars ? t.padStart(chars, ' ').slice(-chars) : t)));
      }

      // Gesamtlänge (aus der Fußleiste der Playlist) und Spielzeit
      let playPos = 0;
      function renderPlBar() {
        if (!plBar) return;
        const summary = document.querySelector('#pg-win-playlist [data-ref="summary"]');
        const text = summary ? summary.textContent.replace(/^(\d+) \p{L}+(?= ·|$)/u, '$1').replace(/\s+/g, ' ').trim() : '';
        setStrip(plBar.querySelector('.pg-cl-pl-info'), text.slice(0, 18));
        const t = Math.max(0, Math.floor(playPos));
        setStrip(plBar.querySelector('.pg-cl-pl-time'), playPos > 0 ? `${Math.floor(t / 60)}:${String(t % 60).padStart(2, '0')}` : '', 5);
      }

      function setTitle(id) {
        const win = document.getElementById(`pg-win-${id}`);
        if (!win) return;
        let t = titles.get(id);
        if (!t) {
          t = document.createElement('span');
          t.className = 'pg-cl-title';
          t.setAttribute('aria-hidden', 'true');
          titles.set(id, t);
        }
        const label = win.querySelector('.pg-titlebar-label');
        const { textStrip, fontChars, px } = cl();
        const chars = fontChars(label ? label.textContent : id);
        t.style.width = px(chars.length * 5);
        t.replaceChildren(textStrip(chars));
        win.querySelector('.pg-titlebar').append(t);
      }

      // --- Ein / Aus ----------------------------------------------------------------------
      async function render() {
        const my = ++generation;
        const skin = cl() && cl().skin();
        if (!skin) return;
        let cutParts;
        let sheet = null;
        try {
          cutParts = await cut(skin);
          if (skin.images.eqmain) sheet = await loadImage(skin.images.eqmain.url);
        } catch (err) {
          console.error('[Pegel] Klassischer Skin (Fenster):', err);
          cutParts = {};
        }
        if (my !== generation || !cl().isActive()) return;
        parts = cutParts;
        graphSheet = sheet;
        active = true;
        styleEl.textContent = buildCss(skin);

        // Equalizer
        const eqWin = document.getElementById('pg-win-equalizer');
        if (eqEl) eqEl.remove();
        eqEl = null;
        if (eqWin && skin.images.eqmain) {
          eqEl = buildEq();
          eqWin.querySelector('.pg-window-body').prepend(eqEl);
          renderEq();
        }
        // Rahmen
        const framed = skin.images.pledit;
        for (const id of FRAMED) {
          const win = document.getElementById(`pg-win-${id}`);
          if (!win) continue;
          win.classList.toggle('pg-cl-framed', Boolean(framed));
          if (framed) setTitle(id);
        }
        if (plBar) plBar.remove();
        plBar = null;
        const plBody = document.querySelector('#pg-win-playlist .pg-window-body');
        if (framed && plBody) {
          plBar = buildPlBar();
          plBody.append(plBar);
          renderPlBar();
        }
        windows.applyLayout();
      }

      function clear() {
        generation++;
        if (!active) return;
        active = false;
        styleEl.textContent = '';
        if (eqEl) eqEl.remove();
        eqEl = null;
        if (plBar) plBar.remove();
        plBar = null;
        titles.forEach((t) => t.remove());
        document.querySelectorAll('.pg-cl-framed').forEach((w) => w.classList.remove('pg-cl-framed'));
        parts = null;
        graphSheet = null;
      }

      events.on('classic:render', render);
      events.on('classic:clear', clear);
      events.on('cmd:equalizer', (s) => active && renderEq(s));
      events.on('engine:time', ({ position }) => {
        playPos = position || 0;
        if (active) renderPlBar();
      });
      events.on('engine:state', ({ state }) => {
        if (state === 'stopped') playPos = 0;
        if (active) renderPlBar();
      });
      // Die Zusammenfassung der Playlist ändert sich mit der Liste.
      const summary = document.querySelector('#pg-win-playlist [data-ref="summary"]');
      if (summary) new MutationObserver(() => active && renderPlBar()).observe(summary, { childList: true, characterData: true, subtree: true });

      return { isActive: () => active };
    },
  });
})(window.Pegel);
