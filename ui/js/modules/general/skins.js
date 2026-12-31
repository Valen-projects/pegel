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
 * Der Knopf mit der Farbpalette im Player (im klassischen Player der Knopf
 * oben links in der Titelleiste) öffnet das Menü (cmd:skin-menu): ein
 * Aufklapp-Menü mit Untermenüs für Fenster, Skins und Größe.
 *
 * Befehle:  cmd:skin-menu, cmd:skin <id>, cmd:skin-import [Pfade] (ohne = Dateiauswahl)
 * Meldung:  skin:changed { id }   (z. B. für die Spektrum-Farben)
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t, i18n } = Pegel;

  /** Mitgelieferte Skins – alle eigene Pegel-Designs. */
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
          console.error('[Pegel] Eigene Skins:', err);
          userSkins = [];
        }
      }

      // --- Menü (Aufklapp-Menü mit Untermenüs, kernel/menu.js) -------------------
      const WINDOW_ITEMS = [
        ['playlist', t('Playlist')],
        ['equalizer', t('Equalizer')],
        ['library', t('Bibliothek')],
        ['info', t('Info & Anleitung')],
      ];

      /** Knopf, unter dem das Menü aufgeht (klassisch: Knopf oben links in der Titelleiste). */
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

      /** Klassische Skins einfügen (ohne Pfade: Dateiauswahl) und den ersten gleich anwenden. */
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

      let opening = false;
      async function toggleMenu() {
        if (Pegel.menu.isOpen() && Pegel.menu.owner() === 'skins') return Pegel.menu.close();
        if (opening) return;
        opening = true;
        try {
          await loadUserSkins(); // neue Dateien im Skin-Ordner gleich mit anzeigen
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
