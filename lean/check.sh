#!/usr/bin/env bash
# Check the Lean models of this directory and compare their generators' output with the
# crate crates/rakkan-kernels generated from them, and with the SHA-256 recorded from
# takakazu's evident-kernels crate that they were copied with.
#
#   1. lake build: the proofs of the four models (IntegerPrng, ChipWord, TilePattern, Crc16)
#      and their four generators.
#   2. The axioms of the main theorems, with the same lists and the same rules as the check.sh
#      of each source experiment in takakazu: Lean's three standard axioms only, and
#      Lean.ofReduceBool (or, from Lean 4.36, the auxiliary axiom NAME._native.TACTIC.ax_*
#      that native_decide and bv_decide add) only in the theorems named below with --native.
#      The checker is takakazu's scripts/check-axioms.py at the pinned commit. For IntegerPrng,
#      also the proven claims of its manifest against those axioms (claim_axioms.py, with its
#      negative controls).
#   3. The 15 files of crates/rakkan-kernels that come from these four models, regenerated
#      into a temporary directory (regenerate.sh), and their SHA-256 compared with
#      evident-kernels.sha256: those of the same files of takakazu's crate
#      crates/evident-kernels at commit d4100d6863233e17c46a83a9a8a409f09d2988c4, recorded from
#      that commit. The manifests, link_entry.wesl and tests.rs of each model of that crate are
#      not recorded: they were written by takakazu's crate assembly, not by these generators.
#   4. The same 15 regenerated files compared with `diff -u` against the committed files of
#      crates/rakkan-kernels, which generate-crate.sh writes. The other files of that crate are
#      written by hand and are not compared.
#
# Nothing is read from takakazu but the Lean library that the models build against and
# scripts/check-axioms.py, both at the pinned commit.
#
# Exit code 0 means every check passed.
#
# Usage: bash lean/check.sh
set -euo pipefail

cd "$(dirname "$0")"
if [ -d "$HOME/.elan/bin" ]; then
  export PATH="$HOME/.elan/bin:$PATH"
fi

current=""
tmp=""
on_exit() {
  status=$?
  if [ -n "$tmp" ]; then
    rm -rf "$tmp"
  fi
  if [ "$status" -ne 0 ]; then
    echo "FAIL: ${current:-setup} (exit code $status)" >&2
  fi
}
trap on_exit EXIT

step() {
  current="$1"
  echo "==> $1"
}

for tool in lake git python3 diff sed grep awk sha256sum; do
  command -v "$tool" >/dev/null || { echo "FAIL: required tool not found: $tool" >&2; exit 127; }
done

rev=d4100d6863233e17c46a83a9a8a409f09d2988c4
evidentc=.lake/packages/evidentc

step "lake build (checks the proofs)"
lake build

step "the evidentc package is takakazu $rev"
got=$(git -C "$evidentc" rev-parse HEAD)
[ "$got" = "$rev" ] || { echo "evidentc is at $got, expected $rev" >&2; exit 1; }

tmp="$(mktemp -d)"
check_axioms="$evidentc/scripts/check-axioms.py"

step "axioms: IntegerPrng"
# Lean breaks a long report over several lines; `join` puts each report on one line, and
# fails on a line that is not a report.
lake env lean Axioms/IntegerPrng.lean > "$tmp/integer-prng-axioms-raw.txt"
axioms=$(python3 -I claim_axioms.py join "$tmp/integer-prng-axioms-raw.txt")
echo "$axioms"
echo "$axioms" > "$tmp/integer-prng-axioms.txt"
# Only the bv_decide proof (step_injective) may trust the compiler (Lean.ofReduceBool).
python3 -I "$check_axioms" check --count 32 \
  --native IntegerPrng.step_injective <<<"$axioms"
# Every theorem named by a proven claim of the manifest has an axiom report, and the claim
# states Lean.ofReduceBool exactly where the theorem depends on it.
lake exe gen-integer-prng manifest > "$tmp/integer-prng-manifest.json"
python3 -I claim_axioms.py check "$tmp/integer-prng-axioms.txt" "$tmp/integer-prng-manifest.json"
# Negative controls: the same check rejects the manifest with the statement of any one of those
# theorems flipped, or with any one of them renamed to a theorem that has no report.
python3 -I claim_axioms.py controls "$tmp/integer-prng-axioms.txt" "$tmp/integer-prng-manifest.json"

step "axioms: ChipWord"
axioms=$(lake env lean Axioms/ChipWord.lean)
echo "$axioms"
# Only the bv_decide proof (wAcc_eq_chips) and the theorems built on it may trust the
# compiler; the lowering theorems and the state theorems must not.
python3 -I "$check_axioms" check --count 24 \
  --native ChipWord.wAcc_eq_chips \
  --native ChipWord.chipWordProgram_eval \
  --native ChipWord.chipWordRust_eval \
  --native ChipWord.chipWordWgsl_eval <<<"$axioms"

step "axioms: TilePattern"
axioms=$(lake env lean Axioms/TilePattern.lean)
echo "$axioms"
# Lean's three standard axioms only: no proof here may trust Lean.ofReduceBool.
python3 -I "$check_axioms" check --count 51 <<<"$axioms"

step "axioms: Crc16"
axioms=$(lake env lean Axioms/Crc16.lean)
echo "$axioms"
# Only the bv_decide proofs (stepU32_eq, bytes_eq) and the theorems built on them may trust
# the compiler; the lowering theorems must not.
python3 -I "$check_axioms" check --count 14 \
  --native Crc16.stepU32_eq \
  --native Crc16.bytes_eq \
  --native Crc16.crcProgram_eval \
  --native Crc16.crcRust_eval \
  --native Crc16.crcWgsl_eval <<<"$axioms"

step "regenerate the crate files of the four models"
g="$tmp/crate"
bash regenerate.sh "$g"

# compare DIR: diff -u each regenerated file against the file of the same path under DIR;
# fails unless there are exactly 15 and none is empty or differs.
compare() {
  local files=0 differ=0 f
  while IFS= read -r f; do
    files=$((files + 1))
    [ -s "$g/$f" ] || { echo "generated file is empty: $f" >&2; differ=$((differ + 1)); continue; }
    if diff -u "$1/$f" "$g/$f"; then
      echo "same: $f"
    else
      differ=$((differ + 1))
    fi
  done < <(cd "$g" && find . -type f | sed 's#^\./##' | LC_ALL=C sort)
  echo "files compared: $files, differing: $differ"
  [ "$files" -eq 15 ] || { echo "expected 15 files" >&2; exit 1; }
  [ "$differ" -eq 0 ] || { echo "the generated files differ from $1" >&2; exit 1; }
}

step "SHA-256 against crates/evident-kernels at d4100d6 (evident-kernels.sha256)"
# The path and SHA-256 of every regenerated file, as sha256sum prints them, in the order of
# the list; any missing, extra or differing file is a difference.
(cd "$g" && find . -type f | sed 's#^\./##' | LC_ALL=C sort | while IFS= read -r f; do
  sha256sum "$f"
done) > "$tmp/crate.sha256"
grep -v '^#' evident-kernels.sha256 > "$tmp/recorded.sha256"
[ "$(wc -l < "$tmp/recorded.sha256")" -eq 15 ] || { echo "expected 15 recorded files" >&2; exit 1; }
diff -u "$tmp/recorded.sha256" "$tmp/crate.sha256"
echo "same SHA-256: 15 files"

step "compare with crates/rakkan-kernels (run lean/generate-crate.sh to update it)"
compare ../crates/rakkan-kernels

current=""
echo "All Lean checks passed."
