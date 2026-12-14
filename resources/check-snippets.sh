#!/usr/bin/env bash
# Compile and run every standalone snippet with edition 2024.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$root/target/snippet-check"
mkdir -p "$out"
fail=0
shopt -s nullglob
found=0
for f in "$root"/resources/snippets/*.rs; do
  found=1
  name="$(basename "$f" .rs)"
  if ! rustc --edition 2024 -o "$out/$name" "$f"; then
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
