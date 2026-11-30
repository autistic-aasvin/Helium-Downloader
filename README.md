# Helium Downloader

A cross-platform (macOS · Windows · Android) video & playlist downloader written in pure Rust ([`iced`](https://iced.rs) 0.14 + [`tokio`](https://tokio.rs)), powered by [`yt-dlp`](https://github.com/yt-dlp/yt-dlp) and [`ffmpeg`](https://ffmpeg.org).

![CI](https://github.com/autistic-aasvin/Helium-Downloader/actions/workflows/release.yml/badge.svg)

## Features

- **Liquid Glass UI**: Native transparent & blurred window compositing on macOS; Liquid Glass glass-card theme on Windows.
- **Universal Video & Playlist Support**: Automatically probes single videos and expands playlists/channels via `yt-dlp --dump-single-json --flat-playlist`.
- **QuickTime / Apple-Compatible MP4 Mode**: Prefers `H.264` (`avc1`) / `HEVC` (`hvc1`) + `AAC` (`mp4a`), writes `-movflags +faststart`, and embeds JPEG cover art so downloaded MP4s play natively in QuickTime Player.
- **Interactive 60fps Canvas Animations**:
  - Cursor-reactive dot matrix, click ripples, drag-and-drop highlight glow, and throughput-driven energy ribbons (`HeroPulseCanvas`)
  - Spring-interpolated circular progress rings (`ProgressRingCanvas`) and progress bars
  - Real-time download speed waveform sparklines (`SpeedWaveCanvas`) with hover inspection
- **Concurrent Queue & File Manager Integration**: Run 1–4 simultaneous downloads, pause/resume/retry jobs, drop `.txt`/`.url` batch files, copy URLs, and reveal completed files in Finder (macOS) or Explorer (Windows).
- **Check for Updates**: Built-in GitHub release checker with one-click download link.
- **Android NDK Shell** (`android/`): Pure-Rust software-rendered `NativeActivity` mobile shell built with `winit` + `softbuffer`.

## Platform Support

| Platform     | Status                             | Notes                                               |
|--------------|------------------------------------|-----------------------------------------------------|
| macOS 13+    | ✅ Fully supported                  | Apple Silicon & Intel; builds locally and in CI     |
| Windows 10+  | ✅ Supported via CI                 | `bundle_windows.ps1` builds portable `.zip`         |
| Android      | 🟡 NDK shell (`android/`)           | UI shell only; `yt-dlp`/`ffmpeg` require JNI bridge |
| Linux        | 🟡 Compiles; no package script yet  | X11 / Wayland via `iced`                            |

## Prerequisites

- Rust toolchain (`1.88+`)
- [`yt-dlp`](https://github.com/yt-dlp/yt-dlp) and [`ffmpeg`](https://ffmpeg.org)
  - macOS: `brew install yt-dlp ffmpeg`
  - Windows: `winget install yt-dlp.yt-dlp` / `winget install Gyan.FFmpeg`

## Build & Run (all platforms)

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

# Build a styled macOS .dmg installer
./scripts/make_dmg.sh

open dist/Helium.app
```

## Build Windows Portable `.zip`

```powershell
# From a Windows machine or the CI runner
./scripts/bundle_windows.ps1 -DownloadDeps
# Output: dist/Helium-<version>-windows-x64.zip
```

## Build Android NDK Shell

```bash
rustup target add aarch64-linux-android
cargo install cargo-ndk
cd android
cargo ndk -t arm64-v8a -p 24 -o jniLibs build --release
# Output: android/jniLibs/arm64-v8a/libhelium_android.so
```

> **Note**: `yt-dlp` and `ffmpeg` are desktop CLI tools and cannot run directly inside an Android NDK sandbox. The `android/` crate provides a Liquid Glass mobile UI shell that demonstrates the architecture; full download functionality on Android would require embedding a Python runtime via JNI.

## CI / GitHub Actions

Every push to `main` and every `v*` tag triggers `.github/workflows/release.yml` which builds and tests on **macOS**, **Windows**, and compiles the **Android NDK** shell on Ubuntu. Tagged releases automatically publish the macOS `.zip`, Windows `.zip`, and Android `.so` to GitHub Releases.

## License & Third-Party Notices

Helium Downloader's Rust source code is licensed under the [MIT License](LICENSE). See [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt) for notices covering bundled `yt-dlp` (Unlicense) and `ffmpeg` (GPLv3/LGPL).
