/*
 * Modul: Skins (Aussehen von Pegel).
 *
 * Grundlage ist immer das Standard-Design (css/themes/default.css). Ein Skin
 * wird zusätzlich geladen und überschreibt nur die Farb-Variablen, die er
 * ändern will:
 *   - mitgelieferte Skins: css/skins/<id>.css
 *   - eigene Skins: CSS-Dateien im Skin-Ordner (liefert der Rust-Kern)
 *   - klassische Skins (.wsz): zeichnet das Modul general.classic-skin
 *
 * Der Knopf mit der Farbpalette im Player öffnet die Auswahl (cmd:skin-menu).
 * Die Auswahl liegt innerhalb des Player-Fensters, weil außerhalb der
 * Fenster in der Desktop-App keine Klicks ankommen.
 *
 * Befehle:  cmd:skin-menu, cmd:skin <id>, cmd:skin-import [Pfade] (ohne = Dateiauswahl)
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
      let userSkins = []; // { id, name, kind: 'css' | 'classic', css }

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

        if (user && user.kind === 'classic') {
          // Klassischer Skin: Grund-Design bleibt, der Player wird aus den Bildern gezeichnet.
          link.removeAttribute('href');
          style.textContent = '';
          events.emit('classic:apply', id);
          renderMenu();
          return;
        }
        events.emit('classic:off');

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
        menu.replaceChildren();
        if (current.startsWith('klassisch:')) {
          // Der klassische Player hat keine BIB/INFO-Knöpfe – darum hier.
          menu.append(heading('Fenster'));
          for (const [id, label] of [['playlist', 'Playlist'], ['equalizer', 'Equalizer'], ['library', 'Bibliothek'], ['info', 'Info & Anleitung']]) {
            const b = item(label, () => {
              events.emit('cmd:toggle-window', id);
              renderMenu();
            }, { active: windows.isVisible(id) });
            b.setAttribute('role', 'menuitemcheckbox');
            menu.append(b);
          }
        }
        menu.append(heading('Pegel-Skins'));
        for (const s of BUILTIN) {
          menu.append(item(s.name, () => apply(s.id), { active: s.id === current }));
        }
        const own = userSkins.filter((s) => s.kind !== 'classic');
        const classic = userSkins.filter((s) => s.kind === 'classic');
        menu.append(heading('Eigene Skins'));
        for (const s of own) {
          menu.append(item(s.name, () => apply(s.id), { active: s.id === current }));
        }
        if (!own.length) {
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

        menu.append(heading('Klassische Skins (.wsz)'));
        for (const s of classic) {
          menu.append(item(s.name, () => apply(s.id), { active: s.id === current }));
        }
        const add = item('Klassischen Skin einfügen …', () => importClassic(), { disabled: !available() });
        add.setAttribute('role', 'menuitem');
        menu.append(add);
        if (current.startsWith('klassisch:')) {
          const scale = classicModule() ? classicModule().scale() : 2;
          for (const n of [1, 2, 3]) {
            const b = item(`Größe ${n}×`, () => {
              events.emit('cmd:classic-scale', n);
              renderMenu();
            }, { active: n === scale });
            menu.append(b);
          }
        }
        const note = document.createElement('div');
        note.className = 'pg-menu-note';
        note.textContent = 'Pegel liefert keine klassischen Skins mit. Eigene .wsz-Dateien hier einfügen oder ins Pegel-Fenster ziehen.';
        menu.append(note);
      }

      function classicModule() {
        try {
          return Pegel.modules.get ? Pegel.modules.get('general.classic-skin') : null;
        } catch {
          return null;
        }
      }

      /** Klassische Skins einfügen (ohne Pfade: Dateiauswahl) und den ersten gleich anwenden. */
      async function importClassic(paths) {
        if (!available()) return;
        try {
          const report = await platform.invoke('skins_import_classic', { paths: paths || null });
          await loadUserSkins();
          if (report.imported.length) {
            apply(report.imported[0]);
            events.emit('playlist:notice', { message: `Skin eingefügt: ${(userSkins.find((s) => s.id === report.imported[0]) || {}).name || ''}` });
          }
          if (report.errors.length) events.emit('playlist:notice', { message: `Kein Skin: ${report.errors.join('; ')}` });
        } catch (err) {
          console.error('[Pegel] Skin einfügen:', err);
        }
      }
      events.on('cmd:skin-import', (paths) => importClassic(Array.isArray(paths) ? paths : null));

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
        if (current.startsWith('eigen:') || current.startsWith('klassisch:')) apply(current, { save: false });
      });

      return {
        list: () => [...BUILTIN, ...userSkins].map(({ id, name }) => ({ id, name })),
        current: () => current,
        apply,
      };
    },
  });
})(window.Pegel);
