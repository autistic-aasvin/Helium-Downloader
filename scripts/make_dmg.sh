#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(grep -m1 '^version = ' "$ROOT_DIR/Cargo.toml" | cut -d'"' -f2)"
ARCH="$(uname -m)"
APP_NAME="Helium"
VOL_NAME="Helium"
DMG_NAME="Helium-${VERSION}-macOS-${ARCH}.dmg"
OUT_DMG="$ROOT_DIR/dist/$DMG_NAME"
APP_BUNDLE="$ROOT_DIR/dist/$APP_NAME.app"
BG_SRC="$ROOT_DIR/assets/dmg_background.png"

# Build the .app bundle first
"$ROOT_DIR/scripts/bundle_macos.sh"

WORK_DIR="/tmp/helium_dmg_$$"
STAGE_DIR="$WORK_DIR/stage"
RW_DMG="$WORK_DIR/Helium-rw.dmg"
MOUNT_POINT="/Volumes/$VOL_NAME"

cleanup() {
    if mount | grep -q "$MOUNT_POINT"; then
        hdiutil detach "$MOUNT_POINT" -quiet || hdiutil detach "$MOUNT_POINT" -force -quiet || true
    fi
    rm -rf "$WORK_DIR"
}
trap cleanup EXIT

rm -rf "$WORK_DIR"
mkdir -p "$STAGE_DIR/.background"

cp -R "$APP_BUNDLE" "$STAGE_DIR/$APP_NAME.app"
ln -s /Applications "$STAGE_DIR/Applications"

# Build HiDPI Retina background.tiff (660x400 @1x + 1320x800 @2x)
BG_1X="$WORK_DIR/bg_1x.png"
BG_2X="$WORK_DIR/bg_2x.png"
sips -z 400 660 "$BG_SRC" --out "$BG_1X" >/dev/null
cp "$BG_SRC" "$BG_2X"
tiffutil -cathidpicheck "$BG_1X" "$BG_2X" -out "$STAGE_DIR/.background/background.tiff" >/dev/null 2>&1 || cp "$BG_1X" "$STAGE_DIR/.background/background.png"

echo "Creating writable DMG..."
hdiutil create \
    -volname "$VOL_NAME" \
    -srcfolder "$STAGE_DIR" \
    -ov \
    -format UDRW \
    -fs HFS+ \
    "$RW_DMG" >/dev/null

echo "Mounting DMG to apply Finder layout..."
ATTACH_OUT="$(hdiutil attach -readwrite -noverify -noautoopen "$RW_DMG")"
DEVICE="$(echo "$ATTACH_OUT" | awk '/\/Volumes\// {print $1; exit}')"
MOUNT_DIR="$(echo "$ATTACH_OUT" | awk -F'\t' '/\/Volumes\// {print $NF; exit}')"

BG_FILE="background.tiff"
if [ ! -f "$MOUNT_DIR/.background/$BG_FILE" ]; then
    BG_FILE="background.png"
fi

osascript <<OSA
tell application "Finder"
    tell disk "$VOL_NAME"
        open
        set current view of container window to icon view
        set toolbar visible of container window to false
        set statusbar visible of container window to false
        set the bounds of container window to {200, 140, 860, 568}
        set viewOptions to the icon view options of container window
        set arrangement of viewOptions to not arranged
        set icon size of viewOptions to 108
        set text size of viewOptions to 13
        set background picture of viewOptions to file ".background:$BG_FILE"
        set position of item "$APP_NAME.app" of container window to {168, 184}
        set position of item "Applications" of container window to {492, 184}
        close
        open
        update without registering applications
        delay 2
    end tell
end tell
OSA

sync
hdiutil detach "$DEVICE" -quiet || hdiutil detach "$MOUNT_DIR" -force -quiet

rm -f "$OUT_DMG"
echo "Compressing final DMG..."
hdiutil convert "$RW_DMG" -format UDZO -imagekey zlib-level=9 -o "$OUT_DMG" >/dev/null

echo "Created DMG at: $OUT_DMG"
ls -lh "$OUT_DMG"
