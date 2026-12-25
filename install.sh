#!/bin/sh
# Installs Mado, or updates it to the newest version. Your wallpapers and settings are kept.
set -eu

main() {
  folder="${MADO_APPS:-/Applications}"
  app="$folder/Mado.app"

  [ "$(uname)" = Darwin ] || stop "Mado only works on the Mac for now."
  [ "$(sw_vers -productVersion | cut -d. -f1)" -ge 13 ] || stop "Mado needs macOS 13 or later."
  [ -w "$folder" ] || stop "You can't add apps to $folder. Try again from an administrator account."

  work="$(mktemp -d)"
  trap 'hdiutil detach -quiet "$work/disk" 2>/dev/null || true; rm -rf "$work"' EXIT

  echo "Downloading Mado. It can take a minute to start."
  curl -fL --progress-bar https://github.com/buricodes/mado/releases/latest/download/Mado.dmg -o "$work/Mado.dmg"
  mkdir "$work/disk"
  hdiutil attach -quiet -nobrowse -readonly -mountpoint "$work/disk" "$work/Mado.dmg"
  codesign --verify --deep --strict "$work/disk/Mado.app" || stop "The download is damaged. Please try again."

  pkill -f "^$app/Contents/MacOS/mado" && sleep 2 || true
  rsync -a --delete "$work/disk/Mado.app/" "$app/"
  open "$app"
  echo "Mado is installed. Look for the M in the menu bar."
}

stop() { echo "$1" >&2; exit 1; }

main
