/*
 * Modul: Bibliothek-Fenster (Platzhalter).
 *
 * Zeigt schon den Aufbau der späteren Bibliothek: links Bereiche und Quellen,
 * rechts Suche und Titeltabelle. Die Funktion folgt später – dann auch mit
 * weiteren Quellen wie Jellyfin und Navidrome (eigene "source"-Module).
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */
(function (Pegel) {
  'use strict';

  Pegel.modules.register({
    id: 'window.library',
    type: 'window',
    name: 'Bibliothek-Fenster',

    start(ctx) {
      const { windows } = ctx;

      const win = windows.create({
        id: 'library',
        title: 'Bibliothek',
        className: 'pg-library',
        placement: 'side',
        resizable: true,
        defaultWidth: 560,
        defaultHeight: 420,
        minWidth: 380,
        minHeight: 200,
      });

      win.body.innerHTML = `
        <div class="pg-lib">
          <nav class="pg-lib-nav" aria-label="Bereiche der Bibliothek">
            <div class="pg-lib-group">Meine Musik</div>
            <ul>
              <li class="is-active">Alle Titel</li>
              <li>Interpreten</li>
              <li>Alben</li>
              <li>Genres</li>
              <li>Zuletzt gespielt</li>
            </ul>
            <div class="pg-lib-group">Quellen</div>
            <ul>
              <li>Lokaler Ordner</li>
              <li class="is-soon">Jellyfin <small>(bald)</small></li>
              <li class="is-soon">Navidrome <small>(bald)</small></li>
            </ul>
          </nav>
          <div class="pg-lib-main">
            <label class="pg-lib-search">
              <span>Suche</span>
              <input class="pg-input" type="search" disabled placeholder="Interpret, Album oder Titel …">
            </label>
            <div class="pg-lib-table" role="table" aria-label="Titel der Bibliothek">
              <div class="pg-lib-head" role="row">
                <span role="columnheader">Interpret</span>
                <span role="columnheader">Album</span>
                <span role="columnheader">Nr.</span>
                <span role="columnheader">Titel</span>
                <span role="columnheader">Länge</span>
              </div>
              <p class="pg-lib-empty">Die Bibliothek folgt in einer späteren Version.<br>
                Bis dahin lädst du Musik über „Ordner“ in der Playlist.</p>
            </div>
          </div>
        </div>
      `;

      return {};
    },
  });
})(window.Pegel);
