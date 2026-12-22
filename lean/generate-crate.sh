#!/usr/bin/env bash
# Write the 15 generated files of crates/rakkan-kernels from the Lean models of this
# directory: `lake build` (which also checks the proofs), then regenerate.sh into a temporary
# directory, so that a failing generator leaves the crate unchanged, then a copy of each file
# into the crate. The other files of the crate are written by hand and are not touched.
# check.sh (CI job `lean`) fails when the committed files differ from what this writes.
#
# When a copy fails, or HUP, INT, PIPE or TERM arrives while the files are copied, the files
# already replaced get their previous content back, and the exit code is not 0. This is not
# atomic: a reader can see a mix during the copies, and SIGKILL or a power loss can leave one.
# When a file cannot be put back, the previous files are kept and their directory is printed.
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
replacing=""
on_exit() {
  local f failed=""
  trap '' HUP INT PIPE TERM
  if [ -n "$replacing" ]; then
    while IFS= read -r f; do
      if [ ! -e "$tmp/previous/$f" ]; then
        rm -f "$dest/$f" || failed=1
      elif ! cmp -s "$tmp/previous/$f" "$dest/$f"; then
        cp "$tmp/previous/$f" "$dest/$f" || failed=1
      fi
    done < "$tmp/files"
    if [ -n "$failed" ]; then
      echo "FAIL: not every file was put back; the previous files are in $tmp/previous" >&2
      return
    fi
    echo "FAIL: the copy stopped; crates/rakkan-kernels has its previous files" >&2 || true
  fi
  rm -rf "$tmp"
}
trap on_exit EXIT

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

(cd "$tmp/crate" && find . -type f | sed 's#^\./##' | LC_ALL=C sort) > "$tmp/files"
while IFS= read -r f; do
  [ -e "$dest/$f" ] || continue
  mkdir -p "$tmp/previous/$(dirname "$f")"
  cp "$dest/$f" "$tmp/previous/$f"
done < "$tmp/files"

trap 'trap "" HUP INT PIPE TERM; exit 129' HUP
trap 'trap "" HUP INT PIPE TERM; exit 130' INT
trap 'trap "" HUP INT PIPE TERM; exit 141' PIPE
trap 'trap "" HUP INT PIPE TERM; exit 143' TERM
replacing=1
while IFS= read -r f; do
  mkdir -p "$dest/$(dirname "$f")"
  cp "$tmp/crate/$f" "$dest/$f"
  echo "wrote crates/rakkan-kernels/$f"
done < "$tmp/files"
replacing=""
