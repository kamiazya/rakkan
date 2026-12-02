#!/usr/bin/env bash
# Runs the embedding shaders (uniform with the default packet code of level L, the default
# level against rakkan_embed::embed, masked, and uniform with the plain packet code) on
# Mesa lavapipe (the llvmpipe Vulkan driver, which runs on the CPU) and compares them byte
# for byte with the CPU reference;
# then runs five negative controls, each a copy of the shaders with one place broken, which
# must fail.
#
# Usage: bash crates/rakkan-embed/run.sh
#
# Requires Rust 1.97.1 or later, the Vulkan loader and lavapipe (on Debian and Ubuntu:
# apt-get install mesa-vulkan-drivers libvulkan1). LVP_ICD overrides the path of the
# lavapipe ICD file.
set -euo pipefail
cd "$(dirname "$0")"

icd="${LVP_ICD:-/usr/share/vulkan/icd.d/lvp_icd.json}"
if [ ! -f "$icd" ]; then
  echo "lavapipe ICD not found: $icd (install mesa-vulkan-drivers, or set LVP_ICD)" >&2
  exit 2
fi
# Only lavapipe is visible to the Vulkan loader (VK_DRIVER_FILES for loaders since 1.3.207,
# VK_ICD_FILENAMES for older ones).
export VK_DRIVER_FILES="$icd" VK_ICD_FILENAMES="$icd"
echo "ICD: $icd"
if command -v dpkg-query > /dev/null; then
  dpkg-query -W -f='package: ${Package} ${Version}\n' mesa-vulkan-drivers libvulkan1 || true
fi

cargo build --release --locked -p rakkan-embed --features gpu --bin rakkan-gpu
bin=../../target/release/rakkan-gpu
out=../../target/rakkan-gpu-mutants

echo "== conformance"
"$bin"

# mutant NAME FILE SED_EXPRESSION PATTERN_AFTER: copies the shaders, applies the edit to
# FILE, checks that it took effect, and requires exit code 1 with some mismatched bytes.
mutant() {
  local name=$1 file=$2 expr=$3 after=$4
  echo "== negative control: $name"
  mkdir -p "$out/$name"
  cp shaders/embed.wesl shaders/embed_masked.wesl "$out/$name/"
  sed -i "$expr" "$out/$name/$file"
  grep -qF "$after" "$out/$name/$file"
  set +e
  "$bin" "$out/$name" > "$out/$name.txt"
  local code=$?
  set -e
  cat "$out/$name.txt"
  if [ "$code" != 1 ] || ! grep -qE '^[0-9]+ cases, .* [1-9][0-9]* bytes mismatched$' "$out/$name.txt"; then
    echo "negative control $name: exit code $code, expected 1 with mismatched bytes" >&2
    exit 1
  fi
}
# The clamp's upper bound 255 becomes 254.
mutant clamp embed.wesl 's/clamp(v + d, 0, 255)/clamp(v + d, 0, 254)/' 'clamp(v + d, 0, 254)'
# Chips 32 to 63 are read from G0 instead of G1.
mutant chip embed.wesl 's/g = (g1 >> (63u - k)) \& 1u;/g = (g0 >> (63u - k)) \& 1u;/' 'g = (g0 >> (63u - k)) & 1u;'
# The masked window shrinks from 7 x 7 to 5 x 5 (the divisor stays 49).
mutant window embed_masked.wesl 's/const RADIUS: i32 = 3;/const RADIUS: i32 = 2;/' 'const RADIUS: i32 = 2;'
# The amplitude rule excludes the boundary 256 k^2 knee = rhs.
mutant boundary embed_masked.wesl 's/if 256u \* n \* n \* params.knee > rhs {/if 256u * n * n * params.knee >= rhs {/' \
  'if 256u * n * n * params.knee >= rhs {'
# The CRC bits of the parity message are read one place too far (bit 48 - i, not 47 - i).
mutant parity embed.wesl 's/b = (crc >> (47u - i)) \& 1u;/b = (crc >> (48u - i)) \& 1u;/' 'b = (crc >> (48u - i)) & 1u;'
echo "negative controls: all five broken shaders were detected"
# The last lines above are the output of a negative control, so restate the result.
echo "result: the default (level L, parity code), default-level, masked and plain-packet embeddings match the CPU reference; all five negative controls failed as required"
