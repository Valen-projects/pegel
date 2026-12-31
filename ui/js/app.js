/*
 * Starts the app.
 *
 * Sets name and theme, builds the "ctx" (toolbox for modules) and starts all registered
 * modules.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { config, events, modules, settings, ui, windows } = Pegel;

  // Take the name from the central configuration.
  document.title = config.appName;

  // Load the theme (basis of the skin system). Only reload it if a different theme is set –
  // otherwise the windows would briefly be measured without a design.
  const themeLink = document.getElementById('pg-theme');
  const themeHref = `css/themes/${config.theme}.css`;
  if (themeLink && themeLink.getAttribute('href') !== themeHref) {
    themeLink.href = themeHref;
    themeLink.addEventListener('load', () => windows.applyLayout(), { once: true });
  }

  const desktop = document.getElementById('pg-desktop');
  windows.init(desktop);

  const ctx = {
    config,
    events,
    modules,
    settings,
    ui,
    windows, // Window manager: create, show and hide windows
    platform: Pegel.platform || null, // Functions of the browser or the desktop app
    desktop,
  };

  function start() {
    modules.startAll(ctx);
    windows.applyLayout(); // Place the windows at their saved or default positions
    events.emit('app:ready', ctx);
  }

  if (ctx.platform && ctx.platform.available) {
    // Tell the Rust core the language first of all: the modules fetch texts from it right at
    // startup (e.g. the manual in the info window).
    ctx.platform
      .invoke('set_language', { id: Pegel.i18n.language })
      .catch((err) => console.error(`[${config.appName}] Language not applied:`, err))
      .then(start)
      // Check the connection to the Rust core and report it.
      .then(() => ctx.platform.invoke('core_info'))
      .then((info) => events.emit('core:ready', info))
      .catch((err) => {
        console.error(`[${config.appName}] Rust core is not responding:`, err);
        events.emit('core:missing', err);
      });
  } else {
    start();
    events.emit('core:missing', null);
  }
})(window.Pegel);
