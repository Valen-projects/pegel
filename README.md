# Pegel

[English](README.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Français](README.fr.md)

> **Pegel is free of charge.** The official source is **https://github.com/Valen-projects/pegel**.
> If you paid for Pegel: you can get it there for free.

A compact, fast open-source music player in the spirit of the classic desktop players of the late 90s: a player with a glowing display, scrolling title and spectrum bars, plus playlist, equalizer and library as separate windows that you can arrange freely and snap together. The design is original, modern and easy to read.

![Pegel with player, equalizer, playlist and library](bilder/pegel.png)

> **Version 0.2.0** – the first published release. Developed and tested on **Linux**. The **Windows package is still untested** – feedback is welcome.

## Download and install

All packages are available free of charge under **[Releases](https://github.com/Valen-projects/pegel/releases/latest)**.

### Linux

- **AppImage** – a single file, no installation: make it executable (`chmod +x Pegel_*.AppImage` or in your file manager under “Properties”) and start it.
- **.deb** for Debian 12, Ubuntu 22.04, Linux Mint 21 and newer.
- **.rpm** for Fedora, openSUSE and similar.

For Opus, WMA and Jellyfin, Pegel also needs the program **FFmpeg** (package `ffmpeg`), which is usually installed already.

### Windows (untested)

`Pegel_…_x64-setup.exe` is meant for Windows 10 and 11 (64-bit) and needs no administrator rights. FFmpeg is included. **So far this version has only been built, never tried on a Windows PC.** If you cannot click something because Pegel is in the way, quit it with **Alt+F4** or the Task Manager.

Windows will probably warn about an unknown publisher, because the program has no paid signature. So please download Pegel only from the official source above. Whether it works or not: please tell us in the [Issues](https://github.com/Valen-projects/pegel/issues).

### Language

Pegel is available in **English, German, Spanish and French**. It starts in English the very first time. To change it: at the top of the info window, or in the menu (palette button) → **Language**. Pegel remembers your choice, also after updates. The music keeps playing while you switch.

### Updates

The **AppImage** can update itself. Shortly after startup, Pegel asks GitHub whether there is a new version. If so, a message appears in the display and **Install update to version …** at the top of the menu. Only then does Pegel download it, check its digital signature and restart. You can switch the check off: menu → **Settings** → **Check for updates at startup**. All other packages are updated by installing the new version over the old one.

### Reporting problems

Please post bugs and wishes in the [Issues](https://github.com/Valen-projects/pegel/issues): which system, which package, what you did and what happened.

### Building it yourself (Linux)

Needed once: Rust and the Tauri dependencies. On Arch/CachyOS:

```sh
sudo pacman -S --needed rust base-devel webkit2gtk-4.1 librsvg libappindicator-gtk3 gst-plugins-base gst-plugins-good
```

Then in the Pegel folder:

```sh
./werkzeuge/installieren.sh             # build and install – also for updating
./werkzeuge/installieren.sh --entfernen # uninstall
```

Building takes a few minutes. Afterwards you will find **Pegel** in the application menu. It is installed for your user only (`~/.local/bin/pegel`), without administrator rights. Your settings are kept when you update or uninstall.

## Loading music and the playlist

Click the **folder icon** in the player and choose your music folder. Pegel searches it and its subfolders for **MP3, FLAC, OGG, M4A (AAC and ALAC), WAV, AIFF, Opus and WMA** and reads title, artist, album and length. If this information is missing, Pegel uses the file name (for example “Artist - Title.mp3”). Hidden folders are skipped.

**Pegel remembers the playlist** including all changes and loads it again at the next start. Files that no longer exist are sorted out.

In the playlist:

- **+ Add:** append files or folders. Or replace the list: open a folder or a playlist file (M3U).
- **Drag and drop:** drag files and folders from your file manager into the playlist. They land exactly where you drop them. Dropped on the player, they are added at the end and play immediately.
- **Select:** a click selects a track, **Ctrl**+click adds single tracks, **Shift**+click selects a range, **Ctrl+A** selects all.
- **Reorder:** drag selected tracks to a new position. A line shows where they will land.
- **− Remove:** remove the selection (also with the **Del** key), everything except the selection, unplayable tracks or the whole list.
- **List:** save as a playlist file (M3U), sort by artist, title, album or folder, reverse the order.
- **Search:** type into the search field at the top (or press **Ctrl+F**). The list then only shows matching tracks. **Enter** plays the first match, **Esc** clears the search.

The music keeps playing while you edit. If you remove the current track, it plays to the end; then the track that has taken its place follows.

## Playing

- **Double-click** a track in the playlist (or select it and press **Enter**) to play it.
- **Play** starts the selected track or resumes after a pause. If a track is already playing, it starts again from the beginning.
- **Pause** stops for a moment and continues at the second click. **Stop** stops and jumps to the beginning.
- **Next** jumps to the next track. **Previous** jumps to the beginning of the track, or to the previous track during the first 3 seconds.
- Use the **progress bar** to jump to a position in the track. The **volume** is remembered.
- When a track ends, the next one follows automatically. Files that cannot be played are skipped and crossed out in the playlist.
- **Resume where you left off:** Pegel remembers the track and the position. After the next start the track is ready there, paused – **Play** continues from that point. (Nothing starts by itself.) To switch it off: menu → **Settings** → **Resume where I left off at startup**.
- **Opus and WMA** are played through the program **FFmpeg**, which is usually installed on Linux (otherwise install the package `ffmpeg`) and included on Windows. If it is missing, Pegel tells you when you try to play such a file.
- **Sound quality:** lossless formats such as FLAC are read without loss, including 24 bit and high sample rates. If a file has a different sample rate than the output device (typically music at 44.1 kHz, system at 48 kHz), Pegel converts it with a high-quality method (FFT resampler, as in studio software) – clean up to the highest notes. If the rates match, the data passes through unchanged.
- **Even volume (ReplayGain):** many music files contain a value that says how loud they are compared with others (written by ripping or tagging programs, for example). Pegel uses it to even out the volume, so you do not have to adjust it for every track. Menu → **Settings** → **Even volume**:
  - **Automatic** (default): albums keep their balance – a quiet interlude stays quiet. With shuffle, each track counts on its own.
  - **Every track equally loud** or **Every album equally loud**.
  - **Off**.
  Tracks are only made louder as far as possible without distortion. Tracks without this value stay as they are.
- **Cover:** if a track has a cover image, Pegel shows it on the left of the player display (smaller in a narrow player, not at all in a very narrow one), at the bottom left of the library for the selected track or album, and in the media controls of your system. Pegel first uses the image embedded in the music file, otherwise an image in the same folder such as `cover.jpg`, `folder.jpg` or `front.jpg` (also `.png`, upper or lower case). Smaller copies are kept in the data folder under `covers/` so that it is faster next time.

### Shuffle and repeat

- **Shuffle** (button with the crossed arrows or the **S** key) mixes the playlist like a deck of cards: every track is played once before anything repeats. **Previous** takes you to the track that really played before.
- **Repeat** (button with the circular arrow or the **R** key) changes with every press: **off** → **whole playlist** → **this track only** (a small **1** appears on the button) → off.
- Both settings are remembered.

### Keyboard shortcuts

| Key | Effect |
|---|---|
| Space bar | play / pause |
| ← → | 5 seconds back / forward |
| ↑ ↓ | louder / quieter |
| Z (or Y) · X · C · V · B | previous · play · pause · stop · next |
| S | shuffle on/off |
| R | change repeat |
| Enter | in the playlist: play the selected track |
| Del | in the playlist: remove the selected tracks |
| Ctrl+A · Ctrl+F | in the playlist: select all · search |

In the playlist, ↑ ↓ select a track. The shortcuts are off while you type into an input field.

### Media keys

The media keys of your keyboard (**play/pause**, **next**, **previous**, **stop**) control Pegel – even when another program is in front. To do this, Pegel registers with the system as a media player (on Linux through the standard interface MPRIS); the current track then also appears in the media controls of your desktop. The **volume keys** deliberately stay with the computer: you control the overall volume there and Pegel separately in the player.

**Pause when another program is playing:** if you start a video in the browser, for example, Pegel pauses by itself. When you pause the video, it ends or you close the tab, Pegel continues after about 2 seconds – but only if it had paused itself. Short interruptions (browsers briefly report “paused” when you switch tabs, for example) have no effect. This way only one thing plays at a time, and the media keys always control what is playing. To switch it off: menu (palette button) → **Settings** → **Pause when another program is playing**.

## Library

The library is your whole collection, independent of the playlist. Open it with **LIB** in the player.

- **Set music folders:** on the left under “Sources”, click **Music folders**, then **+ Add music folder**. Pegel reads the folder and its subfolders in the background. The progress is shown at the bottom right.
- **Fast at the next start:** Pegel remembers the track information it has read. At startup it only looks for new, changed and deleted files. If a folder is not available at the moment (e.g. an external drive), its tracks stay in the library anyway. **Rescan** goes through all folders again. **Remove** takes a folder out of the library; the files themselves are not touched.
- **Views:** **All tracks**, **Artists**, **Albums**, **Genres** and **Recently played**. Double-click an artist, album or genre to see its tracks. **← Back** or the backspace key takes you back.
- **Sort:** click a column header; click again to reverse the order.
- **Search:** the search field finds title, artist, album, genre and year. Several words narrow the result, e.g. “björk 1997”. **Ctrl+F** jumps to the search field while you are using the library.
- **Play:** double-click a track to add it to the end of the playlist and play it immediately. The rest of the playlist is kept.
- **▶ Play** replaces the playlist with the selection, **+ Append** adds the selection to the end of the playlist. If nothing is selected, it applies to everything shown. Selecting works as in the playlist (Ctrl, Shift, Ctrl+A).

## Jellyfin

If your music is on a [Jellyfin](https://jellyfin.org) server, Pegel can play it from there (streaming) and download individual tracks.

- **Connect:** in the library, on the left under “Jellyfin”, click **Connection**. Enter the server address (e.g. `http://192.168.1.20:8096`), user name and password, then **Sign in**. Pegel only stores an access key, not your password. **Sign out** makes the key invalid.
- **Browse and listen:** **All tracks**, **Artists**, **Albums** and **Genres** work the same way as with your own music folders. So do playing, appending and double-clicking. Tracks are streamed in original quality, without conversion. Seeking works too.
- **Download:** select tracks or an album (or open an album) and click **⤓ Download** at the bottom. Downloaded tracks have a ✓ and are listed under **Downloaded**. They also play without a connection to the server; Pegel then uses the file automatically.
- **Download folder:** the default is `Jellyfin` in the music folder of your user account; you can change it under **Connection**. Tracks are stored there as `Artist/Album/01 - Title.flac`. **✕ Delete download** (under “Downloaded”) removes the file again. Everything on the server stays as it is.
- **Without a connection:** the track list is remembered from last time. Tracks that are not downloaded are skipped during playback.
- **Refresh the track list:** happens at every start. To fetch new albums from the server immediately, use **Reload tracks** under “Connection”.
- Pegel needs **FFmpeg** for playback (as with Opus and WMA). The volume adjustment of the server is used if “Even volume” is switched on.

## Spectrum display

During playback, 20 glowing bars dance below the time in the player: bass on the left, treble on the right. The bright lines at the top briefly show the latest peaks. **Click the display** to switch it off and on again. If it is off or the player is collapsed, Pegel does not calculate the spectrum at all.

## Equalizer

Ten sliders from 31 Hz (deep bass) to 16 kHz (fine treble), plus the **preamp** on the left. Each slider raises or lowers by up to 12 dB. You hear the change immediately, even in the middle of a track.

- **ON/OFF** switches the equalizer on and off. The settings are kept.
- **Drag** a slider, move it in steps of 1 dB with the **mouse wheel**, or set it to 0 with a **double-click**. The value is shown briefly at the top right.
- **Presets** opens a menu: ready-made sounds under **Sound presets** (Rock, Pop, Jazz, Classical, Electronic, Hip-hop, More bass, More treble, Quiet listening, Headphones, Small speakers, Speech & podcast) and your saved ones under **My presets**. At the bottom you can **save** the current setting under a name of your own; **Delete my presets** removes them again.
- If you raise the sliders a lot, lower the preamp a little, otherwise the sound may distort. The built-in presets already take care of this.

The spectrum display shows the sound after the equalizer – that is, what you hear.

## Skins (appearance)

The button with the **colour palette** in the player (next to ↺) opens the menu. Entries with ▸ have submenus: **Windows**, **Pegel skins**, **My skins**, **Classic skins (.wsz)**, **Language** and **Settings**. Click a skin to switch immediately; Pegel remembers your choice.

Seven original Pegel designs are included: **Graphite** (default), **Phosphor** (green terminal screen), **Cassette** (warm hi-fi deck in cream and walnut), **Polar** (light, with LCD display), **Neon**, **Deep Sea** and **High contrast** (especially easy to read).

**Making your own skins:**

1. In the menu under **My skins**, click **Open skin folder …**. Pegel puts the template `example.css` there. It contains all colours with short explanations.
2. Copy the template, e.g. as `my-skin.css`, enter a name of your own next to “Name:” at the top and change the colours. You can delete lines you do not need; the default design is used for them.
3. In the menu under **My skins**, click **Reload** and choose your skin. After every change to the file, just click **Reload** again.

A skin only changes colours (and fonts, if you like). Please use your own ideas only, not graphics or designs from other programs.

### Classic skins (.wsz)

Pegel can also show classic skins in the common `.wsz` format. **Pegel itself does not include any such skins.** If you have one, add it like this:

- in the menu under **Classic skins (.wsz)**, click **Add classic skin …** and choose the `.wsz` file, **or**
- simply drag the `.wsz` file from your file manager onto a Pegel window.

Pegel checks the file, stores a copy in the skin folder (subfolder `klassisch`) and switches to the skin right away. Player, equalizer and playlist are then drawn from the images of the skin. In the player: buttons, time, scrolling title, volume, balance, progress bar, mono/stereo, shuffle/repeat and the spectrum in the colours of the skin. Playlist and library use the list colours of the skin.

- **Menu** in the classic player: the small button at the top left of the title bar. Under **Windows** you also find playlist, equalizer, library and info there.
- **Balance:** the small slider next to the volume moves the sound to the left or right. It clicks into place in the middle; a double-click centres it.
- **Size:** the menu offers **1×, 2×, 3×** under **Size**. Classic skins are very small (275 × 116 pixels), so 2× is the default.
- **Equalizer:** drawn entirely from the skin images – sliders (drag, mouse wheel, double-click = 0 dB), **ON** switches it on and off, the curve shows the setting, **PRESETS** opens the presets. The **AUTO** button has no function in Pegel.
- **Playlist:** in the frame of the skin. At the bottom left, **+** (add) and **−** (remove) open the menus, at the bottom right the list menu (save, open, sort); next to it are the small control buttons, number of tracks, total length and playing time.
- **Library and info** also get the frame and the colours of the skin.

## Windows

Player, equalizer, playlist and library are separate windows:

- **Move:** drag the title bar. Windows snap to each other and to the edge of the screen.
- **Move together:** when you move the player, all attached windows move with it.
- **Show/hide:** with the buttons **EQ**, **PL** and **LIB** in the player or with **×** in the title bar.
- **Collapse:** with the line at the top of the title bar or a double-click on the title bar. The window shrinks to its title bar. The player can only be collapsed, not hidden.
- **To the taskbar:** the button with the line at the bottom in the player sends Pegel with all its windows to the taskbar. Click Pegel in the taskbar to bring everything back.
- **Resize:** all windows with the handle at the bottom right. In a larger player, the spectrum display and the scrolling title grow too; in the equalizer the sliders get longer. Player and equalizer cannot get smaller than their basic size. Windows attached below or to the right move along. The edges snap to other windows and to the edge of the screen, so it is easy to make the playlist exactly as wide as the player. Hold **Shift** to resize without snapping.
- **Reset:** the ↺ button in the player restores the default layout.
- **Info:** the **INFO** button in the player shows this manual. It opens by itself at the very first start.
- **Quit:** the **⏻** button at the top right of the player.

Positions and visibility are remembered.

## Planned

- another music source: Navidrome
- Android app with an adapted interface

## Technology

- **Core in Rust** (`crates/pegel-core`): audio, playlist and music sources. The core has no user interface, so it can later run unchanged on Android as well.
- **User interface in HTML, CSS and JavaScript** (`ui/`): window system, design and modules.
- **[Tauri 2](https://tauri.app)** (`src-tauri/`) combines both into a desktop app and will also support Android later.

## Structure

| Path | Content |
|---|---|
| `crates/pegel-core/` | Rust core: audio, equalizer, spectrum, playlist, library, play order, music sources |
| `src-tauri/` | desktop app: window, commands between interface and core, icon |
| `ui/js/config.js` | central settings of the interface (name, version, step sizes) |
| `ui/js/kernel/` | core of the interface: message bus, module management, window manager, settings, language |
| `ui/js/lang/` | translations of the interface (those of the core: `crates/pegel-core/src/i18n.rs`) |
| `ui/js/platform/` | bridge to the Rust core |
| `ui/js/modules/` | all modules: playback (`core`), music sources (`sources`), windows (`windows`), visualisation (`vis`), keyboard shortcuts and more (`general`) |
| `ui/css/base.css` | layout of the interface (without colours) |
| `ui/css/themes/` | basic design. All colours and fonts are variables. |
| `ui/css/skins/` | included skins (only override variables) |
| `werkzeuge/` | helper scripts |

The interface is modular. A small core manages modules that register themselves. The modules talk to each other through messages and can be replaced or extended individually. Code comments are in German.

## For developers

```sh
./pegel-starten.sh      # development version: rebuilds automatically after changes and starts
cargo test              # tests of the Rust core
```

`./werkzeuge/startsymbol-einrichten.sh` creates a launcher for the development version (replaces the one of the installed version).

The folder `crates/pegel-core/examples/` contains small test programs that run without the interface (e.g. `wsz_check` for classic skins), such as `cargo run -p pegel-core --example scan -- <music folder>` or `--example library_check -- <music folder>` (reading with and without the cache).

**Translations:** the code contains the German text; the translations are in `ui/js/lang/` and `crates/pegel-core/src/i18n.rs`. `./werkzeuge/uebersetzungen-pruefen.py` reports missing entries. The manual in the info window is the README of the respective language.

If you open `ui/index.html` directly in a browser, you only see a preview of the interface. Without the Rust core it does not play any music.

The packages for distribution are built by GitHub (`.github/workflows/pakete.yml`); `./werkzeuge/pakete-holen.sh` starts the build and downloads them. `./werkzeuge/pakete-bauen.sh` builds the Linux packages on your own computer, but those only run on systems that are at least as new. After changing dependencies, `./werkzeuge/lizenzen-sammeln.py` refreshes the licence texts.

## Licence

Copyright holder: **Valen-Projects** (contact through the [Issues](https://github.com/Valen-projects/pegel/issues)).

[GPL-3.0-or-later](LICENSE), without additional terms.

- You may use, modify and share Pegel freely. If you share modified versions, they must also be under the GPL with open source code.
- Only the text of the licence is binding.

Pegel contains components of other free projects; their licences are in [DRITTANBIETER-LIZENZEN.txt](DRITTANBIETER-LIZENZEN.txt).

Pegel is an independent project. It is not connected with any other music player and does not use any third-party names, logos or graphics.
