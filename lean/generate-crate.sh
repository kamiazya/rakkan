#!/usr/bin/env bash
# Write the 15 generated files of crates/rakkan-kernels from the Lean models of this
# directory: `lake build` (which also checks the proofs), then regenerate.sh into a temporary
# directory, so that a failing generator leaves the crate unchanged, then a copy of each file
# into the crate. The other files of the crate are written by hand and are not touched.
# check.sh (CI job `lean`) fails when the committed files differ from what this writes.
#
# Usage: bash lean/generate-crate.sh
# Commit the result.
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
dest="$here/../crates/rakkan-kernels"
if [ -d "$HOME/.elan/bin" ]; then
  export PATH="$HOME/.elan/bin:$PATH"
fi
[ -f "$dest/Cargo.toml" ] || { echo "no crate at $dest" >&2; exit 1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

(cd "$here" && lake build)
bash "$here/regenerate.sh" "$tmp/crate"

files=0
while IFS= read -r f; do
  [ -s "$tmp/crate/$f" ] || { echo "generated file is empty: $f" >&2; exit 1; }
  files=$((files + 1))
done < <(cd "$tmp/crate" && find . -type f | sed 's#^\./##' | LC_ALL=C sort)
[ "$files" -eq 15 ] || { echo "expected 15 files, got $files" >&2; exit 1; }

(cd "$tmp/crate" && find . -type f | sed 's#^\./##' | LC_ALL=C sort) | while IFS= read -r f; do
  mkdir -p "$dest/$(dirname "$f")"
  cp "$tmp/crate/$f" "$dest/$f"
  echo "wrote crates/rakkan-kernels/$f"
done
