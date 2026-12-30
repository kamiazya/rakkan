#!/usr/bin/env bash
# Check the Lean model and that the vectors of the Rust tests are its output:
#
#   0. README.md: the theorems and tests that its table names exist.
#   1. lake build: Lean checks the proofs, and the reference model is compiled.
#   2. Axioms.lean: the axioms of the theorems; no declaration uses `sorry` or any axiom other
#      than propext, Classical.choice and Quot.sound.
#   3. leanchecker: Lean's kernel checks every compiled declaration again. An option in a source
#      file can skip that check while building, and the axioms would not show it.
#   4. The vectors, printed again, are the committed file.
#
# Needs elan (https://github.com/leanprover/elan), which installs the version in
# lean-toolchain. The Rust build and tests do not need any of this.
#
# Usage: bash formal/check.sh            check
#        bash formal/check.sh --update   write the vectors instead of comparing them
set -euo pipefail
cd "$(dirname "$0")"

vectors=../crates/rakkan-detect/tests/formal_model.txt
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT

echo "==> modules"
# A file that nothing imports would not be checked.
modules=(Main RakkanFormal)
files=$(find RakkanFormal -name '*.lean' | LC_ALL=C sort)
while IFS= read -r file; do
  module=${file%.lean}
  module=${module//\//.}
  if ! grep -qx "import $module" RakkanFormal.lean; then
    echo "FAIL: RakkanFormal.lean does not import $module" >&2
    exit 1
  fi
  modules+=("$module")
done <<<"$files"
echo "==> names"
# The table of README.md: every name of its Lean and Test columns is still defined.
names() { awk -F'|' -v column="$1" '/^\| [0-9]/ { print $column }' README.md | grep -oE '`[A-Za-z_0-9]{2,}`' | tr -d '`' | sort -u; }
lean=$(names 3)
tests=$(names 5)
for name in $lean; do
  if ! grep -rqE "^(theorem|def|abbrev|structure|inductive) $name\b" RakkanFormal; then
    echo "FAIL: README.md names $name, which RakkanFormal does not define" >&2
    exit 1
  fi
done
for name in $tests; do
  if [ ! -f "../crates/rakkan-detect/tests/$name.rs" ] && ! grep -rqE "fn $name\(" ../crates/rakkan-format/src ../crates/rakkan-detect/src; then
    echo "FAIL: README.md names the test $name, which does not exist" >&2
    exit 1
  fi
done
echo "$(wc -w <<<"$lean") Lean names, $(wc -w <<<"$tests") tests"
echo "==> lake build"
lake build
echo "==> axioms"
lake env lean Axioms.lean
echo "==> kernel"
# One thread: with the default, leanchecker of Lean 4.36.0 has crashed now and then.
LEAN_NUM_THREADS=1 lake env leanchecker "${modules[@]}"
echo "==> vectors"
.lake/build/bin/rakkan-model vectors >"$tmp"
if [ "${1:-}" = --update ]; then
  cp "$tmp" "$vectors"
  echo "wrote $vectors"
elif ! diff -u "$vectors" "$tmp"; then
  echo "FAIL: $vectors is not what the model prints" >&2
  exit 1
fi
echo "OK"
