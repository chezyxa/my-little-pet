#!/bin/bash
# Builds dist/My-little-pet.dmg: the app, a link to Applications and a note on the first launch.
set -euo pipefail
cd "$(dirname "$0")"
./bundle.sh
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
ditto "dist/My little pet.app" "$stage/My little pet.app"
ln -s /Applications "$stage/Applications"
cat > "$stage/READ ME FIRST.txt" <<'T'
1. Drag "My little pet" onto the Applications folder.
2. Open it. macOS will refuse the first time and say it could not check
   the app. This is expected: the app is not signed with a paid Apple
   developer certificate and Apple has not checked it. Click Done.
3. Open System Settings > Privacy & Security, scroll down to the line about
   "My little pet" and click Open Anyway. You need to do this only once
   for each version you download by hand.

Do this only if you trust the project. The source code is open, and you can
build the app yourself instead: https://github.com/chezyxa/my-little-pet

The pet appears on the desktop, and its icon in the menu bar.
To remove it, choose Quit in its menu and move the app to the Trash.
Its settings are in ~/Library/Application Support/My little pet

This version is for Macs with Apple silicon (M1 or later).
T
hdiutil create -quiet -ov -volname "My little pet" -srcfolder "$stage" -format UDZO "dist/My-little-pet.dmg"
echo "Done: dist/My-little-pet.dmg"
