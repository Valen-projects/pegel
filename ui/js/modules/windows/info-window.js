/*
 * Module: info window (manual, licence, official source).
 *
 * Shows the notice "Pegel is free of charge" with the official source at the very top,
 * below it the language selection and the README in the selected language. The README
 * is built into the program at compile time (Rust command "readme_text") and is
 * therefore always available.
 *
 * The window opens automatically at the very first start, afterwards only through the
 * INFO button in the player.
 *
 * This window shows the legal notices of Pegel (GPL-3.0, section 5 d).
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const { t, i18n } = Pegel;

  const SEEN_KEY = 'readmeSeen';
  const REOPEN_KEY = 'pegel-reopen-info';

  Pegel.modules.register({
    id: 'window.info',
    type: 'window',
    name: 'Info window',

    start(ctx) {
      const { windows, events, settings, config, platform } = ctx;
      const markdown = Pegel.markdown;
      const esc = markdown.escapeHtml;

      const win = windows.create({
        id: 'info',
        title: t('Info'),
        className: 'pg-info-window',
        placement: 'center',
        resizable: true,
        visible: false,
        rememberVisible: false, // always starts closed – except at the very first start
        defaultWidth: 620,
        defaultHeight: 560,
        minWidth: 340,
        minHeight: 220,
      });

      win.body.innerHTML = `
        <div class="pg-free-note" role="note">
          <strong>${esc(t('{name} ist kostenlos.', { name: config.appName }))}</strong>
          ${esc(t('Offizielle Quelle:'))}
          <a href="${esc(config.officialSource)}" data-link>${esc(config.officialSource)}</a>
        </div>
        <div class="pg-lang" role="group" aria-label="${esc(t('Sprache'))}">
          ${i18n.languages.map((l) => `<button class="pg-btn pg-btn-text" type="button" lang="${l.id}" data-lang="${l.id}" aria-pressed="${l.id === i18n.language}">${esc(l.name)}</button>`).join('')}
        </div>
        <article class="pg-doc" data-ref="doc" tabindex="0" aria-label="${esc(t('Anleitung'))}">
          <p class="pg-doc-loading">${esc(t('Anleitung wird geladen …'))}</p>
        </article>
        <footer class="pg-info-footer">
          ${esc(config.appName)} ${esc(config.version)} · ${esc(t('Lizenz'))}: ${esc(config.license)} · © ${esc(config.author)}
        </footer>
      `;

      const doc = win.body.querySelector('[data-ref="doc"]');

      // --- Links: never open in the player window but in the browser --------
      function openLink(href) {
        let url = href;
        // References to files in the project (e.g. LICENSE) → show them on the official page.
        if (!/^[a-z][a-z0-9+.-]*:/i.test(url)) {
          url = `${config.officialSource.replace(/\/$/, '')}/blob/main/${url.replace(/^\.?\//, '')}`;
        }
        if (!/^https?:\/\//i.test(url)) return; // ignore everything else (e.g. javascript:)
        if (platform && platform.available) {
          platform.invoke('open_link', { url }).catch((err) =>
            console.error(`[${config.appName}] Link could not be opened:`, err)
          );
        } else {
          window.open(url, '_blank', 'noopener');
        }
      }

      win.body.addEventListener('click', (e) => {
        const lang = e.target.closest('[data-lang]');
        if (lang) {
          i18n.setLanguage(lang.dataset.lang);
          return;
        }
        const link = e.target.closest('a[data-link]');
        if (!link) return;
        e.preventDefault();
        openLink(link.getAttribute('href'));
      });

      // --- Loading the README ----------------------------------------------
      function showText(md) {
        // Only the project page needs the line with the other languages – here the buttons
        // above serve that purpose.
        doc.innerHTML = markdown.render(md.replace(/^\[English\]\(README\.md\).*$/m, ''));
      }

      if (platform && platform.available) {
        platform
          .invoke('readme_text')
          .then(showText)
          .catch((err) => {
            console.error(`[${config.appName}] README could not be loaded:`, err);
            doc.innerHTML = `<p>${esc(t('Die Anleitung konnte nicht geladen werden.'))}</p>`;
          });
      } else {
        doc.innerHTML = `<p>${esc(t('In der Vorschau ohne Rust-Kern ist die Anleitung nicht verfügbar. Du findest sie in der Datei README.md.'))}</p>`;
      }

      // If the language is changed while the window is open, it should be open again after
      // reloading (only until Pegel quits).
      events.on('language:changing', () => {
        if (windows.isVisible('info')) sessionStorage.setItem(REOPEN_KEY, '1');
      });

      // --- Show automatically at the very first start ---------------------
      events.on('app:ready', () => {
        if (sessionStorage.getItem(REOPEN_KEY)) {
          sessionStorage.removeItem(REOPEN_KEY);
          windows.show('info');
        }
        if (!settings.get(SEEN_KEY, false)) {
          windows.show('info');
          settings.set(SEEN_KEY, true);
        }
      });

      return { open: () => windows.show('info') };
    },
  });
})(window.Pegel);
