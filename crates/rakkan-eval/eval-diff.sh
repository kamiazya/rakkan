#!/usr/bin/env bash
# Compares the evaluation output of an earlier commit with that of the working tree.
#
# Usage: bash crates/rakkan-eval/eval-diff.sh [REV] [-- RAKKAN_EVAL_ARGS...]
#   REV               the commit to compare with (default: HEAD~1)
#   RAKKAN_EVAL_ARGS  passed to both builds of rakkan-eval (default: --synthetic 100);
#                     --out is set by this script
# Examples:
#   bash crates/rakkan-eval/eval-diff.sh
#   bash crates/rakkan-eval/eval-diff.sh HEAD~3 -- --synthetic 10 --level M
#
# REV is exported with `git archive` into a temporary directory and built there; the working
# tree (with its uncommitted changes) is built in place. Both run rakkan-eval with the same
# arguments, and the SHA-256 of summary.md, trials.jsonl and images.jsonl are printed side
# by side. When trials.jsonl differs, the trials whose verdict (result_tau0, decoded_id)
# changed are listed; that part needs jq.
#
# The build of REV keeps its dependencies in target/eval-diff, so that a second comparison
# compiles only this workspace's crates. Remove that directory, or run `cargo clean`, to
# get the space back. The sources and the outputs are removed on exit.
#
# Exit code: 0 when the three files are the same, 1 when one differs, 2 on a usage error,
# and the failing command's code when a build or a run fails. Requires Rust 1.97.1 or later;
# RUSTUP_TOOLCHAIN overrides the toolchain used.
set -euo pipefail
cd "$(dirname "$0")/../.."
export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-1.97.1}"

rev=HEAD~1
if [ $# -gt 0 ] && [ "$1" != -- ]; then
  rev=$1
  shift
fi
if [ $# -gt 0 ]; then
  if [ "$1" != -- ]; then
    echo "usage: bash crates/rakkan-eval/eval-diff.sh [REV] [-- RAKKAN_EVAL_ARGS...]" >&2
    exit 2
  fi
  shift
fi
[ $# -gt 0 ] || set -- --synthetic 100
for a in "$@"; do
  if [ "$a" = --out ]; then
    echo "eval-diff.sh: --out is set by this script" >&2
    exit 2
  fi
done
commit=$(git rev-parse --verify --quiet "$rev^{commit}") || { echo "eval-diff.sh: $rev is not a commit" >&2; exit 2; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir "$tmp/src" "$tmp/before" "$tmp/after"
git archive "$commit" | tar -x -C "$tmp/src"

echo "== building $rev ($(git log -1 --format='%h %s' "$commit"))"
before_target=$PWD/target/eval-diff
(cd "$tmp/src" && CARGO_TARGET_DIR=$before_target cargo build --release --locked -p rakkan-eval --bin rakkan-eval)
echo "== building the working tree"
cargo build --release --locked -p rakkan-eval --bin rakkan-eval

echo "== rakkan-eval $*"
# Relative paths in the arguments (for example --images) are read from this directory by both.
"$before_target/release/rakkan-eval" "$@" --out "$tmp/before" > /dev/null
./target/release/rakkan-eval "$@" --out "$tmp/after" > /dev/null

same=1
printf '%-13s %-64s  %s\n' file "$rev" "working tree"
for f in summary.md trials.jsonl images.jsonl; do
  a=$(sha256sum < "$tmp/before/$f" | cut -d' ' -f1)
  b=$(sha256sum < "$tmp/after/$f" | cut -d' ' -f1)
  if [ "$a" = "$b" ]; then
    printf '%-13s %s  same\n' "$f" "$a"
  else
    printf '%-13s %s  %s\n' "$f" "$a" "$b"
    same=0
  fi
done
if [ "$same" = 1 ]; then
  echo "result: no difference"
  exit 0
fi

if ! cmp -s "$tmp/before/trials.jsonl" "$tmp/after/trials.jsonl"; then
  if command -v jq > /dev/null; then
    # One line per trial: what was tried, then the verdict.
    verdicts() { jq -c '[.image, .marked, .amplitude, .condition, .result_tau0, .decoded_id]' "$1"; }
    verdicts "$tmp/before/trials.jsonl" > "$tmp/before.verdicts"
    verdicts "$tmp/after/trials.jsonl" > "$tmp/after.verdicts"
    echo "== trials whose verdict changed (< $rev, > working tree): [image, marked, amplitude, condition, result_tau0, decoded_id]"
    if diff "$tmp/before.verdicts" "$tmp/after.verdicts"; then
      echo "none: trials.jsonl differs only in other fields"
    fi
    echo "trials: $(wc -l < "$tmp/before/trials.jsonl") in $rev, $(wc -l < "$tmp/after/trials.jsonl") in the working tree"
  else
    echo "jq not found: the trials whose verdict changed are not listed" >&2
  fi
fi
echo "result: the outputs differ"
exit 1
