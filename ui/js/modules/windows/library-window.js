/*
 * Modul: Bibliothek-Fenster.
 *
 * Links die Bereiche (Alle Titel, Interpreten, Alben, Genres, Zuletzt
 * gespielt), darunter dieselben Bereiche für Jellyfin (gestreamt; dazu
 * "Heruntergeladen" und "Verbindung") und die Quellen (Musikordner;
 * Navidrome folgt). Rechts Suche und Tabelle.
 *
 * Bedienung:
 *   Klick auf Spaltenkopf   sortieren (noch einmal = andersherum)
 *   Klick / Strg / Shift    auswählen
 *   Doppelklick / Enter     Titel: ans Ende der Playlist hängen und gleich spielen
 *                           Interpret, Album, Genre: dessen Titel zeigen
 *   Rücktaste / Esc         zurück
 *   "▶ Abspielen"           Auswahl (oder alles Angezeigte) ersetzt die Playlist
 *   "+ Anhängen"            Auswahl (oder alles Angezeigte) ans Ende der Playlist
 *   "⤓ Herunterladen"       Jellyfin: Auswahl (bzw. geöffnetes Album) offline verfügbar machen
 *
 * Die Tabelle zeichnet nur die sichtbaren Zeilen – so bleibt sie auch bei
 * zehntausenden Titeln flüssig. Die Daten kommen vom Modul core.library.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t: tr } = Pegel; // hier heißt "t" überall: ein Titel

  const ROW = 18; // Zeilenhöhe in Pixeln (muss zu .pg-lib-row passen)
  const OVERSCAN = 6; // zusätzliche Zeilen ober-/unterhalb
  const NOTICE_MS = 6000;

  const collator = new Intl.Collator(Pegel.i18n.language, { numeric: true, sensitivity: 'base' });

  /** Vergleich, bei dem leere Werte immer hinten landen. */
  function cmpText(a, b) {
    if (!a) return b ? 1 : 0;
    if (!b) return -1;
    return collator.compare(a, b);
  }
  function cmpNum(a, b) {
    const ha = Number.isFinite(a);
    const hb = Number.isFinite(b);
    if (!ha) return hb ? 1 : 0;
    if (!hb) return -1;
    return a - b;
  }
  function chain(...cmps) {
    return (a, b) => {
      for (const c of cmps) {
        const r = c(a, b);
        if (r) return r;
      }
      return 0;
    };
  }

  // Bausteine für die Sortierung von Titeln
  const by = {
    artist: (a, b) => cmpText(a.artist, b.artist),
    album: (a, b) => cmpText(a.album, b.album),
    title: (a, b) => cmpText(a.title, b.title),
    disc: (a, b) => (a.discNumber || 1) - (b.discNumber || 1), // ohne Angabe = CD 1
    track: (a, b) => cmpNum(a.trackNumber, b.trackNumber),
    year: (a, b) => cmpNum(a.year, b.year),
    duration: (a, b) => cmpNum(a.duration, b.duration),
    file: (a, b) => cmpText(a.fileName, b.fileName),
  };
  const albumOrder = chain(by.disc, by.track, by.file, by.title);
  const TRACK_SORTS = {
    artist: chain(by.artist, by.album, albumOrder),
    title: chain(by.title, by.artist),
    album: chain(by.album, albumOrder),
    track: chain(by.track, by.artist, by.album),
    year: chain(by.year, by.artist, by.album, albumOrder),
    duration: by.duration,
  };

  // „Année“ braucht mehr Platz als „Jahr“ oder „Year“.
  const yearWidth = tr('Jahr').length > 4 ? '4.6em' : '4em';

  const TRACK_COLUMNS = [
    { key: 'artist', label: tr('Interpret'), width: 'minmax(0, 1.1fr)' },
    { key: 'title', label: tr('Titel'), width: 'minmax(0, 1.6fr)' },
    { key: 'album', label: tr('Album'), width: 'minmax(0, 1.2fr)' },
    { key: 'track', label: tr('Nr.'), width: '3em', num: true },
    { key: 'year', label: tr('Jahr'), width: yearWidth, num: true },
    { key: 'duration', label: tr('Länge'), width: '4.6em', num: true },
  ];
  /** Jellyfin: vorne ein Häkchen für heruntergeladene Titel. */
  const OFFLINE_COLUMN = { key: 'offline', label: '⤓', width: '1.6em', name: tr('Heruntergeladen') };

  /** Gruppen-Ansichten: Interpreten, Alben, Genres. */
  const GROUPS = {
    artists: {
      title: tr('Interpreten'),
      unknown: tr('(Unbekannter Interpret)'),
      keyOf: (t) => t.artist,
      // Titel eines Interpreten: nach Jahr und Album
      order: chain(by.year, by.album, albumOrder),
      columns: [
        { key: 'name', label: tr('Interpret'), width: 'minmax(0, 1fr)' },
        { key: 'albums', label: tr('Alben'), width: '4.6em', num: true },
        { key: 'count', label: tr('Titel|Anzahl'), width: '4.4em', num: true },
        { key: 'duration', label: tr('Länge'), width: '4.6em', num: true },
      ],
    },
    albums: {
      title: tr('Alben'),
      unknown: tr('(Ohne Album)'),
      keyOf: (t) => t.album,
      order: albumOrder,
      columns: [
        { key: 'name', label: tr('Album'), width: 'minmax(0, 1.4fr)' },
        { key: 'artist', label: tr('Interpret'), width: 'minmax(0, 1fr)' },
        { key: 'year', label: tr('Jahr'), width: yearWidth, num: true },
        { key: 'count', label: tr('Titel|Anzahl'), width: '4.4em', num: true },
      ],
    },
    genres: {
      title: tr('Genres'),
      unknown: tr('(Ohne Genre)'),
      keyOf: (t) => t.genre,
      order: TRACK_SORTS.artist,
      columns: [
        { key: 'name', label: tr('Genre'), width: 'minmax(0, 1fr)' },
        { key: 'artists', label: tr('Interpreten'), width: '5.8em', num: true },
        { key: 'count', label: tr('Titel|Anzahl'), width: '4.4em', num: true },
      ],
    },
  };
  const GROUP_SORTS = {
    name: (a, b) => (a.unknown - b.unknown) || cmpText(a.name, b.name),
    artist: (a, b) => cmpText(a.artist, b.artist) || cmpText(a.name, b.name),
    albums: (a, b) => a.albums - b.albums,
    artists: (a, b) => a.artists - b.artists,
    count: (a, b) => a.count - b.count,
    duration: (a, b) => a.duration - b.duration,
    year: (a, b) => cmpNum(a.year, b.year) || cmpText(a.name, b.name),
  };

  const VIEWS = [
    { id: 'all', label: tr('Alle Titel') },
    { id: 'artists', label: tr('Interpreten') },
    { id: 'albums', label: tr('Alben') },
    { id: 'genres', label: tr('Genres') },
    { id: 'recent', label: tr('Zuletzt gespielt') },
  ];
  const JF_VIEWS = [
    { id: 'jf:all', label: tr('Alle Titel') },
    { id: 'jf:artists', label: tr('Interpreten') },
    { id: 'jf:albums', label: tr('Alben') },
    { id: 'jf:genres', label: tr('Genres') },
    { id: 'jf:offline', label: tr('Heruntergeladen') },
    { id: 'jf:settings', label: tr('Verbindung') },
  ];
  const PANELS = ['folders', 'jf:settings'];
  const DEFAULT_SORTS = {
    all: { key: 'artist', dir: 1 },
    offline: { key: 'artist', dir: 1 },
    recent: { key: null, dir: 1 },
    drill: { key: null, dir: 1 },
    artists: { key: 'name', dir: 1 },
    albums: { key: 'name', dir: 1 },
    genres: { key: 'name', dir: 1 },
  };

  Pegel.modules.register({
    id: 'window.library',
    type: 'window',
    name: 'Bibliothek-Fenster',

    start(ctx) {
      const { ui, events, windows, settings, platform } = ctx;

      const win = windows.create({
        id: 'library',
        title: tr('Bibliothek'),
        className: 'pg-library',
        placement: 'side',
        resizable: true,
        defaultWidth: 560,
        defaultHeight: 420,
        minWidth: 380,
        minHeight: 200,
      });

      win.body.innerHTML = `
        <div class="pg-lib">
          <nav class="pg-lib-nav" aria-label="${tr('Bereiche der Bibliothek')}">
            <div class="pg-lib-group">${tr('Meine Musik')}</div>
            <ul>
              ${VIEWS.map((v) => `<li><button type="button" data-view="${v.id}">${v.label}</button></li>`).join('')}
            </ul>
            <div class="pg-lib-group">Jellyfin</div>
            <ul>
              ${JF_VIEWS.map((v) => `<li><button type="button" data-view="${v.id}">${v.label}</button></li>`).join('')}
            </ul>
            <div class="pg-lib-group">${tr('Quellen')}</div>
            <ul>
              <li><button type="button" data-view="folders">${tr('Musikordner')}</button></li>
              <li class="is-soon" title="${tr('Folgt in einer späteren Version')}">Navidrome <small>${tr('(bald)')}</small></li>
            </ul>
            <div class="pg-lib-cover" data-ref="cover" role="img" hidden></div>
          </nav>
          <div class="pg-lib-main">
            <div class="pg-lib-bar">
              <button class="pg-btn pg-btn-text" type="button" data-ref="back" hidden title="${tr('Zurück (Rücktaste)')}">${tr('← Zurück')}</button>
              <span class="pg-lib-crumb" data-ref="crumb"></span>
              <input class="pg-lib-search" type="search" data-ref="search" placeholder="${tr('Suchen … (Strg+F)')}" aria-label="${tr('Bibliothek durchsuchen')}" spellcheck="false">
            </div>
            <div class="pg-lib-table" data-ref="table">
              <div class="pg-lib-head" data-ref="head" role="row"></div>
              <div class="pg-lib-rows" data-ref="rows" tabindex="0" role="listbox" aria-multiselectable="true" aria-label="${tr('Titel der Bibliothek')}">
                <div class="pg-lib-spacer" data-ref="spacer"></div>
              </div>
              <div class="pg-lib-empty" data-ref="empty" hidden></div>
            </div>
            <div class="pg-lib-folders" data-ref="folders" hidden></div>
            <div class="pg-playlist-footer pg-lib-footer">
              <button class="pg-btn pg-btn-text" type="button" data-ref="play">${tr('▶ Abspielen')}</button>
              <button class="pg-btn pg-btn-text" type="button" data-ref="append">${tr('+ Anhängen')}</button>
              <button class="pg-btn pg-btn-text" type="button" data-ref="download" hidden>${tr('⤓ Herunterladen')}</button>
              <button class="pg-btn pg-btn-text" type="button" data-ref="undownload" hidden>${tr('✕ Download löschen')}</button>
              <span class="pg-playlist-summary" data-ref="status"></span>
            </div>
          </div>
        </div>
      `;

      const refs = ui.refs(win.root);

      // --- Zustand -----------------------------------------------------------
      const saved = settings.get('library', {}) || {};
      let lib = { version: 0, folders: [], tracks: [], recent: [], scanning: false };
      let loadedOnce = false;
      let jf = { connected: false, version: 0, tracks: [], downloaded: [], loading: false, downloading: false, downloadDir: '' };
      let jfDown = new Set(); // heruntergeladene Jellyfin-Titel (ids)
      let jfLoadedOnce = false;
      let jfProgress = null; // { done, total } während die Titelliste lädt
      let jfDownload = null; // { done, total, title } während Downloads laufen
      let jfBusy = false; // Anmeldung läuft
      let jfError = null; // Fehler bei der Anmeldung
      const allViews = [...VIEWS, ...JF_VIEWS];
      let view = allViews.some((v) => v.id === saved.view) || PANELS.includes(saved.view) ? saved.view : 'all';
      let drill = null; // { group, label, ids } – Titel eines Interpreten/Albums/Genres
      const sorts = { ...DEFAULT_SORTS, ...(saved.sorts || {}), drill: { ...DEFAULT_SORTS.drill } };
      let groupCache = { version: -1 }; // gebaute Gruppen je Bibliotheks-Version
      let rows = []; // angezeigte Zeilen (Titel oder Gruppen)
      let mode = 'tracks'; // 'tracks' | 'groups'
      let selected = new Set(); // Positionen in rows
      let anchor = -1;
      let cursor = -1;
      let progress = null; // { done, total } während des Einlesens
      let offline = new Set();
      let notice = null;
      let noticeTimer = 0;
      const searchByView = {}; // Suchtext je Ansicht

      /** Jellyfin-Bereich? */
      const isJf = () => view.startsWith('jf:');
      /** Art der Ansicht ohne Quelle ("jf:albums" → "albums"). */
      const base = () => (isJf() ? view.slice(3) : view);
      /** Daten der gezeigten Quelle. */
      const data = () => (isJf() ? jf : lib);
      /** Einstellungs-Seite statt Tabelle? */
      const isPanel = () => PANELS.includes(view);

      function persist() {
        const { drill: _d, ...keep } = sorts;
        settings.set('library', { view, sorts: keep });
      }

      // --- Gruppen -----------------------------------------------------------
      function groupsFor(type) {
        const src = data();
        const stamp = `${isJf() ? 'jf' : 'lib'}:${src.version}`;
        if (groupCache.version !== stamp) groupCache = { version: stamp };
        if (groupCache[type]) return groupCache[type];
        const def = GROUPS[type];
        const map = new Map();
        for (const t of src.tracks) {
          const raw = def.keyOf(t) || '';
          const key = raw.toLowerCase();
          let g = map.get(key);
          if (!g) {
            g = { type, key, name: raw || def.unknown, unknown: raw ? 0 : 1, ids: [], artistSet: new Set(), albumSet: new Set(), duration: 0, year: null };
            map.set(key, g);
          }
          g.ids.push(t.id);
          if (t.artist) g.artistSet.add(t.artist.toLowerCase());
          if (t.album) g.albumSet.add(t.album.toLowerCase());
          if (Number.isFinite(t.duration)) g.duration += t.duration;
          if (Number.isFinite(t.year)) g.year = Math.max(g.year || 0, t.year);
        }
        const list = [...map.values()].map((g) => {
          let artist = '';
          if (g.artistSet.size === 1) artist = src.tracks[g.ids[0]].artist || '';
          else if (g.artistSet.size > 1) artist = tr('Verschiedene Interpreten');
          return { ...g, count: g.ids.length, artists: g.artistSet.size, albums: g.albumSet.size, artist };
        });
        groupCache[type] = list;
        return list;
      }

      // --- Zeilen zusammenstellen -------------------------------------------
      function sortKey() {
        return drill ? 'drill' : base();
      }

      function words() {
        return refs.search.value.toLowerCase().split(/\s+/).filter(Boolean);
      }

      function matchesTrack(t, w) {
        if (!w.length) return true;
        const hay = `${t.title} ${t.artist || ''} ${t.album || ''} ${t.genre || ''} ${t.year || ''} ${t.fileName}`.toLowerCase();
        return w.every((x) => hay.includes(x));
      }

      function buildRows() {
        const w = words();
        const sort = sorts[sortKey()] || {};
        const src = data();
        const b = base();
        if (drill || b === 'all' || b === 'recent' || b === 'offline') {
          mode = 'tracks';
          let list;
          if (drill) {
            list = drill.ids.map((id) => src.tracks[id]).filter(Boolean);
            if (!sort.key) list.sort(GROUPS[drill.group.type].order);
          } else if (b === 'recent') {
            list = lib.recent.map((id) => lib.tracks[id]).filter(Boolean);
          } else if (b === 'offline') {
            list = jf.tracks.filter((t) => jfDown.has(t.id));
          } else {
            list = src.tracks.slice();
          }
          list = list.filter((t) => matchesTrack(t, w));
          const c = sort.key === 'offline'
            ? (x, y) => (jfDown.has(y.id) - jfDown.has(x.id)) || TRACK_SORTS.artist(x, y)
            : TRACK_SORTS[sort.key];
          if (c) list.sort((x, y) => sort.dir * c(x, y));
          rows = list;
        } else if (GROUPS[b]) {
          mode = 'groups';
          let list = groupsFor(b).filter((g) => !w.length || w.every((x) => `${g.name} ${g.artist}`.toLowerCase().includes(x)));
          const c = GROUP_SORTS[sort.key] || GROUP_SORTS.name;
          list = list.slice().sort((a, b) => sort.dir * c(a, b) || GROUP_SORTS.name(a, b));
          rows = list;
        } else {
          rows = [];
        }
      }

      function columns() {
        if (mode === 'groups') return GROUPS[base()].columns;
        return isJf() ? [OFFLINE_COLUMN, ...TRACK_COLUMNS] : TRACK_COLUMNS;
      }

      // --- Zeichnen ----------------------------------------------------------
      function renderNav() {
        win.body.querySelectorAll('.pg-lib-nav [data-view]').forEach((b) => {
          const on = b.dataset.view === view;
          b.closest('li').classList.toggle('is-active', on);
          b.setAttribute('aria-current', on ? 'page' : 'false');
        });
      }

      function renderHead() {
        const cols = columns();
        const sort = sorts[sortKey()] || {};
        refs.table.style.setProperty('--pg-lib-cols', cols.map((c) => c.width).join(' '));
        refs.head.replaceChildren(
          ...cols.map((c) => {
            const b = document.createElement('button');
            b.type = 'button';
            b.className = 'pg-lib-col' + (c.num ? ' is-num' : '');
            b.dataset.sort = c.key;
            b.setAttribute('role', 'columnheader');
            const arrow = sort.key === c.key ? (sort.dir > 0 ? ' ▲' : ' ▼') : '';
            b.textContent = c.label + arrow;
            b.title = tr('Nach „{name}“ sortieren', { name: c.name || c.label });
            if (arrow) b.setAttribute('aria-sort', sort.dir > 0 ? 'ascending' : 'descending');
            return b;
          }),
        );
      }

      function cellsFor(item) {
        if (mode === 'groups') {
          return columns().map((c) => {
            switch (c.key) {
              case 'name': return item.name;
              case 'artist': return item.artist;
              case 'year': return item.year || '';
              case 'duration': return item.duration ? ui.formatTime(item.duration) : '';
              default: return String(item[c.key] ?? '');
            }
          });
        }
        const t = item;
        const cells = [
          t.artist || '',
          t.title,
          t.album || '',
          t.trackNumber ? (t.discNumber > 1 ? `${t.discNumber}.${t.trackNumber}` : String(t.trackNumber)) : '',
          t.year || '',
          Number.isFinite(t.duration) ? ui.formatTime(t.duration) : '',
        ];
        if (isJf()) cells.unshift(jfDown.has(t.id) ? '✓' : '');
        return cells;
      }

      function tooltipFor(item) {
        if (mode === 'groups') {
          return `${item.name}\n${tr('{n} Titel', { n: item.count })}${item.duration ? ` · ${ui.formatTime(item.duration)}` : ''}\n${tr('Doppelklick: Titel zeigen')}`;
        }
        const t = item;
        return [
          t.artist ? `${t.artist} – ${t.title}` : t.title,
          t.album ? tr('Album: {name}', { name: `${t.album}${t.year ? ` (${t.year})` : ''}` }) : '',
          t.genre ? tr('Genre: {name}', { name: t.genre }) : '',
          [t.format, t.bitrateKbps ? `${t.bitrateKbps} kbit/s` : '', t.sampleRate ? `${(t.sampleRate / 1000).toLocaleString(Pegel.i18n.language)} kHz` : ''].filter(Boolean).join(' · '),
          isJf() ? (jfDown.has(t.id) ? tr('Heruntergeladen – spielt auch ohne Verbindung') : tr('Wird vom Jellyfin-Server gestreamt')) : t.fileName,
        ].filter(Boolean).join('\n');
      }

      let drawQueued = false;
      function queueDraw() {
        if (drawQueued) return;
        drawQueued = true;
        requestAnimationFrame(() => {
          drawQueued = false;
          drawRows();
        });
      }

      // Gezeichnete Zeilen (Position → Element). Vorhandene Zeilen bleiben
      // stehen und bekommen nur neue Markierungen – sonst trifft der zweite
      // Klick eines Doppelklicks eine neue Zeile und zählt nicht als Doppelklick.
      let drawn = new Map();
      let drawnRows = null;

      function makeRow(i, cols) {
        const row = document.createElement('div');
        row.className = 'pg-lib-row';
        row.dataset.pos = i;
        row.style.top = `${i * ROW}px`;
        row.setAttribute('role', 'option');
        row.title = tooltipFor(rows[i]);
        cellsFor(rows[i]).forEach((text, k) => {
          const span = document.createElement('span');
          span.className = 'pg-lib-cell' + (cols[k] && cols[k].num ? ' is-num' : '');
          span.textContent = text;
          row.append(span);
        });
        return row;
      }

      function drawRows() {
        const box = refs.rows;
        if (drawnRows !== rows) {
          // Andere Liste (Ansicht, Sortierung, Suche …): alles neu.
          drawn.forEach((el) => el.remove());
          drawn = new Map();
          drawnRows = rows;
        }
        refs.spacer.style.height = `${rows.length * ROW}px`;
        const first = Math.max(0, Math.floor(box.scrollTop / ROW) - OVERSCAN);
        const last = Math.min(rows.length, Math.ceil((box.scrollTop + box.clientHeight) / ROW) + OVERSCAN);
        for (const [i, el] of drawn) {
          if (i < first || i >= last) {
            el.remove();
            drawn.delete(i);
          }
        }
        const cols = columns();
        const frag = document.createDocumentFragment();
        for (let i = first; i < last; i++) {
          if (!drawn.has(i)) {
            const el = makeRow(i, cols);
            drawn.set(i, el);
            frag.append(el);
          }
        }
        box.append(frag);
        for (const [i, el] of drawn) {
          const on = selected.has(i);
          el.classList.toggle('is-selected', on);
          el.classList.toggle('is-cursor', i === cursor);
          el.setAttribute('aria-selected', String(on));
        }
        // Spaltenköpfe um die Breite der Scrollleiste einrücken, damit sie über den Spalten stehen.
        refs.head.style.paddingRight = `${Math.max(0, box.offsetWidth - box.clientWidth - 2)}px`;
      }

      function emptyMessage() {
        if (!platform || !platform.available) return { text: tr('Die Bibliothek gibt es nur in der Pegel-App.') };
        if (isJf()) {
          if (!jfLoadedOnce) return { text: tr('Lade …') };
          if (!jf.connected) {
            return {
              text: tr('Noch nicht mit Jellyfin verbunden. Melde dich bei deinem Server an – dann kannst du deine Musik von dort hören und einzelne Titel herunterladen.'),
              button: { view: 'jf:settings', label: tr('Mit Jellyfin verbinden …') },
            };
          }
          if (!jf.tracks.length) {
            return jf.loading || jfProgress ? { text: tr('Lade Titel vom Jellyfin-Server …') } : { text: tr('Auf dem Jellyfin-Server wurde keine Musik gefunden.') };
          }
          if (words().length) return { text: tr('Nichts gefunden.') };
          if (base() === 'offline' && !drill) {
            return { text: tr('Noch nichts heruntergeladen. Wähle Titel oder ein Album und klicke unten auf „⤓ Herunterladen“ – dann spielen sie auch ohne Verbindung.') };
          }
          return { text: tr('Keine Titel.') };
        }
        if (!loadedOnce) return { text: tr('Lade Bibliothek …') };
        if (!lib.folders.length) {
          return {
            text: tr('Noch keine Musikordner. Lege fest, wo deine Musik liegt – Pegel liest sie ein und merkt sich alles.'),
            button: ADD_FOLDER,
          };
        }
        if (!lib.tracks.length) {
          return lib.scanning || progress
            ? { text: tr('Lese Musikordner …') }
            : { text: tr('In den Musikordnern wurde keine Musik gefunden (MP3, FLAC, OGG, M4A, WAV, AIFF, Opus, WMA).'), button: ADD_FOLDER };
        }
        if (words().length) return { text: tr('Nichts gefunden.') };
        if (view === 'recent' && !drill) return { text: tr('Noch nichts gespielt. Titel, die du hörst, erscheinen hier.') };
        return { text: tr('Keine Titel.') };
      }

      const ADD_FOLDER = { cmd: 'library-add-folder', label: tr('+ Musikordner hinzufügen …') };

      function renderEmpty() {
        const panel = isPanel();
        refs.table.hidden = panel;
        refs.folders.hidden = !panel;
        const empty = !panel && rows.length === 0;
        refs.empty.hidden = !empty;
        if (!empty) return;
        const msg = emptyMessage();
        refs.empty.replaceChildren();
        const p = document.createElement('p');
        p.textContent = msg.text;
        refs.empty.append(p);
        if (msg.button) {
          const b = document.createElement('button');
          b.type = 'button';
          b.className = 'pg-btn pg-btn-text';
          if (msg.button.cmd) b.dataset.cmd = msg.button.cmd;
          if (msg.button.view) b.dataset.view = msg.button.view;
          b.textContent = msg.button.label;
          refs.empty.append(b);
        }
      }

      function renderCrumb() {
        refs.back.hidden = !drill;
        const prefix = isJf() ? 'Jellyfin · ' : '';
        if (drill) refs.crumb.textContent = `${prefix}${GROUPS[drill.group.type].title}: ${drill.label}`;
        else refs.crumb.textContent = view === 'folders' ? tr('Musikordner') : prefix + allViews.find((v) => v.id === view).label;
        refs.search.hidden = isPanel();
      }

      function renderPanel() {
        if (view === 'folders') renderFolders();
        else if (view === 'jf:settings') renderJfSettings();
      }

      function renderFolders() {
        panelStamp = null;
        const box = refs.folders;
        box.replaceChildren();
        const intro = document.createElement('p');
        intro.className = 'pg-lib-note';
        intro.textContent = tr('Pegel liest diese Ordner samt Unterordnern ein und merkt sich die Titel. Beim Start werden nur neue und geänderte Dateien nachgelesen. Entfernen löscht keine Dateien.');
        const list = document.createElement('ul');
        list.className = 'pg-lib-folder-list';
        if (!lib.folders.length) {
          const li = document.createElement('li');
          li.className = 'pg-lib-note';
          li.textContent = tr('Noch keine Musikordner.');
          list.append(li);
        }
        for (const path of lib.folders) {
          const li = document.createElement('li');
          const name = document.createElement('span');
          name.className = 'pg-lib-folder-path';
          name.textContent = path + (offline.has(path) ? `  ${tr('(nicht erreichbar)')}` : '');
          name.title = path;
          const rm = document.createElement('button');
          rm.type = 'button';
          rm.className = 'pg-btn pg-btn-text';
          rm.textContent = tr('Entfernen');
          rm.title = tr('Ordner aus der Bibliothek nehmen (die Dateien bleiben, wo sie sind)');
          rm.addEventListener('click', () => events.emit('cmd:library-remove-folder', path));
          li.append(name, rm);
          list.append(li);
        }
        const actions = document.createElement('div');
        actions.className = 'pg-lib-folder-actions';
        actions.innerHTML = `
          <button class="pg-btn pg-btn-text" type="button" data-cmd="library-add-folder">${tr('+ Musikordner hinzufügen …')}</button>
          <button class="pg-btn pg-btn-text" type="button" data-cmd="library-rescan" ${lib.folders.length ? '' : 'disabled'} title="${tr('Alle Ordner noch einmal durchsehen')}">${tr('Neu einlesen')}</button>`;
        box.append(intro, list, actions);
      }

      // Die Verbindungs-Seite nur neu bauen, wenn sich etwas geändert hat –
      // sonst gingen beim Tippen Eingabe und Cursor verloren.
      let panelStamp = null;

      // Unverschlüsselt (http://) zu einem Server außerhalb des Heimnetzes? (Gleiche Regel wie im Kern.)
      const INSECURE_NOTE = tr('Achtung: Die Verbindung ist unverschlüsselt (http://) und geht über das Internet. Passwort und Zugangsschlüssel könnten unterwegs mitgelesen werden – besser eine https://-Adresse verwenden.');
      function looksInsecure(address) {
        let a = String(address || '').trim().toLowerCase();
        if (!a) return false;
        if (!a.includes('://')) a = `http://${a}`;
        if (!a.startsWith('http://')) return false;
        let host = a.slice(7).split(/[/?#]/)[0].split('@').pop();
        host = host.startsWith('[') ? host.slice(1).split(']')[0] : host.split(':')[0];
        const v4 = host.match(/^(\d+)\.(\d+)\.(\d+)\.(\d+)$/);
        if (v4) {
          const [x, y] = [Number(v4[1]), Number(v4[2])];
          return !(x === 10 || x === 127 || (x === 172 && y >= 16 && y < 32) || (x === 192 && y === 168)
            || (x === 169 && y === 254) || (x === 100 && y >= 64 && y < 128));
        }
        if (host.includes(':')) return !(host === '::1' || /^f[cd]/.test(host) || /^fe[89ab]/.test(host));
        if (!host.includes('.') || host === 'localhost') return false;
        return !['.local', '.lan', '.home', '.internal', '.fritz.box', '.home.arpa'].some((e) => host.endsWith(e));
      }

      function el(tag, className, text) {
        const e = document.createElement(tag);
        if (className) e.className = className;
        if (text != null) e.textContent = text;
        return e;
      }

      function button(label, onClick, title) {
        const b = el('button', 'pg-btn pg-btn-text', label);
        b.type = 'button';
        if (title) b.title = title;
        b.addEventListener('click', onClick);
        return b;
      }

      function renderJfSettings() {
        const stamp = JSON.stringify([jf.connected, jf.server, jf.userName, jf.downloadDir, jf.tracks.length, jfDown.size, jf.loading, jfBusy, jfError, jfLoadedOnce]);
        if (stamp === panelStamp) return;
        panelStamp = stamp;
        const box = refs.folders;
        // Bisherige Eingaben übernehmen
        const typed = {};
        box.querySelectorAll('input[name]').forEach((i) => { typed[i.name] = i.value; });
        box.replaceChildren();

        if (!jf.connected) {
          const last = settings.get('jellyfinLogin', {}) || {};
          box.append(el('p', 'pg-lib-note', tr('Melde dich bei deinem Jellyfin-Server an. Pegel merkt sich nur einen Zugangsschlüssel – nicht dein Passwort.')));
          const form = el('form', 'pg-lib-form');
          form.autocomplete = 'off';
          const field = (name, label, type, value, placeholder) => {
            const l = el('label', 'pg-lib-field');
            const span = el('span', '', label);
            const input = el('input', 'pg-lib-search');
            input.name = name;
            input.type = type;
            input.spellcheck = false;
            input.value = typed[name] ?? value ?? '';
            if (placeholder) input.placeholder = placeholder;
            l.append(span, input);
            form.append(l);
            return input;
          };
          const server = field('server', tr('Server-Adresse'), 'text', last.server, tr('z. B. http://192.168.1.20:8096'));
          const warn = el('p', 'pg-lib-error', INSECURE_NOTE);
          const updateWarn = () => { warn.hidden = !looksInsecure(server.value); };
          server.addEventListener('input', updateWarn);
          updateWarn();
          form.append(warn);
          const user = field('user', tr('Benutzername'), 'text', last.user);
          const password = field('password', tr('Passwort'), 'password', '');
          const actions = el('div', 'pg-lib-folder-actions');
          const submit = el('button', 'pg-btn pg-btn-text', jfBusy ? tr('Verbinde …') : tr('Anmelden'));
          submit.type = 'submit';
          submit.disabled = jfBusy;
          actions.append(submit);
          form.append(actions);
          if (jfError) form.append(el('p', 'pg-lib-error', jfError));
          form.addEventListener('submit', (e) => {
            e.preventDefault();
            if (jfBusy) return;
            if (!server.value.trim() || !user.value.trim()) {
              jfError = tr('Bitte Server-Adresse und Benutzername eingeben.');
              renderJfSettings();
              return;
            }
            jfBusy = true;
            jfError = null;
            renderJfSettings();
            events.emit('cmd:jellyfin-login', { server: server.value.trim(), user: user.value.trim(), password: password.value });
          });
          box.append(form);
          if (!typed.server && !last.server) requestAnimationFrame(() => server.focus());
          return;
        }

        const who = el('p', 'pg-lib-note');
        who.textContent = tr('Verbunden mit „{name}“ ({server}) als {user}.', { name: jf.serverName || jf.server, server: jf.server, user: jf.userName });
        const count = el('p', 'pg-lib-note', jf.loading && !jf.tracks.length
          ? tr('Lade Titel …')
          : tr('{n} Titel auf dem Server, davon heruntergeladen: {count}.', { n: jf.tracks.length, count: jfDown.size }));
        const actions = el('div', 'pg-lib-folder-actions');
        const reload = button(tr('Titel neu laden'), () => events.emit('cmd:jellyfin-refresh'), tr('Titelliste vom Server neu holen (z. B. nach neuen Alben)'));
        reload.disabled = jf.loading;
        actions.append(
          reload,
          button(tr('Abmelden'), () => events.emit('cmd:jellyfin-logout'), tr('Verbindung trennen. Heruntergeladene Dateien bleiben im Download-Ordner.')),
        );
        const head = el('div', 'pg-lib-group', tr('Download-Ordner'));
        const dirRow = el('ul', 'pg-lib-folder-list');
        const li = el('li');
        const path = el('span', 'pg-lib-folder-path', jf.downloadDir || tr('(keiner)'));
        path.title = jf.downloadDir || '';
        li.append(path, button(tr('Ändern …'), () => events.emit('cmd:jellyfin-choose-dir'), tr('Anderen Ordner für Downloads wählen')));
        dirRow.append(li);
        const note = el('p', 'pg-lib-note', tr('Heruntergeladene Titel landen dort als Interpret/Album/Titel und spielen auch ohne Verbindung zum Server. Alles andere wird gestreamt.'));
        box.append(who);
        if (jf.insecure) box.append(el('p', 'pg-lib-error', INSECURE_NOTE));
        box.append(count, actions, head, dirRow, note);
      }

      function renderStatus() {
        let text;
        const b = base();
        if (isJf() && jfDownload) text = `${tr('Lade herunter …')} ${jfDownload.done + 1} / ${jfDownload.total}: ${jfDownload.title}`;
        else if (isJf() && jfProgress && jfProgress.total) text = `${tr('Lade Titel von Jellyfin …')} ${jfProgress.done} / ${jfProgress.total}`;
        else if (isJf() && jf.loading) text = tr('Lade Titel von Jellyfin …');
        else if (!isJf() && progress && progress.total) text = `${tr('Lese Musikordner …')} ${progress.done} / ${progress.total}`;
        else if (!isJf() && (progress || lib.scanning)) text = tr('Lese Musikordner …');
        else if (notice) text = notice;
        else if (view === 'folders') text = `${tr('{n} Titel', { n: lib.tracks.length })} · ${tr('{n} Ordner', { n: lib.folders.length })}`;
        else if (view === 'jf:settings') text = jf.connected ? `${tr('{n} Titel', { n: jf.tracks.length })} · ${tr('{n} heruntergeladen', { n: jfDown.size })}` : tr('Nicht verbunden');
        else if (mode === 'groups') {
          text = `${GROUPS[b].title}: ${rows.length}`;
          if (selected.size) text = tr('{count} gewählt', { count: `${selected.size}/${rows.length}` });
        } else {
          const total = rows.reduce((s, t) => s + (Number.isFinite(t.duration) ? t.duration : 0), 0);
          text = selected.size ? tr('{count} gewählt', { count: `${selected.size}/${rows.length}` }) : `${tr('{n} Titel', { n: rows.length })}${total ? ` · ${ui.formatTime(total)}` : ''}`;
        }
        refs.status.textContent = text;
        refs.status.title = text;
        const has = !isPanel() && rows.length > 0;
        refs.play.disabled = !has;
        refs.append.disabled = !has;
        const what = selected.size ? tr('Auswahl') : tr('Alle angezeigten Titel');
        refs.play.title = `${what}: ${tr('Playlist ersetzen und abspielen')}`;
        refs.append.title = `${what}: ${tr('ans Ende der Playlist')}`;
        // Herunterladen / löschen: nur Auswahl oder geöffnetes Album – nie versehentlich alles
        const jfList = isJf() && !isPanel();
        const canPick = has && (selected.size > 0 || !!drill);
        refs.download.hidden = !jfList || b === 'offline';
        refs.undownload.hidden = !jfList || b !== 'offline';
        refs.download.disabled = !canPick;
        refs.undownload.disabled = !canPick;
        const pick = selected.size ? tr('Auswahl') : drill ? drill.label : tr('Erst Titel oder Album auswählen');
        refs.download.title = `${pick}: ${tr('herunterladen, zum Hören ohne Verbindung')}`;
        refs.undownload.title = `${pick}: ${tr('heruntergeladene Dateien wieder löschen (bleiben auf dem Server)')}`;
        queueCover();
      }

      // --- Cover des gewählten Titels / Albums ----------------------------------------
      const coverCache = new Map(); // "version:id" → data-Adresse oder null
      let coverTimer = 0;
      let coverWant = null;

      /** Welcher Titel bestimmt das Cover? Der zuletzt angeklickte, sonst der erste im Album. */
      function coverTrackId() {
        if (isPanel()) return null;
        const pos = selected.has(cursor) ? cursor : selected.size ? Math.min(...selected) : -1;
        const item = rows[pos];
        if (item) return mode === 'tracks' ? item.id : item.ids && item.ids.length ? item.ids[0] : null;
        if (drill && drill.ids && drill.ids.length) return drill.ids[0];
        return null;
      }

      function showCover(url) {
        refs.cover.hidden = !url;
        refs.cover.style.backgroundImage = url ? `url("${url}")` : '';
      }

      function queueCover() {
        clearTimeout(coverTimer);
        const id = coverTrackId();
        if (id === null || !platform || !platform.available) {
          coverWant = null;
          showCover(null);
          return;
        }
        const jfCover = isJf();
        const version = data().version;
        const key = `${jfCover ? 'jf' : 'lib'}:${version}:${id}`;
        coverWant = key;
        if (coverCache.has(key)) {
          showCover(coverCache.get(key));
          return;
        }
        // Beim schnellen Durchblättern nicht jedes Cover laden
        coverTimer = setTimeout(async () => {
          let url = null;
          try {
            url = await platform.invoke(jfCover ? 'jellyfin_cover' : 'library_cover', { version, id });
          } catch (err) {
            console.error('[Pegel] Cover:', err);
          }
          if (coverCache.size > 300) coverCache.clear();
          coverCache.set(key, url || null);
          if (coverWant === key) showCover(url || null);
        }, 120);
      }

      /** Alles neu aufbauen. keepScroll: Position behalten (z. B. nach dem Einlesen). */
      function render({ keepScroll = false } = {}) {
        const scroll = refs.rows.scrollTop;
        buildRows();
        selected = new Set();
        anchor = cursor = -1;
        renderNav();
        renderCrumb();
        renderHead();
        renderEmpty();
        renderPanel();
        renderStatus();
        refs.rows.scrollTop = keepScroll ? scroll : 0;
        drawRows();
      }

      function setNotice(text) {
        notice = text;
        clearTimeout(noticeTimer);
        noticeTimer = setTimeout(() => {
          notice = null;
          renderStatus();
        }, NOTICE_MS);
        renderStatus();
      }

      // --- Ansicht wechseln ----------------------------------------------------
      function setView(id) {
        searchByView[sortKey()] = refs.search.value;
        view = id;
        drill = null;
        refs.search.value = searchByView[view] || '';
        persist();
        render();
      }

      function openGroup(group) {
        searchByView[view] = refs.search.value;
        drill = { group, label: group.name, ids: group.ids, from: { scroll: refs.rows.scrollTop } };
        sorts.drill = { ...DEFAULT_SORTS.drill };
        refs.search.value = '';
        render();
        refs.rows.focus();
      }

      function back() {
        if (!drill) return;
        const from = drill.from;
        drill = null;
        refs.search.value = searchByView[view] || '';
        render();
        refs.rows.scrollTop = from.scroll;
        drawRows();
        refs.rows.focus();
      }

      // --- Abspielen / Anhängen ------------------------------------------------
      function trackIdsOf(positions) {
        if (mode === 'tracks') return positions.map((i) => rows[i].id);
        // Gruppen: deren Titel in natürlicher Reihenfolge
        const order = GROUPS[base()].order;
        const tracks = data().tracks;
        return positions.flatMap((i) =>
          rows[i].ids.map((id) => tracks[id]).filter(Boolean).sort(order).map((t) => t.id),
        );
      }

      function chosenPositions() {
        const sel = [...selected].sort((a, b) => a - b);
        return sel.length ? sel : rows.map((_, i) => i);
      }

      function listName() {
        if (drill) return drill.label;
        if (selected.size === 1 && mode === 'groups') return rows[[...selected][0]].name;
        return isJf() ? 'Jellyfin' : tr('Bibliothek');
      }

      const playCmd = () => (isJf() ? 'cmd:jellyfin-play' : 'cmd:library-play');

      function play() {
        const ids = trackIdsOf(chosenPositions());
        if (ids.length) events.emit(playCmd(), { ids, replace: true, start: 0, name: listName() });
      }

      function append() {
        const ids = trackIdsOf(chosenPositions());
        if (ids.length) events.emit(playCmd(), { ids, replace: false });
      }

      /** Auswahl bzw. geöffnetes Album – für Herunterladen und Löschen. */
      function pickedIds() {
        if (selected.size) return trackIdsOf([...selected].sort((a, b) => a - b));
        if (drill) return trackIdsOf(rows.map((_, i) => i));
        return [];
      }

      /** Doppelklick/Enter auf eine Zeile. */
      function activate(pos) {
        const item = rows[pos];
        if (!item) return;
        if (mode === 'groups') {
          openGroup(item);
          return;
        }
        // Nur diesen Titel ans Ende der Playlist hängen und gleich spielen.
        events.emit(playCmd(), { ids: [item.id], replace: false, start: 0 });
      }

      refs.play.addEventListener('click', play);
      refs.append.addEventListener('click', append);
      refs.download.addEventListener('click', () => {
        const ids = pickedIds();
        if (ids.length) events.emit('cmd:jellyfin-download', ids);
      });
      refs.undownload.addEventListener('click', () => {
        const ids = pickedIds().filter((id) => jfDown.has(id));
        if (ids.length) events.emit('cmd:jellyfin-delete', ids);
      });
      refs.back.addEventListener('click', back);

      // --- Auswahl ---------------------------------------------------------------
      function scrollToRow(pos) {
        const box = refs.rows;
        const top = pos * ROW;
        if (top < box.scrollTop) box.scrollTop = top;
        else if (top + ROW > box.scrollTop + box.clientHeight) box.scrollTop = top + ROW - box.clientHeight;
      }

      function select(pos, { add = false, range = false } = {}) {
        if (pos < 0 || pos >= rows.length) return;
        if (range && anchor >= 0) {
          if (!add) selected.clear();
          for (let i = Math.min(anchor, pos); i <= Math.max(anchor, pos); i++) selected.add(i);
        } else if (add) {
          if (selected.has(pos)) selected.delete(pos);
          else selected.add(pos);
          anchor = pos;
        } else {
          selected = new Set([pos]);
          anchor = pos;
        }
        cursor = pos;
        scrollToRow(pos);
        drawRows();
        renderStatus();
      }

      function selectAll() {
        selected = new Set(rows.map((_, i) => i));
        drawRows();
        renderStatus();
      }

      refs.rows.addEventListener('scroll', queueDraw, { passive: true });
      if (window.ResizeObserver) new ResizeObserver(queueDraw).observe(refs.rows);

      function rowPos(e) {
        const row = e.target.closest('.pg-lib-row');
        return row ? Number(row.dataset.pos) : -1;
      }

      // Doppelklick: über "dblclick" und zur Sicherheit über den Klickzähler
      // (e.detail) – je nachdem, was das System meldet. Nur einmal auslösen.
      let lastActivate = -Infinity;
      function activateOnce(pos) {
        const now = performance.now();
        if (now - lastActivate < 500) return;
        lastActivate = now;
        activate(pos);
      }
      refs.rows.addEventListener('click', (e) => {
        const pos = rowPos(e);
        if (pos < 0) return;
        if (e.detail === 2 && !e.ctrlKey && !e.metaKey && !e.shiftKey) activateOnce(pos);
        else select(pos, { add: e.ctrlKey || e.metaKey, range: e.shiftKey });
      });
      refs.rows.addEventListener('dblclick', (e) => {
        const pos = rowPos(e);
        if (pos >= 0) activateOnce(pos);
      });

      refs.head.addEventListener('click', (e) => {
        const b = e.target.closest('[data-sort]');
        if (!b) return;
        const k = sortKey();
        const cur = sorts[k] || {};
        sorts[k] = cur.key === b.dataset.sort ? { key: cur.key, dir: -cur.dir } : { key: b.dataset.sort, dir: 1 };
        persist();
        render();
      });

      win.body.addEventListener('click', (e) => {
        const v = e.target.closest('[data-view]');
        if (v) {
          setView(v.dataset.view);
          return;
        }
        const c = e.target.closest('[data-cmd]');
        if (c && !c.disabled) events.emit('cmd:' + c.dataset.cmd);
      });

      // --- Suche ---------------------------------------------------------------
      let searchTimer = 0;
      refs.search.addEventListener('input', () => {
        clearTimeout(searchTimer);
        // Bei großen Bibliotheken nicht bei jedem Buchstaben neu filtern.
        if (data().tracks.length > 5000) searchTimer = setTimeout(() => render(), 150);
        else render();
      });
      refs.search.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') {
          e.stopPropagation();
          if (refs.search.value) {
            refs.search.value = '';
            render();
          }
          refs.rows.focus();
        } else if (e.key === 'ArrowDown' || e.key === 'Enter') {
          e.preventDefault();
          clearTimeout(searchTimer);
          render();
          if (rows.length) {
            select(0);
            refs.rows.focus();
          }
        }
      });

      // --- Tastatur --------------------------------------------------------------
      refs.rows.addEventListener('keydown', (e) => {
        let handled = true;
        const page = Math.max(1, Math.floor(refs.rows.clientHeight / ROW) - 1);
        const move = (to) => select(Math.max(0, Math.min(rows.length - 1, to)), { range: e.shiftKey });
        if (e.key === 'Enter') {
          if (cursor >= 0) activate(cursor);
        } else if (e.key === 'ArrowDown') move(cursor < 0 ? 0 : cursor + 1);
        else if (e.key === 'ArrowUp') move(cursor < 0 ? 0 : cursor - 1);
        else if (e.key === 'PageDown') move(cursor + page);
        else if (e.key === 'PageUp') move(cursor - page);
        else if (e.key === 'Home') move(0);
        else if (e.key === 'End') move(rows.length - 1);
        else if ((e.key === 'Backspace' || e.key === 'Escape') && drill) back();
        else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a') selectAll();
        else handled = false;
        if (handled) {
          e.preventDefault();
          e.stopPropagation(); // nicht als Lautstärke-/Spul-Taste weitergeben
        }
      });

      // Strg+F sucht in der Bibliothek, wenn sie gerade bedient wird.
      document.addEventListener('keydown', (e) => {
        if (!(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== 'f') return;
        if (!windows.isVisible('library') || !win.root.contains(e.target) || isPanel()) return;
        e.preventDefault();
        refs.search.focus();
        refs.search.select();
      });

      // --- Meldungen -----------------------------------------------------------------
      /** Gezeigte Gruppe nach dem Neuladen neu zuordnen (die ids ändern sich). */
      function regroup() {
        if (!drill) return;
        const g = groupsFor(drill.group.type).find((x) => x.key === drill.group.key);
        if (g) drill = { ...drill, group: g, ids: g.ids };
        else drill = null;
      }

      events.on('library:changed', (fresh) => {
        const first = !loadedOnce;
        lib = fresh;
        loadedOnce = true;
        if (!lib.scanning) progress = null;
        if (isJf()) {
          renderStatus(); // betrifft die gezeigte Jellyfin-Ansicht nicht
          return;
        }
        regroup();
        render({ keepScroll: !first });
      });
      events.on('jellyfin:changed', (fresh) => {
        const first = !jfLoadedOnce;
        // Gleiche Liste (nur Downloads geändert)? Dann Auswahl und Stelle behalten.
        const sameList = jfLoadedOnce && fresh.version === jf.version;
        jf = fresh;
        jfDown = new Set(jf.downloaded || []);
        jfLoadedOnce = true;
        if (!jf.loading) jfProgress = null;
        if (!jf.connected) jfBusy = false;
        if (!isJf()) return;
        if (sameList && view !== 'jf:offline') {
          // Nur Häkchen und Knöpfe auffrischen
          drawn.forEach((row) => row.remove());
          drawn = new Map();
          drawRows();
          renderPanel();
          renderStatus();
          return;
        }
        regroup();
        render({ keepScroll: !first });
      });
      events.on('jellyfin:progress', (p) => {
        jfProgress = p;
        if (!isJf()) return;
        renderStatus();
        if (!jf.tracks.length) renderEmpty();
      });
      events.on('jellyfin:download', (d) => {
        jfDownload = d;
        if (isJf()) renderStatus();
      });
      events.on('jellyfin:login', ({ ok, error }) => {
        jfBusy = false;
        jfError = ok ? null : error;
        if (ok && view === 'jf:settings') setView('jf:all');
        else if (view === 'jf:settings') renderJfSettings();
      });
      events.on('jellyfin:notice', ({ message }) => setNotice(message));
      events.on('library:progress', (p) => {
        progress = p;
        renderStatus();
        if (!lib.tracks.length) renderEmpty();
      });
      events.on('library:scanned', (r) => {
        progress = null;
        offline = new Set(r.offline || []);
        const parts = [];
        if (r.added) parts.push(tr('{n} neu', { n: r.added }));
        if (r.updated) parts.push(tr('{n} geändert', { n: r.updated }));
        if (r.removed) parts.push(tr('{n} entfernt', { n: r.removed }));
        if (r.offline && r.offline.length) parts.push(tr('{n} Ordner nicht erreichbar', { n: r.offline.length }));
        if (parts.length) setNotice(`${tr('Bibliothek')}: ${parts.join(', ')}`);
      });
      events.on('library:recent', (ids) => {
        lib.recent = ids;
        if (view === 'recent' && !drill) render({ keepScroll: true });
      });
      events.on('library:notice', ({ message }) => setNotice(message));

      // --- Startzustand ----------------------------------------------------------------
      render();

      return {
        setView,
        getRows: () => rows,
        select,
        activate,
        back,
      };
    },
  });
})(window.Pegel);
