/*
 * Modul: Info-Fenster (Anleitung, Lizenz, offizielle Quelle).
 *
 * Zeigt ganz oben den Hinweis "Pegel ist kostenlos" mit der offiziellen Quelle
 * und darunter die README. Die README ist beim Übersetzen fest ins Programm
 * eingebaut (Rust-Befehl "readme_text") und damit immer verfügbar.
 *
 * Beim allerersten Start öffnet sich das Fenster automatisch, danach nur noch
 * über den Schalter INFO im Player.
 *
 * WICHTIG: Dieses Fenster gehört zu den rechtlichen Hinweisen von Pegel
 * (GPL-3.0 Abschnitt 5 d und ZUSATZBEDINGUNGEN.md). Es muss in allen
 * Fassungen erhalten und erreichbar bleiben.
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  const SEEN_KEY = 'readmeSeen';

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
        title: 'Info',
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
          <strong>${esc(config.appName)} ist kostenlos.</strong>
          Offizielle Quelle:
          <a href="${esc(config.officialSource)}" data-link>${esc(config.officialSource)}</a>
        </div>
        <article class="pg-doc" data-ref="doc" tabindex="0" aria-label="Anleitung">
          <p class="pg-doc-loading">Anleitung wird geladen …</p>
        </article>
        <footer class="pg-info-footer">
          ${esc(config.appName)} ${esc(config.version)} · Lizenz: ${esc(config.license)} mit Zusatzbedingungen · © ${esc(config.author)}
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
        const link = e.target.closest('a[data-link]');
        if (!link) return;
        e.preventDefault();
        openLink(link.getAttribute('href'));
      });

      // --- README laden ----------------------------------------------------
      function showText(md) {
        doc.innerHTML = markdown.render(md);
      }

      if (platform && platform.available) {
        platform
          .invoke('readme_text')
          .then(showText)
          .catch((err) => {
            console.error(`[${config.appName}] README konnte nicht geladen werden:`, err);
            doc.innerHTML = '<p>Die Anleitung konnte nicht geladen werden.</p>';
          });
      } else {
        doc.innerHTML = `<p>In der Vorschau ohne Rust-Kern ist die Anleitung nicht verfügbar.
          Du findest sie in der Datei <code>README.md</code>.</p>`;
      }

      // --- Beim allerersten Start automatisch zeigen ----------------------
      events.on('app:ready', () => {
        if (!settings.get(SEEN_KEY, false)) {
          windows.show('info');
          settings.set(SEEN_KEY, true);
        }
      });

      return { open: () => windows.show('info') };
    },
  });
})(window.Pegel);
