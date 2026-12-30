# Discko

[Português](README.pt-BR.md)

A cosy turntable for your second monitor. It shows what's playing on Spotify, Spotifast or Apple Music. Native Swift, light on CPU and memory.

![Discko](docs/discko.webp)

## Install

1. [Download Discko.dmg](https://github.com/yagodaoud/Discko/releases/latest/download/Discko.dmg)
2. Open it and drag Discko to Applications.
3. Open Discko. macOS will block it the first time, because the app isn't notarized by Apple. Go to **System Settings → Privacy & Security** and click **Open Anyway**.

Needs macOS 14 or later and an Apple Silicon Mac. The app is in Portuguese for now.

## What it does

- Play, pause, skip, seek, volume, shuffle and repeat, with your recent albums on the shelf
- Synced lyrics on the wall; click a line to jump to it
- Morning, night and rain scenes, or colours taken from the album cover
- Window, full screen or a clock when the music stops

**Queue and search on Spotify** are optional. They need Spotify Premium and your own free Spotify app; Discko walks you through it. There's no Discko server. Lyrics come from [LRCLIB](https://lrclib.net).

## Build it yourself

You need Apple's Command Line Tools (`xcode-select --install`).

```sh
git clone https://github.com/yagodaoud/Discko.git
cd Discko
sh build.sh
open build/Discko.app
```

## Support

Discko is free. If you like it, you can buy me a coffee:

[![GitHub Sponsors](https://img.shields.io/badge/GitHub_Sponsors-EA4AAA?style=for-the-badge&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/yagodaoud)
[![Ko-fi](https://img.shields.io/badge/Ko--fi-FF5E5B?style=for-the-badge&logo=kofi&logoColor=white)](https://ko-fi.com/yagodaoud)

- **Bitcoin:** `bc1quzsglc3w6v6sks8mtrlk2jmxk835hqmvffty7w`
- **Pix (Brazil):** `630e3820-672f-41b4-b9d3-277e46708acf`

## License

[MIT](LICENSE). Not affiliated with Spotify, Apple or Spotifast.
