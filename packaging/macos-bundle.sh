#!/bin/sh
# Builds "ShapeShop 3D.app" from a compiled binary and zips it.
# Usage: packaging/macos-bundle.sh <binary> <version> <out-dir>
set -eu
BIN="$1"
VERSION="$2"
OUT="$3"
APP="$OUT/ShapeShop 3D.app"

mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/shapeshop3d"
chmod +x "$APP/Contents/MacOS/shapeshop3d"

# Icon
ICONSET="$OUT/AppIcon.iconset"
mkdir -p "$ICONSET"
for s in 16 32 128 256 512; do
  "$BIN" --write-icon "$ICONSET/icon_${s}x${s}.png" "$s"
  d=$((s * 2))
  "$BIN" --write-icon "$ICONSET/icon_${s}x${s}@2x.png" "$d"
done
iconutil -c icns "$ICONSET" -o "$APP/Contents/Resources/AppIcon.icns"

cat > "$APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>ShapeShop 3D</string>
  <key>CFBundleDisplayName</key><string>ShapeShop 3D</string>
  <key>CFBundleIdentifier</key><string>io.github.kiischti.shapeshop3d</string>
  <key>CFBundleExecutable</key><string>shapeshop3d</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

# Ad-hoc signature so Apple Silicon Macs will run it.
xattr -cr "$APP"
codesign --force --deep -s - "$APP"
(cd "$OUT" && ditto -c -k --keepParent "ShapeShop 3D.app" "ShapeShop3D-$VERSION-macOS.zip")
