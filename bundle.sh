#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked
app="Camoufox.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources/node_modules" target/Camoufox.iconset
cp target/debug/camoufox-app "$app/MacOS/camoufox-app"
cp -R node_modules/playwright-core "$app/Resources/node_modules/"
target/debug/camoufox-app target/mark.png
for i in 16 32 128 256 512; do
    sips -z "$i" "$i" target/mark.png --out "target/Camoufox.iconset/icon_${i}x${i}.png" >/dev/null
    sips -z "$((i*2))" "$((i*2))" target/mark.png --out "target/Camoufox.iconset/icon_${i}x${i}@2x.png" >/dev/null
done
iconutil -c icns target/Camoufox.iconset -o "$app/Resources/Camoufox.icns"
cat > "$app/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>local.camoufox.manager</string>
<key>CFBundleName</key><string>Camoufox</string>
<key>CFBundleDisplayName</key><string>Camoufox</string>
<key>CFBundleExecutable</key><string>camoufox-app</string>
<key>CFBundleIconFile</key><string>Camoufox</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.5.0</string>
<key>CFBundleVersion</key><string>5</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - Camoufox.app
codesign --verify Camoufox.app
