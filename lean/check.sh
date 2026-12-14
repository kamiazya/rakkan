#!/usr/bin/env bash
# Check the Lean models of this directory and compare their generators' output with the
# evident-kernels crate that rakkan depends on.
#
#   1. lake build: the proofs of the four models (IntegerPrng, ChipWord, TilePattern, Crc16)
#      and their four generators.
#   2. The axioms of the main theorems, with the same lists and the same rules as the check.sh
#      of each source experiment in takakazu: Lean's three standard axioms only, and
#      Lean.ofReduceBool (or, from Lean 4.36, the auxiliary axiom NAME._native.TACTIC.ax_*
#      that native_decide and bv_decide add) only in the theorems named below with --native.
#      The checker is takakazu's scripts/check-axioms.py at the pinned commit. For IntegerPrng,
#      also the proven claims of its manifest against those axioms (check_claim_axioms.py).
#   3. Every file of crates/evident-kernels that takakazu's generate-crate.sh takes from these
#      four models, regenerated here into a temporary directory the same way, and compared
#      with `diff -u` against the crate at the pinned commit (.lake/packages/evidentc). The
#      manifests, link_entry.wesl and tests.rs of each model are not compared: they are
#      written by takakazu's experiments/evident-kernels (the manifests with claims and
#      mutant counts of that crate), not by these generators.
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

for tool in lake git python3 diff sed grep awk; do
  command -v "$tool" >/dev/null || { echo "FAIL: required tool not found: $tool" >&2; exit 127; }
done

rev=d4100d6863233e17c46a83a9a8a409f09d2988c4
evidentc=.lake/packages/evidentc
crate="$evidentc/crates/evident-kernels"

step "lake build (checks the proofs)"
lake build

step "the evidentc package is takakazu $rev"
got=$(git -C "$evidentc" rev-parse HEAD)
[ "$got" = "$rev" ] || { echo "evidentc is at $got, expected $rev" >&2; exit 1; }

tmp="$(mktemp -d)"
check_axioms="$evidentc/scripts/check-axioms.py"

step "axioms: IntegerPrng (experiments/integer-prng)"
# Lean breaks a long report over several lines; `join` puts each report on one line, and
# fails on a line that is not a report.
lake env lean Axioms/IntegerPrng.lean > "$tmp/integer-prng-axioms-raw.txt"
axioms=$(python3 -I "$evidentc/experiments/integer-prng/check_claim_axioms.py" join "$tmp/integer-prng-axioms-raw.txt")
echo "$axioms"
echo "$axioms" > "$tmp/integer-prng-axioms.txt"
# Only the bv_decide proof (step_injective) may trust the compiler (Lean.ofReduceBool).
python3 -I "$check_axioms" check --count 32 \
  --native IntegerPrng.step_injective <<<"$axioms"
# Every theorem named by a proven claim of the manifest has an axiom report, and the claim
# states Lean.ofReduceBool exactly where the theorem depends on it.
lake exe gen-integer-prng manifest > "$tmp/integer-prng-manifest.json"
python3 -I "$evidentc/experiments/integer-prng/check_claim_axioms.py" check \
  "$tmp/integer-prng-axioms.txt" "$tmp/integer-prng-manifest.json"

step "axioms: ChipWord (experiments/chip-word)"
axioms=$(lake env lean Axioms/ChipWord.lean)
echo "$axioms"
# Only the bv_decide proof (wAcc_eq_chips) and the theorems built on it may trust the
# compiler; the lowering theorems and the state theorems must not.
python3 -I "$check_axioms" check --count 24 \
  --native ChipWord.wAcc_eq_chips \
  --native ChipWord.chipWordProgram_eval \
  --native ChipWord.chipWordRust_eval \
  --native ChipWord.chipWordWgsl_eval <<<"$axioms"

step "axioms: TilePattern (experiments/tile-pattern)"
axioms=$(lake env lean Axioms/TilePattern.lean)
echo "$axioms"
# Lean's three standard axioms only: no proof here may trust Lean.ofReduceBool.
python3 -I "$check_axioms" check --count 51 <<<"$axioms"

step "axioms: Crc16 (experiments/crc16)"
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
mkdir -p "$g/src/random/xorshift32" "$g/src/random/chip_word" "$g/src/image/tile_pattern" \
  "$g/src/checksum/crc16_ccitt_false" "$g/src/shaders/random" "$g/src/shaders/image" \
  "$g/src/shaders/checksum"

# wesl_module SRC DEST: the per-model WGSL file as a WESL module whose functions are public,
# as experiments/evident-kernels/generate-crate.sh makes it.
wesl_module() {
  sed 's/^fn /public fn /' "$1" > "$2"
  grep -q '^public fn ' "$2" || { echo "no function in $1" >&2; exit 1; }
}

# tests_of EXPERIMENT: the unit test module that the experiment's generate-crate.sh appends
# to the generated Rust (its one `cat >> "$tmp/lib.rs" <<'RS'` block). This text is written
# by that script, not by the generator.
tests_of() {
  local script="$evidentc/experiments/$1/generate-crate.sh" n
  n=$(grep -c "^cat >> \"\$tmp/lib.rs\" <<'RS'\$" "$script" || true)
  [ "$n" -eq 1 ] || { echo "$script: expected one appended test block, found $n" >&2; exit 1; }
  awk "/^cat >> \"\\\$tmp\/lib.rs\" <<'RS'\$/ { on = 1; next } on && /^RS\$/ { exit } on { print }" "$script"
}

# integer-prng (experiments/integer-prng/generate-crate.sh, then evident-kernels).
lake exe gen-integer-prng rust-api > "$g/src/random/xorshift32.rs"
printf '\npub mod host;\n' >> "$g/src/random/xorshift32.rs"
lake exe gen-integer-prng rust-host > "$g/src/random/xorshift32/host.rs"
lake exe gen-integer-prng wesl > "$tmp/xorshift32.wgsl"
wesl_module "$tmp/xorshift32.wgsl" "$g/src/shaders/random/xorshift32.wesl"
lake exe gen-integer-prng oracle 20240601 1024 > "$g/src/random/xorshift32/vectors.txt"

# chip-word.
lake exe gen-chip-word rust > "$g/src/random/chip_word.rs"
tests_of chip-word >> "$g/src/random/chip_word.rs"
lake exe gen-chip-word wesl > "$tmp/xorshift32_chip_word.wgsl"
wesl_module "$tmp/xorshift32_chip_word.wgsl" "$g/src/shaders/random/chip_word.wesl"
lake exe gen-chip-word vectors > "$g/src/random/chip_word/vectors.txt"

# tile-pattern: the word, masked and pixel functions in one module; the leading `//!` lines
# of the masked and pixel output become `//`.
lake exe gen-tile-pattern rust-crate > "$g/src/image/tile_pattern.rs"
for f in masked pixel; do
  lake exe gen-tile-pattern "rust-$f" > "$tmp/$f.rs"
  grep -q '^//!' "$tmp/$f.rs" || { echo "no inner doc comment in rust-$f" >&2; exit 1; }
  {
    echo
    sed 's#^//!#//#' "$tmp/$f.rs"
  } >> "$g/src/image/tile_pattern.rs"
done
tests_of tile-pattern >> "$g/src/image/tile_pattern.rs"
{
  lake exe gen-tile-pattern wesl-crate
  echo
  lake exe gen-tile-pattern wesl-masked
  echo
  lake exe gen-tile-pattern wesl-pixel
} > "$tmp/tile_pattern.wgsl"
wesl_module "$tmp/tile_pattern.wgsl" "$g/src/shaders/image/tile_pattern.wesl"
lake exe gen-tile-pattern vectors > "$g/src/image/tile_pattern/vectors.txt"
lake exe gen-tile-pattern vectors-masked > "$g/src/image/tile_pattern/vectors_masked.txt"
lake exe gen-tile-pattern vectors-pixel > "$g/src/image/tile_pattern/vectors_pixel.txt"

# crc16.
lake exe gen-crc16 rust > "$g/src/checksum/crc16_ccitt_false.rs"
tests_of crc16 >> "$g/src/checksum/crc16_ccitt_false.rs"
lake exe gen-crc16 wesl > "$tmp/crc16_ccitt_false.wgsl"
wesl_module "$tmp/crc16_ccitt_false.wgsl" "$g/src/shaders/checksum/crc16_ccitt_false.wesl"
lake exe gen-crc16 vectors > "$g/src/checksum/crc16_ccitt_false/vectors.txt"

step "compare with crates/evident-kernels at $rev"
files=0
differ=0
while IFS= read -r f; do
  files=$((files + 1))
  [ -s "$g/$f" ] || { echo "generated file is empty: $f" >&2; differ=$((differ + 1)); continue; }
  if diff -u "$crate/$f" "$g/$f"; then
    echo "same: $f"
  else
    differ=$((differ + 1))
  fi
done < <(cd "$g" && find . -type f | sed 's#^\./##' | LC_ALL=C sort)
echo "files compared: $files, differing: $differ"
[ "$files" -eq 15 ] || { echo "expected 15 files" >&2; exit 1; }
[ "$differ" -eq 0 ] || { echo "the generated files differ from the crate" >&2; exit 1; }

current=""
echo "All Lean checks passed."
