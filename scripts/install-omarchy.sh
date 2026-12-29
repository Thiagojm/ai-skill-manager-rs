#!/usr/bin/env bash
# Installs the latest AI Skill Manager release in the home folder of an Omarchy (Arch-based) system.
# Run it again to repair the program, menu entry or icons; the app updates itself.
set -euo pipefail

RELEASE=https://github.com/Thiagojm/ai-skill-manager-rs/releases/latest/download
work=

# Everything runs from a function, so an interrupted `curl | bash` download runs nothing.
main() {
  local package bin="$HOME/.local/bin" share="$HOME/.local/share" program size
  program="$bin/ai-skill-manager"
  [[ $(uname -m) == x86_64 ]] || fail 'only x86_64 is supported.'
  command -v pacman >/dev/null || fail 'pacman was not found; this installer is for Omarchy.'

  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  mkdir "$work/files"

  echo 'Downloading the latest release…'
  curl -fsSL -o "$work/SHA256SUMS.txt" "$RELEASE/SHA256SUMS.txt"
  package=$(awk '$2 ~ /^[A-Za-z0-9._-]+_amd64\.deb$/ { print $2; exit }' "$work/SHA256SUMS.txt")
  [[ -n $package ]] || fail 'the release has no Linux package.'
  curl -fsSL -o "$work/$package" "$RELEASE/$package"
  (cd "$work" && grep -F "  $package" SHA256SUMS.txt | sha256sum --quiet --strict -c -) ||
    fail 'the downloaded package does not match its checksum.'
  bsdtar -xOf "$work/$package" 'data.tar*' | bsdtar -xf - -C "$work/files"

  echo 'Installing webkit2gtk-4.1, which the app needs…'
  sudo pacman -S --needed --noconfirm webkit2gtk-4.1
  # Pacman does not know about this app; as a dependency the library would be removed as an orphan.
  sudo pacman -D --asexplicit webkit2gtk-4.1

  mkdir -p "$bin" "$share/applications"
  # Staged beside the program, so the swap is atomic even while the app runs.
  install -m755 "$work/files/usr/bin/ai-skill-manager" "$program.new"
  if [[ -f $program ]] && ! cmp -s "$program" "$program.new"; then
    cp -p "$program" "$program.previous"
  fi
  mv "$program.new" "$program"
  for size in 32x32 128x128 512x512; do
    install -Dm644 {"$work/files/usr/share","$share"}"/icons/hicolor/$size/apps/ai-skill-manager.png"
  done
  # The menu may not have ~/.local/bin in its PATH.
  sed "s|^Exec=.*|Exec=\"$program\"|" "$work/files/usr/share/applications/com.tjm.ai-skill-manager.desktop" \
    > "$share/applications/com.tjm.ai-skill-manager.desktop"

  echo "Installed $package. Open AI Skill Manager from the application menu."
}

fail() {
  echo "Not installed: $1" >&2
  exit 1
}

main
