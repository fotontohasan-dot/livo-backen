#!/bin/bash
# scripts/testShards.sh — পুরো টেস্ট ৪ ভাগে, একসাথে; প্রতিটা ভাগের নিজের Redis ও নিজের ডাটাবেস।
# শুধু লোকাল টেস্টের জন্য (docs/TESTING.md)। ব্যবহার: npm run test:shards (Redis ছাড়া: NO_REDIS=1 npm run test:shards; RLS চালু রেখে: RLS=1 npm run test:shards)
set -u
cd "$(dirname "$0")/.."
PG_ADMIN_URL=${PG_ADMIN_URL:-postgres://postgres:postgres@localhost:5432/postgres}
case "$PG_ADMIN_URL" in *@localhost:*|*@127.0.0.1:*) ;; *) echo "শুধু লোকাল PostgreSQL-এ চলে"; exit 1 ;; esac
BASE_PORT=${SHARD_REDIS_PORT:-6400}
OUT=$(mktemp -d "${TMPDIR:-/tmp}/livo-shards.XXXXXX")
PIDS=()
trap 'kill "${PIDS[@]}" 2>/dev/null' EXIT

run() {
  local n=$1 db="livo_shard_$1" port=$((BASE_PORT + $1))
  psql -q "$PG_ADMIN_URL" -c "DROP DATABASE IF EXISTS $db WITH (FORCE)" -c "CREATE DATABASE $db" 2>/dev/null || { echo "ভাগ $n: ডাটাবেস বানানো যায়নি"; return 1; }
  local redis=(REDIS_ENABLED=true REDIS_URL="redis://localhost:$port" TEST_REDIS_URL="redis://localhost:$port")
  [ "${NO_REDIS:-}" = 1 ] && redis=(REDIS_ENABLED=false REDIS_URL= TEST_REDIS_URL=)
  local jest=(--coverage --coverageReporters=json --coverageThreshold='{}' --coverageDirectory="$OUT/$n")
  [ "${RLS:-}" = 1 ] && jest=(-c jest.rls.config.js)
  TZ=UTC NODE_ENV=test CI=true NODE_OPTIONS=--max-old-space-size=2048 DATABASE_SSL=false \
  DATABASE_URL="${PG_ADMIN_URL%/*}/$db" \
  SESSION_SECRET=test_secret_key_for_ci_only SSLCZ_IS_LIVE=false VAPID_SUBJECT=mailto:test@example.com FRONTEND_URL=http://localhost:4123 \
    env "${redis[@]}" npx jest "${jest[@]}" --shard="$n/4" > "$OUT/$n.log" 2>&1
  local code=$?
  echo "ভাগ $n: exit $code"; grep -E '^(FAIL|Tests:|Test Suites:)' "$OUT/$n.log"
  return $code
}

for n in 1 2 3 4; do
  redis-server --port $((BASE_PORT + n)) --save '' --dir "$OUT" > /dev/null &
  PIDS+=($!)
done
sleep 1
JOBS=(); FAIL=0
for n in 1 2 3 4; do run "$n" & JOBS+=($!); done
for j in "${JOBS[@]}"; do wait "$j" || FAIL=1; done
if [ "${RLS:-}" != 1 ]; then
  node scripts/checkCoverage.js "$OUT" | grep -v '^OK' || true
  [ "${PIPESTATUS[0]}" = 0 ] || FAIL=1
fi
echo "লগ: $OUT"
exit $FAIL
