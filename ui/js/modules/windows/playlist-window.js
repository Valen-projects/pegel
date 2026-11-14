/*
 * Modul: Playlist-Fenster.
 *
 * Bedienung:
 *   Klick              auswählen (Strg = dazu/weg, Shift = Bereich)
 *   Doppelklick/Enter  abspielen
 *   Ziehen             ausgewählte Titel verschieben
 *   Entf               ausgewählte Titel entfernen
 *   Strg+A / Strg+F    alles auswählen / suchen
 *   Dateien/Ordner aus dem Dateimanager hineinziehen = an dieser Stelle einfügen
 *
 * Unten: "+ Hinzufügen", "− Entfernen", "Liste" (Speichern, Sortieren …),
 * Zufall, Wiederholen und eine Zusammenfassung.
 *
 * Die Liste selbst verwaltet der Rust-Kern (Modul core.playlist); dieses
 * Fenster zeigt sie nur an und schickt Befehle (cmd:playlist-…).
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const DRAG_THRESHOLD = 5; // Pixel, ab denen ein Klick zum Ziehen wird
  const AUTOSCROLL_EDGE = 28;

  Pegel.modules.register({
    id: 'window.playlist',
    type: 'window',
    name: 'Playlist-Fenster',

    start(ctx) {
      const { ui, events, windows, platform } = ctx;

      const win = windows.create({
        id: 'playlist',
        title: 'Playlist',
        className: 'pg-playlist',
        resizable: true,
        defaultHeight: 280,
        minWidth: 300,
        minHeight: 160,
      });

      win.body.innerHTML = `
        <div class="pg-pl-search">
          <input type="search" data-ref="search" placeholder="Suchen … (Strg+F)" aria-label="Playlist durchsuchen" spellcheck="false">
        </div>
        <ol class="pg-tracklist" data-ref="list" role="listbox" aria-multiselectable="true" tabindex="0" aria-label="Titelliste"></ol>
        <div class="pg-menu pg-pl-menu" data-ref="menu" role="menu" hidden></div>
        <div class="pg-playlist-footer">
          <button class="pg-btn pg-btn-text" type="button" data-menu="add" aria-haspopup="menu" aria-expanded="false" title="Musik hinzufügen">+ Hinzufügen</button>
          <button class="pg-btn pg-btn-text" type="button" data-menu="remove" aria-haspopup="menu" aria-expanded="false" title="Titel entfernen">− Entfernen</button>
          <button class="pg-btn pg-btn-text" type="button" data-menu="list" aria-haspopup="menu" aria-expanded="false" title="Speichern, öffnen, sortieren">Liste ▾</button>
          <button class="pg-btn" type="button" data-cmd="toggle-shuffle" data-ref="shuffle" aria-pressed="false" aria-label="Zufall">${ui.icon('shuffle')}</button>
          <button class="pg-btn" type="button" data-cmd="toggle-repeat" data-ref="repeat" aria-pressed="false" aria-label="Wiederholen">${ui.icon('repeat')}</button>
          <span class="pg-playlist-summary" data-ref="summary"></span>
        </div>
      `;

      const refs = ui.refs(win.root);
      let tracks = [];
      let selected = new Set(); // Positionen in der Liste
      let anchor = -1; // Ausgangspunkt für Shift-Auswahl
      let cursor = -1; // zuletzt angesteuerter Titel (Pfeiltasten)
      let currentIndex = -1;
      let filterWords = [];
      const unplayable = new Set(); // ids, die sich nicht abspielen ließen
      let dropMarker = null; // { el, where: 'before' | 'end' }

      // --- Anzeige ---------------------------------------------------------
      function displayName(track) {
        return track.artist ? `${track.artist} – ${track.title}` : track.title;
      }

      function items() {
        return refs.list.querySelectorAll('.pg-track');
      }
      function itemAt(index) {
        return refs.list.querySelector(`.pg-track[data-index="${index}"]`);
      }
      function visibleItems() {
        return [...items()].filter((el) => !el.hidden);
      }

      function buildItem(track, index) {
        const li = document.createElement('li');
        li.className = 'pg-track';
        li.dataset.index = index;
        li.dataset.id = track.id;
        li.setAttribute('role', 'option');
        li.setAttribute('aria-selected', 'false');

        const num = document.createElement('span');
        num.className = 'pg-track-num';
        num.textContent = `${index + 1}.`;

        const name = document.createElement('span');
        name.className = 'pg-track-title';
        name.textContent = displayName(track);
        name.title = [displayName(track), track.album ? `Album: ${track.album}` : '', track.fileName].filter(Boolean).join('\n');

        const time = document.createElement('span');
        time.className = 'pg-track-time';
        time.textContent = Number.isFinite(track.duration) ? ui.formatTime(track.duration) : '';

        li.append(num, name, time);
        if (unplayable.has(track.id)) li.classList.add('is-unplayable');
        return li;
      }

      function renderTracks(list, { keepSelection = false } = {}) {
        const keepIds = keepSelection ? new Set(selectedIds()) : new Set();
        const scroll = refs.list.scrollTop;
        tracks = list;
        selected = new Set();
        refs.list.replaceChildren();

        if (!tracks.length) {
          const empty = document.createElement('li');
          empty.className = 'pg-empty';
          empty.textContent = 'Noch keine Musik. Über „+ Hinzufügen“ – oder Dateien und Ordner einfach hierher ziehen.';
          refs.list.append(empty);
        } else {
          const frag = document.createDocumentFragment();
          tracks.forEach((track, i) => {
            frag.append(buildItem(track, i));
            if (keepIds.has(track.id)) selected.add(i);
          });
          refs.list.append(frag);
        }
        if (anchor >= tracks.length) anchor = -1;
        if (cursor >= tracks.length) cursor = -1;
        applyFilter();
        renderSelection();
        updateCurrent(false);
        if (keepSelection) refs.list.scrollTop = scroll;
      }

      function renderMessage(text) {
        tracks = [];
        selected = new Set();
        anchor = cursor = -1;
        const li = document.createElement('li');
        li.className = 'pg-empty';
        li.textContent = text;
        refs.list.replaceChildren(li);
        updateSummary();
      }

      function renderSelection() {
        items().forEach((el) => {
          const on = selected.has(Number(el.dataset.index));
          el.classList.toggle('is-selected', on);
          el.setAttribute('aria-selected', String(on));
        });
        updateSummary();
      }

      function updateCurrent(scroll = true) {
        refs.list.querySelectorAll('.pg-track.is-current').forEach((el) => el.classList.remove('is-current'));
        const item = itemAt(currentIndex);
        if (item) {
          item.classList.add('is-current');
          if (scroll && !item.hidden) item.scrollIntoView({ block: 'nearest' });
        }
      }

      function updateSummary() {
        const total = tracks.reduce((sum, t) => sum + (Number.isFinite(t.duration) ? t.duration : 0), 0);
        let text = `${tracks.length} Titel`;
        if (filterWords.length) text = `${visibleItems().length} von ${tracks.length}`;
        else if (selected.size > 1) text = `${selected.size}/${tracks.length} gewählt`;
        else if (total > 0) text += ` · ${ui.formatTime(total)}`;
        refs.summary.textContent = text;
        refs.summary.title = total > 0 ? `${tracks.length} Titel, Gesamtlänge ${ui.formatTime(total)}` : '';
      }

      // --- Suche -----------------------------------------------------------
      function applyFilter() {
        filterWords = refs.search.value.toLowerCase().split(/\s+/).filter(Boolean);
        items().forEach((el) => {
          const t = tracks[Number(el.dataset.index)];
          const hay = `${t.title} ${t.artist || ''} ${t.album || ''} ${t.fileName}`.toLowerCase();
          el.hidden = filterWords.length > 0 && !filterWords.every((w) => hay.includes(w));
        });
        win.root.classList.toggle('is-filtered', filterWords.length > 0);
        updateSummary();
      }

      refs.search.addEventListener('input', applyFilter);
      refs.search.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') {
          e.stopPropagation();
          refs.search.value = '';
          applyFilter();
          refs.list.focus();
        } else if (e.key === 'Enter' || e.key === 'ArrowDown') {
          // In die Treffer springen (Enter spielt den ersten gleich ab).
          const first = visibleItems()[0];
          if (first) {
            select(Number(first.dataset.index));
            refs.list.focus();
            if (e.key === 'Enter') events.emit('cmd:play-index', Number(first.dataset.index));
          }
          e.preventDefault();
        }
      });

      // --- Auswahl ---------------------------------------------------------
      function select(index, { add = false, range = false } = {}) {
        if (index === undefined || index < 0) return;
        if (range && anchor >= 0) {
          const vis = visibleItems().map((el) => Number(el.dataset.index));
          const a = vis.indexOf(anchor);
          const b = vis.indexOf(index);
          if (!add) selected.clear();
          if (a >= 0 && b >= 0) vis.slice(Math.min(a, b), Math.max(a, b) + 1).forEach((i) => selected.add(i));
        } else if (add) {
          if (selected.has(index)) selected.delete(index);
          else selected.add(index);
          anchor = index;
        } else {
          selected = new Set([index]);
          anchor = index;
        }
        cursor = index;
        renderSelection();
        const item = itemAt(index);
        if (item) item.scrollIntoView({ block: 'nearest' });
      }

      function selectAll() {
        selected = new Set(visibleItems().map((el) => Number(el.dataset.index)));
        renderSelection();
      }

      function selectedIds() {
        return [...selected]
          .sort((a, b) => a - b)
          .map((i) => tracks[i] && tracks[i].id)
          .filter((id) => id !== undefined);
      }

      function removeSelected() {
        const ids = selectedIds();
        if (ids.length) events.emit('cmd:playlist-remove', ids);
      }

      // --- Maus: Klick, Doppelklick, Ziehen ---------------------------------
      let drag = null;
      let suppressClick = false;

      refs.list.addEventListener('click', (e) => {
        if (suppressClick) {
          suppressClick = false;
          return;
        }
        const item = e.target.closest('.pg-track');
        if (!item) return;
        select(Number(item.dataset.index), { add: e.ctrlKey || e.metaKey, range: e.shiftKey });
      });

      refs.list.addEventListener('dblclick', (e) => {
        const item = e.target.closest('.pg-track');
        if (item) events.emit('cmd:play-index', Number(item.dataset.index));
      });

      refs.list.addEventListener('pointerdown', (e) => {
        const item = e.target.closest('.pg-track');
        if (!item || e.button !== 0 || e.shiftKey || e.ctrlKey || e.metaKey) return;
        drag = { item, x: e.clientX, y: e.clientY, active: false, pointerId: e.pointerId };
      });

      refs.list.addEventListener('pointermove', (e) => {
        if (!drag || e.pointerId !== drag.pointerId) return;
        if (!drag.active) {
          if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < DRAG_THRESHOLD) return;
          drag.active = true;
          const index = Number(drag.item.dataset.index);
          if (!selected.has(index)) select(index);
          try {
            refs.list.setPointerCapture(e.pointerId);
          } catch {
            /* z. B. bei simulierten Eingaben – Ziehen funktioniert trotzdem. */
          }
          win.root.classList.add('is-reordering');
        }
        showDropMarker(e.clientX, e.clientY);
        autoScroll(e.clientY);
      });

      function endDrag(e, cancelled) {
        if (!drag || (e && e.pointerId !== drag.pointerId)) return;
        const wasActive = drag.active;
        drag = null;
        win.root.classList.remove('is-reordering');
        if (!wasActive) return;
        suppressClick = true;
        setTimeout(() => (suppressClick = false), 0);
        const target = dropMarker;
        clearDropMarker();
        if (cancelled || !target) return;
        let beforeIndex = target.where === 'end' ? -1 : Number(target.el.dataset.index);
        // Liegt das Ziel innerhalb der Auswahl: vor den nächsten nicht gewählten Titel.
        while (beforeIndex >= 0 && selected.has(beforeIndex)) beforeIndex += 1;
        if (beforeIndex >= tracks.length) beforeIndex = -1;
        const before = beforeIndex >= 0 ? tracks[beforeIndex].id : null;
        events.emit('cmd:playlist-move', { ids: selectedIds(), before });
      }
      refs.list.addEventListener('pointerup', (e) => endDrag(e, false));
      refs.list.addEventListener('pointercancel', (e) => endDrag(e, true));

      /** Einfügemarke an der Stelle (x, y) anzeigen und zurückgeben. */
      function showDropMarker(x, y) {
        clearDropMarker();
        const rect = refs.list.getBoundingClientRect();
        if (x < rect.left || x > rect.right || y < rect.top || y > rect.bottom) return null;
        let target = null;
        for (const el of visibleItems()) {
          const r = el.getBoundingClientRect();
          if (y < r.top + r.height / 2) {
            target = el;
            break;
          }
        }
        if (target) {
          target.classList.add('is-drop-before');
          dropMarker = { el: target, where: 'before' };
        } else {
          refs.list.classList.add('is-drop-end');
          dropMarker = { el: null, where: 'end' };
        }
        return dropMarker;
      }

      function clearDropMarker() {
        refs.list.querySelectorAll('.is-drop-before').forEach((el) => el.classList.remove('is-drop-before'));
        refs.list.classList.remove('is-drop-end');
        dropMarker = null;
      }

      function autoScroll(y) {
        const r = refs.list.getBoundingClientRect();
        if (y < r.top + AUTOSCROLL_EDGE) refs.list.scrollTop -= 12;
        else if (y > r.bottom - AUTOSCROLL_EDGE) refs.list.scrollTop += 12;
      }

      // --- Tastatur ----------------------------------------------------------
      refs.list.addEventListener('keydown', (e) => {
        if (!tracks.length) return;
        const vis = visibleItems().map((el) => Number(el.dataset.index));
        if (!vis.length) return;
        let handled = true;
        if (e.key === 'Enter') {
          const first = [...selected].sort((a, b) => a - b)[0];
          if (first !== undefined) events.emit('cmd:play-index', first);
        } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
          const step = e.key === 'ArrowDown' ? 1 : -1;
          const from = vis.indexOf(cursor);
          let pos;
          if (from >= 0) pos = from + step;
          else pos = Math.max(0, vis.indexOf(currentIndex)); // Start: beim laufenden Titel
          pos = Math.min(vis.length - 1, Math.max(0, pos));
          select(vis[pos], { range: e.shiftKey });
        } else if (e.key === 'Home' || e.key === 'End') {
          select(e.key === 'Home' ? vis[0] : vis[vis.length - 1], { range: e.shiftKey });
        } else if (e.key === 'Delete' || e.key === 'Backspace') {
          removeSelected();
        } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a') {
          selectAll();
        } else {
          handled = false;
        }
        if (handled) {
          e.preventDefault();
          e.stopPropagation(); // nicht als Lautstärke-/Spul-Taste weitergeben
        }
      });

      // Auch ohne Fokus in der Liste: Entf entfernt die Auswahl, Strg+F sucht.
      document.addEventListener('keydown', (e) => {
        if (!windows.isVisible('playlist')) return;
        // Wird gerade ein anderes Fenster bedient (z. B. die Bibliothek)? Dann nicht.
        const other = e.target && e.target.closest && e.target.closest('.pg-window');
        if (other && other !== win.root) return;
        const typing = e.target && (e.target.tagName === 'INPUT' || e.target.tagName === 'TEXTAREA');
        if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'f') {
          e.preventDefault();
          refs.search.focus();
          refs.search.select();
        } else if (e.key === 'Delete' && !typing && selected.size) {
          e.preventDefault();
          removeSelected();
        }
      });

      // --- Menüs ---------------------------------------------------------------
      let openMenuName = null;

      function menuItems(name) {
        const hasSel = selected.size > 0;
        const hasTracks = tracks.length > 0;
        const failedIds = tracks.filter((t) => unplayable.has(t.id)).map((t) => t.id);
        switch (name) {
          case 'add':
            return [
              ['Dateien hinzufügen …', () => events.emit('cmd:add-files')],
              ['Ordner hinzufügen …', () => events.emit('cmd:add-folder')],
              ['heading', 'Liste ersetzen'],
              ['Ordner öffnen …', () => events.emit('cmd:open-folder')],
              ['Playlist-Datei öffnen …', () => events.emit('cmd:playlist-open-file')],
              ['note', 'Tipp: Dateien und Ordner lassen sich auch aus dem Dateimanager hierher ziehen.'],
            ];
          case 'remove':
            return [
              [`Auswahl entfernen${hasSel ? ` (${selected.size})` : ''}  ·  Entf`, removeSelected, !hasSel],
              [
                'Alle außer Auswahl entfernen',
                () => {
                  const keep = new Set(selectedIds());
                  events.emit('cmd:playlist-remove', tracks.filter((t) => !keep.has(t.id)).map((t) => t.id));
                },
                !hasSel,
              ],
              [
                `Nicht abspielbare entfernen${failedIds.length ? ` (${failedIds.length})` : ''}`,
                () => events.emit('cmd:playlist-remove', failedIds),
                !failedIds.length,
              ],
              ['Liste leeren', () => events.emit('cmd:playlist-clear'), !hasTracks],
            ];
          case 'list':
            return [
              ['Als Playlist-Datei speichern …', () => events.emit('cmd:playlist-save-file'), !hasTracks],
              ['heading', 'Sortieren'],
              ['Nach Interpret', () => events.emit('cmd:playlist-sort', 'artist'), !hasTracks],
              ['Nach Titel', () => events.emit('cmd:playlist-sort', 'title'), !hasTracks],
              ['Nach Album', () => events.emit('cmd:playlist-sort', 'album'), !hasTracks],
              ['Nach Ordner und Dateiname', () => events.emit('cmd:playlist-sort', 'path'), !hasTracks],
              ['Reihenfolge umkehren', () => events.emit('cmd:playlist-reverse'), !hasTracks],
              ['heading', 'Auswahl'],
              ['Alles auswählen  ·  Strg+A', selectAll, !hasTracks],
              ['Suchen  ·  Strg+F', () => refs.search.focus()],
            ];
          default:
            return [];
        }
      }

      function openMenu(name) {
        const m = refs.menu;
        m.replaceChildren();
        for (const [label, action, disabled] of menuItems(name)) {
          if (label === 'heading' || label === 'note') {
            const d = document.createElement('div');
            d.className = label === 'heading' ? 'pg-menu-heading' : 'pg-menu-note';
            d.textContent = action;
            m.append(d);
            continue;
          }
          const b = document.createElement('button');
          b.type = 'button';
          b.className = 'pg-menu-item';
          b.setAttribute('role', 'menuitem');
          b.textContent = label;
          b.disabled = Boolean(disabled);
          b.addEventListener('click', () => {
            closeMenu();
            action();
          });
          m.append(b);
        }
        m.hidden = false;
        openMenuName = name;
        win.body
          .querySelectorAll('[data-menu]')
          .forEach((b) => b.setAttribute('aria-expanded', String(b.dataset.menu === name)));
      }

      function closeMenu() {
        refs.menu.hidden = true;
        openMenuName = null;
        win.body.querySelectorAll('[data-menu]').forEach((b) => b.setAttribute('aria-expanded', 'false'));
      }

      win.body.addEventListener('click', (e) => {
        const menuBtn = e.target.closest('[data-menu]');
        if (menuBtn) {
          if (openMenuName === menuBtn.dataset.menu) closeMenu();
          else openMenu(menuBtn.dataset.menu);
          return;
        }
        const btn = e.target.closest('[data-cmd]');
        if (btn) events.emit('cmd:' + btn.dataset.cmd);
      });
      document.addEventListener('pointerdown', (e) => {
        if (openMenuName && !e.target.closest('.pg-pl-menu, [data-menu]')) closeMenu();
      });
      document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape' && openMenuName) closeMenu();
      });

      // --- Dateien aus dem Dateimanager -----------------------------------------
      // Tauri meldet die Position in Geräte-Pixeln des Programmfensters.
      function toCss(position) {
        const dpr = window.devicePixelRatio || 1;
        return { x: (position?.x || 0) / dpr, y: (position?.y || 0) / dpr };
      }

      if (platform && platform.available) {
        platform.listen('tauri://drag-over', ({ position }) => {
          const p = toCss(position);
          if (windows.isVisible('playlist')) showDropMarker(p.x, p.y);
        });
        platform.listen('tauri://drag-leave', clearDropMarker);
        platform.listen('tauri://drag-drop', ({ paths: dropped, position }) => {
          if (!dropped || !dropped.length) return;
          // Klassische Skins (.wsz) werden eingefügt statt in die Playlist gelegt.
          const skins = dropped.filter((p) => /\.wsz$/i.test(p));
          if (skins.length) events.emit('cmd:skin-import', skins);
          const paths = dropped.filter((p) => !/\.wsz$/i.test(p));
          if (!paths.length) {
            clearDropMarker();
            return;
          }
          const p = toCss(position);
          const target = windows.isVisible('playlist') ? showDropMarker(p.x, p.y) : null;
          clearDropMarker();
          const wasEmpty = tracks.length === 0;
          if (target) {
            // In die Playlist gezogen: genau dort einfügen.
            const at = target.where === 'end' ? null : Number(target.el.dataset.index);
            events.emit('cmd:playlist-add', { paths, at, play: wasEmpty });
          } else {
            // Auf ein anderes Pegel-Fenster: ans Ende und gleich abspielen.
            events.emit('cmd:playlist-add', { paths, play: true });
          }
        });
      }

      // --- Zufall & Wiederholen ----------------------------------------------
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

      // --- Meldungen -----------------------------------------------------------
      events.on('engine:modes', ({ shuffle, repeat }) => {
        setShuffle(shuffle);
        setRepeat(repeat);
      });
      events.on('source:loading', ({ name }) => {
        closeMenu();
        renderMessage(`Lese „${name}“ …`);
      });
      events.on('playlist:loaded', ({ tracks: list, name }) => {
        currentIndex = -1;
        unplayable.clear();
        if (list.length) renderTracks(list);
        else renderMessage(`In „${name}“ wurde keine Musik gefunden (MP3, FLAC, OGG, M4A).`);
      });
      events.on('playlist:changed', ({ tracks: list, firstAdded, added }) => {
        renderTracks(list, { keepSelection: !added });
        // Neu Hinzugefügtes auswählen und zeigen.
        if (added && firstAdded != null) {
          selected = new Set(Array.from({ length: added }, (_, k) => firstAdded + k));
          anchor = cursor = firstAdded;
          renderSelection();
          const item = itemAt(firstAdded);
          if (item) item.scrollIntoView({ block: 'nearest' });
        }
      });
      events.on('source:error', ({ message }) => {
        if (!tracks.length) renderMessage(message);
      });
      events.on('engine:track', ({ index }) => {
        currentIndex = index;
        updateCurrent();
      });
      events.on('engine:state', ({ index }) => {
        const next = index ?? -1;
        if (next !== currentIndex) {
          currentIndex = next;
          updateCurrent(false);
        }
      });
      events.on('engine:track-failed', ({ index }) => {
        const t = tracks[index];
        if (!t) return;
        unplayable.add(t.id);
        const el = itemAt(index);
        if (el) el.classList.add('is-unplayable');
      });
      events.on('window:changed', ({ id, visible, minimized }) => {
        if (id === 'playlist' && (!visible || minimized)) closeMenu();
      });

      // --- Startzustand ----------------------------------------------------------
      renderTracks([]);

      return {
        renderTracks,
        select,
        selectAll,
        setShuffle,
        setRepeat,
        /** Erste ausgewählte Position oder -1. */
        getSelectedIndex: () => (selected.size ? Math.min(...selected) : -1),
        getSelectedIds: selectedIds,
      };
    },
  });
})(window.Pegel);
