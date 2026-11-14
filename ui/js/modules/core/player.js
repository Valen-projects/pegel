/*
 * Modul: Wiedergabe (Brücke zum Audio-Teil im Rust-Kern).
 *
 * Das eigentliche Abspielen passiert in Rust. Dieses Modul
 *   - übersetzt Befehle der Oberfläche (cmd:…) in Aufrufe an den Kern und
 *   - verteilt die Meldungen des Kerns als engine:… an alle anderen Module.
 *
 * Befehle, auf die es hört:
 *   cmd:play, cmd:pause, cmd:toggle-pause, cmd:stop, cmd:next, cmd:prev,
 *   cmd:play-index (Nummer), cmd:seek (Anteil 0 … 1), cmd:seek-by (Sekunden),
 *   cmd:volume (0 … 1)
 *   cmd:balance (-1 = links … 1 = rechts)
 *
 * Meldungen, die es verschickt:
 *   engine:state         { state: 'playing'|'paused'|'stopped', index }
 *   engine:track         { index, track }
 *   engine:time          { position, duration }
 *   engine:track-failed  { index, message }
 *   engine:error         { message }
 *   engine:spectrum      [Balkenhöhen 0 … 1, tief → hoch], ca. 30× pro Sekunde
 *
 *   engine:modes         { shuffle: true|false, repeat: 'off'|'all'|'one' }
 *
 * cmd:equalizer { enabled, preamp, bands[10] } stellt den Equalizer ein (dB).
 *
 * Außerdem: cmd:spectrum (true/false) schaltet die Spektrum-Daten ein/aus,
 * cmd:toggle-shuffle schaltet Zufall um, cmd:toggle-repeat wechselt
 * Wiederholen: aus → alle → einer → aus. Beides wird gespeichert.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const VOLUME_KEY = 'volume';
  const BALANCE_KEY = 'balance';
  const REPLAY_GAIN_KEY = 'replayGain';
  const REPLAY_GAIN_MODES = ['off', 'track', 'album', 'auto'];
  const SHUFFLE_KEY = 'shuffle';
  const REPEAT_KEY = 'repeat';
  const REPEAT_MODES = ['off', 'all', 'one'];

  Pegel.modules.register({
    id: 'core.player',
    type: 'core',
    name: 'Wiedergabe',

    start(ctx) {
      const { platform, events, settings, modules, config } = ctx;
      let state = 'stopped';
      let hasPlaylist = false;
      let volume = clamp01(settings.get(VOLUME_KEY, config.defaultVolume));
      let shuffle = settings.get(SHUFFLE_KEY, false) === true;
      let repeat = REPEAT_MODES.includes(settings.get(REPEAT_KEY)) ? settings.get(REPEAT_KEY) : 'off';

      function clamp01(v) {
        v = Number(v);
        return Number.isFinite(v) ? Math.min(1, Math.max(0, v)) : config.defaultVolume;
      }

      function send(action) {
        if (!platform || !platform.available) return Promise.resolve();
        return platform.invoke('player', { action }).catch((err) => {
          console.error(`[${config.appName}] Wiedergabe-Befehl fehlgeschlagen:`, action, err);
        });
      }

      function setVolume(v) {
        volume = clamp01(v);
        settings.set(VOLUME_KEY, volume);
        send({ action: 'setVolume', volume });
        send({ action: 'setBalance', balance });
        events.emit('engine:balance', balance);
        events.emit('engine:volume', volume);
      }

      // --- Befehle der Oberfläche ---------------------------------------
      events.on('cmd:play', () => {
        // Gestoppt + in der Playlist ist etwas ausgewählt → genau das spielen.
        const playlist = modules.get('window.playlist');
        const selected = playlist && playlist.getSelectedIndex ? playlist.getSelectedIndex() : -1;
        if (state === 'stopped' && selected >= 0) send({ action: 'playIndex', index: selected });
        else send({ action: 'play' });
      });
      events.on('cmd:pause', () => send({ action: 'pause' }));
      events.on('cmd:toggle-pause', () => {
        if (state === 'stopped') events.emit('cmd:play');
        else send({ action: 'togglePause' });
      });
      events.on('cmd:stop', () => send({ action: 'stop' }));
      events.on('cmd:next', () => send({ action: 'next' }));
      events.on('cmd:prev', () => send({ action: 'previous' }));
      events.on('cmd:play-index', (index) => {
        if (Number.isInteger(index) && index >= 0) send({ action: 'playIndex', index });
      });
      events.on('cmd:seek', (fraction) => {
        if (Number.isFinite(fraction)) send({ action: 'seek', fraction: Math.min(1, Math.max(0, fraction)) });
      });
      events.on('cmd:seek-by', (seconds) => {
        if (Number.isFinite(seconds)) send({ action: 'seekBy', seconds });
      });
      events.on('cmd:volume', setVolume);

      // --- Balance (links/rechts, -1 … 1) ------------------------------------
      let balance = Number(settings.get(BALANCE_KEY, 0));
      if (!Number.isFinite(balance)) balance = 0;
      function setBalance(b) {
        b = Number(b);
        if (!Number.isFinite(b)) return;
        balance = Math.min(1, Math.max(-1, b));
        settings.set(BALANCE_KEY, balance);
        send({ action: 'setBalance', balance });
        events.emit('engine:balance', balance);
      }
      events.on('cmd:balance', setBalance);

      // --- Gleiche Lautstärke (ReplayGain) -----------------------------------
      let replayGain = settings.get(REPLAY_GAIN_KEY, 'auto');
      if (!REPLAY_GAIN_MODES.includes(replayGain)) replayGain = 'auto';
      function setReplayGain(mode) {
        if (!REPLAY_GAIN_MODES.includes(mode)) return;
        replayGain = mode;
        settings.set(REPLAY_GAIN_KEY, mode);
        send({ action: 'setReplayGain', mode });
      }

      // --- Zufall & Wiederholen ------------------------------------------
      function emitModes() {
        events.emit('engine:modes', { shuffle, repeat });
      }
      function setShuffle(on) {
        shuffle = Boolean(on);
        settings.set(SHUFFLE_KEY, shuffle);
        send({ action: 'setShuffle', enabled: shuffle });
        emitModes();
      }
      function setRepeat(mode) {
        if (!REPEAT_MODES.includes(mode)) return;
        repeat = mode;
        settings.set(REPEAT_KEY, repeat);
        send({ action: 'setRepeat', mode: repeat });
        emitModes();
      }
      events.on('cmd:toggle-shuffle', () => setShuffle(!shuffle));
      events.on('cmd:toggle-repeat', () => {
        setRepeat(REPEAT_MODES[(REPEAT_MODES.indexOf(repeat) + 1) % REPEAT_MODES.length]);
      });
      // --- Equalizer -------------------------------------------------------
      // Beim Ziehen eines Reglers kommen viele Werte – höchstens einen pro Bild senden.
      let eqPending = null;
      let eqLast = null;
      events.on('cmd:equalizer', (settings) => {
        eqLast = settings;
        if (eqPending) return;
        eqPending = requestAnimationFrame(() => {
          eqPending = null;
          send({ action: 'setEqualizer', settings: eqLast });
        });
      });

      // Fenster zeigen den gespeicherten Zustand, sobald alles gestartet ist.
      events.on('app:ready', emitModes);
      // Visualisierung meldet, ob sie Spektrum-Daten braucht (true/false).
      let spectrumWanted = false;
      events.on('cmd:spectrum', (enabled) => {
        spectrumWanted = Boolean(enabled);
        send({ action: 'setSpectrum', enabled: spectrumWanted });
      });

      // Eine neue Playlist stoppt im Kern die Wiedergabe.
      events.on('playlist:loaded', ({ tracks }) => {
        hasPlaylist = tracks.length > 0;
      });
      events.on('playlist:changed', ({ tracks }) => {
        hasPlaylist = tracks.length > 0;
      });

      // --- Meldungen des Kerns ------------------------------------------
      // Cover des laufenden Titels (sucht der Kern im Hintergrund)
      platform.listen('cover', ({ index, url }) => events.emit('engine:cover', { index, url: url || null }));

      platform.listen('player', (ev) => {
        switch (ev.type) {
          case 'state':
            state = ev.state;
            events.emit('engine:state', { state: ev.state, index: ev.index ?? null });
            break;
          case 'trackChanged':
            events.emit('engine:track', { index: ev.index, track: ev.track });
            break;
          case 'position':
            events.emit('engine:time', { position: ev.position, duration: ev.duration ?? NaN });
            break;
          case 'trackFailed':
            events.emit('engine:track-failed', { index: ev.index, message: ev.message });
            break;
          case 'error':
            events.emit('engine:error', { message: ev.message });
            break;
          case 'modes':
            // Bestätigung vom Kern – nur übernehmen, wenn sie abweicht.
            if (ev.shuffle !== shuffle || ev.repeat !== repeat) {
              shuffle = ev.shuffle;
              repeat = ev.repeat;
              emitModes();
            }
            break;
          case 'spectrum':
            events.emit('engine:spectrum', ev.bands);
            break;
          default:
            break;
        }
      });

      // Lautstärke vom letzten Mal an den Kern geben.
      events.on('core:ready', () => {
        send({ action: 'setVolume', volume });
        send({ action: 'setSpectrum', enabled: spectrumWanted });
        send({ action: 'setShuffle', enabled: shuffle });
        send({ action: 'setRepeat', mode: repeat });
        if (eqLast) send({ action: 'setEqualizer', settings: eqLast });
        send({ action: 'setReplayGain', mode: replayGain });
      });

      return {
        getState: () => state,
        getVolume: () => volume,
        getBalance: () => balance,
        getReplayGain: () => replayGain,
        setReplayGain,
        getModes: () => ({ shuffle, repeat }),
        setShuffle,
        setRepeat,
        hasPlaylist: () => hasPlaylist,
        setVolume,
      };
    },
  });
})(window.Pegel);
