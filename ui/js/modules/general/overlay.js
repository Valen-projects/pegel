/*
 * Module: transparent program window (overlay).
 *
 * In the desktop app, the program window is transparent and borderless. This module
 *  - makes the background of the desktop area transparent,
 *  - reports the outlines of the visible Pegel windows to the Rust core after
 *    every change ("click mask"), so that clicks on empty areas go through to
 *    the desktop or other programs (open menus count as well),
 *  - quits Pegel on the command "cmd:quit",
 *  - sends Pegel with all its windows to the taskbar ("cmd:minimize-app").
 *
 * Without the Rust core (preview in the browser) it does nothing.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  Pegel.modules.register({
    id: 'general.overlay',
    type: 'general',
    name: 'Transparent program window',

    start(ctx) {
      const { platform, events, windows, config } = ctx;
      if (!platform || !platform.available) return {};

      document.documentElement.classList.add('pg-overlay');

      function sendRegions() {
        platform
          .invoke('set_hit_regions', { regions: [...windows.visibleRects(), ...(Pegel.menu ? Pegel.menu.rects() : [])] })
          .catch((err) => console.error(`[${config.appName}] Click mask could not be set:`, err));
      }

      events.on('windows:layout', sendRegions);
      events.on('app:ready', sendRegions);
      events.on('menu:layout', sendRegions); // an open menu extends beyond the windows

      // All Pegel windows are inside one program window – it is minimised as a whole.
      events.on('cmd:minimize-app', () => {
        platform.invoke('minimize_app').catch((err) => console.error(`[${config.appName}] Minimising failed:`, err));
      });

      events.on('cmd:quit', () => {
        platform.invoke('quit').catch((err) => console.error(`[${config.appName}] Quitting failed:`, err));
      });

      return { sendRegions };
    },
  });
})(window.Pegel);
