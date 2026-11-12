/*
 * Modul: Hauptfenster.
 *
 * Zeigt Lauftext, Zeit, Status, Fortschrittsbalken, Knöpfe und Lautstärke.
 * Es spielt selbst nichts ab – es schickt nur Befehle (cmd:…) los und
 * zeigt an, was andere Module melden.
 *
 * Die Visualisierung zeichnet in den Platz "visSlot", den dieses Fenster bereitstellt.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  Pegel.modules.register({
    id: 'window.main',
    type: 'window',
    name: 'Hauptfenster',

    start(ctx) {
      const { ui, events, config, settings } = ctx;
      const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

      const win = ui.createWindow({ id: 'main', title: config.appName, className: 'pg-main' });

      win.body.innerHTML = `
        <div class="pg-display">
          <div class="pg-display-left">
            <div class="pg-time-row">
              <span class="pg-state" data-ref="state" role="img" aria-label="Gestoppt">${ui.icon('stop')}</span>
              <span class="pg-time" data-ref="time">--:--</span>
            </div>
            <div class="pg-vis-slot" data-ref="visSlot"></div>
          </div>
          <div class="pg-display-right">
            <div class="pg-marquee" data-ref="marquee">
              <div class="pg-marquee-track" data-ref="marqueeTrack"></div>
            </div>
            <div class="pg-info">
              <span class="pg-badge" data-ref="format">----</span>
              <span class="pg-info-item" data-ref="duration">--:--</span>
              <span class="pg-info-item pg-info-pos" data-ref="position"></span>
            </div>
          </div>
        </div>

        <input class="pg-range pg-seek" data-ref="seek" type="range"
               min="0" max="1000" step="1" value="0" disabled
               aria-label="Position im Titel">

        <div class="pg-controls">
          <div class="pg-transport" role="group" aria-label="Wiedergabe">
            <button class="pg-btn" type="button" data-cmd="prev"  title="Zurück"            aria-label="Zurück">${ui.icon('prev')}</button>
            <button class="pg-btn" type="button" data-cmd="play"  title="Play (Leertaste)"  aria-label="Play">${ui.icon('play')}</button>
            <button class="pg-btn" type="button" data-cmd="pause" title="Pause (Leertaste)" aria-label="Pause">${ui.icon('pause')}</button>
            <button class="pg-btn" type="button" data-cmd="stop"  title="Stop"              aria-label="Stop">${ui.icon('stop')}</button>
            <button class="pg-btn" type="button" data-cmd="next"  title="Vor"               aria-label="Vor">${ui.icon('next')}</button>
          </div>
          <button class="pg-btn" type="button" data-cmd="open-folder" title="Musikordner öffnen" aria-label="Musikordner öffnen">${ui.icon('folder')}</button>
          <label class="pg-volume" title="Lautstärke (Pfeiltasten ↑ ↓)">
            <span class="pg-volume-icon">${ui.icon('volume')}</span>
            <input class="pg-range" data-ref="volume" type="range" min="0" max="100" step="1" aria-label="Lautstärke">
          </label>
        </div>
      `;

      const refs = ui.refs(win.root);
      let duration = NaN;
      let seeking = false;

      // --- Knöpfe: schicken nur Befehle los -------------------------------
      win.body.addEventListener('click', (e) => {
        const btn = e.target.closest('[data-cmd]');
        if (btn) events.emit('cmd:' + btn.dataset.cmd);
      });

      // --- Fortschrittsbalken -------------------------------------------
      refs.seek.addEventListener('input', () => {
        seeking = true; // Während des Ziehens nicht von außen überschreiben.
        ui.setRangeFill(refs.seek);
        refs.time.textContent = ui.formatTime((refs.seek.value / 1000) * duration);
      });
      refs.seek.addEventListener('change', () => {
        seeking = false;
        events.emit('cmd:seek', refs.seek.value / 1000); // Anteil 0 … 1
      });

      // --- Lautstärke ----------------------------------------------------
      refs.volume.addEventListener('input', () => {
        ui.setRangeFill(refs.volume);
        events.emit('cmd:volume', refs.volume.value / 100);
      });

      // --- Lauftext ------------------------------------------------------
      function setMarquee(text) {
        const track = refs.marqueeTrack;
        track.classList.remove('is-scrolling');
        track.replaceChildren();

        const first = document.createElement('span');
        first.className = 'pg-marquee-text';
        first.textContent = text;
        track.append(first);
        refs.marquee.title = text;

        // Erst nach dem Zeichnen messen, ob der Text zu lang ist.
        requestAnimationFrame(() => {
          if (reduceMotion.matches) return; // Wer keine Bewegung möchte, bekommt "…".
          const textWidth = first.scrollWidth;
          if (textWidth <= first.clientWidth) return; // passt komplett hinein
          const copy = first.cloneNode(true); // zweite Kopie für nahtloses Endlos-Laufen
          copy.setAttribute('aria-hidden', 'true');
          track.append(copy);
          track.style.setProperty('--pg-marquee-duration', `${Math.max(6, textWidth / 35)}s`);
          track.classList.add('is-scrolling');
        });
      }

      // --- Anzeige-Funktionen für andere Module --------------------------
      const STATE_LABELS = { playing: 'Spielt', paused: 'Pausiert', stopped: 'Gestoppt' };
      const STATE_ICONS = { playing: 'play', paused: 'pause', stopped: 'stop' };

      function setState(state) {
        refs.state.innerHTML = ui.icon(STATE_ICONS[state] || 'stop');
        refs.state.setAttribute('aria-label', STATE_LABELS[state] || STATE_LABELS.stopped);
        win.root.dataset.state = state;
      }

      function setTime(current, total) {
        duration = total;
        refs.duration.textContent = ui.formatTime(total);
        if (seeking) return;
        refs.time.textContent = ui.formatTime(current);
        const canSeek = Number.isFinite(total) && total > 0;
        refs.seek.disabled = !canSeek;
        refs.seek.value = canSeek ? Math.round((current / total) * 1000) : 0;
        ui.setRangeFill(refs.seek);
      }

      function setTrackInfo({ format = '----', position = '' } = {}) {
        refs.format.textContent = format;
        refs.position.textContent = position;
      }

      function setVolume(value) {
        refs.volume.value = Math.round(value * 100);
        ui.setRangeFill(refs.volume);
      }

      // --- Startzustand --------------------------------------------------
      ctx.desktop.appendChild(win.root);
      setState('stopped');
      setTime(0, NaN);
      setVolume(settings.get('volume', config.defaultVolume));
      setMarquee(`${config.appName} ${config.version}  ·  Wähle einen Musikordner, um loszulegen.`);

      return { visSlot: refs.visSlot, setMarquee, setState, setTime, setTrackInfo, setVolume };
    },
  });
})(window.Pegel);
