# Helium Downloader

A native macOS video & playlist downloader (`Helium.app`) written in pure Rust ([`iced`](https://iced.rs) 0.14 + [`tokio`](https://tokio.rs)), powered by [`yt-dlp`](https://github.com/yt-dlp/yt-dlp) and [`ffmpeg`](https://ffmpeg.org).

## Features

- **Liquid Glass macOS UI**: Native transparent & blurred window compositing (`titlebar_transparent`, `fullsize_content_view`), specular glass cards, and a dedicated **Settings** card.
- **Universal Video & Playlist Support**: Automatically probes single videos and expands playlists/channels via `yt-dlp --dump-single-json --flat-playlist`.
- **QuickTime / Apple-Compatible MP4 Mode**: Prefers `H.264` (`avc1`) / `HEVC` (`hvc1`) + `AAC` (`mp4a`), writes `-movflags +faststart`, and embeds JPEG cover art so downloaded MP4s play natively in QuickTime Player and Finder QuickLook.
- **Interactive 60fps Canvas Animations**:
  - Cursor-reactive dot matrix, click ripples, drag-and-drop highlight glow, and throughput-driven energy ribbons (`HeroPulseCanvas`)
  - Spring-interpolated circular progress rings (`ProgressRingCanvas`) and progress bars
  - Real-time download speed waveform sparklines (`SpeedWaveCanvas`) with hover inspection
- **Concurrent Queue & Finder Integration**: Run 1–4 simultaneous downloads, pause/resume/retry jobs, drop `.txt`/`.url` batch files, copy URLs, and reveal completed files in Finder.

## Prerequisites

- macOS 13+ (Apple Silicon or Intel)
- Rust toolchain (`1.88+`)
- [`yt-dlp`](https://github.com/yt-dlp/yt-dlp) and [`ffmpeg`](https://ffmpeg.org) (e.g. `brew install yt-dlp ffmpeg`)

## Build & Run

```bash
cargo test
cargo run --release
```

## Build macOS `.app` Bundle

```bash
# Bundle app with yt-dlp, ffmpeg, and ffprobe inside Helium.app/Contents/MacOS
./scripts/bundle_macos.sh

# Or build a lightweight Helium.app that uses system/Homebrew yt-dlp & ffmpeg
BUNDLE_DEPS=0 ./scripts/bundle_macos.sh

open dist/Helium.app
```

## License & Third-Party Notices

Helium Downloader's Rust source code is licensed under the [MIT License](LICENSE).

- `yt-dlp` is released into the public domain under the Unlicense.
- If you redistribute `Helium.app` binaries with `ffmpeg` bundled (`BUNDLE_DEPS=1`), ensure you comply with your `ffmpeg` build's license (typically LGPL or GPLv3). Distributing with `BUNDLE_DEPS=0` avoids bundling `ffmpeg` directly.
