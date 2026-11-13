# Pegel

Ein kompakter, schneller Open-Source-Musikplayer im Geist der klassischen Desktop-Player der späten 90er: Hauptfenster mit Leuchtanzeige und Lauftext, Playlist und Spektrum-Visualisierung, in einem eigenen, modernen und gut lesbaren Retro-Design.

> **Status:** frühe Entwicklung (v0.1). Die Oberfläche und das Fenster-System stehen, die Wiedergabe wird gerade gebaut.

## Fenster

Player, Equalizer, Playlist und Bibliothek sind eigenständige Fenster:

- **Verschieben:** an der Titelleiste ziehen. Fenster rasten magnetisch aneinander und am Bildschirmrand ein.
- **Mitnehmen:** Verschiebst du den Player, wandern alle angedockten Fenster mit.
- **Ein-/Ausblenden:** mit den Schaltern **EQ**, **PL** und **BIB** im Player oder mit **×** in der Titelleiste.
- **Minimieren:** mit **–** oder einem Doppelklick auf die Titelleiste. Der Player lässt sich nur minimieren, nicht ausblenden.
- **Größe ändern:** Playlist und Bibliothek am Griff unten rechts.
- **Zurücksetzen:** der Knopf ↺ im Player stellt die Standard-Anordnung wieder her.

Positionen und Sichtbarkeit werden im Browser gespeichert.

## Starten

Es gibt keinen Server und keinen Build-Schritt.

1. Repository herunterladen oder klonen.
2. `index.html` im Browser öffnen (Doppelklick oder in ein Browserfenster ziehen).

Getestet unter Linux mit **Firefox** und **Chromium**.

## Aufbau

Pegel ist modular aufgebaut. Ein kleiner Kern (`js/kernel/`) verwaltet Module, die sich selbst anmelden. Das sind Fenster, Audio-Engine, Musikquellen, Visualisierungen und Tastenkürzel (`js/modules/`). Die Module sprechen über Nachrichten miteinander und lassen sich deshalb einzeln austauschen oder ergänzen.

| Pfad | Inhalt |
|---|---|
| `js/config.js` | zentrale Einstellungen (Name, Version, Formate) |
| `js/kernel/` | Kern: Nachrichtenbus, Modul-Verwaltung, Fenster-Manager, Einstellungen, UI-Helfer |
| `js/modules/` | alle Module |
| `css/base.css` | Aufbau der Oberfläche (ohne Farben) |
| `css/themes/` | Designs. Alle Farben und Schriften sind Variablen. |

## Geplant

- Equalizer (das Fenster gibt es schon, die Funktion folgt)
- Bibliothek mit Sortierung nach Interpret, Album und Genre (das Fenster gibt es schon)
- Skin-System (eigene Designs laden)
- Weitere Musikquellen: Jellyfin, Navidrome
- Desktop-App (modular, Plugins als eigene Dateien)

## Lizenz

[GPL-3.0-or-later](LICENSE). Du darfst Pegel frei nutzen, verändern und weitergeben. Veränderte Versionen müssen aber ebenfalls unter der GPL mit offenem Quellcode weitergegeben werden.

Pegel ist ein eigenständiges Projekt. Es steht in keiner Verbindung zu anderen Musikplayern und verwendet keine fremden Namen, Logos oder Grafiken.
