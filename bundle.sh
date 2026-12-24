#!/bin/bash
# Собирает dist/My little pet.app: релизный бинарник, иконка, Info.plist, локальная подпись.
set -euo pipefail
cd "$(dirname "$0")"
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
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
iconutil -c icns "$tmp/i.iconset" -o "$app/Resources/icon.icns"
cat > "$app/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>My little pet</string>
  <key>CFBundleDisplayName</key><string>My little pet</string>
  <key>CFBundleIdentifier</key><string>io.github.chezyxa.my-little-pet</string>
  <key>CFBundleExecutable</key><string>my-little-pet</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSLocalNetworkUsageDescription</key><string>Чтобы питомец мог ходить в гости к питомцам на соседних компьютерах. Работает, только если включить гостей в меню.</string>
</dict></plist>
P
codesign --force --sign - "dist/My little pet.app"
echo "Готово: dist/My little pet.app"
