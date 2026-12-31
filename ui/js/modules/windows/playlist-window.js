/*
 * Module: playlist window.
 *
 * Controls:
 *   Click               select (Ctrl = add/remove, Shift = range)
 *   Double-click/Enter  play
 *   Drag                move selected tracks
 *   Del                 remove selected tracks
 *   Ctrl+A / Ctrl+F     select all / search
 *   Drag files/folders in from the file manager = insert at that position
 *
 * At the bottom: "+ Add", "− Remove", "List" (save, sort …), shuffle, repeat and a
 * summary.
 *
 * The Rust core manages the list itself (module core.playlist); this window only shows
 * it and sends commands (cmd:playlist-…).
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t } = Pegel;

  const DRAG_THRESHOLD = 5; // Pixels from which a click becomes a drag
  const AUTOSCROLL_EDGE = 28;

  Pegel.modules.register({
    id: 'window.playlist',
    type: 'window',
    name: 'Playlist window',

    start(ctx) {
      const { ui, events, windows, platform } = ctx;

      const win = windows.create({
        id: 'playlist',
        title: t('Playlist'),
        className: 'pg-playlist',
        resizable: true,
        defaultHeight: 280,
        minWidth: 300,
        minHeight: 160,
      });

      win.body.innerHTML = `
        <div class="pg-pl-search">
          <input type="search" data-ref="search" placeholder="${t('Suchen … (Strg+F)')}" aria-label="${t('Playlist durchsuchen')}" spellcheck="false">
        </div>
        <ol class="pg-tracklist" data-ref="list" role="listbox" aria-multiselectable="true" tabindex="0" aria-label="${t('Titelliste')}"></ol>
        <div class="pg-playlist-footer">
          <button class="pg-btn pg-btn-text" type="button" data-menu="add" aria-haspopup="menu" aria-expanded="false" title="${t('Musik hinzufügen')}">${t('+ Hinzufügen')}</button>
          <button class="pg-btn pg-btn-text" type="button" data-menu="remove" aria-haspopup="menu" aria-expanded="false" title="${t('Titel entfernen')}">${t('− Entfernen')}</button>
          <button class="pg-btn pg-btn-text" type="button" data-menu="list" aria-haspopup="menu" aria-expanded="false" title="${t('Speichern, öffnen, sortieren')}">${t('Liste')} ▾</button>
          <button class="pg-btn" type="button" data-cmd="toggle-shuffle" data-ref="shuffle" aria-pressed="false" aria-label="${t('Zufall')}">${ui.icon('shuffle')}</button>
          <button class="pg-btn" type="button" data-cmd="toggle-repeat" data-ref="repeat" aria-pressed="false" aria-label="${t('Wiederholen')}">${ui.icon('repeat')}</button>
          <span class="pg-playlist-summary" data-ref="summary"></span>
        </div>
      `;

      const refs = ui.refs(win.root);
      let tracks = [];
      let selected = new Set(); // positions in the list
      let anchor = -1; // starting point for Shift selection
      let cursor = -1; // track visited last (arrow keys)
      let currentIndex = -1;
      let filterWords = [];
      const unplayable = new Set(); // ids that could not be played
      let dropMarker = null; // { el, where: 'before' | 'end' }

      // --- Display ---------------------------------------------------------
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
        name.title = [displayName(track), track.album ? t('Album: {name}', { name: track.album }) : '', track.fileName].filter(Boolean).join('\n');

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
          empty.textContent = t('Noch keine Musik. Über „+ Hinzufügen“ – oder Dateien und Ordner einfach hierher ziehen.');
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
        const total = tracks.reduce((sum, x) => sum + (Number.isFinite(x.duration) ? x.duration : 0), 0);
        let text = t('{n} Titel', { n: tracks.length });
        if (filterWords.length) text = t('{count} von {total}', { count: visibleItems().length, total: tracks.length });
        else if (selected.size > 1) text = t('{count} gewählt', { count: `${selected.size}/${tracks.length}` });
        else if (total > 0) text += ` · ${ui.formatTime(total)}`;
        refs.summary.textContent = text;
        refs.summary.title = total > 0 ? t('{n} Titel, Gesamtlänge {time}', { n: tracks.length, time: ui.formatTime(total) }) : '';
      }

      // --- Search ----------------------------------------------------------
      function applyFilter() {
        filterWords = refs.search.value.toLowerCase().split(/\s+/).filter(Boolean);
        items().forEach((el) => {
          const item = tracks[Number(el.dataset.index)];
          const hay = `${item.title} ${item.artist || ''} ${item.album || ''} ${item.fileName}`.toLowerCase();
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
          // Jump to the matches (Enter plays the first one right away).
          const first = visibleItems()[0];
          if (first) {
            select(Number(first.dataset.index));
            refs.list.focus();
            if (e.key === 'Enter') events.emit('cmd:play-index', Number(first.dataset.index));
          }
          e.preventDefault();
        }
      });

      // --- Selection -------------------------------------------------------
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

      // --- Mouse: click, double-click, drag ---------------------------------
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
            /* e.g. with simulated input – dragging works anyway. */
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
        // If the target is inside the selection: before the next track that is not selected.
        while (beforeIndex >= 0 && selected.has(beforeIndex)) beforeIndex += 1;
        if (beforeIndex >= tracks.length) beforeIndex = -1;
        const before = beforeIndex >= 0 ? tracks[beforeIndex].id : null;
        events.emit('cmd:playlist-move', { ids: selectedIds(), before });
      }
      refs.list.addEventListener('pointerup', (e) => endDrag(e, false));
      refs.list.addEventListener('pointercancel', (e) => endDrag(e, true));

      /** Show the insertion mark at (x, y) and return it. */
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

      // --- Keyboard ----------------------------------------------------------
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
          else pos = Math.max(0, vis.indexOf(currentIndex)); // Start: at the current track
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
          e.stopPropagation(); // do not pass on as a volume/seek key
        }
      });

      // Also without focus in the list: Del removes the selection, Ctrl+F searches.
      document.addEventListener('keydown', (e) => {
        if (!windows.isVisible('playlist')) return;
        // Is another window being used (e.g. the library)? Then do not.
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

      // --- Menus (dropdown menus, kernel/menu.js) ------------------------------------
      function menuItems(name) {
        const hasSel = selected.size > 0;
        const hasTracks = tracks.length > 0;
        const failedIds = tracks.filter((x) => unplayable.has(x.id)).map((x) => x.id);
        const run = (fn) => () => fn();
        const sortItems = [
          { label: t('Nach Interpret'), disabled: !hasTracks, onSelect: () => events.emit('cmd:playlist-sort', 'artist') },
          { label: t('Nach Titel'), disabled: !hasTracks, onSelect: () => events.emit('cmd:playlist-sort', 'title') },
          { label: t('Nach Album'), disabled: !hasTracks, onSelect: () => events.emit('cmd:playlist-sort', 'album') },
          { label: t('Nach Ordner und Dateiname'), disabled: !hasTracks, onSelect: () => events.emit('cmd:playlist-sort', 'path') },
          { separator: true },
          { label: t('Reihenfolge umkehren'), disabled: !hasTracks, onSelect: () => events.emit('cmd:playlist-reverse') },
        ];
        const selectItems = [
          { label: `${t('Alles auswählen')}  ·  ${t('Strg+A')}`, disabled: !hasTracks, onSelect: run(selectAll) },
          { label: `${t('Suchen')}  ·  ${t('Strg+F')}`, onSelect: () => refs.search.focus() },
        ];
        switch (name) {
          case 'add':
            return [
              { label: t('Dateien hinzufügen …'), onSelect: () => events.emit('cmd:add-files') },
              { label: t('Ordner hinzufügen …'), onSelect: () => events.emit('cmd:add-folder') },
              { separator: true },
              {
                label: t('Liste ersetzen'),
                submenu: [
                  { label: t('Ordner öffnen …'), onSelect: () => events.emit('cmd:open-folder') },
                  { label: t('Playlist-Datei öffnen …'), onSelect: () => events.emit('cmd:playlist-open-file') },
                ],
              },
              { note: t('Tipp: Dateien und Ordner lassen sich auch aus dem Dateimanager hierher ziehen.') },
            ];
          case 'remove':
            return [
              { label: `${t('Auswahl entfernen')}${hasSel ? ` (${selected.size})` : ''}  ·  ${t('Entf')}`, disabled: !hasSel, onSelect: run(removeSelected) },
              {
                label: t('Alle außer Auswahl entfernen'),
                disabled: !hasSel,
                onSelect: () => {
                  const keep = new Set(selectedIds());
                  events.emit('cmd:playlist-remove', tracks.filter((x) => !keep.has(x.id)).map((x) => x.id));
                },
              },
              {
                label: `${t('Nicht abspielbare entfernen')}${failedIds.length ? ` (${failedIds.length})` : ''}`,
                disabled: !failedIds.length,
                onSelect: () => events.emit('cmd:playlist-remove', failedIds),
              },
              { separator: true },
              { label: t('Liste leeren'), disabled: !hasTracks, onSelect: () => events.emit('cmd:playlist-clear') },
            ];
          case 'list':
            return [
              { label: t('Als Playlist-Datei speichern …'), disabled: !hasTracks, onSelect: () => events.emit('cmd:playlist-save-file') },
              { label: t('Playlist-Datei öffnen …'), onSelect: () => events.emit('cmd:playlist-open-file') },
              { separator: true },
              { label: t('Sortieren'), submenu: sortItems },
              { label: t('Auswahl'), submenu: selectItems },
            ];
          case 'sort': // classic skin: button "MISC"
            return sortItems;
          case 'select': // classic skin: button "SEL"
            return selectItems;
          default:
            return [];
        }
      }

      function closeMenu() {
        if (Pegel.menu.owner() && Pegel.menu.owner().startsWith('playlist-')) Pegel.menu.close();
      }

      win.body.addEventListener('click', (e) => {
        const menuBtn = e.target.closest('[data-menu]');
        if (menuBtn) {
          const name = menuBtn.dataset.menu;
          Pegel.menu.toggle(menuBtn, () => menuItems(name), `playlist-${name}`);
          return;
        }
        const btn = e.target.closest('[data-cmd]');
        if (btn) events.emit('cmd:' + btn.dataset.cmd);
      });

      // --- Files from the file manager ------------------------------------------
      // Tauri reports the position in device pixels of the program window.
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
          // Classic skins (.wsz) are added as skins instead of being put into the playlist.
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
            // Dragged into the playlist: insert exactly there.
            const at = target.where === 'end' ? null : Number(target.el.dataset.index);
            events.emit('cmd:playlist-add', { paths, at, play: wasEmpty });
          } else {
            // Onto another Pegel window: to the end and play immediately.
            events.emit('cmd:playlist-add', { paths, play: true });
          }
        });
      }

      // --- Shuffle & repeat --------------------------------------------------
      function setShuffle(on) {
        refs.shuffle.setAttribute('aria-pressed', String(Boolean(on)));
        refs.shuffle.title = `${on ? t('Zufall: an') : t('Zufall: aus')} (S)`;
      }

      /** mode: 'off' | 'all' | 'one' (true/false work as well). */
      function setRepeat(mode) {
        if (mode === true) mode = 'all';
        if (!mode) mode = 'off';
        const titles = { off: t('Wiederholen: aus'), all: t('Wiederholen: ganze Playlist'), one: t('Wiederholen: dieser Titel') };
        refs.repeat.setAttribute('aria-pressed', String(mode !== 'off'));
        refs.repeat.dataset.repeat = mode;
        refs.repeat.title = `${titles[mode] || titles.off} (R)`;
        refs.repeat.setAttribute('aria-label', titles[mode] || titles.off);
      }

      // --- Messages ------------------------------------------------------------
      events.on('engine:modes', ({ shuffle, repeat }) => {
        setShuffle(shuffle);
        setRepeat(repeat);
      });
      events.on('source:loading', ({ name }) => {
        closeMenu();
        renderMessage(t('Lese „{name}“ …', { name }));
      });
      events.on('playlist:loaded', ({ tracks: list, name }) => {
        currentIndex = -1;
        unplayable.clear();
        if (list.length) renderTracks(list);
        else renderMessage(t('In „{name}“ wurde keine Musik gefunden (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA).', { name }));
      });
      events.on('playlist:changed', ({ tracks: list, firstAdded, added }) => {
        renderTracks(list, { keepSelection: !added });
        // Select and show newly added tracks.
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
        const track = tracks[index];
        if (!track) return;
        unplayable.add(track.id);
        const el = itemAt(index);
        if (el) el.classList.add('is-unplayable');
      });
      events.on('window:changed', ({ id, visible, minimized }) => {
        if (id === 'playlist' && (!visible || minimized)) closeMenu();
      });

      // --- Initial state ---------------------------------------------------------
      renderTracks([]);

      return {
        renderTracks,
        select,
        selectAll,
        setShuffle,
        setRepeat,
        /** First selected position or -1. */
        getSelectedIndex: () => (selected.size ? Math.min(...selected) : -1),
        getSelectedIds: selectedIds,
      };
    },
  });
})(window.Pegel);
