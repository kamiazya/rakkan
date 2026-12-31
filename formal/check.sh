#!/usr/bin/env bash
# Check the Lean model and that the vectors of the Rust tests are its output:
#
#   0. The theorems and tests that README.md and the how-to guide name exist, the tests name the
#      IDs of the properties in README.md, and the Rust test of the chips has the rows of the model.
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

vectors=../test-vectors/packet_and_decode.txt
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
# Every name in the Lean and Test columns of README.md, and in the evidence column of the guide,
# is still defined.
guide=../docs/how-to-guides/check-the-calculations.md
names() { awk -F'|' -v row="$2" -v column="$3" '$0 ~ row { print $column }' "$1" | grep -oE '`[A-Za-z_0-9]{2,}`' | tr -d '`' | sort -u; }
is_lean() { grep -rqE "^(theorem|def|abbrev|structure|inductive) $1([[:space:]:({]|\$)" RakkanFormal; }
is_test() {
  [ -f "../crates/rakkan-detect/tests/$1.rs" ] ||
    grep -rqE "^[[:space:]]*fn $1\(" ../crates/rakkan-format/src ../crates/rakkan-detect/src \
      ../crates/rakkan-eval/tests
}
fail() {
  echo "FAIL: $1" >&2
  exit 1
}
lean=$(names README.md '^[|] R[0-9]' 4) || fail "no Lean names in the table of README.md"
tests=$(names README.md '^[|] R[0-9]' 6) || fail "no tests in the table of README.md"
evidence=$(names "$guide" '^[|] `' 4) || fail "no names in the table of $guide"
for name in $lean; do is_lean "$name" || fail "README.md names $name, which RakkanFormal does not define"; done
for name in $tests; do is_test "$name" || fail "README.md names the test $name, which does not exist"; done
for name in $evidence; do
  is_lean "$name" || is_test "$name" || fail "$guide names $name, which is neither a theorem nor a test"
done
echo "$(wc -w <<<"$lean") Lean names, $(wc -w <<<"$tests") tests, $(wc -w <<<"$evidence") in the guide"
# Every property with a test in README.md is on the `Properties:` line of a test, and every ID on
# such a line is in README.md. A row or a line of another form fails: it would not be looked at.
ids() { grep -oE 'R[0-9]+' | sort -u; }
table=$(awk '/^[|] ID [|]/ { on = 1; getline; next } on && /^$/ { exit } on' README.md)
! grep -vE '^[|] R[0-9]+ [|]' <<<"$table" || fail "a row in the table of README.md does not start with an ID"
listed=$(awk -F'|' '/^[|] R[0-9]/ { print $2 }' README.md | ids) || fail "no IDs in the table of README.md"
tested=$(awk -F'|' '/^[|] R[0-9]/ && $6 ~ /[^ ]/ { print $2 }' README.md | ids) || fail "no IDs with a test in README.md"
noted=$(grep -rh 'Properties:' --include='*.rs' ../crates) || fail "no test has a Properties: line"
! grep -vE '^ */// Properties: R[0-9]+(, R[0-9]+)*$' <<<"$noted" || fail "a Properties: line has another form"
noted=$(ids <<<"$noted")
for id in $tested; do grep -qx "$id" <<<"$noted" || fail "README.md has tests for $id, but no test has it on its Properties: line"; done
for id in $noted; do grep -qx "$id" <<<"$listed" || fail "a test has the property $id, which is not in README.md"; done
echo "$(wc -w <<<"$listed") properties, $(wc -w <<<"$tested") with tests"
echo "==> chip rows"
# The table that `chips_rows` proves and the one that the Rust test compares with `Key::from_seed`.
rows() { sed -n "/$2/,/\]\(;\|\$\)/p" "$1" | grep -oE '0x[0-9a-f_]{16,}' | tr -d _; }
rust=$(rows ../crates/rakkan-format/src/lib.rs 'const CHIP_ROWS')
model=$(rows RakkanFormal/Chips.lean 'def chipRows')
[ "$(wc -w <<<"$model")" = 32 ] && [ "$rust" = "$model" ] || fail "the rows of the Rust test are not chipRows"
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
