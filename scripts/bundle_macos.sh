#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="Helium"
BUNDLE_DIR="$ROOT_DIR/dist/$APP_NAME.app"
CONTENTS_DIR="$BUNDLE_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"

export PATH="$HOME/.cargo/bin:$HOME/.local/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"

echo "Building $APP_NAME in release mode..."
cd "$ROOT_DIR"
# Strip local home/workspace paths from panic and dependency strings in the distributed binary.
RUSTFLAGS="--remap-path-prefix=$HOME=/build --remap-path-prefix=$ROOT_DIR=/src ${RUSTFLAGS:-}" \
    cargo build --release

rm -rf "$BUNDLE_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"

cp "$ROOT_DIR/target/release/helium" "$MACOS_DIR/$APP_NAME"
chmod +x "$MACOS_DIR/$APP_NAME"

# Bundle yt-dlp, ffmpeg, and ffprobe inside Contents/MacOS unless BUNDLE_DEPS=0
if [ "${BUNDLE_DEPS:-1}" = "1" ]; then
    for bin in yt-dlp ffmpeg ffprobe; do
        if BIN_PATH="$(command -v "$bin" 2>/dev/null)"; then
            echo "Bundling $bin from $BIN_PATH"
            cp "$BIN_PATH" "$MACOS_DIR/$bin"
            chmod +x "$MACOS_DIR/$bin"
        else
            echo "Warning: $bin not found in PATH; app will look for it at runtime."
        fi
    done
fi

ICON_SRC="$ROOT_DIR/assets/helium_midnight.png"
if [ -f "$ICON_SRC" ]; then
    echo "Packaging custom icon from $ICON_SRC"
    ICON_TMP="/tmp/helium_icns_$$"
    mkdir -p "$ICON_TMP"
    sips -z 128 128 "$ICON_SRC" --out "$ICON_TMP/128.png" >/dev/null
    sips -z 256 256 "$ICON_SRC" --out "$ICON_TMP/256.png" >/dev/null
    sips -z 512 512 "$ICON_SRC" --out "$ICON_TMP/512.png" >/dev/null
    sips -z 1024 1024 "$ICON_SRC" --out "$ICON_TMP/1024.png" >/dev/null

    python3 - "$ICON_TMP" "$RESOURCES_DIR/$APP_NAME.icns" <<'PY'
import os, struct, sys

tmp_dir, out_icns = sys.argv[1], sys.argv[2]
entries = bytearray()
for ostype, name in ((b"ic07", "128.png"), (b"ic08", "256.png"), (b"ic09", "512.png"), (b"ic10", "1024.png")):
    with open(os.path.join(tmp_dir, name), "rb") as f:
        png = f.read()
    entries.extend(ostype)
    entries.extend(struct.pack("!I", 8 + len(png)))
    entries.extend(png)

with open(out_icns, "wb") as f:
    f.write(b"icns")
    f.write(struct.pack("!I", 8 + len(entries)))
    f.write(entries)
PY
    rm -rf "$ICON_TMP"
else
    # Fallback: generate Helium.icns directly using Python stdlib only
    python3 - "$RESOURCES_DIR/$APP_NAME.icns" <<'PY'
import math, struct, sys, zlib

out_icns = sys.argv[1]

def render_png(size: int) -> bytes:
    rows = bytearray()
    for y in range(size):
        rows.append(0)
        ny = (y / (size - 1)) * 2.0 - 1.0
        for x in range(size):
            nx = (x / (size - 1)) * 2.0 - 1.0
            d = (abs(nx) ** 4.2 + abs(ny) ** 4.2) ** (1.0 / 4.2)
            if d > 0.94:
                rows.extend((0, 0, 0, 0))
                continue

            alpha = 255
            if d > 0.90:
                alpha = int(255 * max(0.0, (0.94 - d) / 0.04))

            t = 0.5 * (nx + 1.0) * 0.4 + 0.5 * (ny + 1.0) * 0.6
            r = 14 + int(18 * (1.0 - t))
            g = 20 + int(32 * (1.0 - t))
            b = 38 + int(56 * (1.0 - t))

            ring_dist = abs(math.hypot(nx, ny) - 0.56)
            if ring_dist < 0.065:
                glow = 1.0 - ring_dist / 0.065
                r = min(255, int(r + glow * 45))
                g = min(255, int(g + glow * 175))
                b = min(255, int(b + glow * 235))

            in_shaft = abs(nx) < 0.075 and -0.28 <= ny <= 0.14
            in_head = 0.02 <= ny <= 0.30 and abs(nx) <= (0.30 - ny) * 1.15
            if in_shaft or in_head:
                r, g, b = 120, 232, 255

            rows.extend((r, g, b, alpha))

    def png_chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack("!I", len(data))
            + tag
            + data
            + struct.pack("!I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    ihdr = struct.pack("!IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=6)
    return b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr) + png_chunk(b"IDAT", idat) + png_chunk(b"IEND", b"")

entries = bytearray()
for ostype, px in ((b"ic07", 128), (b"ic08", 256), (b"ic09", 512)):
    png = render_png(px)
    entries.extend(ostype)
    entries.extend(struct.pack("!I", 8 + len(png)))
    entries.extend(png)

with open(out_icns, "wb") as f:
    f.write(b"icns")
    f.write(struct.pack("!I", 8 + len(entries)))
    f.write(entries)
PY
fi

cat > "$CONTENTS_DIR/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>Helium</string>
    <key>CFBundleExecutable</key>
    <string>Helium</string>
    <key>CFBundleIconFile</key>
    <string>Helium</string>
    <key>CFBundleIdentifier</key>
    <string>com.helium.downloader</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>Helium</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>0.1.0</string>
    <key>CFBundleVersion</key>
    <string>1</string>
    <key>LSMinimumSystemVersion</key>
    <string>13.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
PLIST

codesign --force --deep --sign - "$BUNDLE_DIR"
touch "$BUNDLE_DIR"
echo "Created macOS app bundle at: $BUNDLE_DIR"
