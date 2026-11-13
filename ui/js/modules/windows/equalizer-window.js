/*
 * Modul: Equalizer-Fenster.
 *
 * Vorverstärkung + 10 Bänder (31 Hz … 16 kHz), je −12 … +12 dB.
 * Der Klangfilter selbst läuft im Rust-Kern; dieses Fenster schickt nur die
 * Einstellungen los ("cmd:equalizer") und speichert sie.
 *
 * Bedienung:
 *   AN                Equalizer ein/aus
 *   Voreinstellungen  fertige Klangbilder, eigene speichern/löschen
 *   Regler            ziehen, Mausrad (±1 dB), Doppelklick = 0 dB
 *
 * Gespeichert unter "eq" ({ enabled, preamp, bands, preset }) und
 * "eqPresets" (eigene Voreinstellungen).
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  // Standard-Frequenzen nach ISO, wie bei vielen 10-Band-Equalizern.
  const BANDS = ['31', '62', '125', '250', '500', '1k', '2k', '4k', '8k', '16k'];
  const BAND_NAMES = ['31 Hz', '62 Hz', '125 Hz', '250 Hz', '500 Hz', '1 kHz', '2 kHz', '4 kHz', '8 kHz', '16 kHz'];
  const MAX_DB = 12;
  const FLAT = 'Flach';
  const CUSTOM = 'Eigene Einstellung';

  // Fertige Klangbilder. Die Vorverstärkung ist jeweils so gesenkt, dass
  // starke Anhebungen nicht übersteuern.
  const PRESETS = [
    { name: FLAT, preamp: 0, bands: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0] },
    { name: 'Rock', preamp: -4, bands: [5, 4, 3, 1, -1, -1, 1, 3, 4, 5] },
    { name: 'Pop', preamp: -4, bands: [-1, 0, 2, 4, 5, 4, 2, 0, -1, -1] },
    { name: 'Jazz', preamp: -2, bands: [3, 2, 1, 2, -1, -1, 0, 1, 2, 3] },
    { name: 'Klassik', preamp: 0, bands: [0, 0, 0, 0, 0, 0, -2, -3, -3, -5] },
    { name: 'Elektronisch', preamp: -5, bands: [6, 5, 2, 0, -2, -1, 1, 2, 4, 5] },
    { name: 'Hip-Hop', preamp: -5, bands: [6, 5, 2, 3, -1, -1, 1, 0, 2, 3] },
    { name: 'Mehr Bass', preamp: -6, bands: [8, 7, 5, 2, 0, 0, 0, 0, 0, 0] },
    { name: 'Mehr Höhen', preamp: -5, bands: [0, 0, 0, 0, 0, 1, 3, 5, 6, 7] },
    { name: 'Leise hören', preamp: -4, bands: [6, 4, 2, 0, -1, 0, 0, 1, 3, 5] },
    { name: 'Kopfhörer', preamp: -2, bands: [3, 2, 0, -1, -1, 0, 1, 2, 3, 2] },
    { name: 'Kleine Lautsprecher', preamp: -3, bands: [-4, -2, 1, 3, 3, 2, 1, 2, 3, 4] },
    { name: 'Sprache & Podcast', preamp: -3, bands: [-6, -4, -1, 1, 3, 4, 3, 1, -1, -3] },
  ];

  const clampDb = (v) => {
    v = Number(v);
    return Number.isFinite(v) ? Math.min(MAX_DB, Math.max(-MAX_DB, Math.round(v * 2) / 2)) : 0;
  };
  const formatDb = (v) => `${v > 0 ? '+' : v < 0 ? '−' : '±'}${String(Math.abs(v)).replace('.', ',')} dB`;
  const sameValues = (a, b) => a.preamp === b.preamp && a.bands.every((v, i) => v === b.bands[i]);

  Pegel.modules.register({
    id: 'window.equalizer',
    type: 'window',
    name: 'Equalizer-Fenster',

    start(ctx) {
      const { windows, events, settings, ui } = ctx;

      const win = windows.create({
        id: 'equalizer',
        title: 'Equalizer',
        className: 'pg-equalizer',
        resizable: true, // größer = längere Regler
        minWidth: 360,
        minHeight: 'auto',
      });

      const slider = (index, label, aria) => `
        <div class="pg-eq-band">
          <input class="pg-vrange" type="range" min="-${MAX_DB}" max="${MAX_DB}" step="0.5" value="0"
                 data-band="${index}" aria-label="${aria}">
          <span>${label}</span>
        </div>`;

      win.body.innerHTML = `
        <div class="pg-eq-top">
          <button class="pg-btn pg-btn-mini" type="button" data-ref="power" aria-pressed="false"
                  title="Equalizer ein-/ausschalten">AN</button>
          <div class="pg-eq-presets">
            <button class="pg-btn pg-btn-mini" type="button" data-ref="presetBtn" aria-haspopup="menu" aria-expanded="false">Voreinstellungen ▾</button>
            <div class="pg-menu" data-ref="menu" role="menu" hidden></div>
          </div>
          <span class="pg-eq-name" data-ref="name" aria-live="polite"></span>
        </div>
        <div class="pg-eq-panel" data-ref="panel">
          ${slider('pre', 'Vorv.', 'Vorverstärkung')}
          <div class="pg-eq-scale" aria-hidden="true"><span>+12</span><span>0 dB</span><span>−12</span></div>
          <div class="pg-eq-bands">
            ${BANDS.map((b, i) => slider(i, b, BAND_NAMES[i])).join('')}
          </div>
        </div>
      `;

      const refs = ui.refs(win.root);
      const sliders = [...win.body.querySelectorAll('.pg-vrange')];
      const preSlider = sliders.find((s) => s.dataset.band === 'pre');
      const bandSliders = sliders.filter((s) => s.dataset.band !== 'pre');

      // --- Zustand -------------------------------------------------------
      const saved = settings.get('eq', null) || {};
      const state = {
        enabled: saved.enabled === true,
        preamp: clampDb(saved.preamp),
        bands: Array.from({ length: 10 }, (_, i) => clampDb(saved.bands && saved.bands[i])),
        preset: typeof saved.preset === 'string' ? saved.preset : FLAT,
      };
      let customPresets = loadCustom();
      let readoutTimer = 0;

      function loadCustom() {
        const list = settings.get('eqPresets', []);
        if (!Array.isArray(list)) return [];
        return list
          .filter((p) => p && typeof p.name === 'string' && p.name.trim())
          .map((p) => ({
            name: p.name.trim().slice(0, 40),
            preamp: clampDb(p.preamp),
            bands: Array.from({ length: 10 }, (_, i) => clampDb(p.bands && p.bands[i])),
          }));
      }

      function apply({ save = true } = {}) {
        events.emit('cmd:equalizer', { enabled: state.enabled, preamp: state.preamp, bands: state.bands.slice() });
        if (save) settings.set('eq', state);
        render();
      }

      function render() {
        refs.power.setAttribute('aria-pressed', String(state.enabled));
        refs.power.textContent = state.enabled ? 'AN' : 'AUS';
        win.root.classList.toggle('is-eq-off', !state.enabled);
        preSlider.value = state.preamp;
        bandSliders.forEach((s, i) => (s.value = state.bands[i]));
        sliders.forEach((s) => {
          const v = Number(s.value);
          s.title = `${s.getAttribute('aria-label')}: ${formatDb(v)} (Doppelklick = 0)`;
          s.setAttribute('aria-valuetext', formatDb(v));
        });
        if (!readoutTimer) refs.name.textContent = state.preset;
      }

      /** Zeigt kurz den Wert des gerade bewegten Reglers an. */
      function readout(text) {
        refs.name.textContent = text;
        clearTimeout(readoutTimer);
        readoutTimer = setTimeout(() => {
          readoutTimer = 0;
          refs.name.textContent = state.preset;
        }, 1200);
      }

      /** Welche Voreinstellung passt zu den aktuellen Werten? */
      function matchPreset() {
        const all = [...PRESETS, ...customPresets];
        const hit = all.find((p) => p.name === state.preset && sameValues(p, state)) || all.find((p) => sameValues(p, state));
        state.preset = hit ? hit.name : CUSTOM;
      }

      function setSlider(el, value) {
        const v = clampDb(value);
        if (el === preSlider) state.preamp = v;
        else state.bands[Number(el.dataset.band)] = v;
        matchPreset();
        readout(`${el.getAttribute('aria-label')}: ${formatDb(v)}`);
        apply();
      }

      // --- Regler ----------------------------------------------------------
      refs.panel.addEventListener('input', (e) => {
        if (e.target.classList.contains('pg-vrange')) setSlider(e.target, e.target.value);
      });
      refs.panel.addEventListener('dblclick', (e) => {
        if (e.target.classList.contains('pg-vrange')) setSlider(e.target, 0);
      });
      refs.panel.addEventListener(
        'wheel',
        (e) => {
          const el = e.target.closest('.pg-vrange');
          if (!el) return;
          e.preventDefault();
          setSlider(el, Number(el.value) + (e.deltaY < 0 ? 1 : -1));
        },
        { passive: false }
      );

      refs.power.addEventListener('click', () => {
        state.enabled = !state.enabled;
        apply();
      });

      // --- Voreinstellungen ------------------------------------------------
      function clearReadout() {
        clearTimeout(readoutTimer);
        readoutTimer = 0;
      }

      function choosePreset(p) {
        clearReadout();
        state.preamp = p.preamp;
        state.bands = p.bands.slice();
        state.preset = p.name;
        state.enabled = true; // Wer ein Klangbild wählt, will es auch hören.
        apply();
      }

      function buildMenu() {
        const m = refs.menu;
        m.replaceChildren();
        const item = (text, onClick, extra) => {
          const b = document.createElement('button');
          b.type = 'button';
          b.className = 'pg-menu-item';
          b.setAttribute('role', 'menuitem');
          b.textContent = text;
          if (state.preset === text) b.classList.add('is-active');
          b.addEventListener('click', onClick);
          if (!extra) {
            m.append(b);
            return b;
          }
          const row = document.createElement('div');
          row.className = 'pg-menu-row';
          row.append(b, extra);
          m.append(row);
          return b;
        };
        const heading = (text) => {
          const h = document.createElement('div');
          h.className = 'pg-menu-heading';
          h.textContent = text;
          m.append(h);
        };

        heading('Klangbilder');
        PRESETS.forEach((p) => item(p.name, () => (choosePreset(p), closeMenu())));

        heading('Eigene');
        if (!customPresets.length) {
          const none = document.createElement('div');
          none.className = 'pg-menu-note';
          none.textContent = 'Noch keine gespeichert.';
          m.append(none);
        }
        customPresets.forEach((p) => {
          const del = document.createElement('button');
          del.type = 'button';
          del.className = 'pg-menu-del';
          del.title = `„${p.name}“ löschen`;
          del.setAttribute('aria-label', `Voreinstellung ${p.name} löschen`);
          del.innerHTML = ui.icon('close');
          del.addEventListener('click', (e) => {
            e.stopPropagation();
            customPresets = customPresets.filter((c) => c !== p);
            settings.set('eqPresets', customPresets);
            matchPreset();
            render();
            buildMenu();
          });
          item(p.name, () => (choosePreset(p), closeMenu()), del);
        });

        // Speichern: Name eintippen, Enter oder "Speichern".
        const form = document.createElement('form');
        form.className = 'pg-menu-save';
        form.innerHTML = `
          <input type="text" maxlength="40" placeholder="Name für aktuelle Einstellung" aria-label="Name der neuen Voreinstellung">
          <button class="pg-btn pg-btn-mini" type="submit">Speichern</button>`;
        const input = form.querySelector('input');
        if (state.preset !== CUSTOM && !PRESETS.some((p) => p.name === state.preset)) input.value = state.preset;
        form.addEventListener('submit', (e) => {
          e.preventDefault();
          const name = input.value.trim().slice(0, 40);
          if (!name) {
            input.focus();
            return;
          }
          if (PRESETS.some((p) => p.name.toLowerCase() === name.toLowerCase())) {
            input.setCustomValidity('Diesen Namen hat schon ein fertiges Klangbild.');
            input.reportValidity();
            return;
          }
          const entry = { name, preamp: state.preamp, bands: state.bands.slice() };
          const idx = customPresets.findIndex((c) => c.name.toLowerCase() === name.toLowerCase());
          if (idx >= 0) customPresets[idx] = entry; // gleicher Name = überschreiben
          else customPresets.push(entry);
          settings.set('eqPresets', customPresets);
          clearReadout();
          state.preset = name;
          apply();
          closeMenu();
        });
        input.addEventListener('input', () => input.setCustomValidity(''));
        heading('Speichern');
        m.append(form);
      }

      function openMenu() {
        buildMenu();
        refs.menu.hidden = false;
        refs.presetBtn.setAttribute('aria-expanded', 'true');
        win.root.classList.add('has-menu');
      }
      function closeMenu() {
        refs.menu.hidden = true;
        refs.presetBtn.setAttribute('aria-expanded', 'false');
        win.root.classList.remove('has-menu');
      }

      refs.presetBtn.addEventListener('click', () => (refs.menu.hidden ? openMenu() : closeMenu()));
      document.addEventListener('pointerdown', (e) => {
        if (!refs.menu.hidden && !e.target.closest('.pg-eq-presets')) closeMenu();
      });
      document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape' && !refs.menu.hidden) closeMenu();
      });
      events.on('window:changed', ({ id, visible, minimized }) => {
        if (id === 'equalizer' && (!visible || minimized)) closeMenu();
      });

      // --- Start -----------------------------------------------------------
      matchPreset();
      apply({ save: false });

      return {
        getSettings: () => ({ enabled: state.enabled, preamp: state.preamp, bands: state.bands.slice() }),
        presets: () => [...PRESETS, ...customPresets].map((p) => p.name),
      };
    },
  });
})(window.Pegel);
