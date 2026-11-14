/*
 * Modul: Skins (Aussehen von Pegel).
 *
 * Grundlage ist immer das Standard-Design (css/themes/default.css). Ein Skin
 * wird zusätzlich geladen und überschreibt nur die Farb-Variablen, die er
 * ändern will:
 *   - mitgelieferte Skins: css/skins/<id>.css
 *   - eigene Skins: CSS-Dateien im Skin-Ordner (liefert der Rust-Kern)
 *
 * Der Knopf mit der Farbpalette im Player öffnet die Auswahl (cmd:skin-menu).
 * Die Auswahl liegt innerhalb des Player-Fensters, weil außerhalb der
 * Fenster in der Desktop-App keine Klicks ankommen.
 *
 * Befehle:  cmd:skin-menu, cmd:skin <id>
 * Meldung:  skin:changed { id }   (z. B. für die Spektrum-Farben)
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  /** Mitgelieferte Skins – alle eigene Pegel-Designs. */
  const BUILTIN = [
    { id: 'graphit', name: 'Graphit (Standard)', file: null },
    { id: 'phosphor', name: 'Phosphor', file: 'css/skins/phosphor.css' },
    { id: 'kassette', name: 'Kassette', file: 'css/skins/kassette.css' },
    { id: 'polar', name: 'Polar (hell)', file: 'css/skins/polar.css' },
    { id: 'neon', name: 'Neon', file: 'css/skins/neon.css' },
    { id: 'tiefsee', name: 'Tiefsee', file: 'css/skins/tiefsee.css' },
    { id: 'kontrast', name: 'Hoher Kontrast', file: 'css/skins/kontrast.css' },
  ];
  const DEFAULT_ID = 'graphit';

  Pegel.modules.register({
    id: 'general.skins',
    type: 'general',
    name: 'Skins',

    start(ctx) {
      const { events, settings, windows, platform } = ctx;
      const available = () => platform && platform.available;

      let current = settings.get('skin', DEFAULT_ID) || DEFAULT_ID;
      let userSkins = []; // { id, name, css }

      // Zwei Plätze im <head>: Datei-Skin (link) und eigener Skin (style).
      const link = document.createElement('link');
      link.rel = 'stylesheet';
      link.id = 'pg-skin';
      const style = document.createElement('style');
      style.id = 'pg-skin-user';
      document.head.append(link, style);

      function changed() {
        // Ein Skin kann auch Schriften und Maße ändern – Fenster neu vermessen.
        windows.applyLayout();
        events.emit('skin:changed', { id: current });
      }

      /** Skin anwenden. Unbekannte ids → Standard. */
      function apply(id, { save = true } = {}) {
        const builtin = BUILTIN.find((s) => s.id === id);
        const user = userSkins.find((s) => s.id === id);
        if (!builtin && !user) id = DEFAULT_ID;
        current = id;
        if (save) settings.set('skin', id);

        if (user) {
          link.removeAttribute('href');
          style.textContent = user.css;
          requestAnimationFrame(changed);
        } else {
          style.textContent = '';
          const file = (builtin || BUILTIN[0]).file;
          if (file) {
            link.addEventListener('load', changed, { once: true });
            link.href = file;
          } else {
            link.removeAttribute('href');
            requestAnimationFrame(changed);
          }
        }
        renderMenu();
      }

      async function loadUserSkins() {
        if (!available()) return;
        try {
          userSkins = (await platform.invoke('skins_list')) || [];
        } catch (err) {
          console.error('[Pegel] Eigene Skins:', err);
          userSkins = [];
        }
        renderMenu();
      }

      // --- Auswahl im Player-Fenster ------------------------------------------------
      let menu = null;

      function host() {
        return document.querySelector('#pg-win-main .pg-window-body');
      }
      function menuButton() {
        return document.querySelector('#pg-win-main [data-cmd="skin-menu"]');
      }

      function item(label, onClick, { active = false, disabled = false } = {}) {
        const b = document.createElement('button');
        b.type = 'button';
        b.className = 'pg-menu-item' + (active ? ' is-active' : '');
        b.setAttribute('role', 'menuitemradio');
        b.setAttribute('aria-checked', String(active));
        b.textContent = (active ? '✓ ' : '') + label;
        b.disabled = disabled;
        b.addEventListener('click', onClick);
        return b;
      }

      function heading(text) {
        const d = document.createElement('div');
        d.className = 'pg-menu-heading';
        d.textContent = text;
        return d;
      }

      function renderMenu() {
        if (!menu) return;
        menu.replaceChildren(heading('Pegel-Skins'));
        for (const s of BUILTIN) {
          menu.append(item(s.name, () => apply(s.id), { active: s.id === current }));
        }
        menu.append(heading('Eigene Skins'));
        for (const s of userSkins) {
          menu.append(item(s.name, () => apply(s.id), { active: s.id === current }));
        }
        if (!userSkins.length) {
          const note = document.createElement('div');
          note.className = 'pg-menu-note';
          note.textContent = available()
            ? 'Noch keine. Im Skin-Ordner liegt eine Vorlage zum Kopieren und Anpassen.'
            : 'Eigene Skins gibt es nur in der Pegel-App.';
          menu.append(note);
        }
        const folder = item('Skin-Ordner öffnen …', openFolder, { disabled: !available() });
        folder.setAttribute('role', 'menuitem');
        const reload = item('Neu laden', reloadUser, { disabled: !available() });
        reload.setAttribute('role', 'menuitem');
        menu.append(folder, reload);
      }

      async function openFolder() {
        try {
          await platform.invoke('skins_open_folder');
          await loadUserSkins(); // die Vorlage ist jetzt da
        } catch (err) {
          console.error('[Pegel] Skin-Ordner:', err);
        }
      }

      async function reloadUser() {
        await loadUserSkins();
        // Eigenen Skin mit dem geänderten Inhalt neu anwenden.
        if (current.startsWith('eigen:')) apply(current, { save: false });
      }

      function openMenu() {
        const h = host();
        if (!h) return;
        if (!menu) {
          menu = document.createElement('div');
          menu.className = 'pg-menu pg-skin-menu';
          menu.setAttribute('role', 'menu');
          menu.setAttribute('aria-label', 'Skin wählen');
        }
        h.append(menu);
        menu.hidden = false;
        renderMenu();
        const b = menuButton();
        if (b) b.setAttribute('aria-expanded', 'true');
        loadUserSkins(); // neue Dateien im Skin-Ordner gleich mit anzeigen
      }

      function closeMenu() {
        if (!menu || menu.hidden) return;
        menu.hidden = true;
        const b = menuButton();
        if (b) b.setAttribute('aria-expanded', 'false');
      }

      const isOpen = () => menu && !menu.hidden;

      events.on('cmd:skin-menu', () => (isOpen() ? closeMenu() : openMenu()));
      events.on('cmd:skin', (id) => apply(id));
      document.addEventListener('pointerdown', (e) => {
        if (isOpen() && !e.target.closest('.pg-skin-menu, [data-cmd="skin-menu"]')) closeMenu();
      });
      document.addEventListener('keydown', (e) => {
        if (e.key === 'Escape') closeMenu();
      });
      events.on('window:changed', ({ id, minimized }) => {
        if (id === 'main' && minimized) closeMenu();
      });

      // --- Start ---------------------------------------------------------------
      // Mitgelieferten Skin sofort laden; ein eigener kommt, sobald der Kern bereit ist.
      if (BUILTIN.some((s) => s.id === current)) apply(current, { save: false });
      events.on('core:ready', async () => {
        await loadUserSkins();
        if (current.startsWith('eigen:')) apply(current, { save: false });
      });

      return {
        list: () => [...BUILTIN, ...userSkins].map(({ id, name }) => ({ id, name })),
        current: () => current,
        apply,
      };
    },
  });
})(window.Pegel);
