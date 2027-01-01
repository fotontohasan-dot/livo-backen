#!/usr/bin/env bash
# Rust সার্ভারের উত্তর, টাকা ও ডাটাবেস পুরনো Node সার্ভারের সাথে হুবহু মেলে কি না।
# পুরনো কোড আর রিপোতে নেই; git ইতিহাসের যে কমিটে শেষবার ছিল সেখান থেকে আলাদা ফোল্ডারে আনা হয়।
#   DATABASE_URL=… tests/parity/run.sh plain|rows|transfer|jobs|strange|guard|cloud [টেস্ট…]
# শুধু পরীক্ষার ডাটাবেসে চালান। আগে: npm run build, আর server-rs-এ cargo build --release
set -euo pipefail
LAST_NODE_COMMIT=850fa3d31fe1eb61afff1fd6deb95d8364c3c3fc
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
OLD="${NODE_REFERENCE:-/tmp/livo-node-reference}"
GROUP="${1:?plain, rows, transfer, jobs, strange, guard বা cloud}"; shift

if [ ! -e "$OLD/server.js" ]; then
  git -C "$ROOT" worktree add --detach "$OLD" "$LAST_NODE_COMMIT"
  (cd "$OLD" && npm ci --legacy-peer-deps --no-audit --no-fund && rm -rf server-rs/target && ln -s "$ROOT/server-rs/target" server-rs/target)
fi
rm -rf "$OLD/locales" && ln -s "$ROOT/locales" "$OLD/locales" # ভাষার ফাইল বদলানোর টেস্ট একটাই ফোল্ডার দেখে
cp -r "$ROOT/tests/parity/." "$OLD/tests/parity/"
# একই সময়চিহ্নসহ, কারণ ফাইলের ETag তা থেকেই হয়
mkdir -p "$OLD/build" && cp -rp "$ROOT/build/." "$OLD/build/" && cp -rp "$ROOT/public/." "$OLD/public/" && cp -p "$ROOT/assets/service-worker.js" "$OLD/assets/"

# পুরনো কোডেও ছিল এমন XSS Rust-এ ঠিক করা হয়েছে; মেলানোর জন্য একই জায়গায় একই escape
sed -i -E 's/\$\{h\.(title|message|type)\}/${escapeHtml(h.\1)}/; s/\$\{h\.admin_username \|\| .-.\}/${escapeHtml(h.admin_username || "-")}/' "$OLD/views/admin/notifications.ejs"
sed -i "s/'+g\.badge+'/'+esc(g.badge)+'/" "$OLD/views/admin/games.ejs"
sed -i -E 's/<\/i>\$\{c\.(error|note)\}/<\/i>${escapeHtml(c.\1)}/; s/u-text-1">\$\{value\}/u-text-1">${escapeHtml(value)}/' "$OLD/views/admin/diagnostics.ejs"

# রিস্টোর এখন শুধু সুপার অ্যাডমিনের; মেলানোর জন্য পুরনো কোডেও একই নিয়ম
sed -i "s#'/backups/:id/restore', rbac.requirePermission('backups_manage')#'/backups/:id/restore', rbac.requireSuperAdmin()#" "$OLD/routes/admin.js"

# অ্যাডমিনের সেশন এখন ২৪ ঘণ্টা অলস, সর্বোচ্চ ৭ দিন; মেলানোর জন্য পুরনো কোডেও তাই
sed -i "s#ADMIN_IDLE_MS = 30 \* 24 \* HOUR_MS#ADMIN_IDLE_MS = 24 * HOUR_MS#; s#ADMIN_MAX_MS = 90 \* 24 \* HOUR_MS#ADMIN_MAX_MS = 7 * 24 * HOUR_MS#" "$OLD/middleware/sessionLifetime.js"

# ভুলে-যাওয়া পাতায় এখন শুধু ইমেইল লিংক, পাসওয়ার্ডের ঘর নেই; লিংকে বদলালে চালু কোড বাতিল। মেলানোর জন্য পুরনো কোডেও তাই
python3 - "$OLD" <<'PY'
import re, sys
p = sys.argv[1] + '/views/forgot-password.ejs'; s = open(p).read()
s = re.sub(r'\n          <div class="form-group">\n            <label class="form-label" for="(?:password|confirmPassword)">.*?</div>', '', s, flags=re.S)
s = s.replace('t.password_reset_intro_direct', 't.password_reset_intro_link').replace('t.save_password', 't.password_reset_link_btn'); open(p, 'w').write(s)
p = sys.argv[1] + '/routes/auth.js'; s = open(p).read(); mark = "    await afterPasswordReset(req, updated.rows[0], 'reset_link');"
more = "    await require('../services/dbContext').scoped('job', { stop: (id) => pool.query(`UPDATE password_reset_requests SET status = 'cancelled' WHERE user_id = $1 AND status = 'pending'`, [id]) }).stop(updated.rows[0].id);\n"
if more not in s:
    assert s.count(mark) == 1; open(p, 'w').write(s.replace(mark, more + mark))
PY

export NODE_ENV=development TZ=UTC DATABASE_SSL=false REDIS_ENABLED=false SESSION_STORE_TYPE=postgres DISABLE_BACKGROUND_WORKER=true
export SESSION_SECRET="${SESSION_SECRET:-parity_only_session_secret_parity_only_session_secret_parity_only_0123456789}" EMAIL_DELIVERY=queue VAPID_SUBJECT=mailto:test@example.com
export PUBLIC_APP_URL=http://localhost:4200 TRUST_PROXY_HOPS=2 APP_ROOT="$ROOT"
export PROVIDER_PARITY_SECRET=parity_provider_secret FEED_API_KEY=parity_feed_key_parity_feed_key_1234 METRICS_TOKEN=parity_metrics_token
export FIREWALL_BAN_ENABLED=false
# পুরনো সার্ভার bcrypt লেখে, তাই মেলানোর সময় একই; Argon2id-র পরীক্ষা tests/security/hard.js-এ, আর e2e-তে সেটাই চলে
export ARGON2_WRITE="${ARGON2_WRITE:-false}"
# নকল গেটওয়ে, Google, গেম-প্রোভাইডার ও Telegram; সব এই মেশিনেই
export SSLCZ_IS_LIVE=false SSLCZ_STORE_ID=parity_store SSLCZ_STORE_PASSWD='parity&pass word' SSLCZ_FAKE_PORT=4290
export GOOGLE_FAKE_PORT=4291 GOOGLE_CLIENT_ID=parity-app.apps.test GOOGLE_CLIENT_SECRET=parity_google
export PARITY_NAGAD_KEY=/tmp/nagad.pem
[ -f "$PARITY_NAGAD_KEY" ] || openssl genrsa -out "$PARITY_NAGAD_KEY" 2048 2>/dev/null
WALLET_CALLBACK_NAGAD_PUBLIC_KEY="$(openssl rsa -in "$PARITY_NAGAD_KEY" -pubout 2>/dev/null)"; export WALLET_CALLBACK_NAGAD_PUBLIC_KEY
for w in BKASH ROCKET UPAY; do export "WALLET_CALLBACK_${w}_SECRET=parity_wallet_$w"; done
for w in BKASH NAGAD ROCKET UPAY; do export "WALLET_CALLBACK_${w}_DOC_CONFIRMED=true"; done
HOUSE=http://127.0.0.1:4292
export SCORPIO_API_URL=$HOUSE/scorpio SCORPIO_API_TOKEN=scorpio_test_token
export DB_SLOTS_API_URL=$HOUSE/slots DB_SLOTS_MERCHANT_CODE=parity_slots DB_SLOTS_SECRET_KEY=A678Cb51413gyi66 DB_SLOTS_AES_IV=0102030405060708 DB_SLOTS_ALLOWED_IPS=198.51.100.0/24
export DB_ESPORTS_API_URL=$HOUSE/esports DB_ESPORTS_MERCHANT_CODE=1790018173194 DB_ESPORTS_SECRET_KEY=parity_esports_key DB_ESPORTS_ALLOWED_IPS=198.51.100.9
export PANDA_SPORTS_API_URL=$HOUSE/panda PANDA_SPORTS_MERCHANT_CODE=parity_panda PANDA_SPORTS_MD5_KEY=parity_panda_key WALLET_ALLOWED_IPS_PANDA_SPORTS=198.51.100.9
export DB_LIVE_API_URL=$HOUSE/live DB_LIVE_DATA_URL=$HOUSE/live DB_LIVE_MERCHANT_CODE=PARITY DB_LIVE_SECRET_KEY=0123456789abcdef DB_LIVE_MD5_KEY=parity_live_key DB_LIVE_ALLOWED_IPS=198.51.100.9 DB_LIVE_WALLET_MODE=single

rows() {
  export APP_DB_PASSWORD=ParityOnlyPasswordParityOnlyPassword1234
  export RLS_TABLES=bank_cards,payment_requests,coin_transactions,chat_messages,bets,device_sessions,deposit_turnovers,free_bets,notifications,withdraw_pin_logs,login_logs,refresh_tokens,password_reset_requests,agent_ledger
}
transfer() {
  export DB_LIVE_WALLET_MODE=transfer DB_ESPORTS_WALLET_MODE=transfer PANDA_SPORTS_WALLET_MODE=transfer PANDA_SPORTS_LAUNCH_MODE=iframe AUTO_RETURN_QUIET_SECONDS=1
  export LIVE_SYNC_PAGE_DELAY_MS=0 LIVE_TRANSFER_QUERY_DELAY_MS=0 LIVE_TRANSFER_NOTFOUND_GRACE_MS=0 DB_ESPORTS_TRANSFER_QUERY_DELAY_MS=0 DB_ESPORTS_NOT_FOUND_GRACE_MS=0 PANDA_SPORTS_TRANSFER_QUERY_DELAY_MS=0
}
MONEY="accounts claims bets payments settle approve ipn recover edit chores sms smsPhone ewallet casino seamless live launch cash till judge portal"
SITE="reads admin desk entry watch shelf words tele keep moves google agentUsers bits cron leaf machine refused odd gates"
case "$GROUP" in
  plain) TESTS="gateway pages $MONEY" ;;
  rows) rows; TESTS="$MONEY $SITE pages" ;;
  transfer) transfer; TESTS="launch syncJobs" ;;
  jobs) rows; transfer
    export TELEGRAM_FAKE_PORT=4293 BREVO_FAKE_PORT=4293 TELEGRAM_BOT_TOKEN=1:parity TELEGRAM_ADMIN_CHAT_ID=5550001 TELEGRAM_ADMIN_USER_IDS=5550001
    export TELEGRAM_WEBHOOK_SECRET=parity_hook_secret BREVO_API_KEY=xkeysib-parity MAIL_FROM=no-reply@example.com
    TESTS="moneyJobs live-room queueWork houses vault schema" ;;
  strange) export IDS=1,2,3,4,5,6; TESTS="strange odd" ;; # odd আগেরটার রাখা সারিগুলোতে কাজ চালায়
  guard) export FIREWALL_BAN_ENABLED=true; TESTS=guard ;;
  cloud) export TURNSTILE_SITE_KEY=1x00000000000000000000AA TURNSTILE_SECRET_KEY=1x0000000000000000000000000000000AA; TESTS=cloud ;; # Cloudflare-এর সবার জন্য খোলা পরীক্ষার কী
  *) echo "অচেনা দল: $GROUP"; exit 2 ;;
esac
[ $# -eq 0 ] || TESTS="$*"

up() { for _ in $(seq 90); do curl -sf "http://localhost:$1/health" >/dev/null && return; sleep 1; done; echo "পোর্ট $1-এ সার্ভার ওঠেনি"; tail -40 "$2"; exit 1; }
stop() { kill -TERM "$@" 2>/dev/null || true; wait "$@" 2>/dev/null || true; }
A_PORT="${A_PORT:-4200}"; B_PORT="${B_PORT:-4201}"; SERVER="${SERVER:-$ROOT/server-rs/target/release/livo_server}"
for port in "$A_PORT" "$B_PORT"; do if curl -s -o /dev/null "http://127.0.0.1:$port/health"; then echo "পোর্ট $port-এ আগে থেকেই কিছু চলছে"; exit 2; fi; done
LOGS="${LOGS:-/tmp/parity-logs}"; mkdir -p "$LOGS"
export BACKUP_DIR="$LOGS/backups"; mkdir -p "$BACKUP_DIR"; failed=""

# নতুন ডাটাবেসে গেমের তালিকা আগেই আনা: নইলে প্রথম পাতা খোলার সময় আসে, আর Node মাঝপথের তালিকা ধরে ছবির মিল ১০ মিনিট মনে রাখে
(cd "$ROOT" && PORT=$A_PORT exec "$SERVER") > "$LOGS/rust.log" 2>&1 & A=$!; trap 'stop $A' EXIT
up "$A_PORT" "$LOGS/rust.log" # টেবিল বানায়
(cd "$OLD" && node -e 'require("./services/casinoGameSync").syncNewProvidersOnBoot().then(() => process.exit(0), (e) => { console.error(e.message); process.exit(1); })') > "$LOGS/games.log" 2>&1 || { tail -20 "$LOGS/games.log"; exit 1; }
stop $A; trap - EXIT
for t in $TESTS; do
  # প্রতি টেস্টে নতুন সার্ভার: অনুরোধের সীমা ও মনে রাখা মান আগের টেস্ট থেকে আসে না
  (cd "$ROOT" && PORT=$A_PORT exec "$SERVER") > "$LOGS/rust.log" 2>&1 & A=$!
  B=""; trap 'stop $A $B' EXIT
  up "$A_PORT" "$LOGS/rust.log"
  if [ "$t" = guard ]; then
    "$ROOT/tests/parity/guard.sh" || failed="$failed $t"
  else
    (cd "$OLD" && NODE_OPTIONS="-r $OLD/tests/parity/stubGateway.js" PORT=$B_PORT BIND_HOST=127.0.0.1 exec node server.js) > "$LOGS/node.log" 2>&1 & B=$!
    up "$B_PORT" "$LOGS/node.log"
    sleep 6 # চালুর ৫ সেকেন্ড পরে Node একবার সব গেমের ছবি নতুন করে বসায় (server.js); টেস্টের মাঝে সেটা হলে অমিল দেখাত
    (cd "$OLD" && NODE_URL=http://127.0.0.1:$B_PORT GATEWAY_URL=http://127.0.0.1:$A_PORT timeout 1500 node "tests/parity/$t.js") || { failed="$failed $t"; grep -aE "panicked|উত্তর তৈরি হয়নি" "$LOGS/rust.log" | sort | uniq -c | head || true; }
  fi
  stop $A $B; trap - EXIT
done
[ -z "$failed" ] || { echo "মেলেনি:$failed"; exit 1; }
echo "সব মিলেছে"
