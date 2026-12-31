/*
 * Kernel: dropdown menu with submenus.
 *
 * The menu lies above everything and may extend beyond the Pegel windows. In the desktop
 * app, the overlay module reports its area as clickable (event "menu:layout", areas
 * through Pegel.menu.rects()).
 *
 * Entries:
 *   { label, onSelect }                 normal entry
 *   { label, checked: true|false }      with a check mark (together with onSelect)
 *   { label, submenu: [ … ] }           opens a submenu (▸)
 *   { label, disabled: true }           greyed out
 *   { note: 'Text' }                    note, not clickable
 *   { heading: 'Text' }                 small heading
 *   { input: { placeholder, value, button, onSubmit(text) } }
 *                                       input field with a button (e.g. save a name);
 *                                       onSubmit returns an error text or nothing
 *   { separator: true }                 separator line
 *
 * Operation: mouse (submenus open on hover or click) and keyboard (arrow keys, Enter,
 * Escape).
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const HOVER_DELAY = 160; // ms until a submenu opens on hover
  const MARGIN = 4; // Distance to the edge of the screen

  let levels = []; // [{ el, items, buttons, row }]
  let anchor = null;
  let owner = null;
  let hoverTimer = null;

  function emitLayout() {
    Pegel.events.emit('menu:layout');
  }

  function isOpen() {
    return levels.length > 0;
  }

  function close() {
    if (!isOpen()) return;
    clearTimeout(hoverTimer);
    levels.forEach((l) => l.el.remove());
    levels = [];
    if (anchor) {
      anchor.setAttribute('aria-expanded', 'false');
      anchor.classList.remove('is-menu-open');
    }
    anchor = null;
    owner = null;
    emitLayout();
  }

  /** Close submenus from depth `depth` on. */
  function closeFrom(depth) {
    while (levels.length > depth) {
      const l = levels.pop();
      l.el.remove();
      if (l.row) l.row.classList.remove('is-open');
    }
    emitLayout();
  }

  function build(items, depth) {
    const el = document.createElement('div');
    el.className = 'pg-popmenu';
    el.setAttribute('role', 'menu');
    const buttons = [];
    items.forEach((it) => {
      if (!it) return;
      if (it.separator) {
        const s = document.createElement('div');
        s.className = 'pg-popmenu-sep';
        s.setAttribute('role', 'separator');
        el.append(s);
        return;
      }
      if (it.input) {
        el.append(inputRow(it.input));
        return;
      }
      if (it.heading) {
        const h = document.createElement('div');
        h.className = 'pg-popmenu-heading';
        h.textContent = it.heading;
        el.append(h);
        return;
      }
      if (it.note) {
        const n = document.createElement('div');
        n.className = 'pg-popmenu-note';
        n.textContent = it.note;
        el.append(n);
        return;
      }
      const b = document.createElement('button');
      b.type = 'button';
      b.className = 'pg-popmenu-item';
      b.disabled = Boolean(it.disabled);
      const hasCheck = typeof it.checked === 'boolean';
      b.setAttribute('role', hasCheck ? 'menuitemcheckbox' : 'menuitem');
      if (hasCheck) b.setAttribute('aria-checked', String(it.checked));
      if (it.submenu) b.setAttribute('aria-haspopup', 'menu');
      b.innerHTML = '<span class="pg-popmenu-check"></span><span class="pg-popmenu-label"></span><span class="pg-popmenu-arrow"></span>';
      b.children[0].textContent = it.checked ? '✓' : '';
      b.children[1].textContent = it.label;
      b.children[2].textContent = it.submenu ? '▸' : '';
      if (it.checked) b.classList.add('is-checked');

      b.addEventListener('pointerenter', () => {
        clearTimeout(hoverTimer);
        b.focus({ preventScroll: true });
        hoverTimer = setTimeout(() => {
          if (it.submenu && !b.disabled) openSub(depth, b, it);
          else closeFrom(depth + 1);
        }, HOVER_DELAY);
      });
      b.addEventListener('click', () => activate(depth, b, it));
      el.append(b);
      buttons.push(b);
      b._item = it;
    });
    return { el, buttons };
  }

  function inputRow(o) {
    const form = document.createElement('form');
    form.className = 'pg-popmenu-form';
    const input = document.createElement('input');
    input.type = 'text';
    input.maxLength = 40;
    input.placeholder = o.placeholder || '';
    input.value = o.value || '';
    input.setAttribute('aria-label', o.placeholder || Pegel.t('Eingabe'));
    const btn = document.createElement('button');
    btn.type = 'submit';
    btn.className = 'pg-btn pg-btn-mini';
    btn.textContent = o.button || 'OK';
    form.append(input, btn);
    input.addEventListener('input', () => input.setCustomValidity(''));
    input.addEventListener('pointerenter', () => clearTimeout(hoverTimer));
    form.addEventListener('submit', (e) => {
      e.preventDefault();
      const text = input.value.trim();
      if (!text) return input.focus();
      const err = o.onSubmit ? o.onSubmit(text) : null;
      if (err) {
        input.setCustomValidity(err);
        input.reportValidity();
        return;
      }
      close();
    });
    return form;
  }

  function activate(depth, b, it) {
    if (b.disabled) return;
    if (it.submenu) {
      clearTimeout(hoverTimer);
      openSub(depth, b, it, true);
      return;
    }
    close();
    if (typeof it.onSelect === 'function') it.onSelect();
  }

  function subItems(it) {
    return typeof it.submenu === 'function' ? it.submenu() : it.submenu;
  }

  function openSub(depth, row, it, focusFirst) {
    if (levels[depth + 1] && levels[depth + 1].row === row) {
      if (focusFirst) focusIndex(depth + 1, 0);
      return;
    }
    closeFrom(depth + 1);
    const { el, buttons } = build(subItems(it), depth + 1);
    document.body.append(el);
    row.classList.add('is-open');
    levels.push({ el, buttons, row });
    placeBeside(el, row.getBoundingClientRect());
    if (focusFirst) focusIndex(depth + 1, 0);
    emitLayout();
  }

  function fit(el) {
    el.style.maxHeight = `${window.innerHeight - 2 * MARGIN}px`;
    return el.getBoundingClientRect();
  }

  /** Below the button (above if it does not fit), never beyond the edge of the screen. */
  function placeBelow(el, a) {
    const r = fit(el);
    let x = Math.min(a.left, window.innerWidth - r.width - MARGIN);
    let y = a.bottom + 1;
    if (y + r.height > window.innerHeight - MARGIN) {
      y = a.top - r.height - 1 >= MARGIN ? a.top - r.height - 1 : window.innerHeight - r.height - MARGIN;
    }
    el.style.left = `${Math.max(MARGIN, x)}px`;
    el.style.top = `${Math.max(MARGIN, y)}px`;
  }

  /** To the right of the entry (to the left if it does not fit). */
  function placeBeside(el, row) {
    const r = fit(el);
    let x = row.right - 2;
    if (x + r.width > window.innerWidth - MARGIN) x = row.left - r.width + 2;
    let y = row.top - 4;
    if (y + r.height > window.innerHeight - MARGIN) y = window.innerHeight - r.height - MARGIN;
    el.style.left = `${Math.max(MARGIN, x)}px`;
    el.style.top = `${Math.max(MARGIN, y)}px`;
  }

  function focusIndex(depth, i) {
    const l = levels[depth];
    if (!l) return;
    const usable = l.buttons.filter((b) => !b.disabled);
    if (!usable.length) return;
    const b = usable[(i + usable.length) % usable.length];
    b.focus({ preventScroll: false });
  }

  /**
   * Open a menu.
   * @param {Element} anchorEl  button below which the menu opens
   * @param {Array} items       entries (see above)
   * @param {string} [id]       who opened the menu (for toggle)
   */
  function open(anchorEl, items, id) {
    close();
    const { el, buttons } = build(items, 0);
    el.classList.add('is-root');
    document.body.append(el);
    levels = [{ el, buttons, row: null }];
    anchor = anchorEl || null;
    owner = id || null;
    const a = anchor ? anchor.getBoundingClientRect() : { left: 20, top: 20, bottom: 20 };
    placeBelow(el, a);
    if (anchor) {
      anchor.setAttribute('aria-expanded', 'true');
      anchor.classList.add('is-menu-open');
    }
    emitLayout();
  }

  /** Already open by the same owner → close, otherwise open. */
  function toggle(anchorEl, items, id) {
    if (isOpen() && owner === id) close();
    else open(anchorEl, typeof items === 'function' ? items() : items, id);
  }

  /** Areas of the open menus (for the click mask of the desktop app). */
  function rects() {
    return levels.map(({ el }) => {
      const r = el.getBoundingClientRect();
      const x = Math.floor(r.left);
      const y = Math.floor(r.top);
      return { x, y, width: Math.ceil(r.right) - x, height: Math.ceil(r.bottom) - y };
    });
  }

  // --- Closing & keyboard ------------------------------------------------------
  document.addEventListener(
    'pointerdown',
    (e) => {
      if (!isOpen()) return;
      if (e.target.closest('.pg-popmenu')) return;
      if (anchor && anchor.contains(e.target)) return; // the button itself toggles
      close();
    },
    true
  );
  window.addEventListener('blur', close); // Click on the desktop or another program
  window.addEventListener('resize', close);

  document.addEventListener(
    'keydown',
    (e) => {
      if (!isOpen()) return;
      if (e.target instanceof HTMLInputElement && e.key !== 'Escape') return; // Do not disturb typing
      const depth = levels.findIndex((l) => l.el.contains(document.activeElement));
      const l = levels[depth];
      const cur = l ? l.buttons.filter((b) => !b.disabled).indexOf(document.activeElement) : -1;
      switch (e.key) {
        case 'Escape':
          if (levels.length > 1) {
            const row = levels[levels.length - 1].row;
            closeFrom(levels.length - 1);
            if (row) row.focus();
          } else {
            const a = anchor;
            close();
            if (a) a.focus();
          }
          break;
        case 'ArrowDown':
          focusIndex(Math.max(0, depth), cur + 1);
          break;
        case 'ArrowUp':
          focusIndex(Math.max(0, depth), cur < 0 ? -1 : cur - 1);
          break;
        case 'ArrowRight':
          if (document.activeElement && document.activeElement._item && document.activeElement._item.submenu) {
            openSub(depth, document.activeElement, document.activeElement._item, true);
          }
          break;
        case 'ArrowLeft':
          if (depth > 0) {
            const row = levels[depth].row;
            closeFrom(depth);
            if (row) row.focus();
          }
          break;
        default:
          return;
      }
      e.preventDefault();
      e.stopPropagation();
    },
    true
  );

  Pegel.menu = Object.freeze({ open, toggle, close, isOpen, rects, owner: () => owner });
})(window.Pegel);
