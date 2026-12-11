#!/usr/bin/env bash
# Stage the Foliyo Nightly-only handoff for the Arch packager.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
source_tree="$1"
work="$2"
destination="$3"
basename="$4"
stage="$work/$basename"

mkdir -p "$work"
cp -R "$source_tree" "$stage"
mkdir "$stage/bin/.foliyo-nightly"
mv "$stage/bin/foliyo" "$stage/bin/.foliyo-nightly/foliyo"
cp "$here/nightly-launcher.sh" "$stage/bin/foliyo"
chmod 755 "$stage/bin/foliyo"
tar -C "$work" -czf "$destination/$basename.tar.gz" "$basename"
echo "wrote $destination/$basename.tar.gz"
