#!/bin/sh
set -eu
cd "$(dirname "$0")"
profile=debug
package=Tocanix.app
if [ "${1:-}" = "--release" ]; then
    profile=release
    cargo build --locked --release --bins
    mkdir -p target
    package="$(mktemp -d target/installer.XXXXXX)/Tocanix.app"
else
    cargo build --locked --bins
fi
app="$package/Contents"
mkdir -p "$app/MacOS" "$app/Resources/node_modules" target/Tocanix.iconset
for bin in tocanix-server tocanix; do
    cp "target/$profile/$bin" "$app/MacOS/$bin.new"
    mv -f "$app/MacOS/$bin.new" "$app/MacOS/$bin"
done
codesign --force --sign - "$app/MacOS/tocanix-server"
node -e 'for(const p of Object.keys(require("./package-lock.json").packages)) if(p.startsWith("node_modules/")) console.log(p)' |
while read -r module; do
    mkdir -p "$app/Resources/$module"
    cp -R "$module/." "$app/Resources/$module/"
done
if [ "$profile" = release ]; then
    # Copy only Node, npm and their licenses. Never include global packages or user config.
    runtime="$app/Resources/runtime"
    node="$(node -p 'process.execPath')"
    prefix="$(dirname "$(dirname "$node")")"
    npm_dir="${TOCANIX_NPM_DIR:-$prefix/lib/node_modules/npm}"
    test -f "$npm_dir/bin/npm-cli.js"
    test -f "$prefix/LICENSE"
    test ! -e "$npm_dir/.npmrc"
    mkdir -p "$runtime/bin" "$runtime/lib/node_modules"
    cp "$node" "$runtime/bin/node"
    cp "$prefix/LICENSE" "$runtime/LICENSE"
    cp -R "$npm_dir" "$runtime/lib/node_modules/npm"
    ln -s ../lib/node_modules/npm/bin/npm-cli.js "$runtime/bin/npm"
    PATH="$PWD/$runtime/bin:/usr/bin:/bin" "$runtime/bin/npm" --version >/dev/null
    codesign --verify --strict "$runtime/bin/node"
fi
"target/$profile/tocanix" target/mark.png
for i in 16 32 128 256 512; do
    sips -z "$i" "$i" target/mark.png --out "target/Tocanix.iconset/icon_${i}x${i}.png" >/dev/null
    sips -z "$((i*2))" "$((i*2))" target/mark.png --out "target/Tocanix.iconset/icon_${i}x${i}@2x.png" >/dev/null
done
iconutil -c icns target/Tocanix.iconset -o "$app/Resources/Tocanix.icns"
cat > "$app/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>app.tocanix.desktop</string>
<key>CFBundleName</key><string>Tocanix</string>
<key>CFBundleDisplayName</key><string>Tocanix</string>
<key>CFBundleExecutable</key><string>tocanix</string>
<key>CFBundleIconFile</key><string>Tocanix</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.11.0</string>
<key>CFBundleVersion</key><string>15</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - "$package"
codesign --verify --deep --strict "$package"
if [ "$profile" = release ]; then
    printf '%s\n' "$package" > target/installer-app.path
fi
