/*
 * Modul: Playlist-Fenster.
 *
 * Zeigt die Titelliste. Einfacher Klick wählt aus, Doppelklick spielt ab.
 * Unten: Ordner öffnen, Zufall, Wiederholen und eine Zusammenfassung.
 *
 * Ein Titel ("track") ist ein einfaches Objekt, das jede Musikquelle liefert:
 *   { id, title, artist, album, duration, format, unplayable }
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  Pegel.modules.register({
    id: 'window.playlist',
    type: 'window',
    name: 'Playlist-Fenster',

    start(ctx) {
      const { ui, events, windows } = ctx;

      const win = windows.create({
        id: 'playlist',
        title: 'Playlist',
        className: 'pg-playlist',
        resizable: true,
        defaultHeight: 280,
        minWidth: 300,
        minHeight: 140,
      });

      win.body.innerHTML = `
        <ol class="pg-tracklist" data-ref="list" role="listbox" tabindex="0" aria-label="Titelliste"></ol>
        <div class="pg-playlist-footer">
          <button class="pg-btn pg-btn-text" type="button" data-cmd="open-folder">${ui.icon('folder')}<span>Ordner</span></button>
          <button class="pg-btn pg-btn-text" type="button" data-cmd="toggle-shuffle" data-ref="shuffle" aria-pressed="false">${ui.icon('shuffle')}<span>Zufall</span></button>
          <button class="pg-btn pg-btn-text" type="button" data-cmd="toggle-repeat" data-ref="repeat" aria-pressed="false">${ui.icon('repeat')}<span>Wiederholen</span></button>
          <span class="pg-playlist-summary" data-ref="summary"></span>
        </div>
      `;

      const refs = ui.refs(win.root);
      let tracks = [];
      let selectedIndex = -1;
      let currentIndex = -1;

      // --- Bedienung -----------------------------------------------------
      win.body.addEventListener('click', (e) => {
        const btn = e.target.closest('[data-cmd]');
        if (btn) {
          events.emit('cmd:' + btn.dataset.cmd);
          return;
        }
        const item = e.target.closest('.pg-track');
        if (item) select(Number(item.dataset.index));
      });

      refs.list.addEventListener('dblclick', (e) => {
        const item = e.target.closest('.pg-track');
        if (item) events.emit('cmd:play-index', Number(item.dataset.index));
      });

      // Tastatur in der Liste: Enter spielt, Pfeile wählen aus.
      refs.list.addEventListener('keydown', (e) => {
        if (!tracks.length) return;
        if (e.key === 'Enter' && selectedIndex >= 0) {
          events.emit('cmd:play-index', selectedIndex);
        } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
          const step = e.key === 'ArrowDown' ? 1 : -1;
          const start = selectedIndex >= 0 ? selectedIndex : Math.max(currentIndex, 0) - step;
          select(Math.min(tracks.length - 1, Math.max(0, start + step)));
        } else {
          return;
        }
        e.preventDefault();
        e.stopPropagation(); // nicht als Lautstärke-Taste weitergeben
      });

      // --- Anzeige -------------------------------------------------------
      function displayName(track) {
        return track.artist ? `${track.artist} – ${track.title}` : track.title;
      }

      function renderTracks(list) {
        tracks = list;
        selectedIndex = -1;
        currentIndex = -1;
        refs.list.replaceChildren();

        if (!tracks.length) {
          const empty = document.createElement('li');
          empty.className = 'pg-empty';
          empty.textContent = 'Noch keine Musik geladen. Klicke auf „Ordner öffnen“.';
          refs.list.append(empty);
        } else {
          const frag = document.createDocumentFragment();
          tracks.forEach((track, i) => frag.append(buildItem(track, i)));
          refs.list.append(frag);
        }
        updateCurrent();
        updateSummary();
      }

      function buildItem(track, index) {
        const li = document.createElement('li');
        li.className = 'pg-track';
        li.dataset.index = index;
        li.setAttribute('role', 'option');
        li.setAttribute('aria-selected', 'false');

        const num = document.createElement('span');
        num.className = 'pg-track-num';
        num.textContent = `${index + 1}.`;

        const name = document.createElement('span');
        name.className = 'pg-track-title';
        name.textContent = displayName(track);
        name.title = displayName(track);

        const time = document.createElement('span');
        time.className = 'pg-track-time';
        time.textContent = Number.isFinite(track.duration) ? ui.formatTime(track.duration) : '';

        li.append(num, name, time);
        if (track.unplayable) li.classList.add('is-unplayable');
        return li;
      }

      /** Einen Titel neu zeichnen, z. B. wenn Tags oder Dauer nachgeladen wurden. */
      function updateTrack(index) {
        const old = refs.list.querySelector(`.pg-track[data-index="${index}"]`);
        if (!old || !tracks[index]) return;
        const fresh = buildItem(tracks[index], index);
        fresh.className = old.className;
        fresh.classList.toggle('is-unplayable', Boolean(tracks[index].unplayable));
        fresh.setAttribute('aria-selected', old.getAttribute('aria-selected'));
        old.replaceWith(fresh);
        updateSummary();
      }

      function select(index) {
        const prev = refs.list.querySelector('.pg-track.is-selected');
        if (prev) {
          prev.classList.remove('is-selected');
          prev.setAttribute('aria-selected', 'false');
        }
        selectedIndex = index;
        const item = refs.list.querySelector(`.pg-track[data-index="${index}"]`);
        if (item) {
          item.classList.add('is-selected');
          item.setAttribute('aria-selected', 'true');
          item.scrollIntoView({ block: 'nearest' });
        }
      }

      function setCurrent(index) {
        currentIndex = index;
        updateCurrent();
      }

      function updateCurrent() {
        refs.list.querySelectorAll('.pg-track.is-current').forEach((el) => el.classList.remove('is-current'));
        const item = refs.list.querySelector(`.pg-track[data-index="${currentIndex}"]`);
        if (item) {
          item.classList.add('is-current');
          item.scrollIntoView({ block: 'nearest' });
        }
      }

      function updateSummary() {
        const total = tracks.reduce((sum, t) => sum + (Number.isFinite(t.duration) ? t.duration : 0), 0);
        const count = `${tracks.length} Titel`;
        refs.summary.textContent = total > 0 ? `${count} · ${ui.formatTime(total)}` : count;
      }

      function setShuffle(on) {
        refs.shuffle.setAttribute('aria-pressed', String(Boolean(on)));
        refs.shuffle.title = `Zufall: ${on ? 'an' : 'aus'} (S)`;
      }

      /** mode: 'off' | 'all' | 'one' (true/false gehen auch). */
      function setRepeat(mode) {
        if (mode === true) mode = 'all';
        if (!mode) mode = 'off';
        const titles = { off: 'Wiederholen: aus', all: 'Wiederholen: ganze Playlist', one: 'Wiederholen: dieser Titel' };
        refs.repeat.setAttribute('aria-pressed', String(mode !== 'off'));
        refs.repeat.dataset.repeat = mode;
        refs.repeat.title = `${titles[mode] || titles.off} (R)`;
        refs.repeat.setAttribute('aria-label', titles[mode] || titles.off);
      }

      events.on('engine:modes', ({ shuffle, repeat }) => {
        setShuffle(shuffle);
        setRepeat(repeat);
      });

      function renderMessage(text) {
        tracks = [];
        selectedIndex = -1;
        const li = document.createElement('li');
        li.className = 'pg-empty';
        li.textContent = text;
        refs.list.replaceChildren(li);
        updateSummary();
      }

      // --- Meldungen der Musikquellen ------------------------------------
      events.on('source:loading', ({ name }) => renderMessage(`Lese Ordner „${name}“ …`));
      events.on('playlist:loaded', ({ tracks: list, name }) => {
        if (list.length) renderTracks(list);
        else renderMessage(`Im Ordner „${name}“ wurde keine Musik gefunden (MP3, FLAC, OGG, M4A).`);
      });
      events.on('source:error', ({ message }) => {
        if (!tracks.length) renderMessage(message);
      });

      // --- Meldungen der Wiedergabe -------------------------------------
      events.on('engine:track', ({ index }) => setCurrent(index));
      events.on('engine:track-failed', ({ index }) => {
        if (!tracks[index]) return;
        tracks[index].unplayable = true;
        updateTrack(index);
      });

      // --- Startzustand --------------------------------------------------
      renderTracks([]);

      return {
        renderTracks,
        updateTrack,
        select,
        setCurrent,
        setShuffle,
        setRepeat,
        getSelectedIndex: () => selectedIndex,
      };
    },
  });
})(window.Pegel);
