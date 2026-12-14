#!/usr/bin/env bash
# Regenerate the 15 files of crates/rakkan-kernels that come from the Lean models of this
# directory into OUT, laid out as in the crate:
#
#   src/random/xorshift32.rs, src/random/xorshift32/host.rs, src/random/chip_word.rs,
#   src/image/tile_pattern.rs, src/checksum/crc16_ccitt_false.rs     (Rust)
#   src/shaders/{random/xorshift32,random/chip_word,image/tile_pattern,
#     checksum/crc16_ccitt_false}.wesl                                  (WESL)
#   src/random/xorshift32/vectors.txt, src/random/chip_word/vectors.txt,
#   src/image/tile_pattern/vectors{,_masked,_pixel}.txt,
#   src/checksum/crc16_ccitt_false/vectors.txt                         (test vectors)
#
# The commands are those of takakazu's per-model generate-crate.sh and
# experiments/evident-kernels/generate-crate.sh at the commit pinned in lakefile.toml, which
# assembled these files into its evident-kernels crate. The unit tests appended to three Rust
# modules are read from those per-model scripts in .lake/packages/evidentc. Every other file
# of crates/rakkan-kernels is written by hand.
#
# Used by check.sh (compare) and generate-crate.sh (write); run `lake build` first, so that
# `lake exe` prints only the generators' output.
#
# Usage: bash lean/regenerate.sh OUT
set -euo pipefail

[ "$#" -eq 1 ] || { echo "usage: $0 OUT" >&2; exit 2; }
mkdir -p "$1"
g="$(cd "$1" && pwd)"
cd "$(dirname "$0")"
if [ -d "$HOME/.elan/bin" ]; then
  export PATH="$HOME/.elan/bin:$PATH"
fi
evidentc=.lake/packages/evidentc
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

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
