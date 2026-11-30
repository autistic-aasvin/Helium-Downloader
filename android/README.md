# Helium Android NDK Shell

Pure-Rust Android `NativeActivity` shell built with `winit` (`android-native-activity`) and `softbuffer`, isolated from the desktop `iced 0.14` app (which does not support Android `AndroidApp` event loops).

## Why this is a UI shell

Android does not ship or execute desktop `yt-dlp` / `ffmpeg` CLI binaries inside a pure-Rust NDK sandbox without bundling an embedded Python runtime + JNI bridge (such as `youtubedl-android`). This subproject renders Helium's Liquid Glass mobile shell natively in Rust (`libhelium_android.so`).

## Building

1. Install Android NDK and `cargo-ndk` (or `cargo-apk`):
   ```bash
   rustup target add aarch64-linux-android
   cargo install cargo-ndk
   ```
2. Compile `libhelium_android.so` for `arm64-v8a`:
   ```bash
   cd android
   cargo ndk -t arm64-v8a -p 24 -o jniLibs build --release
   ```
3. Or build an APK directly via `cargo-apk` using `package.metadata.android` in `android/Cargo.toml`:
   ```bash
   cd android
   cargo apk build --release
   ```
