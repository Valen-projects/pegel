/*
 * Kern: Fenster-Manager.
 *
 * Jedes Fenster (Player, Equalizer, Playlist, Bibliothek …) ist eigenständig:
 *  - an der Titelleiste verschiebbar, mit Magnet-Andocken an andere Fenster
 *    und an den Bildschirmrand
 *  - das "Leit-Fenster" (der Player) nimmt angedockte Fenster beim Verschieben mit
 *  - ausblendbar (×) – außer Fenster mit closable: false (der Player)
 *  - minimierbar (zusammenrollen auf die Titelleiste)
 *  - optional in der Größe veränderbar (Griff unten rechts)
 *  - Position, Größe und Sichtbarkeit werden gespeichert
 *
 * Auf schmalen Bildschirmen (Handy) werden die Fenster einfach untereinander
 * gestapelt und lassen sich nicht verschieben.
 *
 * Später in einer Desktop-App kann dieser Manager durch echte Betriebssystem-
 * Fenster ersetzt werden – die Fenster-Module bleiben gleich.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const SNAP = 12;                          // Magnet-Abstand in Pixeln
  const FREE_MEDIA = '(min-width: 700px)';  // ab dieser Breite frei verschiebbar
  const STORE_KEY = 'layout';
  const MARGIN = 16;                        // Abstand zum Rand bei der Standard-Anordnung

  const wins = new Map();
  let desktop = null;
  let saved = {};
  let freeMode = true;
  let zTop = 10;
  let mq = null;

  // ---------------------------------------------------------------------
  // Start
  // ---------------------------------------------------------------------

  function init(desktopEl) {
    desktop = desktopEl;
    saved = Pegel.settings.get(STORE_KEY, {}) || {};
    mq = window.matchMedia(FREE_MEDIA);
    mq.addEventListener('change', applyLayout);
    window.addEventListener('resize', () => {
      // Noch nichts selbst angeordnet? Dann Standard-Anordnung neu berechnen
      // (z. B. wenn das Programmfenster erst nach dem Start bildschirmfüllend wird).
      if (!userArranged()) applyLayout();
      else if (freeMode) wins.forEach(clampIntoView);
      layoutChanged();
    });

    Pegel.events.on('cmd:toggle-window', (id) => toggle(id));
    Pegel.events.on('cmd:reset-layout', resetLayout);
  }

  // ---------------------------------------------------------------------
  // Fenster anlegen
  // ---------------------------------------------------------------------

  /**
   * Legt ein Fenster an.
   * Optionen:
   *   id, title, className
   *   closable     (true)   – darf ausgeblendet werden
   *   minimizable  (true)   – darf minimiert werden
   *   leader       (false)  – nimmt angedockte Fenster beim Verschieben mit
   *   resizable    (false)  – Größe veränderbar
   *   placement    ('stack' | 'side' | 'center') – Standard-Anordnung:
   *                in der Spalte, daneben oder mittig über allem
   *   visible      (true)   – beim allerersten Start sichtbar?
   *   rememberVisible (true) – Sichtbarkeit beim nächsten Start wiederherstellen?
   *                (false: startet immer mit "visible", z. B. das Info-Fenster)
   *   defaultWidth, defaultHeight, minWidth, minHeight – für veränderbare Fenster.
   *                minHeight: 'auto' = nie kleiner als der Inhalt von Natur aus ist
   *   mini         Element, das im minimierten Zustand in der Titelleiste erscheint
   */
  function create(options) {
    const o = Object.assign(
      {
        closable: true,
        minimizable: true,
        leader: false,
        resizable: false,
        placement: 'stack',
        visible: true,
        rememberVisible: true,
        minWidth: 300,
        minHeight: 120,
      },
      options
    );
    const { ui } = Pegel;

    const root = document.createElement('section');
    root.className = `pg-window ${o.className || ''}`.trim();
    root.id = `pg-win-${o.id}`;
    root.dataset.window = o.id;
    root.setAttribute('aria-label', o.title);
    if (o.resizable) root.classList.add('is-resizable');
    if (o.mini) root.classList.add('has-mini');

    // Titelleiste: Rille – Titel – Rille – (Mini-Inhalt) – Knöpfe
    const titlebar = document.createElement('header');
    titlebar.className = 'pg-titlebar';

    const gripL = document.createElement('span');
    gripL.className = 'pg-titlebar-grip';
    gripL.setAttribute('aria-hidden', 'true');

    const label = document.createElement('span');
    label.className = 'pg-titlebar-label';
    label.textContent = o.title;

    const gripR = gripL.cloneNode();

    titlebar.append(gripL, label, gripR);

    if (o.mini) {
      const miniSlot = document.createElement('span');
      miniSlot.className = 'pg-titlebar-mini';
      miniSlot.append(o.mini);
      titlebar.append(miniSlot);
    }

    const buttons = document.createElement('span');
    buttons.className = 'pg-titlebar-buttons';
    let minBtn = null;
    if (o.minimizable) {
      minBtn = document.createElement('button');
      minBtn.type = 'button';
      minBtn.className = 'pg-tb-btn';
      minBtn.innerHTML = ui.icon('minimize');
      buttons.append(minBtn);
    }
    if (o.closable) {
      const closeBtn = document.createElement('button');
      closeBtn.type = 'button';
      closeBtn.className = 'pg-tb-btn';
      closeBtn.title = Pegel.t('Ausblenden');
      closeBtn.setAttribute('aria-label', Pegel.t('{name} ausblenden', { name: o.title }));
      closeBtn.innerHTML = ui.icon('close');
      closeBtn.addEventListener('click', () => hide(o.id));
      buttons.append(closeBtn);
    }
    titlebar.append(buttons);

    const body = document.createElement('div');
    body.className = 'pg-window-body';

    root.append(titlebar, body);

    let resizeHandle = null;
    if (o.resizable) {
      resizeHandle = document.createElement('span');
      resizeHandle.className = 'pg-resize';
      resizeHandle.title = Pegel.t('Größe ändern');
      resizeHandle.setAttribute('aria-hidden', 'true');
      root.append(resizeHandle);
    }

    const win = {
      id: o.id,
      opts: o,
      root,
      titlebar,
      body,
      minBtn,
      rect: { x: 0, y: 0, w: 0, h: 0 },
      size: null, // {w, h} nur bei veränderbaren Fenstern
      visible: o.visible,
      minimized: false,
    };
    wins.set(o.id, win);
    desktop.append(root);

    // Bedienung
    root.addEventListener('pointerdown', () => bringToFront(win));
    titlebar.addEventListener('pointerdown', (e) => startDrag(win, e));
    titlebar.addEventListener('dblclick', (e) => {
      if (!e.target.closest('button, input') && o.minimizable) toggleMinimize(o.id);
    });
    if (minBtn) minBtn.addEventListener('click', () => toggleMinimize(o.id));
    if (resizeHandle) resizeHandle.addEventListener('pointerdown', (e) => startResize(win, e));

    return {
      root,
      titlebar,
      body,
      setTitle(text) {
        label.textContent = text;
        root.setAttribute('aria-label', text);
      },
    };
  }

  // ---------------------------------------------------------------------
  // Anordnung
  // ---------------------------------------------------------------------

  /** Setzt alle Fenster an ihre gespeicherte oder an die Standard-Position. */
  function applyLayout() {
    freeMode = mq.matches;
    desktop.classList.toggle('is-free', freeMode);

    for (const win of wins.values()) {
      const s = saved[win.id] || {};
      const remembered = win.opts.rememberVisible && typeof s.visible === 'boolean';
      // Wird nur neu angeordnet (z. B. weil das Programmfenster erst nach dem Start
      // bildschirmfüllend wird), bleibt ein gerade geöffnetes Fenster offen.
      const fallback = win.placed ? win.visible : win.opts.visible;
      win.visible = win.opts.closable ? (remembered ? s.visible : fallback) : true;
      win.placed = true;
      win.minimized = win.opts.minimizable ? Boolean(s.minimized) : false;

      if (win.opts.resizable) {
        win.autoMinHeight = 0; // neu messen (Schrift/Design kann sich geändert haben)
        win.size = {
          // Ohne eigene Standardbreite gilt die Spaltenbreite aus dem Design.
          w: Math.max(win.opts.minWidth, s.w || win.opts.defaultWidth || designWidth(win)),
          h: Math.max(minHeightOf(win), s.h || win.opts.defaultHeight || minHeightOf(win)),
        };
        applySize(win);
      }
      renderState(win);
    }

    if (!freeMode) {
      wins.forEach((w) => {
        w.root.style.left = '';
        w.root.style.top = '';
      });
      return;
    }

    const defaults = defaultPositions();
    for (const win of wins.values()) {
      const s = saved[win.id];
      const pos = s && Number.isFinite(s.x) && Number.isFinite(s.y) ? s : defaults[win.id];
      setPos(win, pos.x, pos.y);
      clampIntoView(win);
    }
  }

  /**
   * Standard-Anordnung wie bei den klassischen Playern:
   * Player, Equalizer und Playlist untereinander, die Bibliothek rechts daneben
   * (oder darunter, wenn der Platz nicht reicht).
   */
  function defaultPositions() {
    const all = [...wins.values()];
    // Auch ausgeblendete Fenster kurz messen (ohne dass man es sieht).
    all.forEach((w) => {
      const wasHidden = w.root.hidden;
      w.root.hidden = false;
      measure(w);
      w.root.hidden = wasHidden;
    });

    const stack = all.filter((w) => w.opts.placement === 'stack');
    const center = all.filter((w) => w.opts.placement === 'center');
    const side = all.filter((w) => w.opts.placement === 'side');
    const colW = Math.max(0, ...stack.map((w) => w.rect.w));
    const stackH = stack.reduce((sum, w) => sum + w.rect.h, 0);
    const sideW = Math.max(0, ...side.map((w) => w.rect.w));
    const vw = desktop.clientWidth;

    const sideBySide = colW + sideW + MARGIN * 2 <= vw;
    const totalW = sideBySide ? colW + sideW : colW;
    const x0 = Math.max(MARGIN, Math.round((vw - totalW) / 2));
    const y0 = MARGIN + 8;

    const out = {};
    let y = y0;
    for (const w of stack) {
      out[w.id] = { x: x0, y };
      y += w.rect.h;
    }

    let sideY = sideBySide ? y0 : y;
    for (const w of side) {
      out[w.id] = { x: sideBySide ? x0 + colW : x0, y: sideY };
      // Beim allerersten Start so hoch wie die Spalte daneben – wirkt aufgeräumt.
      if (sideBySide && w.opts.resizable && !(saved[w.id] && saved[w.id].h)) {
        w.size.h = Math.max(minHeightOf(w), stackH);
        applySize(w);
      }
      sideY += w.rect.h;
    }

    const vh = desktop.clientHeight;
    for (const w of center) {
      out[w.id] = {
        x: Math.max(MARGIN, Math.round((vw - w.rect.w) / 2)),
        y: Math.max(MARGIN, Math.round((vh - w.rect.h) / 2)),
      };
    }
    return out;
  }

  /**
   * Breite, die das Design für ein Fenster vorsieht – ohne eigene Größe
   * und auch dann, wenn das Fenster gerade ausgeblendet ist
   * (ausgeblendete Fenster haben sonst die Breite 0).
   */
  /** Natürliche Höhe des Inhalts (ohne eingestellte Höhe, ausgeklappt). */
  function designHeight(win) {
    const { root } = win;
    const wasHidden = root.hidden;
    const wasMin = root.classList.contains('is-minimized');
    const oldHeight = root.style.height;
    root.hidden = false;
    root.classList.remove('is-minimized');
    root.style.height = '';
    const height = root.offsetHeight;
    root.style.height = oldHeight;
    root.classList.toggle('is-minimized', wasMin);
    root.hidden = wasHidden;
    return height;
  }

  /** Kleinste erlaubte Höhe eines veränderbaren Fensters. */
  function minHeightOf(win) {
    if (win.opts.minHeight !== 'auto') return win.opts.minHeight;
    if (!win.autoMinHeight) win.autoMinHeight = designHeight(win);
    return win.autoMinHeight;
  }

  function designWidth(win) {
    const { root } = win;
    const wasHidden = root.hidden;
    const oldWidth = root.style.width;
    root.hidden = false;
    root.style.width = '';
    const width = root.offsetWidth;
    root.style.width = oldWidth;
    root.hidden = wasHidden;
    return width;
  }

  /** Hat der Nutzer schon Fenster verschoben (gespeicherte Positionen)? */
  function userArranged() {
    return Object.values(saved).some((entry) => entry && Number.isFinite(entry.x));
  }

  function resetLayout() {
    saved = {};
    Pegel.settings.set(STORE_KEY, saved);
    wins.forEach((win) => (win.placed = false)); // auch die Sichtbarkeit zurücksetzen
    applyLayout();
  }

  // ---------------------------------------------------------------------
  // Sichtbarkeit & Minimieren
  // ---------------------------------------------------------------------

  function renderState(win) {
    win.root.hidden = !win.visible;
    win.root.classList.toggle('is-minimized', win.minimized);
    if (win.minBtn) {
      const label = win.minimized ? Pegel.t('Ausklappen') : Pegel.t('Einklappen');
      win.minBtn.title = label;
      win.minBtn.setAttribute('aria-label', `${win.opts.title}: ${label}`);
      win.minBtn.setAttribute('aria-pressed', String(win.minimized));
    }
    Pegel.events.emit('window:changed', { id: win.id, visible: win.visible, minimized: win.minimized });
    layoutChanged();
  }

  function show(id) {
    const win = wins.get(id);
    if (!win || win.visible) return;
    win.visible = true;
    renderState(win);
    if (freeMode) clampIntoView(win);
    bringToFront(win);
    save();
  }

  function hide(id) {
    const win = wins.get(id);
    if (!win || !win.opts.closable || !win.visible) return;
    win.visible = false;
    renderState(win);
    save();
  }

  function toggle(id) {
    const win = wins.get(id);
    if (!win) return;
    if (win.visible) hide(id);
    else show(id);
  }

  function toggleMinimize(id) {
    const win = wins.get(id);
    if (!win || !win.opts.minimizable) return;
    win.minimized = !win.minimized;
    renderState(win);
    save();
  }

  function isVisible(id) {
    const win = wins.get(id);
    return Boolean(win && win.visible);
  }

  function bringToFront(win) {
    win.root.style.zIndex = String(++zTop);
    wins.forEach((w) => w.root.classList.toggle('is-active', w === win));
  }

  // ---------------------------------------------------------------------
  // Position & Größe
  // ---------------------------------------------------------------------

  /**
   * Meldet (höchstens einmal pro Bild), dass sich Position, Größe oder
   * Sichtbarkeit eines Fensters geändert hat. Nutzt z. B. das Overlay-Modul.
   */
  let layoutPending = false;
  function layoutChanged() {
    if (layoutPending) return;
    layoutPending = true;
    requestAnimationFrame(() => {
      layoutPending = false;
      Pegel.events.emit('windows:layout');
    });
  }

  /** Umrisse aller sichtbaren Fenster (Pixel im Programmfenster). */
  function visibleRects() {
    const out = [];
    for (const win of wins.values()) {
      if (!win.visible) continue;
      const r = win.root.getBoundingClientRect();
      // Nach außen runden, damit kein Rand-Pixel "durchklickbar" wird.
      const x = Math.floor(r.left);
      const y = Math.floor(r.top);
      out.push({
        x,
        y,
        width: Math.ceil(r.right) - x,
        height: Math.ceil(r.bottom) - y,
      });
    }
    return out;
  }

  function measure(win) {
    win.rect.w = win.root.offsetWidth;
    win.rect.h = win.root.offsetHeight;
  }

  function setPos(win, x, y) {
    win.rect.x = Math.round(x);
    win.rect.y = Math.round(y);
    win.root.style.left = `${win.rect.x}px`;
    win.root.style.top = `${win.rect.y}px`;
    layoutChanged();
  }

  function applySize(win) {
    win.root.style.width = `${win.size.w}px`;
    win.root.style.height = `${win.size.h}px`;
    measure(win);
    layoutChanged();
  }

  /** Sorgt dafür, dass jedes Fenster greifbar bleibt (Titelleiste sichtbar). */
  function clampIntoView(win) {
    if (!win.visible) return;
    measure(win);
    const vw = desktop.clientWidth;
    const vh = desktop.clientHeight;
    const x = Math.min(Math.max(win.rect.x, -(win.rect.w - 80)), vw - 80);
    const y = Math.min(Math.max(win.rect.y, 0), vh - 24);
    setPos(win, x, y);
  }

  // ---------------------------------------------------------------------
  // Verschieben mit Magnet-Andocken
  // ---------------------------------------------------------------------

  function startDrag(win, e) {
    if (!freeMode || e.button !== 0 || e.target.closest('button, input')) return;
    e.preventDefault();
    bringToFront(win);

    wins.forEach((w) => w.visible && measure(w));
    const group = win.opts.leader ? dockedGroup(win) : [win];
    const others = [...wins.values()].filter((w) => w.visible && !group.includes(w));
    const starts = group.map((w) => ({ w, x: w.rect.x, y: w.rect.y }));
    const lead = starts[0];
    const sx = e.clientX;
    const sy = e.clientY;

    capture(win.titlebar, e.pointerId);
    desktop.classList.add('is-dragging');

    const move = (ev) => {
      let dx = ev.clientX - sx;
      let dy = ev.clientY - sy;
      const r = { x: lead.x + dx, y: lead.y + dy, w: win.rect.w, h: win.rect.h };
      const s = snap(r, others.map((o) => o.rect));
      dx += s.dx;
      dy += s.dy;
      starts.forEach(({ w, x, y }) => setPos(w, x + dx, y + dy));
    };

    const end = () => {
      win.titlebar.removeEventListener('pointermove', move);
      win.titlebar.removeEventListener('pointerup', end);
      win.titlebar.removeEventListener('pointercancel', end);
      desktop.classList.remove('is-dragging');
      group.forEach(clampIntoView);
      save();
    };

    win.titlebar.addEventListener('pointermove', move);
    win.titlebar.addEventListener('pointerup', end);
    win.titlebar.addEventListener('pointercancel', end);
  }

  /** Maus "festhalten", damit das Ziehen auch außerhalb des Elements weiterläuft. */
  function capture(el, pointerId) {
    try {
      el.setPointerCapture(pointerId);
    } catch {
      /* z. B. bei simulierten Eingaben – Ziehen funktioniert trotzdem. */
    }
  }

  /** Alle Fenster, die (direkt oder über andere) am Leit-Fenster kleben. */
  function dockedGroup(leader) {
    const visible = [...wins.values()].filter((w) => w.visible);
    const group = [leader];
    for (let i = 0; i < group.length; i++) {
      for (const w of visible) {
        if (!group.includes(w) && touching(group[i].rect, w.rect)) group.push(w);
      }
    }
    return group;
  }

  function touching(a, b) {
    const t = 1;
    const vOverlap = a.y < b.y + b.h && b.y < a.y + a.h;
    const hOverlap = a.x < b.x + b.w && b.x < a.x + a.w;
    const sideBySide = Math.abs(a.x + a.w - b.x) <= t || Math.abs(b.x + b.w - a.x) <= t;
    const stacked = Math.abs(a.y + a.h - b.y) <= t || Math.abs(b.y + b.h - a.y) <= t;
    return (vOverlap && sideBySide) || (hOverlap && stacked);
  }

  /** Berechnet, wie weit ein Fenster "einrasten" soll (Magnet). */
  function snap(r, targets) {
    const vw = desktop.clientWidth;
    const vh = desktop.clientHeight;
    let bestX = null;
    let bestY = null;
    const tryX = (d) => {
      if (Math.abs(d) <= SNAP && (bestX === null || Math.abs(d) < Math.abs(bestX))) bestX = d;
    };
    const tryY = (d) => {
      if (Math.abs(d) <= SNAP && (bestY === null || Math.abs(d) < Math.abs(bestY))) bestY = d;
    };

    // Bildschirmrand
    tryX(-r.x);
    tryX(vw - (r.x + r.w));
    tryY(-r.y);
    tryY(vh - (r.y + r.h));

    // Andere Fenster: Kanten aneinander und bündig ausrichten
    for (const t of targets) {
      const nearV = r.y < t.y + t.h + SNAP && t.y < r.y + r.h + SNAP;
      const nearH = r.x < t.x + t.w + SNAP && t.x < r.x + r.w + SNAP;
      if (nearV) {
        tryX(t.x + t.w - r.x);
        tryX(t.x - (r.x + r.w));
        tryX(t.x - r.x);
        tryX(t.x + t.w - (r.x + r.w));
      }
      if (nearH) {
        tryY(t.y + t.h - r.y);
        tryY(t.y - (r.y + r.h));
        tryY(t.y - r.y);
        tryY(t.y + t.h - (r.y + r.h));
      }
    }
    return { dx: bestX || 0, dy: bestY || 0 };
  }

  /**
   * Magnet beim Größe-Ändern: Wie weit sollen rechte und untere Kante
   * verschoben werden, um an einer Fensterkante oder am Rand einzurasten?
   */
  function snapEdges(r, targets) {
    let bestR = null;
    let bestB = null;
    const tryR = (d) => {
      if (Math.abs(d) <= SNAP && (bestR === null || Math.abs(d) < Math.abs(bestR))) bestR = d;
    };
    const tryB = (d) => {
      if (Math.abs(d) <= SNAP && (bestB === null || Math.abs(d) < Math.abs(bestB))) bestB = d;
    };
    const right = r.x + r.w;
    const bottom = r.y + r.h;

    tryR(desktop.clientWidth - right);
    tryB(desktop.clientHeight - bottom);

    for (const t of targets) {
      const nearV = r.y < t.y + t.h + SNAP && t.y < bottom + SNAP;
      const nearH = r.x < t.x + t.w + SNAP && t.x < right + SNAP;
      if (nearV) {
        tryR(t.x - right); // an das Nachbarfenster heran
        tryR(t.x + t.w - right); // bündig mit dessen rechter Kante
      }
      if (nearH) {
        tryB(t.y - bottom);
        tryB(t.y + t.h - bottom);
      }
    }
    return { dw: bestR || 0, dh: bestB || 0 };
  }

  /**
   * Fenster, die unten (axis 'y') bzw. rechts (axis 'x') an `win` andocken –
   * auch über mehrere Ecken. Sie wandern beim Größe-Ändern mit.
   */
  function attachedBeyond(win, axis) {
    const t = 1;
    const visible = [...wins.values()].filter((w) => w.visible && w !== win);
    const chain = [win];
    for (let i = 0; i < chain.length; i++) {
      const a = chain[i].rect;
      for (const w of visible) {
        if (chain.includes(w)) continue;
        const b = w.rect;
        const hit =
          axis === 'y'
            ? Math.abs(a.y + a.h - b.y) <= t && a.x < b.x + b.w && b.x < a.x + a.w
            : Math.abs(a.x + a.w - b.x) <= t && a.y < b.y + b.h && b.y < a.y + a.h;
        if (hit) chain.push(w);
      }
    }
    return chain.slice(1).map((w) => ({ win: w, x: w.rect.x, y: w.rect.y }));
  }

  // ---------------------------------------------------------------------
  // Größe ändern
  // ---------------------------------------------------------------------

  function startResize(win, e) {
    if (!freeMode || e.button !== 0) return;
    e.preventDefault();
    e.stopPropagation();
    bringToFront(win);

    const handle = e.currentTarget;
    const sx = e.clientX;
    const sy = e.clientY;
    const sw = win.size.w;
    const sh = win.size.h;
    measure(win);
    // Rahmen: Unterschied zwischen eingestellter und tatsächlicher Größe.
    const extraW = win.rect.w - sw;
    const extraH = win.rect.h - sh;
    // Angedockte Fenster unten/rechts wandern mit und zählen nicht als Magnet.
    const below = attachedBeyond(win, 'y');
    const right = attachedBeyond(win, 'x');
    // Fenster → wandert nach unten (y) und/oder nach rechts (x) mit.
    const followers = new Map();
    for (const f of below) followers.set(f.win, { x: f.x, y: f.y, down: true, right: false });
    for (const f of right) {
      const e = followers.get(f.win) || { x: f.x, y: f.y, down: false, right: false };
      e.right = true;
      followers.set(f.win, e);
    }
    const others = [...wins.values()]
      .filter((w) => w !== win && w.visible && !followers.has(w))
      .map((w) => w.rect);
    capture(handle, e.pointerId);
    desktop.classList.add('is-resizing');

    const move = (ev) => {
      let w = Math.max(win.opts.minWidth, Math.round(sw + ev.clientX - sx));
      let h = Math.max(minHeightOf(win), Math.round(sh + ev.clientY - sy));
      // Shift gedrückt = frei, ohne Magnet.
      if (!ev.shiftKey) {
        const snapped = snapEdges({ x: win.rect.x, y: win.rect.y, w: w + extraW, h: h + extraH }, others);
        w = Math.max(win.opts.minWidth, w + snapped.dw);
        h = Math.max(minHeightOf(win), h + snapped.dh);
      }
      win.size.w = w;
      win.size.h = h;
      applySize(win);
      const dw = win.rect.w - (sw + extraW);
      const dh = win.rect.h - (sh + extraH);
      for (const [fw, f] of followers) {
        setPos(fw, f.x + (f.right ? dw : 0), f.y + (f.down ? dh : 0));
      }
    };
    const end = () => {
      handle.removeEventListener('pointermove', move);
      handle.removeEventListener('pointerup', end);
      handle.removeEventListener('pointercancel', end);
      desktop.classList.remove('is-resizing');
      save();
    };
    handle.addEventListener('pointermove', move);
    handle.addEventListener('pointerup', end);
    handle.addEventListener('pointercancel', end);
  }

  // ---------------------------------------------------------------------
  // Speichern
  // ---------------------------------------------------------------------

  function save() {
    for (const win of wins.values()) {
      const entry = Object.assign({}, saved[win.id], {
        visible: win.visible,
        minimized: win.minimized,
      });
      if (freeMode) {
        entry.x = win.rect.x;
        entry.y = win.rect.y;
      }
      if (win.size) {
        entry.w = win.size.w;
        entry.h = win.size.h;
      }
      saved[win.id] = entry;
    }
    Pegel.settings.set(STORE_KEY, saved);
  }

  Pegel.windows = Object.freeze({
    init,
    create,
    applyLayout,
    resetLayout,
    show,
    hide,
    toggle,
    toggleMinimize,
    isVisible,
    visibleRects,
  });
})(window.Pegel);
