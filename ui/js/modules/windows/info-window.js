/*
 * Modul: Info-Fenster (Anleitung, Lizenz, offizielle Quelle).
 *
 * Zeigt ganz oben den Hinweis "Pegel ist kostenlos" mit der offiziellen Quelle,
 * darunter die Sprach-Auswahl und die README in der gewählten Sprache. Die
 * README ist beim Übersetzen fest ins Programm eingebaut (Rust-Befehl
 * "readme_text") und damit immer verfügbar.
 *
 * Beim allerersten Start öffnet sich das Fenster automatisch, danach nur noch
 * über den Schalter INFO im Player.
 *
 * Dieses Fenster zeigt die rechtlichen Hinweise von Pegel (GPL-3.0, Abschnitt 5 d).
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
    name: 'Info-Fenster',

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
        rememberVisible: false, // startet immer geschlossen – außer beim allerersten Start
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

      // --- Links: nie im Player-Fenster öffnen, sondern im Browser ----------
      function openLink(href) {
        let url = href;
        // Verweise auf Dateien im Projekt (z. B. LICENSE) → auf der offiziellen Seite zeigen.
        if (!/^[a-z][a-z0-9+.-]*:/i.test(url)) {
          url = `${config.officialSource.replace(/\/$/, '')}/blob/main/${url.replace(/^\.?\//, '')}`;
        }
        if (!/^https?:\/\//i.test(url)) return; // alles andere (z. B. javascript:) ignorieren
        if (platform && platform.available) {
          platform.invoke('open_link', { url }).catch((err) =>
            console.error(`[${config.appName}] Link konnte nicht geöffnet werden:`, err)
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

      // --- README laden ----------------------------------------------------
      function showText(md) {
        // Die Zeile mit den anderen Sprachen braucht nur die Projektseite –
        // hier gibt es dafür die Knöpfe darüber.
        doc.innerHTML = markdown.render(md.replace(/^\[English\]\(README\.md\).*$/m, ''));
      }

      if (platform && platform.available) {
        platform
          .invoke('readme_text')
          .then(showText)
          .catch((err) => {
            console.error(`[${config.appName}] README konnte nicht geladen werden:`, err);
            doc.innerHTML = `<p>${esc(t('Die Anleitung konnte nicht geladen werden.'))}</p>`;
          });
      } else {
        doc.innerHTML = `<p>${esc(t('In der Vorschau ohne Rust-Kern ist die Anleitung nicht verfügbar. Du findest sie in der Datei README.md.'))}</p>`;
      }

      // Wird die Sprache gewechselt, während das Fenster offen ist, soll es das
      // nach dem Neuladen wieder sein (gilt nur bis zum Beenden).
      events.on('language:changing', () => {
        if (windows.isVisible('info')) sessionStorage.setItem(REOPEN_KEY, '1');
      });

      // --- Beim allerersten Start automatisch zeigen ----------------------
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
