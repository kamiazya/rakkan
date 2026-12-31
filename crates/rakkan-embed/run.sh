#!/usr/bin/env bash
# Runs the embedding shaders (uniform with the default packet code of level L, the default
# level against rakkan_embed::embed, masked, uniform with the plain packet code, and
# every amplitude on every byte value) on
# Mesa lavapipe (the llvmpipe Vulkan driver, which runs on the CPU) and compares them byte
# for byte with the CPU reference, and the generated CRC value by value with a reference
# written from its definition;
# then runs eight negative controls, each a copy of the shaders with one place broken, which
# must fail. The parity of the packet code is computed on the host (rakkan_format), not in
# a shader, so no control breaks it here; its tests are in rakkan-format.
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
# FILE, checks that it took effect, and requires exit code 1 with some mismatched bytes, or
# CRC values for crc_values.wesl.
mutant() {
  local name=$1 file=$2 expr=$3 after=$4
  echo "== negative control: $name"
  mkdir -p "$out/$name"
  cp shaders/*.wesl "$out/$name/"
  sed -i "$expr" "$out/$name/$file"
  grep -qF "$after" "$out/$name/$file"
  set +e
  "$bin" "$out/$name" > "$out/$name.txt"
  local code=$?
  set -e
  cat "$out/$name.txt"
  local mismatch='^[0-9]+ cases, .* [1-9][0-9]* bytes mismatched$'
  if [ "$file" = crc_values.wesl ]; then
    mismatch='^[0-9]+ inputs, [1-9][0-9]* CRC values mismatched$'
  fi
  if [ "$code" != 1 ] || ! grep -qE "$mismatch" "$out/$name.txt"; then
    echo "negative control $name: exit code $code, expected 1 with mismatches" >&2
    exit 1
  fi
}
# The two pattern words are passed to the generated function in the wrong order.
mutant pattern embed.wesl 's/params.g0, params.g1, w,/params.g1, params.g0, w,/' 'params.g1, params.g0, w,'
# The channel mask is ignored: every byte of every pixel moves.
mutant mask embed.wesl 's/params.mask, params.width/0xFFFFFFFFu, params.width/' '0xFFFFFFFFu, params.width'
# The word index passed to the generated function is one too large.
mutant index embed.wesl 's/params.g1, w, params.channels/params.g1, w + 1u, params.channels/' 'params.g1, w + 1u, params.channels'
# The amplitude is wrong for one value only, 200.
mutant amplitude-one-value embed.wesl 's/params.chip, params.amplitude,/params.chip, params.amplitude ^ u32(params.amplitude == 200u),/' \
  '^ u32(params.amplitude == 200u)'
# The masked window shrinks from 7 x 7 to 5 x 5 (the divisor stays 49).
mutant window embed_masked.wesl 's/const RADIUS: i32 = 3;/const RADIUS: i32 = 2;/' 'const RADIUS: i32 = 2;'
# The amplitude rule excludes the boundary 256 k^2 knee = rhs.
mutant boundary embed_masked.wesl 's/if 256u \* n \* n \* params.knee > rhs {/if 256u * n * n * params.knee >= rhs {/' \
  'if 256u * n * n * params.knee >= rhs {'
# The CRC in the packet of the masked embedding has its lowest bit flipped.
mutant masked-crc embed_masked.wesl 's/params\.id) & 0xFFFFu;/params.id) \& 0xFFFFu; crc ^= 1u;/; s/let crc = /var crc = /' 'crc ^= 1u;'
# The CRC is wrong for one ID only, 0xFFFFFFFF.
mutant crc-one-id crc_values.wesl 's/rows\[i\]\.y);/rows[i].y) ^ u32(rows[i].y == 0xFFFFFFFFu);/' '^ u32(rows[i].y == 0xFFFFFFFFu);'
echo "negative controls: all eight broken shaders were detected"
# The last lines above are the output of a negative control, so restate the result.
echo "result: the default (level L, parity code), default-level, masked and plain-packet embeddings match the CPU reference, every amplitude does on every byte value, and the CRC values match theirs; all eight negative controls failed as required"
