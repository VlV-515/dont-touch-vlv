#!/usr/bin/env bash
set -euo pipefail

ARCHIVE_NAME_PREFIX="Dont-Touch-vlv"
APP_DISPLAY_NAME="Dont Touch vlv"
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIST_DIR="$ROOT_DIR/dist"
VERSION="$(node -p "require('$ROOT_DIR/package.json').version")"

ARCHIVE_NAME="$ARCHIVE_NAME_PREFIX-$VERSION-macos-$(uname -m)-unsigned.zip"
ARCHIVE_PATH="$DIST_DIR/$ARCHIVE_NAME"

"$ROOT_DIR/scripts/package-app.sh"

rm -f "$ARCHIVE_PATH" "$ARCHIVE_PATH.sha256"
(
  cd "$DIST_DIR"
  /usr/bin/ditto -c -k --sequesterRsrc --keepParent "$APP_DISPLAY_NAME.app" "$ARCHIVE_NAME"
  shasum -a 256 "$ARCHIVE_NAME" > "$ARCHIVE_NAME.sha256"
)

echo "Created $ARCHIVE_PATH"
echo "Created $ARCHIVE_PATH.sha256"
echo "Release build: ad-hoc signed only. No Developer ID. Not notarized."
