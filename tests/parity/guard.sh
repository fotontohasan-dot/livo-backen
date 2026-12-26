#!/usr/bin/env bash
# চলমান Rust সার্ভার ব্লক করা IP আটকায় কি না, আর টাকার কলব্যাক ও অন্য IP চলে কি না।
# সার্ভার FIREWALL_BAN_ENABLED=true দিয়ে চালু থাকতে হবে; DATABASE_URL একই ডাটাবেসের।
set -euo pipefail
URL="${GATEWAY_URL:-http://127.0.0.1:4200}"
BAD=203.0.113.77; GOOD=203.0.113.78
sql() { psql "$DATABASE_URL" -qAt -c "$1"; }
code() { curl -s -o /dev/null -w '%{http_code}' -H "X-Forwarded-For: $1" "${@:3}" "$URL$2"; }
want() { [ "$2" = "$3" ] && echo "ঠিক: $1 ($2)" || { echo "ভুল: $1 — পাওয়া $2, দরকার $3"; exit 1; }; }
trap 'sql "DELETE FROM firewall_bans WHERE ip = '"'$BAD'"'" || true' EXIT

want "স্বাভাবিক IP পাতা পায়" "$(code $BAD /login)" 200
for _ in $(seq 10); do code $BAD /.env >/dev/null; done
sleep 3
want "ব্লক: পাতা" "$(code $BAD /login)" 403
want "ব্লক: ফাইল" "$(code $BAD /css/style.css)" 403
want "অন্য IP চলে" "$(code $GOOD /login)" 200
want "প্রোভাইডার কলব্যাক ব্লকে আটকায় না" "$(code $BAD /provider/x/balance -X POST)" "$(code $GOOD /provider/x/balance -X POST)"
want "হেলথচেক চলে" "$(code $BAD /health)" 200
want "ভেতরের তালিকা বাইরে নেই" "$(code $GOOD /__livo/bans)" 404
