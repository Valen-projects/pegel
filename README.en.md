# Pegel

> **Pegel is free of charge.** The official source is **https://github.com/Valen-projects/pegel**.

A compact, fast open-source music player in the spirit of late-90s desktop players: a main window with a glowing display, scrolling title and spectrum bars, plus playlist, equalizer and library as separate windows that you can arrange freely and snap together.

![Pegel with player, equalizer, playlist and library](bilder/pegel.png)

**The user interface and the [full manual](README.md) are currently in German only.**

## Features

- Plays MP3, FLAC, OGG, M4A (AAC, ALAC), WAV and AIFF; Opus and WMA through FFmpeg
- Playlist with drag and drop, search, and M3U loading and saving
- 10-band equalizer with presets, spectrum display, ReplayGain
- Library by artist, album, genre and recently played
- Jellyfin: stream your music in original quality or download tracks
- Seven built-in skins, your own skins in CSS, and classic `.wsz` skins (none are included)
- Media keys and system media controls

## Download

All packages are under **[Releases](https://github.com/Valen-projects/pegel/releases/latest)**.

- **Linux:** AppImage (updates itself), `.deb` (Debian 12, Ubuntu 22.04, Mint 21 or newer) or `.rpm`. Install `ffmpeg` for Opus, WMA and Jellyfin.
- **Windows 10/11:** `Pegel_…_x64-setup.exe`. **Untested so far:** it has been built, but never run on a real Windows PC. If Pegel gets in the way of your mouse, quit it with **Alt+F4**. Windows will probably warn about an unknown publisher because the installer is not code-signed.

Please report problems in the [Issues](https://github.com/Valen-projects/pegel/issues). English is fine.

## Licence

[GPL-3.0-or-later](LICENSE) with [additional terms](ZUSATZBEDINGUNGEN.md) under section 7 (name and logo, marking of changes, legal notices). Copyright holder: Valen-Projects. Licences of included components: [DRITTANBIETER-LIZENZEN.txt](DRITTANBIETER-LIZENZEN.txt).
