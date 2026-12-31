#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build --locked
app="Camoufox.app/Contents"
mkdir -p "$app/MacOS" "$app/Resources/node_modules" target/Camoufox.iconset
for bin in camoufox-server camoufox-app; do
    cp "target/debug/$bin" "$app/MacOS/$bin.new"
    mv -f "$app/MacOS/$bin.new" "$app/MacOS/$bin"
done
codesign --force --sign - "$app/MacOS/camoufox-server"
node -e 'for(const p of Object.keys(require("./package-lock.json").packages)) if(p.startsWith("node_modules/")) console.log(p)' |
while read -r module; do
    mkdir -p "$app/Resources/$module"
    cp -R "$module/." "$app/Resources/$module/"
done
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
<key>CFBundleShortVersionString</key><string>0.10.0</string>
<key>CFBundleVersion</key><string>10</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - Camoufox.app
codesign --verify Camoufox.app
