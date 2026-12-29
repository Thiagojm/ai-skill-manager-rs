#!/usr/bin/env bash
# Runs the Omarchy installer against a disposable home folder, with fake curl, sudo and pacman.
set -euo pipefail

installer=$(realpath "$(dirname "$0")/install-omarchy.sh")
root=$(mktemp -d)
trap 'rm -rf "$root"' EXIT
mkdir -p "$root"/{stubs,release,'home folder'}
export RELEASE_FILES="$root/release" CALLS="$root/calls" HOME="$root/home folder" PATH="$root/stubs:$PATH"

cat > "$root/stubs/curl" <<'STUB'
#!/usr/bin/env bash
# curl -fsSL -o <output> <url>
cp "$RELEASE_FILES/${4##*/}" "$3"
STUB
printf '#!/bin/sh\nexec "$@"\n' > "$root/stubs/sudo"
printf '#!/bin/sh\necho "$*" >> "$CALLS"\n' > "$root/stubs/pacman"
chmod +x "$root"/stubs/*

package=AI.Skill.Manager_9.9.9_amd64.deb
publish() { # <program content>
  local tree="$root/tree" size
  mkdir -p "$tree"/usr/{bin,share/applications}
  echo "$1" > "$tree/usr/bin/ai-skill-manager"
  printf '[Desktop Entry]\nExec=ai-skill-manager\nName=AI Skill Manager\n' > "$tree/usr/share/applications/com.tjm.ai-skill-manager.desktop"
  for size in 32x32 128x128 512x512; do
    mkdir -p "$tree/usr/share/icons/hicolor/$size/apps"
    echo "$size" > "$tree/usr/share/icons/hicolor/$size/apps/ai-skill-manager.png"
  done
  bsdtar -czf "$root/data.tar.gz" -C "$tree" ./usr
  echo 2.0 > "$root/debian-binary"
  (cd "$root" && bsdtar --format=ar -cf "release/$package" debian-binary data.tar.gz)
  (cd "$root/release" && sha256sum "$package" > SHA256SUMS.txt)
}
check() { "$@" || { echo "FAILED: $*" >&2; exit 1; }; }
program="$HOME/.local/bin/ai-skill-manager"

publish one
bash < "$installer" # As in `curl | bash`.
check test "$(cat "$program")" = one
check test -x "$program"
check test ! -e "$program.previous"
check grep -qxF "Exec=\"$program\"" "$HOME/.local/share/applications/com.tjm.ai-skill-manager.desktop"
for size in 32x32 128x128 512x512; do
  check test "$(cat "$HOME/.local/share/icons/hicolor/$size/apps/ai-skill-manager.png")" = "$size"
done
check grep -qx -- '-D --asexplicit webkit2gtk-4.1' "$CALLS"

publish two
bash "$installer"
bash "$installer" # Repairing the same version keeps the older program.
check test "$(cat "$program")" = two
check test "$(cat "$program.previous")" = one
check test ! -e "$program.new"

rm "$CALLS"
echo tampered >> "$root/release/$package"
if bash "$installer"; then echo 'FAILED: accepted a wrong checksum' >&2; exit 1; fi
check test "$(cat "$program")" = two
check test ! -e "$CALLS"

echo 'install-omarchy: all checks passed'
