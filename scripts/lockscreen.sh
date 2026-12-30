#!/bin/sh
set -eu
[ "$(uname)" = Darwin ] || exit 0
cd "$(dirname "$0")/../src-tauri"
code=lockscreen
maker=target/lockscreen/mado-maker
app=target/lockscreen/MadoLive.appex
work=target/lockscreen/work
binary="$app/Contents/MacOS/MadoLive"
if [ -f "$binary" ] && [ -z "$(find "$code" maker ../scripts/lockscreen.sh -newer "$binary")" ]; then exit 0; fi
mkdir -p "$work" "$app/Contents/MacOS" "$app/Contents/Resources"

compile() {
  xcrun swiftc -swift-version 6 -target "$1-apple-macos26.0" -O -wmo -application-extension -Xlinker -e -Xlinker _NSExtensionMain -module-name MadoLive \
    -enable-upcoming-feature MemberImportVisibility -enable-upcoming-feature NonisolatedNonsendingByDefault -enable-upcoming-feature InferIsolatedConformances \
    -import-objc-header "$code/WallpaperExtension-Bridging-Header.h" "$code"/*.swift -o "$work/$1"
}
helper() { xcrun swiftc -swift-version 6 -target "$1-apple-macos13.0" -O maker/main.swift -o "$work/maker-$1"; }
compile arm64 & one=$!
compile x86_64 & two=$!
helper arm64 & three=$!
helper x86_64 & four=$!
for job in $one $two $three $four; do wait "$job"; done

lipo -create "$work/maker-arm64" "$work/maker-x86_64" -output "$maker"
strip -x "$maker"
codesign --force --sign - --options runtime "$maker"

for kind in arm64 x86_64; do
  nm -u "$work/$kind" | grep -q '_NSExtensionMain$' || { echo "macOS would close Mado Live straight away: _NSExtensionMain is missing" >&2; exit 1; }
done
lipo -create "$work/arm64" "$work/x86_64" -output "$binary"
strip -x "$binary"
cp "$code/Info.plist" "$app/Contents/"
cp "$code/LICENSE" "$app/Contents/Resources/Phosphene-LICENSE.txt"
codesign --force --sign - --options runtime --entitlements "$code/sandbox.entitlements" "$app"
