#!/usr/bin/env bash
# docs/SECURITY_TESTS.md-এর তালিকার সব Jest টেস্ট চালায়; তালিকার কোনো ফাইল না থাকলে থামে।
set -euo pipefail
cd "$(dirname "$0")/.."
files=()
for name in $(grep -E '^\| [0-9]+ \|' docs/SECURITY_TESTS.md | cut -d'|' -f4 | grep -oE '`(security|integration|persistentSession)[A-Za-z0-9/.]*`' | tr -d '`' | sort -u); do
  f="tests/$name.test.js"
  [ -f "$f" ] || { echo "নেই: $f"; exit 1; }
  files+=("$f")
done
[ "${1:-}" = "--list" ] && { printf '%s\n' "${files[@]}"; exit 0; }
TZ=UTC NODE_ENV=test npx jest --coverage=false --runInBand --runTestsByPath "${files[@]}"
