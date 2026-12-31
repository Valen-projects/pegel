/*
 * Module: skins (appearance of Pegel).
 *
 * The basis is always the default design (css/themes/default.css). A skin is loaded in
 * addition and only overrides the colour variables it wants to change:
 *   - included skins: css/skins/<id>.css
 *   - the user's own skins: CSS files in the skin folder (provided by the Rust core)
 *   - classic skins (.wsz): drawn by the module general.classic-skin
 *
 * The button with the colour palette in the player (in the classic player the button at
 * the top left of the title bar) opens the menu (cmd:skin-menu): a dropdown menu with
 * submenus for windows, skins, language, settings and size.
 *
 * Commands: cmd:skin-menu, cmd:skin <id>, cmd:skin-import [paths] (without = file
 * dialog)
 * Message:  skin:changed { id }   (e.g. for the spectrum colours)
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t, i18n } = Pegel;

  /** Included skins – all original Pegel designs. */
  const BUILTIN = [
    { id: 'graphit', name: t('Graphit (Standard)'), file: null },
    { id: 'phosphor', name: 'Phosphor', file: 'css/skins/phosphor.css' },
    { id: 'kassette', name: t('Kassette'), file: 'css/skins/kassette.css' },
    { id: 'polar', name: t('Polar (hell)'), file: 'css/skins/polar.css' },
    { id: 'neon', name: 'Neon', file: 'css/skins/neon.css' },
    { id: 'tiefsee', name: t('Tiefsee'), file: 'css/skins/tiefsee.css' },
    { id: 'kontrast', name: t('Hoher Kontrast'), file: 'css/skins/kontrast.css' },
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

      // Two places in <head>: file skin (link) and the user's own skin (style).
      const link = document.createElement('link');
      link.rel = 'stylesheet';
      link.id = 'pg-skin';
      const style = document.createElement('style');
      style.id = 'pg-skin-user';
      document.head.append(link, style);

      function changed() {
        // A skin can also change fonts and sizes – measure the windows again.
        windows.applyLayout();
        events.emit('skin:changed', { id: current });
      }

      /** Apply a skin. Unknown ids → default. */
      function apply(id, { save = true } = {}) {
        const builtin = BUILTIN.find((s) => s.id === id);
        const user = userSkins.find((s) => s.id === id);
        if (!builtin && !user) id = DEFAULT_ID;
        current = id;
        if (save) settings.set('skin', id);

        if (user && user.kind === 'classic') {
          // Classic skin: the basic design stays, the player is drawn from the images.
          link.removeAttribute('href');
          style.textContent = '';
          events.emit('classic:apply', id);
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
      }

      async function loadUserSkins() {
        if (!available()) return;
        try {
          userSkins = (await platform.invoke('skins_list')) || [];
        } catch (err) {
          console.error('[Pegel] Own skins:', err);
          userSkins = [];
        }
      }

      // --- Menu (dropdown menu with submenus, kernel/menu.js) --------------------
      const WINDOW_ITEMS = [
        ['playlist', t('Playlist')],
        ['equalizer', t('Equalizer')],
        ['library', t('Bibliothek')],
        ['info', t('Info & Anleitung')],
      ];

      /** Button below which the menu opens (classic: button at the top left of the title bar). */
      function anchor() {
        return (
          (current.startsWith('klassisch:') && document.querySelector('#pg-win-main .pg-cl-options')) ||
          document.querySelector('#pg-win-main [data-cmd="skin-menu"]')
        );
      }

      const skinItem = (s) => ({ label: s.name, checked: s.id === current, onSelect: () => apply(s.id) });

      function menuItems() {
        const own = userSkins.filter((s) => s.kind !== 'classic');
        const classic = userSkins.filter((s) => s.kind === 'classic');
        const isClassic = current.startsWith('klassisch:');
        const updates = Pegel.modules.get('general.updates');
        const update = updates && updates.pending();
        const items = [
          update && { label: t('Update auf Version {version} installieren', { version: update.version }), onSelect: () => updates.install() },
          update && { separator: true },
          {
            label: t('Fenster'),
            submenu: WINDOW_ITEMS.map(([id, label]) => ({
              label,
              checked: windows.isVisible(id),
              onSelect: () => events.emit('cmd:toggle-window', id),
            })),
          },
          { separator: true },
          { label: t('Pegel-Skins'), submenu: BUILTIN.map(skinItem) },
          {
            label: t('Eigene Skins'),
            submenu: [
              ...own.map(skinItem),
              own.length ? null : { note: available() ? t('Noch keine. Im Skin-Ordner liegt eine Vorlage zum Kopieren und Anpassen.') : t('Eigene Skins gibt es nur in der Pegel-App.') },
              { separator: true },
              { label: t('Skin-Ordner öffnen …'), disabled: !available(), onSelect: openFolder },
              { label: t('Neu laden'), disabled: !available(), onSelect: reloadUser },
            ],
          },
          {
            label: t('Klassische Skins (.wsz)'),
            submenu: [
              ...classic.map(skinItem),
              classic.length ? null : { note: t('Noch keine eingefügt.') },
              { separator: true },
              { label: t('Klassischen Skin einfügen …'), disabled: !available(), onSelect: () => importClassic() },
              { note: t('Pegel liefert keine klassischen Skins mit. Eigene .wsz-Dateien hier einfügen oder ins Pegel-Fenster ziehen.') },
            ],
          },
        ];
        if (isClassic) {
          const scale = classicModule() ? classicModule().scale() : 2;
          items.push({
            label: t('Größe'),
            submenu: [1, 2, 3].map((n) => ({
              label: `${n}×`,
              checked: n === scale,
              onSelect: () => events.emit('cmd:classic-scale', n),
            })),
          });
        }
        items.push({ separator: true }, {
          label: t('Sprache'),
          submenu: i18n.languages.map(({ id, name }) => ({
            label: name,
            checked: id === i18n.language,
            onSelect: () => i18n.setLanguage(id),
          })),
        });
        const media = Pegel.modules.get('general.media-keys');
        const pl = Pegel.modules.get('core.playlist');
        const player = Pegel.modules.get('core.player');
        if (media && media.available()) {
          items.push({
            label: t('Einstellungen'),
            submenu: [
              pl && {
                label: t('Beim Start an der letzten Stelle fortsetzen'),
                checked: pl.resumeOnStart(),
                onSelect: () => pl.setResumeOnStart(!pl.resumeOnStart()),
              },
              {
                label: t('Pausieren, wenn ein anderes Programm abspielt'),
                checked: media.autoPause(),
                onSelect: () => media.setAutoPause(!media.autoPause()),
              },
              { note: t('Z. B. ein Video im Browser. Ist es aus oder angehalten, spielt Pegel weiter.') },
              updates && updates.supported() && {
                label: t('Beim Start nach Updates suchen'),
                checked: updates.searching(),
                onSelect: () => updates.setSearching(!updates.searching()),
              },
              player && { separator: true },
              player && {
                label: t('Gleiche Lautstärke'),
                submenu: () => [
                  ...[
                    ['auto', t('Automatisch')],
                    ['track', t('Jeder Titel gleich laut')],
                    ['album', t('Jedes Album gleich laut')],
                    ['off', t('Aus')],
                  ].map(([mode, label]) => ({
                    label,
                    checked: player.getReplayGain() === mode,
                    onSelect: () => player.setReplayGain(mode),
                  })),
                  { note: t('Nutzt die ReplayGain-Angaben in den Musikdateien. Automatisch: ganze Alben bleiben in sich stimmig, bei Zufall gilt jeder Titel für sich.') },
                ],
              },
            ],
          });
        }
        return items;
      }

      function classicModule() {
        try {
          return Pegel.modules.get ? Pegel.modules.get('general.classic-skin') : null;
        } catch {
          return null;
        }
      }

      /** Add classic skins (without paths: file dialog) and apply the first one right away. */
      async function importClassic(paths) {
        if (!available()) return;
        try {
          const report = await platform.invoke('skins_import_classic', { paths: paths || null });
          await loadUserSkins();
          if (report.imported.length) {
            apply(report.imported[0]);
            events.emit('playlist:notice', { message: t('Skin eingefügt: {name}', { name: (userSkins.find((s) => s.id === report.imported[0]) || {}).name || '' }) });
          }
          if (report.errors.length) events.emit('playlist:notice', { message: t('Kein Skin: {e}', { e: report.errors.join('; ') }) });
        } catch (err) {
          console.error('[Pegel] Adding a skin:', err);
        }
      }
      events.on('cmd:skin-import', (paths) => importClassic(Array.isArray(paths) ? paths : null));

      async function openFolder() {
        try {
          await platform.invoke('skins_open_folder');
          await loadUserSkins(); // the template exists now
        } catch (err) {
          console.error('[Pegel] Skin folder:', err);
        }
      }

      async function reloadUser() {
        await loadUserSkins();
        // Apply the user's own skin again with the changed content.
        if (current.startsWith('eigen:')) apply(current, { save: false });
      }

      let opening = false;
      async function toggleMenu() {
        if (Pegel.menu.isOpen() && Pegel.menu.owner() === 'skins') return Pegel.menu.close();
        if (opening) return;
        opening = true;
        try {
          await loadUserSkins(); // also show new files in the skin folder right away
        } finally {
          opening = false;
        }
        Pegel.menu.open(anchor(), menuItems(), 'skins');
      }

      events.on('cmd:skin-menu', toggleMenu);
      events.on('cmd:skin', (id) => apply(id));
      events.on('window:changed', ({ id, minimized }) => {
        if (id === 'main' && minimized && Pegel.menu.owner() === 'skins') Pegel.menu.close();
      });

      // --- Start ---------------------------------------------------------------
      // Load an included skin immediately; the user's own follows once the core is ready.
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
