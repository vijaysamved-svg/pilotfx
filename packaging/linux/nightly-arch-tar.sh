#!/usr/bin/env bash
# Stage the PilotFX Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.pilotfx-nightly"
mv "$stage/bin/pilotfx" "$stage/bin/.pilotfx-nightly/pilotfx"
cp "$here/nightly-arch-launch.sh" "$stage/bin/pilotfx"
chmod 755 "$stage/bin/pilotfx"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
