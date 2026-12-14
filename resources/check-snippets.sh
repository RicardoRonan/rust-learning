#!/usr/bin/env bash
# Compile and run every standalone snippet with the newest edition this rustc knows.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/target/snippet-check"
mkdir -p "$out"

ver=$(rustc --version | awk '{print $2}')
edition=$(awk -v ver="$ver" 'BEGIN {
  n = split(ver, v, ".")
  major = v[1] + 0
  minor = v[2] + 0
  if (major > 1 || minor >= 85) print "2024"
  else if (minor >= 56) print "2021"
  else if (minor >= 31) print "2018"
  else print "2015"
}')
echo "rustc $ver, edition $edition"

older_than() {
  awk -v have="$ver" -v need="$1" 'BEGIN {
    split(have, h, ".")
    split(need, n, ".")
    for (i = 1; i <= 3; i++) {
      hv = h[i] + 0
      nv = n[i] + 0
      if (hv < nv) { print "yes"; exit }
      if (hv > nv) { exit }
    }
  }'
}

fail=0
shopt -s nullglob
found=0
for f in "$root"/resources/snippets/*.rs; do
  found=1
  name="$(basename "$f" .rs)"
  need=$(sed -n 's|^// requires-rust: ||p' "$f" | head -1)
  if [[ -n "$need" && "$(older_than "$need")" == yes ]]; then
    echo "skip $name (needs rustc $need)"
    continue
  fi
  if ! rustc --edition "$edition" -o "$out/$name" "$f"; then
    echo "FAIL compile $name"
    fail=1
    continue
  fi
  if ! "$out/$name"; then
    echo "FAIL run $name"
    fail=1
    continue
  fi
  echo "ok $name"
done
if [[ "$found" -eq 0 ]]; then
  echo "no snippets"
  exit 1
fi
exit "$fail"
