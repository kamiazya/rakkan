#!/usr/bin/env bash
# Check the generation request of crates/rakkan-kernels (RakkanRequest.lean) with takakazu's
# Evidentc.GenerationRequest, at the evidentc commit pinned in lakefile.toml here:
#
#   1. the evidentc package is at the pinned commit (read from the `rev` line of lakefile.toml);
#   2. lake build in lean/ (nothing new after lean/check.sh), whose evidentc pin is unchanged:
#      Check.lean reads the four models from there, since they do not compile against this
#      package's evidentc;
#   3. lake build here: the module and the request;
#   4. Check.lean: the request against the models' environment, the crate's file tree,
#      lean/evident-kernels.sha256 and crates/rakkan-kernels/hand-written.txt (the same lists
#      tests/file_classification.rs reads), the functions each generated file defines and the
#      function names the models declare;
#   5. Controls.lean: the negative controls, each with its exact expected result.
#
# It reads the crate and lean/, and writes only into the .lake directories of lean/ and of this
# directory. The proofs of the models and the files they generate are checked by lean/check.sh,
# not here. Every Lean and Lake process after the fetch runs under the memory bound of
# lean/check.sh.
#
# Usage: bash lean/generation-request/check.sh
set -euo pipefail

cd "$(dirname "$0")"
if [ -d "$HOME/.elan/bin" ]; then
  export PATH="$HOME/.elan/bin:$PATH"
fi
export MALLOC_ARENA_MAX=2

current=""
on_exit() {
  status=$?
  if [ "$status" -ne 0 ]; then
    echo "FAIL: ${current:-setup} (exit code $status)" >&2
  fi
}
trap on_exit EXIT

step() {
  current="$1"
  echo "==> $1"
}

rss_kib=$(sed -n 's/^rss_kib=\([0-9]*\)$/\1/p' ../check.sh)
vm_kib=$(sed -n 's/^vm_kib=\([0-9]*\)$/\1/p' ../check.sh)
rev=$(sed -n 's/^rev = "\([0-9a-f]\{40\}\)"$/\1/p' lakefile.toml)
[ -n "$rss_kib" ] && [ -n "$vm_kib" ] || { echo "no memory bound in ../check.sh" >&2; exit 1; }
[ "$(printf '%s\n' "$rev" | grep -c .)" -eq 1 ] || { echo "expected one rev in lakefile.toml" >&2; exit 1; }
evidentc=.lake/packages/evidentc
# The models' .olean files are read by this package's Lean, so both must be the same toolchain.
cmp -s lean-toolchain ../lean-toolchain || {
  echo "lean-toolchain differs from ../lean-toolchain; the models' .olean files would not load" >&2
  exit 1
}

step "fetch the evidentc package"
lake env true

step "the evidentc package is takakazu $rev"
got=$(git -C "$evidentc" rev-parse HEAD)
[ "$got" = "$rev" ] || { echo "evidentc is at $got, expected $rev (run lake update evidentc)" >&2; exit 1; }

mem() {
  python3 -I "$evidentc/scripts/lean-mem.py" "$rss_kib" --vm-kib "$vm_kib" -- "$@"
}

main_rev=$(sed -n 's/^rev=\([0-9a-f]\{40\}\)$/\1/p' ../check.sh)
step "the models' environment: lake build in lean/, whose evidentc is takakazu $main_rev"
(cd .. && mem lake build)
got=$(git -C ../.lake/packages/evidentc rev-parse HEAD)
[ "$got" = "$main_rev" ] || { echo "lean/ has evidentc $got, expected $main_rev" >&2; exit 1; }

step "lake build"
mem lake build

step "the request against the crate (Check.lean)"
mem lake env lean Check.lean

step "negative controls (Controls.lean)"
mem lake env lean Controls.lean

current=""
echo "The generation request agrees with the crate."
