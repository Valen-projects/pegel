# Pegel

> **Pegel ist kostenlos.** Die offizielle Quelle ist **https://github.com/Valen-projects/pegel**.
> Falls du für Pegel bezahlt hast: Dort bekommst du ihn kostenlos.

Ein kompakter, schneller Open-Source-Musikplayer im Geist der klassischen Desktop-Player der späten 90er. Er hat ein Hauptfenster mit Leuchtanzeige und Lauftext, Equalizer, Playlist, Bibliothek und Spektrum-Visualisierung, in einem eigenen, modernen und gut lesbaren Retro-Design.

> **Status:** frühe Entwicklung (v0.1). Oberfläche, Fenster-System, Einlesen von Musikordnern, Wiedergabe mit Zufall und Wiederholen, Spektrum-Anzeige und Tastenkürzel funktionieren.

## Musik laden

Klicke im Player auf das **Ordner-Symbol** oder in der Playlist auf **Ordner** und wähle deinen Musikordner. Pegel durchsucht ihn samt Unterordnern nach **MP3, FLAC, OGG und M4A** und liest Titel, Interpret, Album und Länge aus. Fehlen diese Angaben, nimmt Pegel den Dateinamen (zum Beispiel „Interpret - Titel.mp3“). Versteckte Ordner werden übersprungen.

Pegel merkt sich den Ordner und lädt ihn beim nächsten Start automatisch.

## Abspielen

- **Doppelklick** auf einen Titel in der Playlist (oder auswählen und **Enter**) spielt ihn ab.
- **Play** startet den ausgewählten Titel bzw. setzt eine Pause fort. Läuft schon ein Titel, beginnt er von vorn.
- **Pause** hält an und setzt beim zweiten Klick fort. **Stop** hält an und springt an den Anfang.
- **Vor** springt zum nächsten Titel. **Zurück** springt an den Anfang des Titels, in den ersten 3 Sekunden zum vorherigen.
- Am **Fortschrittsbalken** springst du an eine Stelle im Titel, der **Lautstärkeregler** wird gespeichert.
- Nach dem Ende eines Titels geht es automatisch weiter. Dateien, die sich nicht abspielen lassen, werden übersprungen und in der Playlist durchgestrichen.

### Zufall und Wiederholen

- **Zufall** (Knopf mit den gekreuzten Pfeilen oder Taste **S**) mischt die Playlist wie einen Kartenstapel: Jeder Titel kommt einmal dran, bevor sich etwas wiederholt. **Zurück** führt zum Titel, der wirklich vorher lief.
- **Wiederholen** (Knopf mit dem Kreis-Pfeil oder Taste **R**) wechselt bei jedem Druck: **aus** → **ganze Playlist** → **nur dieser Titel** (am Knopf erscheint eine kleine **1**) → aus.
- Beide Einstellungen werden gespeichert.

### Tastenkürzel

| Taste | Wirkung |
|---|---|
| Leertaste | Play / Pause |
| ← → | 5 Sekunden zurück / vor |
| ↑ ↓ | lauter / leiser |
| Z (oder Y) · X · C · V · B | Zurück · Play · Pause · Stop · Vor |
| S | Zufall an/aus |
| R | Wiederholen umschalten |
| Enter | in der Playlist: ausgewählten Titel spielen |

In der Playlist wählen ↑ ↓ einen Titel aus. Beim Tippen in ein Eingabefeld sind die Kürzel aus.

## Spektrum-Anzeige

Unter der Zeit im Player tanzen während der Wiedergabe 20 Leuchtbalken: links die Bässe, rechts die Höhen. Die hellen Striche oben zeigen kurz die letzten Spitzen. Ein **Klick auf die Anzeige** schaltet sie aus und wieder ein. Ist sie aus oder der Player minimiert, rechnet Pegel das Spektrum gar nicht erst aus.

## Technik

- **Kern in Rust** (`crates/pegel-core`): Audio, Playlist und Musikquellen. Der Kern hat keine Oberfläche und kann deshalb später unverändert auch auf Android laufen.
- **Oberfläche in HTML, CSS und JavaScript** (`ui/`): Fenster-System, Design und Module.
- **[Tauri 2](https://tauri.app)** (`src-tauri/`) verbindet beides zu einer Desktop-App und unterstützt später auch Android.

## Starten (Linux)

Einmalig nötig: Rust (`rust`) und die Tauri-Abhängigkeiten. Unter Arch/CachyOS sind das `webkit2gtk-4.1`, `base-devel`, `librsvg`, `libappindicator-gtk3`, `gst-plugins-base` und `gst-plugins-good`.

```sh
./werkzeuge/startsymbol-einrichten.sh   # einmalig: legt "Pegel" im Anwendungsmenü an
./pegel-starten.sh                      # oder einfach das Startsymbol anklicken
```

Beim ersten Start wird Pegel übersetzt. Das dauert ein paar Minuten, danach startet es in Sekunden. Nach Code-Änderungen baut das Startskript automatisch neu.

Wird `ui/index.html` direkt im Browser geöffnet, sieht man nur eine Vorschau der Oberfläche. Ohne Rust-Kern spielt sie keine Musik.

## Fenster

Player, Equalizer, Playlist und Bibliothek sind eigenständige Fenster:

- **Verschieben:** an der Titelleiste ziehen. Fenster rasten magnetisch aneinander und am Rand ein.
- **Mitnehmen:** Verschiebst du den Player, wandern alle angedockten Fenster mit.
- **Ein-/Ausblenden:** mit den Schaltern **EQ**, **PL** und **BIB** im Player oder mit **×** in der Titelleiste.
- **Einklappen:** mit dem Strich oben in der Titelleiste oder einem Doppelklick auf die Titelleiste. Das Fenster schrumpft auf seine Titelleiste. Der Player lässt sich nur einklappen, nicht ausblenden.
- **In die Taskleiste:** der Knopf mit dem Strich unten im Player schickt Pegel mit allen Fenstern in die Taskleiste. Ein Klick auf Pegel in der Taskleiste holt alles zurück.
- **Größe ändern:** alle Fenster am Griff unten rechts. Im größeren Player wachsen Spektrum-Anzeige und Lauftext mit, im Equalizer werden die Regler länger. Kleiner als ihre Grundgröße werden Player und Equalizer nicht. Fenster, die unten oder rechts angedockt sind, rücken beim Vergrößern mit. Die Kanten rasten magnetisch an anderen Fenstern und am Bildschirmrand ein, so wird die Playlist z. B. leicht genau so breit wie der Player. Mit gedrückter **Shift**-Taste geht es ohne Magnet.
- **Zurücksetzen:** der Knopf ↺ im Player stellt die Standard-Anordnung wieder her.
- **Info:** der Schalter **INFO** im Player zeigt diese Anleitung. Beim allerersten Start öffnet sie sich automatisch.

Positionen und Sichtbarkeit werden gespeichert.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `crates/pegel-core/` | Rust-Kern: Audio, Playlist, Musikquellen |
| `src-tauri/` | Desktop-App: Fenster, Befehle zwischen Oberfläche und Kern, Symbol |
| `ui/js/config.js` | zentrale Einstellungen der Oberfläche (Name, Version, Formate) |
| `ui/js/kernel/` | Kern der Oberfläche: Nachrichtenbus, Modul-Verwaltung, Fenster-Manager, Einstellungen |
| `ui/js/platform/` | Brücke zum Rust-Kern |
| `ui/js/modules/` | alle Module (Fenster usw.) |
| `ui/css/base.css` | Aufbau der Oberfläche (ohne Farben) |
| `ui/css/themes/` | Designs. Alle Farben und Schriften sind Variablen. |
| `werkzeuge/` | Hilfsskripte |

Die Oberfläche ist modular aufgebaut. Ein kleiner Kern verwaltet Module, die sich selbst anmelden. Die Module sprechen über Nachrichten miteinander und lassen sich einzeln austauschen oder ergänzen.

## Geplant

- Equalizer (das Fenster gibt es schon, die Funktion folgt)
- Bibliothek mit Sortierung nach Interpret, Album und Genre (das Fenster gibt es schon)
- Skin-System für eigene Pegel-Designs
- optionales Modul zum Laden klassischer Skins im `.wsz`-Format (Pegel liefert selbst keine fremden Skins mit)
- weitere Musikquellen: Jellyfin, Navidrome
- Android-App mit angepasster Oberfläche

## Lizenz

[GPL-3.0-or-later](LICENSE) mit [Zusatzbedingungen](ZUSATZBEDINGUNGEN.md) nach Abschnitt 7.

- Du darfst Pegel frei nutzen, verändern und weitergeben. Veränderte Fassungen müssen ebenfalls unter der GPL mit offenem Quellcode weitergegeben werden.
- **Name und Logo „Pegel“** dürfen für veränderte oder verkaufte Fassungen nur mit Erlaubnis verwendet werden.
- Veränderte Fassungen müssen als verändert gekennzeichnet sein.
- Das Info-Fenster mit Lizenzhinweis und offizieller Quelle muss erhalten bleiben.

Pegel ist ein eigenständiges Projekt. Es steht in keiner Verbindung zu anderen Musikplayern und verwendet keine fremden Namen, Logos oder Grafiken.
