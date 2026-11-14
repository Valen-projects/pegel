/*
 * Modul: Klassische Skins (.wsz).
 *
 * Zeichnet den Player mit den Bildern eines klassischen Skins (main.bmp,
 * cbuttons.bmp, numbers.bmp, text.bmp …) im ursprünglichen Aufbau von
 * 275 × 116 Bildpunkten – vergrößert um einen ganzzahligen Faktor, damit die
 * Pixel scharf bleiben. Die Farben aus pledit.txt gehen an Playlist und
 * Bibliothek, die aus viscolor.txt an das Spektrum.
 *
 * Pegel liefert selbst keine solchen Skins mit. Der Nutzer fügt eigene ein
 * (Modul general.skins, Rust: skin_cmds.rs).
 *
 * Meldungen, auf die das Modul hört:
 *   classic:apply  id    Skin laden und einschalten
 *   classic:off          ausschalten (normales Pegel-Design)
 *   cmd:classic-scale n  Vergrößerung 1, 2 oder 3
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const W = 275; // Player-Breite im Original
  const BODY_H = 102; // Höhe unter der Titelleiste (116 − 14)
  const TITLE_H = 14;
  const CH_W = 5; // Zeichen in text.bmp
  const CH_H = 6;
  const MARQUEE_CHARS = 31; // 154 px Lauftext
  const VIS_W = 76;
  const VIS_H = 16;

  // Zeichen in text.bmp: [Spalte, Zeile]
  const FONT = (() => {
    const map = {};
    'abcdefghijklmnopqrstuvwxyz'.split('').forEach((c, i) => (map[c] = [i, 0]));
    map['"'] = [26, 0];
    map['@'] = [27, 0];
    map[' '] = [30, 0];
    '0123456789'.split('').forEach((c, i) => (map[c] = [i, 1]));
    const row1 = { '…': 10, '.': 11, ':': 12, '(': 13, ')': 14, '-': 15, "'": 16, '!': 17, '_': 18, '+': 19, '\\': 20, '/': 21, '[': 22, ']': 23, '^': 24, '&': 25, '%': 26, ',': 27, '=': 28, '$': 29, '#': 30 };
    Object.entries(row1).forEach(([c, x]) => (map[c] = [x, 1]));
    map['å'] = [0, 2];
    map['ö'] = [1, 2];
    map['ä'] = [2, 2];
    map['?'] = [3, 2];
    map['*'] = [4, 2];
    Object.assign(map, { '<': map['('], '>': map[')'], '{': map['('], '}': map[')'], ';': map[':'], '`': map["'"], '~': map['-'], '|': map['!'] });
    return map;
  })();

  /** Zeichen auf die Schrift des Skins abbilden (Kleinbuchstaben, ohne Akzente). */
  function fontChars(text) {
    const out = [];
    for (let ch of String(text).toLowerCase()) {
      if (ch === 'ß') {
        out.push('s', 's');
        continue;
      }
      if (ch === 'ü') ch = 'u';
      if (!FONT[ch]) ch = ch.normalize('NFD').replace(/[̀-ͯ]/g, '')[0] || ' ';
      out.push(FONT[ch] ? ch : ' ');
    }
    return out;
  }

  // Ersatzfarben, falls der Skin keine viscolor.txt hat (Verlauf rot → grün).
  const FALLBACK_VIS = [
    [0, 0, 0], [40, 40, 40],
    [240, 50, 20], [230, 70, 20], [225, 95, 15], [220, 115, 10], [215, 135, 10], [210, 155, 15], [205, 175, 20], [195, 195, 25],
    [170, 205, 30], [140, 205, 30], [110, 200, 25], [85, 190, 20], [65, 180, 20], [50, 165, 15], [40, 150, 10], [30, 135, 10],
    [255, 255, 255], [220, 220, 220], [190, 190, 190], [160, 160, 160], [130, 130, 130], [200, 200, 200],
  ];

  function hexToRgb(hex) {
    const m = /^#?([0-9a-f]{6})$/i.exec(hex || '');
    if (!m) return null;
    const n = parseInt(m[1], 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  function mix(a, b, t) {
    const ca = hexToRgb(a);
    const cb = hexToRgb(b);
    if (!ca || !cb) return a;
    return '#' + ca.map((v, i) => Math.round(v * (1 - t) + cb[i] * t).toString(16).padStart(2, '0')).join('');
  }

  Pegel.modules.register({
    id: 'general.classic-skin',
    type: 'general',
    name: 'Klassische Skins',

    start(ctx) {
      const { events, settings, windows, platform, ui } = ctx;
      const root = document.documentElement;

      let skin = null; // geladener Skin { id, images, playlistColors, visColors }
      let active = false;
      let S = [1, 2, 3].includes(settings.get('classicScale', 2)) ? settings.get('classicScale', 2) : 2;

      // Zustand der Wiedergabe (wird immer mitgeführt, auch wenn der Skin aus ist)
      const st = { state: 'stopped', position: 0, duration: NaN, track: null, index: -1, volume: 0.8, balance: 0, shuffle: false, repeat: 'off' };

      const styleEl = document.createElement('style');
      styleEl.id = 'pg-classic-style';
      document.head.append(styleEl);

      // --- Sprite-Hilfen -----------------------------------------------------------
      const img = (name) => skin && skin.images[name];
      const px = (v) => `${v * S}px`;

      /** CSS für einen Ausschnitt (x, y) aus Bild `name`. */
      function bg(name, x, y) {
        const i = img(name);
        if (!i) return '';
        return `background-image:url("${i.url}");background-position:-${px(x)} -${px(y)};background-size:${px(i.width)} ${px(i.height)};background-repeat:no-repeat;`;
      }
      const box = (x, y, w, h) => `left:${px(x)};top:${px(y)};width:${px(w)};height:${px(h)};`;
      // Ohne balance.bmp nimmt man (wie früher üblich) das Lautstärke-Bild.
      const balImg = () => (img('balance') ? 'balance' : 'volume');
      const numbersImg = () => (img('nums_ex') ? 'nums_ex' : 'numbers');

      function buildCss() {
        const M = '.pg-classic #pg-win-main';
        const c = [];
        c.push(`:root.pg-classic { --pg-column-width: ${px(W)}; }`);
        c.push(`${M} { width:${px(W)} !important; height:auto !important; min-width:0 !important; padding:0 !important; border:0 !important; background:none !important; box-shadow:none !important; }`);
        c.push(`${M} > .pg-resize { display:none !important; }`);
        // Titelleiste
        c.push(`${M} .pg-titlebar { position:relative; display:block; height:${px(TITLE_H)}; min-height:0; margin:0; padding:0; border:0; ${bg('titlebar', 27, 15)} image-rendering:pixelated; }`);
        c.push(`${M}.is-active .pg-titlebar { ${bg('titlebar', 27, 0)} }`);
        c.push(`${M} .pg-titlebar > :not(.pg-titlebar-buttons):not(.pg-cl-options) { display:none !important; }`);
        c.push(`.pg-cl-options { position:absolute; ${box(6, 3, 9, 9)} padding:0; border:0; min-width:0; background-color:transparent; ${bg('titlebar', 0, 0)} }`);
        c.push(`.pg-cl-options:active { ${bg('titlebar', 0, 9)} }`);
        c.push(`${M} .pg-titlebar-buttons { position:absolute; inset:0; display:block; }`);
        c.push(`${M} .pg-titlebar-buttons .pg-tb-btn { position:absolute; top:${px(3)}; width:${px(9)}; height:${px(9)}; min-width:0; padding:0; border:0; background-color:transparent; }`);
        c.push(`${M} .pg-titlebar-buttons .pg-tb-btn > * { visibility:hidden; }`);
        // Reihenfolge in Pegel: Einklappen, Taskleiste, Beenden
        const tb = [[254, 0, 18, 9, 18], [244, 9, 0, 9, 9], [264, 18, 0, 18, 9]];
        tb.forEach(([left, x, y, ax, ay], i) => {
          c.push(`${M} .pg-titlebar-buttons .pg-tb-btn:nth-child(${i + 1}) { left:${px(left)}; ${bg('titlebar', x, y)} }`);
          c.push(`${M} .pg-titlebar-buttons .pg-tb-btn:nth-child(${i + 1}):active { ${bg('titlebar', ax, ay)} }`);
        });
        c.push(`${M} .pg-titlebar-buttons .pg-tb-btn:nth-child(n+4) { display:none; }`);
        // Fensterinhalt
        c.push(`${M} .pg-window-body { padding:0 !important; margin:0; gap:0; }`);
        c.push(`${M} .pg-window-body > :not(.pg-cl-main):not(.pg-skin-menu) { display:none !important; }`);
        c.push(`.pg-cl-main { position:relative; display:block; width:${px(W)}; height:${px(BODY_H)}; overflow:hidden; ${bg('main', 0, TITLE_H)} image-rendering:pixelated; }`);
        c.push(`.pg-cl-main > *, .pg-cl-main .pg-cl-abs { position:absolute; display:block; margin:0; padding:0; border:0; min-width:0; image-rendering:pixelated; }`);
        c.push(`.pg-cl-main button { cursor:default; background-color:transparent; }`);
        // Bedienknöpfe (cbuttons.bmp)
        const cb = [['prev', 16, 0, 23], ['play', 39, 23, 23], ['pause', 62, 46, 23], ['stop', 85, 69, 23], ['next', 108, 92, 22]];
        cb.forEach(([cmd, left, x, w]) => {
          c.push(`.pg-cl-btn-${cmd} { ${box(left, 74, w, 18)} ${bg('cbuttons', x, 0)} }`);
          c.push(`.pg-cl-btn-${cmd}:active { ${bg('cbuttons', x, 18)} }`);
        });
        c.push(`.pg-cl-btn-eject { ${box(136, 75, 22, 16)} ${bg('cbuttons', 114, 0)} }`);
        c.push(`.pg-cl-btn-eject:active { ${bg('cbuttons', 114, 16)} }`);
        // Zufall / Wiederholen / EQ / PL (shufrep.bmp)
        const sr = [
          ['shuffle', 164, 75, 47, 15, 28, 0],
          ['repeat', 210, 75, 28, 15, 0, 0],
        ];
        sr.forEach(([n, l, t, w, h, x]) => {
          c.push(`.pg-cl-${n} { ${box(l, t, w, h)} ${bg('shufrep', x, 0)} }`);
          c.push(`.pg-cl-${n}:active { ${bg('shufrep', x, 15)} }`);
          c.push(`.pg-cl-${n}[aria-pressed="true"] { ${bg('shufrep', x, 30)} }`);
          c.push(`.pg-cl-${n}[aria-pressed="true"]:active { ${bg('shufrep', x, 45)} }`);
        });
        [['eq', 219, 0, 46], ['pl', 242, 23, 69]].forEach(([n, l, x, px2]) => {
          c.push(`.pg-cl-${n} { ${box(l, 44, 23, 12)} ${bg('shufrep', x, 61)} }`);
          c.push(`.pg-cl-${n}:active { ${bg('shufrep', px2, 61)} }`);
          c.push(`.pg-cl-${n}[aria-pressed="true"] { ${bg('shufrep', x, 73)} }`);
          c.push(`.pg-cl-${n}[aria-pressed="true"]:active { ${bg('shufrep', px2, 73)} }`);
        });
        // Anzeigen
        c.push(`.pg-cl-state { ${box(26, 14, 9, 9)} }`);
        c.push(`.pg-cl-state[data-state="playing"] { ${bg('playpaus', 0, 0)} }`);
        c.push(`.pg-cl-state[data-state="paused"] { ${bg('playpaus', 9, 0)} }`);
        c.push(`.pg-cl-state[data-state="stopped"] { ${bg('playpaus', 18, 0)} }`);
        c.push(`.pg-cl-work { ${box(24, 14, 3, 9)} ${bg('playpaus', 36, 0)} }`);
        c.push(`.pg-cl-work[data-on="true"] { ${bg('playpaus', 39, 0)} }`);
        c.push(`.pg-cl-digit { width:${px(9)}; height:${px(13)}; top:${px(12)}; }`);
        c.push(`.pg-cl-mono { ${box(212, 27, 27, 12)} ${bg('monoster', 29, 12)} }`);
        c.push(`.pg-cl-mono[data-on="true"] { ${bg('monoster', 29, 0)} }`);
        c.push(`.pg-cl-stereo { ${box(239, 27, 29, 12)} ${bg('monoster', 0, 12)} }`);
        c.push(`.pg-cl-stereo[data-on="true"] { ${bg('monoster', 0, 0)} }`);
        c.push(`.pg-cl-marquee { ${box(111, 13, 154, 6)} overflow:hidden; }`);
        c.push(`.pg-cl-kbps { ${box(111, 29, 15, 6)} overflow:hidden; }`);
        c.push(`.pg-cl-khz { ${box(156, 29, 10, 6)} overflow:hidden; }`);
        c.push(`.pg-cl-strip { position:absolute; left:0; top:0; height:${px(CH_H)}; white-space:nowrap; display:flex; }`);
        c.push(`.pg-cl-ch { flex:none; width:${px(CH_W)}; height:${px(CH_H)}; image-rendering:pixelated; }`);
        c.push(`.pg-cl-vis { ${box(24, 29, VIS_W, VIS_H)} }`);
        // Regler
        c.push(`.pg-cl-volume { ${box(107, 43, 68, 13)} touch-action:none; }`);
        c.push(`.pg-cl-balance { ${box(177, 43, 38, 13)} ${bg(balImg(), 9, 0)} touch-action:none; }`);
        // Kleine Buchstaben-Leiste links im Player (aus main.bmp): O = Menü, A = Bibliothek, I = Info
        c.push(`.pg-cl-clutter-o { ${box(10, 11, 8, 8)} }`);
        c.push(`.pg-cl-clutter-a { ${box(10, 19, 8, 7)} }`);
        c.push(`.pg-cl-clutter-i { ${box(10, 26, 8, 7)} }`);
        c.push(`[class^="pg-cl-clutter-"] { position:absolute; padding:0; margin:0; border:0; min-width:0; background:transparent; cursor:pointer; }`);
        if (img('titlebar')) {
          c.push(`.pg-cl-clutter-o:active { ${bg('titlebar', 304, 47)} }`);
          c.push(`.pg-cl-clutter-a:active { ${bg('titlebar', 312, 55)} }`);
          c.push(`.pg-cl-clutter-i:active { ${bg('titlebar', 320, 62)} }`);
        }
        c.push(`.pg-cl-thumb { top:${px(1)}; width:${px(14)}; height:${px(11)}; }`);
        c.push(`.pg-cl-volume .pg-cl-thumb { ${bg('volume', 15, 422)} }`);
        c.push(`.pg-cl-volume.is-dragging .pg-cl-thumb { ${bg('volume', 0, 422)} }`);
        c.push(`.pg-cl-balance .pg-cl-thumb { left:${px(12)}; ${bg(balImg(), 15, 422)} }`);
        c.push(`.pg-cl-balance.is-dragging .pg-cl-thumb { ${bg(balImg(), 0, 422)} }`);
        c.push(`.pg-cl-pos { ${box(16, 58, 248, 10)} ${bg('posbar', 0, 0)} touch-action:none; }`);
        c.push(`.pg-cl-pos .pg-cl-thumb { top:0; width:${px(29)}; height:${px(10)}; ${bg('posbar', 248, 0)} }`);
        c.push(`.pg-cl-pos.is-dragging .pg-cl-thumb { ${bg('posbar', 278, 0)} }`);
        c.push(`.pg-cl-pos[data-empty="true"] .pg-cl-thumb { display:none; }`);
        // Farben aus pledit.txt für Playlist, Bibliothek & Co.
        const pc = skin.playlistColors || {};
        if (pc.normal && pc.normalBg) {
          const sel = pc.selectedBg || mix(pc.normalBg, pc.normal, 0.3);
          const cur = pc.current || pc.normal;
          c.push(`:root.pg-classic {
            --pg-list-bg: ${pc.normalBg}; --pg-list-alt: ${mix(pc.normalBg, pc.normal, 0.06)};
            --pg-list-text: ${pc.normal}; --pg-list-dim: ${mix(pc.normal, pc.normalBg, 0.4)};
            --pg-list-current: ${cur}; --pg-list-selected-bg: ${sel}; --pg-list-selected-text: ${pc.normal};
            --pg-list-current-selected: ${cur}; --pg-scrollbar-thumb: ${mix(pc.normalBg, pc.normal, 0.35)};
            --pg-input-bg: ${pc.normalBg}; --pg-input-text: ${pc.normal};
          }`);
        }
        return c.join('\n');
      }

      // --- Aufbau -----------------------------------------------------------------
      let el = null; // Elemente des klassischen Players

      function textStrip(chars) {
        const strip = document.createElement('span');
        strip.className = 'pg-cl-strip';
        const t = img('text');
        for (const ch of chars) {
          const s = document.createElement('span');
          s.className = 'pg-cl-ch';
          const [cx, cy] = FONT[ch] || FONT[' '];
          if (t) {
            s.style.backgroundImage = `url("${t.url}")`;
            s.style.backgroundSize = `${px(t.width)} ${px(t.height)}`;
            s.style.backgroundPosition = `-${px(cx * CH_W)} -${px(cy * CH_H)}`;
          }
          strip.append(s);
        }
        return strip;
      }

      function build() {
        const main = document.createElement('div');
        main.className = 'pg-cl-main';
        main.innerHTML = `
          <canvas class="pg-cl-vis" width="${VIS_W}" height="${VIS_H}" aria-hidden="true"></canvas>
          <span class="pg-cl-work"></span>
          <span class="pg-cl-state" data-state="stopped" role="img"></span>
          <span class="pg-cl-digit" data-d="0" style="left:${px(48)}"></span>
          <span class="pg-cl-digit" data-d="1" style="left:${px(60)}"></span>
          <span class="pg-cl-digit" data-d="2" style="left:${px(78)}"></span>
          <span class="pg-cl-digit" data-d="3" style="left:${px(90)}"></span>
          <span class="pg-cl-marquee" aria-live="off"></span>
          <span class="pg-cl-kbps"></span>
          <span class="pg-cl-khz"></span>
          <span class="pg-cl-mono"></span>
          <span class="pg-cl-stereo"></span>
          <span class="pg-cl-volume" title="Lautstärke"><span class="pg-cl-abs pg-cl-thumb"></span></span>
          <span class="pg-cl-balance" title="Balance links/rechts (Doppelklick: Mitte)"><span class="pg-cl-abs pg-cl-thumb"></span></span>
          <button type="button" class="pg-cl-clutter-o" data-cmd="skin-menu" aria-label="Menü" title="Menü (Skins, Fenster)"></button>
          <button type="button" class="pg-cl-clutter-a" data-window="library" aria-label="Bibliothek" title="Bibliothek"></button>
          <button type="button" class="pg-cl-clutter-i" data-window="info" aria-label="Info und Anleitung" title="Info &amp; Anleitung"></button>
          <button type="button" class="pg-cl-eq" data-window="equalizer" aria-pressed="false" title="Equalizer"></button>
          <button type="button" class="pg-cl-pl" data-window="playlist" aria-pressed="false" title="Playlist"></button>
          <span class="pg-cl-pos" title="Position"><span class="pg-cl-abs pg-cl-thumb"></span></span>
          <button type="button" class="pg-cl-btn-prev" data-cmd="prev" aria-label="Zurück"></button>
          <button type="button" class="pg-cl-btn-play" data-cmd="play" aria-label="Play"></button>
          <button type="button" class="pg-cl-btn-pause" data-cmd="pause" aria-label="Pause"></button>
          <button type="button" class="pg-cl-btn-stop" data-cmd="stop" aria-label="Stop"></button>
          <button type="button" class="pg-cl-btn-next" data-cmd="next" aria-label="Vor"></button>
          <button type="button" class="pg-cl-btn-eject" data-cmd="open-folder" aria-label="Musikordner öffnen" title="Musikordner öffnen"></button>
          <button type="button" class="pg-cl-shuffle" data-cmd="toggle-shuffle" aria-pressed="false" title="Zufall"></button>
          <button type="button" class="pg-cl-repeat" data-cmd="toggle-repeat" aria-pressed="false" title="Wiederholen"></button>
        `;
        const q = (s) => main.querySelector(s);
        el = {
          main,
          vis: q('.pg-cl-vis'),
          work: q('.pg-cl-work'),
          state: q('.pg-cl-state'),
          digits: [...main.querySelectorAll('.pg-cl-digit')],
          marquee: q('.pg-cl-marquee'),
          kbps: q('.pg-cl-kbps'),
          khz: q('.pg-cl-khz'),
          mono: q('.pg-cl-mono'),
          stereo: q('.pg-cl-stereo'),
          volume: q('.pg-cl-volume'),
          volThumb: q('.pg-cl-volume .pg-cl-thumb'),
          balance: q('.pg-cl-balance'),
          balThumb: q('.pg-cl-balance .pg-cl-thumb'),
          pos: q('.pg-cl-pos'),
          posThumb: q('.pg-cl-pos .pg-cl-thumb'),
          eq: q('.pg-cl-eq'),
          pl: q('.pg-cl-pl'),
          shuffle: q('.pg-cl-shuffle'),
          repeat: q('.pg-cl-repeat'),
        };
        setupDrag(el.volume, 68, 14, (f) => events.emit('cmd:volume', f), true);
        // Balance: Mitte rastet ein, Doppelklick stellt auf Mitte.
        const toBalance = (f) => {
          const b = f * 2 - 1;
          return Math.abs(b) < 0.12 ? 0 : b;
        };
        setupDrag(el.balance, 38, 14, (f) => events.emit('cmd:balance', toBalance(f)), true, (f) => paintBalance(toBalance(f)));
        el.balance.addEventListener('dblclick', () => events.emit('cmd:balance', 0));
        setupDrag(el.pos, 248, 29, (f) => {
          if (Number.isFinite(st.duration) && st.duration > 0) events.emit('cmd:seek', f);
        }, false);
        return main;
      }

      // --- Anzeige aktualisieren ---------------------------------------------------
      function renderTime() {
        if (!el) return;
        const n = numbersImg();
        const stopped = st.state === 'stopped' && !st.track;
        const t = Math.max(0, Math.floor(st.position || 0));
        const m = Math.min(99, Math.floor(t / 60));
        const s = t % 60;
        const ds = [Math.floor(m / 10), m % 10, Math.floor(s / 10), s % 10];
        el.digits.forEach((d, i) => {
          d.style.cssText = `left:${d.style.left};` + bg(n, stopped ? 90 : ds[i] * 9, 0);
        });
      }

      function renderState() {
        if (!el) return;
        el.state.dataset.state = st.state;
        el.work.dataset.on = String(st.state === 'playing');
        renderTime();
      }

      function setText(target, text, chars) {
        target.replaceChildren(textStrip(fontChars(String(text).padStart(chars, ' ').slice(-chars))));
      }

      function renderInfo() {
        if (!el) return;
        const t = st.track;
        setText(el.kbps, t && t.bitrateKbps ? String(Math.min(999, t.bitrateKbps)) : '', 3);
        setText(el.khz, t && t.sampleRate ? String(Math.round(t.sampleRate / 1000)) : '', 2);
        el.mono.dataset.on = String(Boolean(t && t.channels === 1));
        el.stereo.dataset.on = String(Boolean(t && t.channels >= 2));
        renderMarquee();
      }

      // Lauftext
      let marqueeTimer = 0;
      let marqueeOffset = 0;
      function marqueeText() {
        const t = st.track;
        if (!t) return 'Pegel';
        const name = t.artist ? `${t.artist} - ${t.title}` : t.title;
        const len = Number.isFinite(t.duration) ? ` (${ui.formatTime(t.duration)})` : '';
        return `${st.index + 1}. ${name}${len}`;
      }
      function renderMarquee() {
        clearInterval(marqueeTimer);
        marqueeOffset = 0;
        const chars = fontChars(marqueeText());
        if (chars.length <= MARQUEE_CHARS) {
          el.marquee.replaceChildren(textStrip(chars));
          return;
        }
        const loop = [...chars, ...fontChars('  ***  ')];
        const strip = textStrip([...loop, ...loop.slice(0, MARQUEE_CHARS)]);
        el.marquee.replaceChildren(strip);
        const width = loop.length * CH_W;
        if (window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
        marqueeTimer = setInterval(() => {
          marqueeOffset = (marqueeOffset + 1) % width;
          strip.style.transform = `translateX(-${px(marqueeOffset)})`;
        }, 55);
      }

      function renderVolume() {
        if (!el) return;
        const v = Math.max(0, Math.min(1, st.volume));
        const frame = Math.round(v * 27);
        el.volume.style.cssText = bg('volume', 0, frame * 15);
        el.volThumb.style.left = px(Math.round(v * (68 - 14)));
      }

      /** Balance-Bild: Bild 0 = Mitte, 27 = ganz außen (wie bei der Lautstärke je 15 px). */
      function paintBalance(b) {
        if (!el) return;
        const frame = Math.round(Math.abs(b) * 27);
        el.balance.style.cssText = bg(balImg(), 9, frame * 15);
        el.balThumb.style.left = px(Math.round(((b + 1) / 2) * (38 - 14)));
      }
      function renderBalance() {
        paintBalance(Math.max(-1, Math.min(1, st.balance || 0)));
      }

      function renderPos() {
        if (!el) return;
        const has = Number.isFinite(st.duration) && st.duration > 0 && st.state !== 'stopped';
        el.pos.dataset.empty = String(!has);
        if (has && !el.pos.classList.contains('is-dragging')) {
          el.posThumb.style.left = px(Math.round(Math.min(1, st.position / st.duration) * (248 - 29)));
        }
      }

      function renderModes() {
        if (!el) return;
        el.shuffle.setAttribute('aria-pressed', String(Boolean(st.shuffle)));
        el.repeat.setAttribute('aria-pressed', String(st.repeat && st.repeat !== 'off'));
        el.repeat.title = st.repeat === 'one' ? 'Wiederholen: dieser Titel' : st.repeat === 'all' ? 'Wiederholen: ganze Playlist' : 'Wiederholen: aus';
      }

      function renderWindows() {
        if (!el) return;
        el.eq.setAttribute('aria-pressed', String(windows.isVisible('equalizer')));
        el.pl.setAttribute('aria-pressed', String(windows.isVisible('playlist')));
      }

      function renderAll() {
        renderState();
        renderInfo();
        renderVolume();
        renderBalance();
        renderPos();
        renderModes();
        renderWindows();
        drawVis(null);
      }

      /** Ziehen auf Lautstärke- oder Positionsbalken. */
      function setupDrag(target, width, thumb, onValue, live, paint) {
        let dragging = false;
        const frac = (e) => {
          const r = target.getBoundingClientRect();
          return Math.max(0, Math.min(1, (e.clientX - r.left - (thumb * S) / 2) / (r.width - thumb * S)));
        };
        const show = (f) => {
          if (paint) return paint(f);
          const t = target.querySelector('.pg-cl-thumb');
          t.style.left = px(Math.round(f * (width - thumb)));
          if (target === el.volume) {
            target.style.cssText = bg('volume', 0, Math.round(f * 27) * 15);
          }
        };
        target.addEventListener('pointerdown', (e) => {
          if (e.button !== 0) return;
          dragging = true;
          target.classList.add('is-dragging');
          try {
            target.setPointerCapture(e.pointerId);
          } catch {
            /* egal */
          }
          const f = frac(e);
          show(f);
          if (live) onValue(f);
        });
        target.addEventListener('pointermove', (e) => {
          if (!dragging) return;
          const f = frac(e);
          show(f);
          if (live) onValue(f);
        });
        const end = (e, apply) => {
          if (!dragging) return;
          dragging = false;
          target.classList.remove('is-dragging');
          if (apply) onValue(frac(e));
        };
        target.addEventListener('pointerup', (e) => end(e, true));
        target.addEventListener('pointercancel', (e) => end(e, false));
      }

      // --- Visualisierung -------------------------------------------------------------
      const BARS = 19;
      let peaks = new Array(BARS).fill(0);
      let lastVis = 0;
      function visColors() {
        const v = skin && skin.visColors && skin.visColors.length >= 24 ? skin.visColors : FALLBACK_VIS;
        return v.map(([r, g, b]) => `rgb(${r},${g},${b})`);
      }
      let colors = null;

      function drawVis(bands) {
        if (!el) return;
        const ctx2 = el.vis.getContext('2d');
        if (!ctx2) return;
        colors = colors || visColors();
        ctx2.fillStyle = colors[0];
        ctx2.fillRect(0, 0, VIS_W, VIS_H);
        ctx2.fillStyle = colors[1];
        for (let y = 1; y < VIS_H; y += 2) for (let x = 1; x < VIS_W; x += 2) ctx2.fillRect(x, y, 1, 1);
        if (!bands || !bands.length) {
          peaks.fill(0);
          return;
        }
        const now = performance.now();
        const dt = lastVis ? Math.min(0.1, (now - lastVis) / 1000) : 0;
        lastVis = now;
        for (let i = 0; i < BARS; i++) {
          // 20 Bänder auf 19 Balken verteilen
          const p = (i * (bands.length - 1)) / (BARS - 1);
          const a = bands[Math.floor(p)] || 0;
          const b = bands[Math.ceil(p)] || 0;
          const v = Math.max(0, Math.min(1, a + (b - a) * (p - Math.floor(p))));
          const h = Math.round(v * VIS_H);
          for (let y = VIS_H - h; y < VIS_H; y++) {
            ctx2.fillStyle = colors[2 + y];
            ctx2.fillRect(i * 4, y, 3, 1);
          }
          peaks[i] = Math.max(h, peaks[i] - dt * 12);
          if (peaks[i] >= 1) {
            ctx2.fillStyle = colors[23];
            ctx2.fillRect(i * 4, VIS_H - Math.ceil(peaks[i]), 3, 1);
          }
        }
      }

      // --- Ein- und Ausschalten -------------------------------------------------------
      function mount() {
        const win = document.getElementById('pg-win-main');
        if (!win) return;
        const body = win.querySelector('.pg-window-body');
        if (el && el.main.isConnected) el.main.remove();
        body.prepend(build());
        // Knopf oben links in der Titelleiste öffnet die Skin-Auswahl.
        if (!win.querySelector('.pg-cl-options')) {
          const opt = document.createElement('button');
          opt.type = 'button';
          opt.className = 'pg-cl-options';
          opt.dataset.cmd = 'skin-menu';
          opt.title = 'Skin wählen';
          opt.setAttribute('aria-label', 'Skin wählen');
          win.querySelector('.pg-titlebar').append(opt);
        }
      }

      function render() {
        styleEl.textContent = buildCss();
        root.classList.add('pg-classic');
        mount();
        colors = null;
        renderAll();
        windows.applyLayout();
        events.emit('skin:changed', { id: skin.id, classic: true });
      }

      async function activate(id) {
        if (!platform || !platform.available) return;
        try {
          skin = await platform.invoke('skin_classic_load', { id });
        } catch (err) {
          console.error('[Pegel] Klassischer Skin:', err);
          events.emit('playlist:notice', { message: `Skin nicht ladbar: ${err}` });
          events.emit('cmd:skin', 'graphit');
          return;
        }
        active = true;
        render();
      }

      function deactivate() {
        if (!active) return;
        active = false;
        skin = null;
        clearInterval(marqueeTimer);
        if (el) el.main.remove();
        el = null;
        document.querySelectorAll('.pg-cl-options').forEach((b) => b.remove());
        styleEl.textContent = '';
        root.classList.remove('pg-classic');
        windows.applyLayout();
      }

      events.on('classic:apply', (id) => activate(id));
      events.on('classic:off', deactivate);
      events.on('cmd:classic-scale', (n) => {
        if (![1, 2, 3].includes(n)) return;
        S = n;
        settings.set('classicScale', n);
        if (active) render();
      });

      // --- Wiedergabe mitverfolgen ------------------------------------------------------
      events.on('engine:state', ({ state }) => {
        st.state = state;
        if (state === 'stopped') st.position = 0;
        renderState();
        renderPos();
        if (state !== 'playing') drawVis(null);
      });
      events.on('engine:track', ({ index, track }) => {
        st.index = index;
        st.track = track;
        st.duration = track && Number.isFinite(track.duration) ? track.duration : NaN;
        renderInfo();
      });
      events.on('engine:time', ({ position, duration }) => {
        st.position = position;
        if (Number.isFinite(duration)) st.duration = duration;
        renderTime();
        renderPos();
      });
      events.on('engine:volume', (v) => {
        st.volume = v;
        if (!(el && el.volume.classList.contains('is-dragging'))) renderVolume();
      });
      events.on('engine:balance', (b) => {
        st.balance = b;
        if (!(el && el.balance.classList.contains('is-dragging'))) renderBalance();
      });
      events.on('engine:modes', ({ shuffle, repeat }) => {
        st.shuffle = shuffle;
        st.repeat = repeat === true ? 'all' : repeat || 'off';
        renderModes();
      });
      events.on('engine:spectrum', (bands) => {
        if (active && st.state === 'playing') drawVis(bands);
      });
      events.on('playlist:loaded', () => {
        st.track = null;
        st.index = -1;
        renderInfo();
        renderTime();
      });
      events.on('window:changed', renderWindows);

      return {
        isActive: () => active,
        scale: () => S,
      };
    },
  });
})(window.Pegel);
