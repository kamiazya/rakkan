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

# The memory bound of every Lean and Lake process, read from check.sh (rss_kib, vm_kib, and
# the reasons there), run with takakazu's scripts/lean-mem.py; `lake env true` only fetches
# the evidentc package that holds it, which must be at the revision pinned in check.sh, as
# check.sh checks. A process over the bound stops this script before any file of the crate
# is written.
bound() { sed -n "s/^$1=\([0-9][0-9]*\)$/\1/p" "$here/check.sh"; }
rss_kib=$(bound rss_kib)
vm_kib=$(bound vm_kib)
rev=$(sed -n 's/^rev=\([0-9a-f]\{40\}\)$/\1/p' "$here/check.sh")
[ -n "$rss_kib" ] && [ -n "$vm_kib" ] || { echo "no memory bound in $here/check.sh" >&2; exit 1; }
[ -n "$rev" ] || { echo "no pinned revision in $here/check.sh" >&2; exit 1; }
export MALLOC_ARENA_MAX=2
(cd "$here" && lake env true)
got=$(git -C "$here/.lake/packages/evidentc" rev-parse HEAD)
[ "$got" = "$rev" ] || { echo "evidentc is at $got, expected $rev" >&2; exit 1; }
mem() {
  local status=0
  python3 -I "$here/.lake/packages/evidentc/scripts/lean-mem.py" "$rss_kib" --vm-kib "$vm_kib" \
    -- "$@" || status=$?
  if [ "$status" -eq 3 ]; then
    echo "FAIL: a process of \`$*\` went over the memory bound of $rss_kib KiB of resident" \
      "memory (rss_kib in lean/check.sh), or exited with 3; see the lean-mem line above" >&2
  fi
  return "$status"
}

(cd "$here" && mem lake build)
mem bash "$here/regenerate.sh" "$tmp/crate"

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
