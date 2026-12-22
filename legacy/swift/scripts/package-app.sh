#!/usr/bin/env bash
set -euo pipefail

APP_DISPLAY_NAME="Dont Touch vlv"
EXECUTABLE_NAME="Dont-Touch-vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_DIR="$ROOT_DIR/dist/$APP_DISPLAY_NAME.app"
CONTENTS_DIR="$APP_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"
APP_VERSION="${APP_VERSION:-1.1.1}"
APP_BUILD="${APP_BUILD:-1}"

cd "$ROOT_DIR"
python3 scripts/generate-app-icon.py
python3 scripts/generate-sounds.py
iconutil -c icns "$ROOT_DIR/Assets/AppIcon.iconset" -o "$ROOT_DIR/Assets/AppIcon.icns"
swift build -c release

rm -rf "$APP_DIR"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR"
cp ".build/release/$EXECUTABLE_NAME" "$MACOS_DIR/$EXECUTABLE_NAME"
cp "$ROOT_DIR/Assets/AppIcon.icns" "$RESOURCES_DIR/AppIcon.icns"
cp -R "$ROOT_DIR/Assets/Sounds" "$RESOURCES_DIR/Sounds"
cp "$ROOT_DIR/Support/Info.plist" "$CONTENTS_DIR/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleShortVersionString $APP_VERSION" "$CONTENTS_DIR/Info.plist"
/usr/libexec/PlistBuddy -c "Set :CFBundleVersion $APP_BUILD" "$CONTENTS_DIR/Info.plist"

chmod +x "$MACOS_DIR/$EXECUTABLE_NAME"
codesign --force --deep --sign - "$APP_DIR"
echo "Created $APP_DIR"
