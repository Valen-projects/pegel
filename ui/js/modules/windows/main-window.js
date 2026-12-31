/*
 * Modul: Player-Fenster (Hauptfenster).
 *
 * Zeigt Zeit, Lauftext, Technik-Anzeige (kbps, kHz, Format, Mono/Stereo),
 * Lautstärke, Fenster-Schalter, Fortschrittsbalken und die Bedienknöpfe.
 * Es spielt selbst nichts ab – es schickt nur Befehle (cmd:…) los und
 * zeigt an, was andere Module melden.
 *
 * Der Player ist das "Leit-Fenster": Er kann nicht ausgeblendet, nur minimiert
 * werden, und nimmt angedockte Fenster beim Verschieben mit.
 *
 * Die Visualisierung zeichnet in den Platz "visSlot", den dieses Fenster bereitstellt.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  // Fenster, die man vom Player aus ein- und ausblenden kann.
  const WINDOW_TOGGLES = [
    { id: 'equalizer', label: 'EQ', title: t('Equalizer') },
    { id: 'playlist', label: 'PL', title: t('Playlist') },
    { id: 'library', label: t('BIB'), title: t('Bibliothek') },
    // Pflicht: Info-Fenster (Anleitung, Lizenz, offizielle Quelle) muss immer erreichbar sein.
    { id: 'info', label: 'INFO', title: t('Info & Anleitung') },
  ];

  Pegel.modules.register({
    id: 'window.main',
    type: 'window',
    name: 'Player-Fenster',

    start(ctx) {
      const { ui, events, config, settings, windows } = ctx;
      const reduceMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

      // Inhalt der Titelleiste im minimierten Zustand: Zeit + Mini-Knöpfe.
      const mini = document.createElement('span');
      mini.className = 'pg-mini';
      mini.innerHTML = `
        <span class="pg-mini-time" data-ref="miniTime">--:--</span>
        <button class="pg-tb-btn" type="button" data-cmd="prev"  aria-label="${t('Zurück')}">${ui.icon('prev')}</button>
        <button class="pg-tb-btn" type="button" data-cmd="play"  aria-label="Play">${ui.icon('play')}</button>
        <button class="pg-tb-btn" type="button" data-cmd="pause" aria-label="Pause">${ui.icon('pause')}</button>
        <button class="pg-tb-btn" type="button" data-cmd="stop"  aria-label="Stop">${ui.icon('stop')}</button>
        <button class="pg-tb-btn" type="button" data-cmd="next"  aria-label="${t('Vor')}">${ui.icon('next')}</button>
      `;

      const win = windows.create({
        id: 'main',
        title: config.appName,
        className: 'pg-main',
        closable: false, // Der Player lässt sich nur minimieren.
        leader: true,
        resizable: true, // größer = größere Anzeige und längere Regler
        minWidth: 360,
        minHeight: 'auto',
        mini,
      });

      const toggleButtons = WINDOW_TOGGLES.map(
        (w) => `<button class="pg-btn pg-btn-mini" type="button" data-window="${w.id}" aria-pressed="false"
                  title="${t('{name} ein-/ausblenden', { name: w.title })}" aria-label="${t('{name} ein-/ausblenden', { name: w.title })}">${w.label}</button>`
      ).join('');

      win.body.innerHTML = `
        <div class="pg-display" data-ref="display">
          <div class="pg-cover" data-ref="cover" role="img" hidden></div>
          <div class="pg-display-left">
            <div class="pg-time-row">
              <span class="pg-state" data-ref="state" role="img" aria-label="${t('Gestoppt')}">${ui.icon('stop')}</span>
              <span class="pg-time" data-ref="time">--:--</span>
            </div>
            <div class="pg-vis-slot" data-ref="visSlot"></div>
          </div>
          <div class="pg-display-right">
            <div class="pg-marquee" data-ref="marquee">
              <div class="pg-marquee-track" data-ref="marqueeTrack"></div>
            </div>
            <div class="pg-info">
              <span class="pg-readout"><b data-ref="kbps">---</b><i>kbps</i></span>
              <span class="pg-readout"><b data-ref="khz">--</b><i>kHz</i></span>
              <span class="pg-badge" data-ref="format">----</span>
              <span class="pg-lamps">
                <span class="pg-lamp" data-ref="mono">mono</span>
                <span class="pg-lamp" data-ref="stereo">stereo</span>
              </span>
            </div>
          </div>
        </div>

        <div class="pg-mixer">
          <label class="pg-volume" title="${t('Lautstärke (Pfeiltasten ↑ ↓)')}">
            <span class="pg-volume-icon">${ui.icon('volume')}</span>
            <input class="pg-range" data-ref="volume" type="range" min="0" max="100" step="1" aria-label="${t('Lautstärke')}">
          </label>
          <div class="pg-toggles" role="group" aria-label="${t('Fenster')}">
            ${toggleButtons}
            <button class="pg-btn pg-btn-mini" type="button" data-cmd="skin-menu" aria-haspopup="menu" aria-expanded="false"
                    title="${t('Menü: Skins, Sprache, Einstellungen')}" aria-label="${t('Menü: Skins, Sprache, Einstellungen')}">${ui.icon('palette')}</button>
            <button class="pg-btn pg-btn-mini" type="button" data-cmd="reset-layout"
                    title="${t('Fenster-Anordnung zurücksetzen')}" aria-label="${t('Fenster-Anordnung zurücksetzen')}">${ui.icon('reset')}</button>
          </div>
        </div>

        <input class="pg-range pg-seek" data-ref="seek" type="range"
               min="0" max="1000" step="1" value="0" disabled
               aria-label="${t('Position im Titel')}">

        <div class="pg-controls">
          <div class="pg-transport" role="group" aria-label="${t('Wiedergabe')}">
            <button class="pg-btn" type="button" data-cmd="prev"  title="${t('Zurück')}"            aria-label="${t('Zurück')}">${ui.icon('prev')}</button>
            <button class="pg-btn" type="button" data-cmd="play"  title="${t('Play (Leertaste)')}"  aria-label="Play">${ui.icon('play')}</button>
            <button class="pg-btn" type="button" data-cmd="pause" title="${t('Pause (Leertaste)')}" aria-label="Pause">${ui.icon('pause')}</button>
            <button class="pg-btn" type="button" data-cmd="stop"  title="Stop"              aria-label="Stop">${ui.icon('stop')}</button>
            <button class="pg-btn" type="button" data-cmd="next"  title="${t('Vor')}"               aria-label="${t('Vor')}">${ui.icon('next')}</button>
          </div>
          <button class="pg-btn" type="button" data-cmd="open-folder" title="${t('Musikordner öffnen')}" aria-label="${t('Musikordner öffnen')}">${ui.icon('folder')}</button>
          <div class="pg-modes">
            <button class="pg-btn" type="button" data-cmd="toggle-shuffle" data-ref="shuffle" aria-pressed="false" title="${t('Zufall')}" aria-label="${t('Zufall')}">${ui.icon('shuffle')}</button>
            <button class="pg-btn" type="button" data-cmd="toggle-repeat" data-ref="repeat" aria-pressed="false" title="${t('Wiederholen')}" aria-label="${t('Wiederholen')}">${ui.icon('repeat')}</button>
          </div>
        </div>
      `;

      // "In die Leiste" und Beenden – nur in der Desktop-App.
      if (ctx.platform && ctx.platform.available) {
        const trayBtn = document.createElement('button');
        trayBtn.type = 'button';
        trayBtn.className = 'pg-tb-btn';
        trayBtn.dataset.cmd = 'minimize-app';
        trayBtn.title = t('In die Taskleiste (alle Fenster)');
        trayBtn.setAttribute('aria-label', t('In die Taskleiste (alle Fenster)'));
        trayBtn.innerHTML = ui.icon('taskbar');
        win.titlebar.querySelector('.pg-titlebar-buttons').append(trayBtn);

        const quitBtn = document.createElement('button');
        quitBtn.type = 'button';
        quitBtn.className = 'pg-tb-btn';
        quitBtn.dataset.cmd = 'quit';
        quitBtn.title = t('{name} beenden', { name: config.appName });
        quitBtn.setAttribute('aria-label', t('{name} beenden', { name: config.appName }));
        quitBtn.innerHTML = ui.icon('power');
        win.titlebar.querySelector('.pg-titlebar-buttons').append(quitBtn);
      }

      const refs = Object.assign(ui.refs(win.root), ui.refs(mini));
      let duration = NaN;
      let seeking = false;

      // --- Knöpfe: schicken nur Befehle los -------------------------------
      win.root.addEventListener('click', (e) => {
        const btn = e.target.closest('[data-cmd], [data-window]');
        if (!btn) return;
        if (btn.dataset.window) events.emit('cmd:toggle-window', btn.dataset.window);
        else events.emit('cmd:' + btn.dataset.cmd);
      });

      // Fenster-Schalter zeigen an, ob das Fenster gerade sichtbar ist.
      events.on('window:changed', ({ id, visible }) => {
        const btn = win.body.querySelector(`[data-window="${id}"]`);
        if (btn) btn.setAttribute('aria-pressed', String(visible));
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
      const MARQUEE_REST_AFTER = 2; // Durchläufe ohne laufende Musik, dann ruht der Text
      let stopMarquee = () => {};
      let startMarquee = () => {};

      function setMarquee(text) {
        const track = refs.marqueeTrack;
        stopMarquee();
        startMarquee = () => {};
        track.style.transform = '';
        track.classList.remove('is-scrolling');
        track.replaceChildren();

        const first = document.createElement('span');
        first.className = 'pg-marquee-text';
        first.textContent = text;
        track.append(first);
        refs.marquee.title = text;

        // Erst nach dem Zeichnen messen, ob der Text zu lang ist.
        requestAnimationFrame(() => {
          if (!first.isConnected) return; // inzwischen kam schon ein neuer Text
          if (reduceMotion.matches) return; // Wer keine Bewegung möchte, bekommt "…".
          const textWidth = first.scrollWidth;
          if (textWidth <= first.clientWidth) return; // passt komplett hinein
          const copy = first.cloneNode(true); // zweite Kopie für nahtloses Endlos-Laufen
          copy.setAttribute('aria-hidden', 'true');
          track.append(copy);
          track.classList.add('is-scrolling');
          const loop = copy.offsetLeft - first.offsetLeft; // Abstand bis zur zweiten Kopie
          if (!(loop > 0)) return;
          let offset = 0;
          let rounds = 0;
          // Ein ganzer Bildpunkt je Takt: gleichmäßig und immer scharf.
          const step = () => {
            offset += 1;
            if (offset >= loop) {
              offset = 0;
              rounds += 1;
            }
            track.style.transform = offset ? `translateX(-${offset}px)` : '';
            // Ohne laufende Musik nicht endlos weiterlaufen (spart Leistung).
            return !(offset === 0 && rounds >= MARQUEE_REST_AFTER && win.root.dataset.state !== 'playing');
          };
          startMarquee = () => {
            rounds = 0;
            stopMarquee = Pegel.ticker.add(step);
          };
          startMarquee();
        });
      }
      // Ruht der Text, läuft er beim Darüberfahren mit der Maus noch einmal.
      refs.marquee.addEventListener('mouseenter', () => startMarquee());

      // --- Anzeige-Funktionen für andere Module --------------------------
      const STATE_LABELS = { playing: t('Spielt'), paused: t('Pausiert'), stopped: t('Gestoppt') };
      const STATE_ICONS = { playing: 'play', paused: 'pause', stopped: 'stop' };

      function setState(state) {
        refs.state.innerHTML = ui.icon(STATE_ICONS[state] || 'stop');
        refs.state.setAttribute('aria-label', STATE_LABELS[state] || STATE_LABELS.stopped);
        win.root.dataset.state = state;
      }

      function setTime(current, total) {
        duration = total;
        // Kommt fünfmal pro Sekunde: nur anfassen, was sich wirklich geändert hat.
        const text = ui.formatTime(current);
        if (refs.miniTime.textContent !== text) refs.miniTime.textContent = text;
        if (seeking) return;
        if (refs.time.textContent !== text) refs.time.textContent = text;
        const canSeek = Number.isFinite(total) && total > 0;
        if (refs.seek.disabled === canSeek) refs.seek.disabled = !canSeek;
        const value = String(canSeek ? Math.round((current / total) * 1000) : 0);
        if (refs.seek.value === value) return;
        refs.seek.value = value;
        ui.setRangeFill(refs.seek);
      }

      /** Technik-Anzeige. channels: 1 = mono, 2+ = stereo, sonst unbekannt. */
      function setTrackInfo({ format, kbps, khz, channels } = {}) {
        refs.format.textContent = format || '----';
        refs.kbps.textContent = Number.isFinite(kbps) ? String(Math.round(kbps)) : '---';
        refs.khz.textContent = Number.isFinite(khz) ? String(Math.round(khz)) : '--';
        refs.mono.classList.toggle('is-on', channels === 1);
        refs.stereo.classList.toggle('is-on', channels >= 2);
      }

      function setVolume(value) {
        refs.volume.value = Math.round(value * 100);
        ui.setRangeFill(refs.volume);
      }

      function setShuffle(on) {
        refs.shuffle.setAttribute('aria-pressed', String(Boolean(on)));
        refs.shuffle.title = `${on ? t('Zufall: an') : t('Zufall: aus')} (S)`;
      }

      /** mode: 'off' | 'all' | 'one' (true/false gehen auch). */
      function setRepeat(mode) {
        if (mode === true) mode = 'all';
        if (!mode) mode = 'off';
        const titles = { off: t('Wiederholen: aus'), all: t('Wiederholen: ganze Playlist'), one: t('Wiederholen: dieser Titel') };
        refs.repeat.setAttribute('aria-pressed', String(mode !== 'off'));
        refs.repeat.dataset.repeat = mode;
        refs.repeat.title = `${titles[mode] || titles.off} (R)`;
        refs.repeat.setAttribute('aria-label', titles[mode] || titles.off);
      }

      events.on('engine:modes', ({ shuffle, repeat }) => {
        setShuffle(shuffle);
        setRepeat(repeat);
      });

      // --- Startzustand --------------------------------------------------
      setState('stopped');
      setTime(0, NaN);
      setTrackInfo();
      setVolume(settings.get('volume', config.defaultVolume));
      setMarquee(`${config.appName} ${config.version}  ·  ${t('Starte …')}`);

      // Lebenszeichen vom Rust-Kern
      events.on('core:ready', () => {
        setMarquee(`${config.appName} ${config.version}  ·  ${t('Wähle einen Musikordner, um loszulegen.')}`);
      });
      events.on('source:loading', ({ name }) => setMarquee(t('Lese „{name}“ …', { name })));
      events.on('playlist:loaded', ({ tracks, name, unreadable, missing }) => {
        let extra = unreadable ? `  ·  ${t('{n} Dateien ohne lesbare Titel-Infos', { n: unreadable })}` : '';
        if (missing) extra += `  ·  ${t('{n} Dateien nicht mehr gefunden', { n: missing })}`;
        setMarquee(`${t('{n} Titel aus „{name}“ geladen', { n: tracks.length, name })}${extra}`);
      });
      // Hinweise beim Bearbeiten der Playlist – nur, wenn gerade nichts läuft,
      // damit der Titel des laufenden Stücks stehen bleibt.
      const showNotice = (text) => {
        if (win.root.dataset.state !== 'playing' && win.root.dataset.state !== 'paused') setMarquee(text);
      };
      events.on('playlist:notice', ({ message }) => showNotice(message));
      events.on('playlist:changed', ({ tracks, added, removed, missing }) => {
        if (added) showNotice(`${t('{n} Titel hinzugefügt', { n: added })}  ·  ${t('jetzt {n} Titel', { n: tracks.length })}${missing ? `  ·  ${t('{n} nicht gefunden', { n: missing })}` : ''}`);
        else if (removed) showNotice(`${t('{n} Titel entfernt', { n: removed })}  ·  ${t('jetzt {n} Titel', { n: tracks.length })}`);
      });
      events.on('source:error', ({ message }) => setMarquee(message));
      // --- Wiedergabe ----------------------------------------------------
      let lastTrackText = '';
      events.on('engine:state', ({ state }) => {
        setState(state);
        if (state === 'playing') startMarquee();
        if (state === 'stopped') setTime(0, duration);
      });
      events.on('engine:time', ({ position, duration: total }) => setTime(position, total));
      // Cover (kommt kurz nach dem Titelwechsel)
      let coverIndex = -1;
      // Cover so groß wie die Anzeige hoch ist (höchstens knapp ein Drittel der Breite).
      // Bei schmalem Player blendet das CSS es ganz aus.
      function fitCover() {
        const h = refs.display.clientHeight - 10; // ohne Innenabstand oben/unten
        const w = refs.display.clientWidth * 0.3;
        const size = Math.max(40, Math.floor(Math.min(h, w)));
        refs.display.style.setProperty('--pg-cover-size', `${size}px`);
      }
      if (typeof ResizeObserver === 'function') new ResizeObserver(fitCover).observe(refs.display);

      function setCover(url, title) {
        refs.cover.hidden = !url;
        refs.display.classList.toggle('has-cover', Boolean(url));
        if (url) fitCover();
        refs.cover.style.backgroundImage = url ? `url("${url}")` : '';
        refs.cover.setAttribute('aria-label', url ? t('Cover: {name}', { name: title || '' }) : '');
      }
      let coverTitle = '';
      events.on('engine:cover', ({ index, url }) => {
        if (index === coverIndex) setCover(url, coverTitle);
      });
      events.on('engine:track', ({ index, track }) => {
        coverIndex = index;
        coverTitle = track.album || track.title || '';
        setCover(null);
        const name = track.artist ? `${track.artist} – ${track.title}` : track.title;
        const len = Number.isFinite(track.duration) ? ` (${ui.formatTime(track.duration)})` : '';
        lastTrackText = `${index + 1}. ${name}${len}`;
        setMarquee(lastTrackText);
        setTrackInfo({
          format: track.format,
          kbps: track.bitrateKbps ?? NaN,
          khz: track.sampleRate ? track.sampleRate / 1000 : NaN,
          channels: track.channels ?? 0,
        });
        setTime(0, track.duration ?? NaN);
      });
      events.on('engine:track-failed', ({ index, message }) => {
        setMarquee(t('Titel {number} übersprungen: {message}', { number: index + 1, message }));
      });
      events.on('engine:error', ({ message }) => setMarquee(message));
      events.on('engine:volume', setVolume);
      events.on('playlist:loaded', () => {
        setState('stopped');
        setTime(0, NaN);
        setTrackInfo();
      });

      events.on('core:missing', () => {
        setMarquee(`${config.appName} ${config.version}  ·  ${t('Vorschau ohne Rust-Kern – bitte Pegel über das Startsymbol öffnen.')}`);
      });

      return {
        visSlot: refs.visSlot,
        setMarquee,
        setState,
        setTime,
        setTrackInfo,
        setVolume,
        setShuffle,
        setRepeat,
      };
    },
  });
})(window.Pegel);
