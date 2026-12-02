#!/usr/bin/env bash
# Downloads the images listed in manifest.tsv from Wikimedia Commons, checks the SHA-256 of
# each download, and prepares the 512 × 512 PNGs that `rakkan-eval --images` reads.
#
# usage: datasets/wallpaper-pd-cc0/fetch.sh        (from any directory; needs bash, curl,
#                                                 sha256sum and cargo)
#
# Downloads go to downloads/, prepared PNGs to png/; both are ignored by git. Requests are
# spaced by DELAY seconds (default 10), send a generic User-Agent, and are retried after a
# 429 answer. A download that is already present with the recorded digest is not fetched
# again. The script exits with status 1 if any download or prepared PNG differs from its
# recorded SHA-256.
set -euo pipefail
dir=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
root=$(cd "$dir/../.." && pwd)
delay=${DELAY:-10}
ua="Mozilla/5.0 (X11; Linux x86_64)"
mkdir -p "$dir/downloads" "$dir/png"
cargo build --release --quiet --manifest-path "$root/Cargo.toml" -p rakkan-eval --bin rakkan-prepare
prepare=$root/target/release/rakkan-prepare
fail=0
ok=0
while IFS=$'\t' read -r name kind page_id page revision url author license tag retrieved commons_sha1 download_sha png_sha; do
  [ "$name" = name ] && continue
  file=$dir/downloads/$name.jpg
  if ! { [ -f "$file" ] && echo "$download_sha  $file" | sha256sum -c --status; }; then
    curl -fsSL --retry 10 --retry-max-time 1800 -A "$ua" -o "$file.part" "$url"
    mv "$file.part" "$file"
    sleep "$delay"
  fi
  if ! echo "$download_sha  $file" | sha256sum -c --status; then
    echo "download differs from the manifest: $name ($page)" >&2
    fail=1
    continue
  fi
  "$prepare" "$file" "$dir/png/$name.png"
  if ! echo "$png_sha  $dir/png/$name.png" | sha256sum -c --status; then
    echo "prepared PNG differs from the manifest: $name.png" >&2
    fail=1
    continue
  fi
  ok=$((ok + 1))
done < "$dir/manifest.tsv"
echo "$ok images verified in $dir/png"
exit $fail
