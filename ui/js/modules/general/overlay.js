/*
 * Modul: Durchsichtiges Programmfenster (Overlay).
 *
 * In der Desktop-App ist das Programmfenster durchsichtig und randlos.
 * Dieses Modul
 *  - macht den Hintergrund der Arbeitsfläche durchsichtig,
 *  - meldet dem Rust-Kern nach jeder Änderung die Umrisse der sichtbaren
 *    Pegel-Fenster ("Klick-Maske"), damit Klicks auf leere Stellen zum
 *    Desktop bzw. zu anderen Programmen durchgehen (offene Menüs zählen mit),
 *  - beendet Pegel auf den Befehl "cmd:quit".
 *  - schickt Pegel samt aller Fenster in die Taskleiste ("cmd:minimize-app").
 *
 * Ohne Rust-Kern (Vorschau im Browser) tut es nichts.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  Pegel.modules.register({
    id: 'general.overlay',
    type: 'general',
    name: 'Durchsichtiges Programmfenster',

    start(ctx) {
      const { platform, events, windows, config } = ctx;
      if (!platform || !platform.available) return {};

      document.documentElement.classList.add('pg-overlay');

      function sendRegions() {
        platform
          .invoke('set_hit_regions', { regions: [...windows.visibleRects(), ...(Pegel.menu ? Pegel.menu.rects() : [])] })
          .catch((err) => console.error(`[${config.appName}] Klick-Maske konnte nicht gesetzt werden:`, err));
      }

      events.on('windows:layout', sendRegions);
      events.on('app:ready', sendRegions);
      events.on('menu:layout', sendRegions); // offenes Menü ragt über die Fenster hinaus

      // Alle Pegel-Fenster liegen in einem Programmfenster – das wird als Ganzes minimiert.
      events.on('cmd:minimize-app', () => {
        platform.invoke('minimize_app').catch((err) => console.error(`[${config.appName}] Minimieren fehlgeschlagen:`, err));
      });

      events.on('cmd:quit', () => {
        platform.invoke('quit').catch((err) => console.error(`[${config.appName}] Beenden fehlgeschlagen:`, err));
      });

      return { sendRegions };
    },
  });
})(window.Pegel);
