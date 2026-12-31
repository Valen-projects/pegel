# Pegel

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md)

> **Pegel ist kostenlos.** Die offizielle Quelle ist **https://github.com/Valen-projects/pegel**.
> Falls du für Pegel bezahlt hast: Dort bekommst du ihn kostenlos.

Ein kompakter, schneller Open-Source-Musikplayer im Geist der klassischen Desktop-Player der späten 90er: ein Player mit Leuchtanzeige, Lauftext und Spektrum-Balken, dazu Playlist, Equalizer und Bibliothek als eigenständige Fenster, die sich frei anordnen und aneinander andocken lassen. Das Design ist eigenständig, modern und gut lesbar.

![Pegel mit Player, Equalizer, Playlist und Bibliothek](bilder/pegel-de.png)

> **Version 0.2.0** – die erste veröffentlichte Fassung. Entwickelt und getestet unter **Linux**. Das **Windows-Paket ist noch ungetestet** – Rückmeldungen sind willkommen.

## Herunterladen und installieren

Alle Pakete gibt es kostenlos unter **[Releases](https://github.com/Valen-projects/pegel/releases/latest)**.

### Linux

- **AppImage** – eine einzige Datei ohne Installation: ausführbar machen (`chmod +x Pegel_*.AppImage` oder im Dateimanager unter „Eigenschaften“) und starten.
- **.deb** für Debian 12, Ubuntu 22.04, Linux Mint 21 und neuere Fassungen.
- **.rpm** für Fedora, openSUSE und ähnliche.

Für Opus, WMA und Jellyfin braucht Pegel zusätzlich das Programm **FFmpeg** (Paket `ffmpeg`), das meist schon installiert ist.

### Windows (ungetestet)

`Pegel_…_x64-setup.exe` ist für Windows 10 und 11 (64 Bit) gedacht und braucht keine Administrator-Rechte. FFmpeg ist enthalten. **Diese Fassung wurde bisher nur gebaut, aber noch auf keinem Windows-Rechner ausprobiert.** Lässt sich etwas nicht anklicken, weil Pegel im Weg ist: mit **Alt+F4** oder über den Task-Manager beenden.

Windows warnt vermutlich vor einem unbekannten Herausgeber, weil das Programm nicht kostenpflichtig signiert ist. Lade Pegel deshalb nur von der offiziellen Quelle oben. Ob es klappt oder nicht: Schreib es bitte in die [Issues](https://github.com/Valen-projects/pegel/issues).

### Sprache

Pegel gibt es auf **Englisch, Deutsch, Spanisch und Französisch**. Beim allerersten Start ist Englisch eingestellt. Umstellen: oben im Info-Fenster oder im Menü (Paletten-Knopf) → **Sprache (Language)**. Pegel merkt sich die Wahl, auch über Updates hinweg. Die Musik läuft beim Umstellen weiter.

### Updates

Das **AppImage** kann sich selbst aktualisieren. Kurz nach dem Start fragt Pegel bei GitHub nach einer neuen Version. Gibt es eine, erscheint ein Hinweis in der Anzeige und oben im Menü **Update auf Version … installieren**. Erst dann lädt Pegel sie, prüft die digitale Unterschrift und startet neu. Die Suche lässt sich abschalten: Menü → **Einstellungen** → **Beim Start nach Updates suchen**. Alle anderen Pakete aktualisiert man, indem man die neue Fassung drüber installiert.

### Fehler melden

Fehler und Wünsche bitte in die [Issues](https://github.com/Valen-projects/pegel/issues) schreiben: welches System, welches Paket, was du gemacht hast und was passiert ist.

### Selbst bauen (Linux)

Einmalig nötig: Rust und die Tauri-Abhängigkeiten. Unter Arch/CachyOS:

```sh
sudo pacman -S --needed rust base-devel webkit2gtk-4.1 librsvg libappindicator-gtk3 gst-plugins-base gst-plugins-good
```

Dann im Pegel-Ordner:

```sh
./werkzeuge/installieren.sh             # bauen und installieren – auch zum Aktualisieren
./werkzeuge/installieren.sh --entfernen # wieder entfernen
```

Das Bauen dauert einige Minuten. Danach ist **Pegel** im Anwendungsmenü zu finden. Installiert wird nur für deinen Benutzer (`~/.local/bin/pegel`), ohne Administrator-Rechte. Deine Einstellungen bleiben beim Aktualisieren und Entfernen erhalten.

## Musik laden und Playlist

Klicke im Player auf das **Ordner-Symbol** und wähle deinen Musikordner. Pegel durchsucht ihn samt Unterordnern nach **MP3, FLAC, OGG, M4A (AAC und ALAC), WAV, AIFF, Opus und WMA** und liest Titel, Interpret, Album und Länge aus. Fehlen diese Angaben, nimmt Pegel den Dateinamen (zum Beispiel „Interpret - Titel.mp3“). Versteckte Ordner werden übersprungen.

**Pegel merkt sich die Playlist** samt allen Änderungen und lädt sie beim nächsten Start wieder. Dateien, die es inzwischen nicht mehr gibt, werden dabei aussortiert.

In der Playlist:

- **+ Hinzufügen:** Dateien oder Ordner ans Ende anhängen. Oder die Liste ersetzen: Ordner öffnen bzw. eine Playlist-Datei (M3U) öffnen.
- **Hineinziehen:** Dateien und Ordner aus dem Dateimanager in die Playlist ziehen. Sie landen genau dort, wo du sie loslässt. Auf dem Player losgelassen, kommen sie ans Ende und spielen sofort.
- **Auswählen:** Klick wählt einen Titel, **Strg**+Klick fügt einzelne hinzu, **Shift**+Klick wählt einen Bereich, **Strg+A** alle.
- **Umsortieren:** ausgewählte Titel mit der Maus an eine neue Stelle ziehen. Eine Linie zeigt, wo sie landen.
- **− Entfernen:** die Auswahl entfernen (auch mit der Taste **Entf**), alle außer der Auswahl, nicht abspielbare Titel oder die ganze Liste.
- **Liste:** als Playlist-Datei (M3U) speichern, nach Interpret, Titel, Album oder Ordner sortieren, Reihenfolge umkehren.
- **Suchen:** ins Suchfeld oben tippen (oder **Strg+F**). Die Liste zeigt nur noch passende Titel. **Enter** spielt den ersten Treffer, **Esc** leert die Suche.

Die Musik läuft beim Bearbeiten weiter. Entfernst du den laufenden Titel, spielt er zu Ende, danach geht es mit dem Titel weiter, der jetzt an seiner Stelle steht.

## Abspielen

- **Doppelklick** auf einen Titel in der Playlist (oder auswählen und **Enter**) spielt ihn ab.
- **Play** startet den ausgewählten Titel bzw. setzt eine Pause fort. Läuft schon ein Titel, beginnt er von vorn.
- **Pause** hält an und setzt beim zweiten Klick fort. **Stop** hält an und springt an den Anfang.
- **Vor** springt zum nächsten Titel. **Zurück** springt an den Anfang des Titels, in den ersten 3 Sekunden zum vorherigen.
- Am **Fortschrittsbalken** springst du an eine Stelle im Titel, der **Lautstärkeregler** wird gespeichert.
- Nach dem Ende eines Titels geht es automatisch weiter. Dateien, die sich nicht abspielen lassen, werden übersprungen und in der Playlist durchgestrichen.
- **Weiterspielen, wo du aufgehört hast:** Pegel merkt sich den Titel und die Stelle. Nach dem nächsten Start steht der Titel pausiert an dieser Stelle bereit – **Play** spielt dort weiter. (Es startet nichts von selbst.) Abschalten: Menü → **Einstellungen** → **Beim Start an der letzten Stelle fortsetzen**.
- **Opus und WMA** spielt Pegel über das Programm **FFmpeg** ab, das unter Linux meist schon installiert ist (sonst Paket `ffmpeg` installieren) und unter Windows mitgeliefert wird. Fehlt es, sagt Pegel das beim Abspielen.
- **Klangqualität:** Verlustfreie Formate wie FLAC werden verlustfrei gelesen, auch mit 24 Bit und hohen Abtastraten. Hat eine Datei eine andere Abtastrate als das Ausgabegerät (typisch: Musik mit 44,1 kHz, System mit 48 kHz), rechnet Pegel mit einem hochwertigen Verfahren um (FFT-Resampler, wie in Studio-Programmen) – sauber bis in die höchsten Töne. Passen die Raten zusammen, gehen die Daten unverändert durch.
- **Gleiche Lautstärke (ReplayGain):** Viele Musikdateien tragen eine Angabe, wie laut sie im Vergleich zu anderen sind (geschrieben z. B. von Ripping- oder Tagging-Programmen). Pegel gleicht damit die Lautstärke an, sodass du nicht bei jedem Titel nachregeln musst. Einstellung: Menü → **Einstellungen** → **Gleiche Lautstärke**:
  - **Automatisch** (Standard): Alben bleiben in sich stimmig – ein leises Zwischenstück bleibt leise. Bei Zufallswiedergabe gilt jeder Titel für sich.
  - **Jeder Titel gleich laut** bzw. **Jedes Album gleich laut**.
  - **Aus**.
  Lauter gemacht wird höchstens so weit, dass nichts übersteuert. Titel ohne Angabe bleiben, wie sie sind.
- **Cover:** Hat ein Titel ein Cover-Bild, zeigt Pegel es links in der Anzeige des Players (bei schmalem Player kleiner, bei sehr schmalem gar nicht), in der Bibliothek unten links für den gewählten Titel bzw. das gewählte Album und im Medien-Bedienfeld des Systems. Pegel nimmt zuerst das in die Musikdatei eingebettete Bild, sonst ein Bild im selben Ordner wie `cover.jpg`, `folder.jpg` oder `front.jpg` (auch `.png`, Groß-/Kleinschreibung egal). Verkleinerte Fassungen landen im Datenordner unter `covers/`, damit es beim nächsten Mal schneller geht.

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
| Entf | in der Playlist: ausgewählte Titel entfernen |
| Strg+A · Strg+F | in der Playlist: alles auswählen · suchen |

In der Playlist wählen ↑ ↓ einen Titel aus. Beim Tippen in ein Eingabefeld sind die Kürzel aus.

### Medientasten

Die Medientasten der Tastatur (**Play/Pause**, **Vor**, **Zurück**, **Stop**) steuern Pegel – auch wenn ein anderes Programm vorne ist. Pegel meldet sich dafür beim System als Medienspieler an (unter Linux über die Standard-Schnittstelle MPRIS); der laufende Titel erscheint dann auch im Medien-Bedienfeld der Arbeitsfläche. Die **Lautstärke-Tasten** bleiben bewusst beim Computer: So regelst du die Gesamtlautstärke dort und Pegel getrennt im Player.

**Pausieren, wenn ein anderes Programm abspielt:** Startet z. B. ein Video im Browser, pausiert Pegel von selbst. Hältst du das Video an, ist es zu Ende oder schließt du den Tab, spielt Pegel nach etwa 2 Sekunden weiter – aber nur, wenn Pegel sich selbst pausiert hatte. Kurze Aussetzer (Browser melden z. B. beim Tab-Wechsel kurz „pausiert“) lösen nichts aus. So läuft immer nur eins, und die Medientasten steuern immer das, was gerade läuft. Abschalten: Menü (Paletten-Knopf) → **Einstellungen** → **Pausieren, wenn ein anderes Programm abspielt**.

## Bibliothek

Die Bibliothek ist deine ganze Sammlung, unabhängig von der Playlist. Öffnen mit **BIB** im Player.

- **Musikordner festlegen:** links unter „Quellen“ auf **Musikordner**, dann **+ Musikordner hinzufügen**. Pegel liest den Ordner samt Unterordnern im Hintergrund ein. Unten rechts steht, wie weit es ist.
- **Schnell beim nächsten Start:** Pegel merkt sich die gelesenen Titel-Infos. Beim Start schaut es nur nach neuen, geänderten und gelöschten Dateien. Ist ein Ordner gerade nicht erreichbar (z. B. eine externe Festplatte), bleiben seine Titel trotzdem in der Bibliothek. **Neu einlesen** sieht alle Ordner noch einmal durch. **Entfernen** nimmt einen Ordner aus der Bibliothek, die Dateien selbst bleiben unberührt.
- **Ansichten:** **Alle Titel**, **Interpreten**, **Alben**, **Genres** und **Zuletzt gespielt**. Ein Doppelklick auf einen Interpreten, ein Album oder ein Genre zeigt dessen Titel. **← Zurück** oder die Rücktaste führt zurück.
- **Sortieren:** Klick auf einen Spaltenkopf, noch ein Klick sortiert andersherum.
- **Suchen:** Das Suchfeld findet Titel, Interpret, Album, Genre und Jahr. Mehrere Wörter grenzen ein, z. B. „björk 1997“. **Strg+F** springt ins Suchfeld, wenn die Bibliothek gerade bedient wird.
- **Abspielen:** Doppelklick auf einen Titel hängt ihn ans Ende der Playlist und spielt ihn sofort. Die übrige Playlist bleibt erhalten.
- **▶ Abspielen** ersetzt die Playlist durch die Auswahl, **+ Anhängen** setzt die Auswahl ans Ende der Playlist. Ist nichts ausgewählt, gilt es für alles Angezeigte. Auswählen geht wie in der Playlist (Strg, Shift, Strg+A).

## Jellyfin

Liegt deine Musik auf einem [Jellyfin](https://jellyfin.org)-Server, kann Pegel sie von dort abspielen (streamen) und einzelne Titel herunterladen.

- **Verbinden:** In der Bibliothek links unter „Jellyfin“ auf **Verbindung**. Server-Adresse (z. B. `http://192.168.1.20:8096`), Benutzername und Passwort eingeben, **Anmelden**. Pegel speichert nur einen Zugangsschlüssel, nicht dein Passwort. **Abmelden** macht den Schlüssel ungültig.
- **Stöbern und hören:** **Alle Titel**, **Interpreten**, **Alben** und **Genres** funktionieren wie bei den eigenen Musikordnern. Abspielen, Anhängen und Doppelklick ebenso. Die Titel werden in Originalqualität gestreamt, nicht umgewandelt. Spulen geht auch.
- **Herunterladen:** Titel oder ein Album auswählen (oder ein Album öffnen) und unten **⤓ Herunterladen**. Heruntergeladene Titel haben ein ✓ und stehen unter **Heruntergeladen**. Sie spielen auch ohne Verbindung zum Server, Pegel nimmt dann automatisch die Datei.
- **Download-Ordner:** Standard ist `Musik/Jellyfin` im Benutzerordner, unter **Verbindung** änderbar. Darin liegen die Titel als `Interpret/Album/01 - Titel.flac`. **✕ Download löschen** (unter „Heruntergeladen“) entfernt die Datei wieder. Auf dem Server bleibt alles, wie es ist.
- **Ohne Verbindung:** Die Titelliste bleibt vom letzten Mal gespeichert. Titel, die nicht heruntergeladen sind, werden beim Abspielen übersprungen.
- **Titelliste auffrischen:** passiert bei jedem Start. Neue Alben auf dem Server holt man sofort mit **Titel neu laden** unter „Verbindung“.
- Zum Abspielen braucht Pegel **FFmpeg** (wie bei Opus und WMA). Die Lautstärke-Angleichung des Servers wird übernommen, wenn „Gleiche Lautstärke“ eingeschaltet ist.

## Spektrum-Anzeige

Unter der Zeit im Player tanzen während der Wiedergabe 20 Leuchtbalken: links die Bässe, rechts die Höhen. Die hellen Striche oben zeigen kurz die letzten Spitzen. Ein **Klick auf die Anzeige** schaltet sie aus und wieder ein. Ist sie aus oder der Player eingeklappt, rechnet Pegel das Spektrum gar nicht erst aus.

## Equalizer

Zehn Regler von 31 Hz (tiefer Bass) bis 16 kHz (feine Höhen), dazu links die **Vorverstärkung**. Jeder Regler hebt oder senkt um bis zu 12 dB. Die Änderung ist sofort zu hören, auch mitten im Titel.

- **AN/AUS** schaltet den Equalizer ein und aus. Die Einstellungen bleiben dabei erhalten.
- Regler **ziehen**, mit dem **Mausrad** in 1-dB-Schritten verstellen oder per **Doppelklick** auf 0 setzen. Rechts oben steht kurz der eingestellte Wert.
- **Voreinstellungen** klappt ein Menü auf: unter **Klangbilder** fertige Klangbilder (Rock, Pop, Jazz, Klassik, Elektronisch, Hip-Hop, Mehr Bass, Mehr Höhen, Leise hören, Kopfhörer, Kleine Lautsprecher, Sprache & Podcast), unter **Eigene** deine gespeicherten. Ganz unten kannst du die aktuelle Einstellung unter einem eigenen Namen **speichern**; **Eigene löschen** entfernt sie wieder.
- Bei starker Anhebung den Klang mit der Vorverstärkung etwas leiser machen, sonst kann es verzerren. Die fertigen Klangbilder tun das schon von selbst.

Die Spektrum-Anzeige zeigt den Klang nach dem Equalizer, also das, was du hörst.

## Skins (Aussehen)

Der Knopf mit der **Farbpalette** im Player (neben ↺) öffnet das Menü. Es klappt nach unten auf, die Einträge mit ▸ haben Untermenüs: **Fenster**, **Pegel-Skins**, **Eigene Skins**, **Klassische Skins (.wsz)**, **Sprache** und **Einstellungen**. Ein Klick auf einen Skin wechselt sofort, Pegel merkt sich die Wahl.

Mitgeliefert sind sieben eigene Pegel-Designs: **Graphit** (Standard), **Phosphor** (grüner Terminal-Bildschirm), **Kassette** (warmes Hi-Fi-Deck in Creme und Nussbaum), **Polar** (hell, mit LCD-Anzeige), **Neon**, **Tiefsee** und **Hoher Kontrast** (besonders gut lesbar).

**Eigene Skins bauen:**

1. Im Menü unter **Eigene Skins** auf **Skin-Ordner öffnen …** klicken. Pegel legt dort die Vorlage `beispiel.css` an. Darin stehen alle Farben mit kurzen Erklärungen.
2. Die Vorlage kopieren, z. B. als `mein-skin.css`, oben bei „Name:“ einen eigenen Namen eintragen und Farben ändern. Zeilen, die du nicht brauchst, darfst du löschen, dann gilt dafür das Standard-Design.
3. Im Menü unter **Eigene Skins** auf **Neu laden** klicken und den eigenen Skin wählen. Nach jeder Änderung an der Datei genügt wieder **Neu laden**.

Ein Skin ändert nur Farben (und auf Wunsch Schriften). Bitte nur eigene Ideen verwenden, keine Grafiken oder Designs anderer Programme.

### Klassische Skins (.wsz)

Pegel kann auch klassische Skins im verbreiteten `.wsz`-Format anzeigen. **Pegel liefert selbst keine solchen Skins mit.** Wer einen besitzt, fügt ihn so ein:

- im Menü unter **Klassische Skins (.wsz)** auf **Klassischen Skin einfügen …** klicken und die `.wsz`-Datei wählen, **oder**
- die `.wsz`-Datei einfach aus dem Dateimanager auf ein Pegel-Fenster ziehen.

Pegel prüft die Datei, legt eine Kopie im Skin-Ordner (Unterordner `klassisch`) ab und schaltet den Skin gleich ein. Player, Equalizer und Playlist werden dann aus den Bildern des Skins gezeichnet. Im Player: Knöpfe, Zeitanzeige, Lauftext, Lautstärke, Balance, Fortschrittsbalken, Mono/Stereo, Zufall/Wiederholen und das Spektrum mit den Farben des Skins. Playlist und Bibliothek übernehmen die Listenfarben des Skins.

- **Menü** im klassischen Player: der kleine Knopf oben links in der Titelleiste. Unter **Fenster** stehen dort auch Playlist, Equalizer, Bibliothek und Info.
- **Balance:** der kleine Regler neben der Lautstärke verschiebt den Ton nach links oder rechts. In der Mitte rastet er ein, ein Doppelklick stellt ihn auf Mitte.
- **Größe:** Im Menü gibt es unter **Größe** die Stufen **1×, 2×, 3×**. Klassische Skins sind sehr klein (275 × 116 Bildpunkte), deshalb ist 2× voreingestellt.
- **Equalizer:** ganz aus den Skin-Bildern – Regler (ziehen, Mausrad, Doppelklick = 0 dB), **ON** schaltet ein und aus, die Kurve zeigt die Einstellung, **PRESETS** öffnet die Voreinstellungen. Den Knopf **AUTO** gibt es in Pegel nicht.
- **Playlist:** im Rahmen des Skins. Unten links öffnen **+** (hinzufügen) und **−** (entfernen) die Menüs, unten rechts das Listen-Menü (Speichern, Öffnen, Sortieren); daneben die kleinen Bedienknöpfe, Titelzahl, Gesamtlänge und Spielzeit.
- **Bibliothek und Info** bekommen ebenfalls den Rahmen des Skins und seine Farben.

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
- **Beenden:** der Knopf **⏻** oben rechts im Player.

Positionen und Sichtbarkeit werden gespeichert.

## Geplant

- weitere Musikquelle: Navidrome
- Android-App mit angepasster Oberfläche

## Technik

- **Kern in Rust** (`crates/pegel-core`): Audio, Playlist und Musikquellen. Der Kern hat keine Oberfläche und kann deshalb später unverändert auch auf Android laufen.
- **Oberfläche in HTML, CSS und JavaScript** (`ui/`): Fenster-System, Design und Module.
- **[Tauri 2](https://tauri.app)** (`src-tauri/`) verbindet beides zu einer Desktop-App und unterstützt später auch Android.

## Aufbau

| Pfad | Inhalt |
|---|---|
| `crates/pegel-core/` | Rust-Kern: Audio, Equalizer, Spektrum, Playlist, Bibliothek, Abspiel-Reihenfolge, Musikquellen |
| `src-tauri/` | Desktop-App: Fenster, Befehle zwischen Oberfläche und Kern, Symbol |
| `ui/js/config.js` | zentrale Einstellungen der Oberfläche (Name, Version, Schrittweiten) |
| `ui/js/kernel/` | Kern der Oberfläche: Nachrichtenbus, Modul-Verwaltung, Fenster-Manager, Einstellungen |
| `ui/js/lang/` | Übersetzungen der Oberfläche (die des Kerns: `crates/pegel-core/src/i18n.rs`) |
| `ui/js/platform/` | Brücke zum Rust-Kern |
| `ui/js/modules/` | alle Module: Wiedergabe (`core`), Musikquellen (`sources`), Fenster (`windows`), Visualisierung (`vis`), Tastenkürzel und mehr (`general`) |
| `ui/css/base.css` | Aufbau der Oberfläche (ohne Farben) |
| `ui/css/themes/` | Grund-Design. Alle Farben und Schriften sind Variablen. |
| `ui/css/skins/` | mitgelieferte Skins (überschreiben nur Variablen) |
| `werkzeuge/` | Hilfsskripte |

Die Oberfläche ist modular aufgebaut. Ein kleiner Kern verwaltet Module, die sich selbst anmelden. Die Module sprechen über Nachrichten miteinander und lassen sich einzeln austauschen oder ergänzen.

## Für Entwickler

```sh
./pegel-starten.sh      # Entwickler-Version: baut bei Änderungen automatisch neu und startet
cargo test              # Tests des Rust-Kerns
```

`./werkzeuge/startsymbol-einrichten.sh` legt ein Startsymbol für die Entwickler-Version an (ersetzt das der installierten Version).

Im Ordner `crates/pegel-core/examples/` liegen kleine Prüfprogramme, die ohne Oberfläche laufen (u. a. `wsz_check` für klassische Skins), z. B. `cargo run -p pegel-core --example scan -- <Musikordner>` oder `--example library_check -- <Musikordner>` (Einlesen mit und ohne Zwischenspeicher).

**Übersetzungen:** Im Code steht der deutsche Text, die Übersetzungen liegen in `ui/js/lang/` und `crates/pegel-core/src/i18n.rs`. `./werkzeuge/uebersetzungen-pruefen.py` meldet fehlende Einträge. Die Anleitung im Info-Fenster ist die README der jeweiligen Sprache.

Wird `ui/index.html` direkt im Browser geöffnet, sieht man nur eine Vorschau der Oberfläche. Ohne Rust-Kern spielt sie keine Musik.

Die Pakete zum Weitergeben baut GitHub (`.github/workflows/pakete.yml`); `./werkzeuge/pakete-holen.sh` startet das und holt sie ab. `./werkzeuge/pakete-bauen.sh` baut die Linux-Pakete auf dem eigenen Rechner. Diese laufen aber nur auf Systemen, die mindestens so neu sind. Nach Änderungen an den Abhängigkeiten frischt `./werkzeuge/lizenzen-sammeln.py` die Lizenztexte auf.

## Lizenz

Rechteinhaber: **Valen-Projects** (Kontakt über die [Issues](https://github.com/Valen-projects/pegel/issues)).

[GPL-3.0-or-later](LICENSE), ohne zusätzliche Bedingungen.

- Du darfst Pegel frei nutzen, verändern und weitergeben. Veränderte Fassungen müssen ebenfalls unter der GPL mit offenem Quellcode weitergegeben werden.
- Verbindlich ist allein der Text der Lizenz.

Pegel enthält Bausteine anderer freier Projekte, ihre Lizenzen stehen in [DRITTANBIETER-LIZENZEN.txt](DRITTANBIETER-LIZENZEN.txt).

Pegel ist ein eigenständiges Projekt. Es steht in keiner Verbindung zu anderen Musikplayern und verwendet keine fremden Namen, Logos oder Grafiken.
