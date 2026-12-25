#!/bin/bash
# Builds dist/My little pet.app: release binary, icon, Info.plist, local signature.
set -euo pipefail
cd "$(dirname "$0")"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
# The build folder must not end up in the panic messages of a program others download.
export RUSTFLAGS="--remap-path-prefix=$HOME=/build"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
cargo build --release
app="dist/My little pet.app/Contents"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$app/MacOS" "$app/Resources" "$tmp/i.iconset"
cp target/release/my-little-pet "$app/MacOS/my-little-pet"
target/release/my-little-pet --icon "$tmp/icon.bmp"
sips -s format png "$tmp/icon.bmp" --out "$tmp/icon.png" >/dev/null
for n in 16 32 128 256 512; do
  sips -z $n $n "$tmp/icon.png" --out "$tmp/i.iconset/icon_${n}x${n}.png" >/dev/null
  sips -z $((n * 2)) $((n * 2)) "$tmp/icon.png" --out "$tmp/i.iconset/icon_${n}x${n}@2x.png" >/dev/null
done
iconutil -c icns "$tmp/i.iconset" -o "$app/Resources/egg.icns"
# macOS remembers icons by file name, so a new picture gets a new name.
rm -f "$app/Resources/icon.icns"
cat > "$app/Info.plist" <<P
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>My little pet</string>
  <key>CFBundleDisplayName</key><string>My little pet</string>
  <key>CFBundleIdentifier</key><string>io.github.chezyxa.my-little-pet</string>
  <key>CFBundleExecutable</key><string>my-little-pet</string>
  <key>CFBundleIconFile</key><string>egg</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
P
codesign --force --sign - "dist/My little pet.app"
# A new date makes Finder look at the icon again.
touch "dist/My little pet.app"
echo "Done: dist/My little pet.app"
