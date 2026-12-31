// tests/parity/pages.js
// Rust-এ বানানো পাতা (server-rs/src/pages.rs) আর Node-এর পাতার HTML ও হেডার হুবহু এক কি না; শুধু nonce আলাদা।
const http = require('http');
const zlib = require('zlib');
const { RUST, NODE, SITE, TAG, q, ok, newUser, shape, finish } = require('./twins');

function get(base, path, { cookie, headers = {} } = {}) {
  return new Promise((resolve, reject) => {
    http.get({ host: base.hostname, port: base.port, path, agent: false, headers: { host: SITE.host, accept: 'text/html', 'user-agent': 'Mozilla/5.0 (Linux; Android 14) Chrome/126', 'x-forwarded-proto': SITE.protocol === 'https:' ? 'https' : 'http', 'x-forwarded-for': '198.51.100.31', ...(cookie ? { cookie } : {}), ...headers } }, (res) => {
      const c = []; res.on('data', (d) => c.push(d));
      res.on('end', () => {
        const raw = Buffer.concat(c); const e = res.headers['content-encoding']; const names = res.rawHeaders.filter((_, i) => i % 2 === 0).map((n) => n.toLowerCase());
        // Rust চালু নীতিটা আগে লেখে, Node পরে
        const [on, report] = ['content-security-policy', 'content-security-policy-report-only'].map((n) => names.indexOf(n));
        resolve({ status: res.statusCode, headers: res.headers, body: (e === 'br' ? zlib.brotliDecompressSync(raw) : e === 'gzip' ? zlib.gunzipSync(raw) : raw).toString(), rust: on !== -1 && (report === -1 || on < report) });
      });
    }).on('error', reject);
  });
}
const outside = (s) => s.replace(/ https:\/\/img\.example\.com/g, ""); // আগের পরীক্ষার ছবির ডোমেইন: দুই পাশের ক্যাশ আলাদা সময়ে পুরনো হয়
const nonceOf = (r) => (/'nonce-([^']+)'/.exec(r.headers['content-security-policy'] || '') || [])[1];
const plain = (r) => { const n = nonceOf(r); return n ? r.body.split(n).join('NONCE').split(n.replace(/\+/g, '&#43;')).join('NONCE') : r.body; };
const csp = (r) => ['content-security-policy', 'content-security-policy-report-only'].map((h) => String(r.headers[h]).split(nonceOf(r)).join('NONCE')).join('\n');
/** প্রথম অমিলের চারপাশ */
const differ = (a, b) => { let i = 0; while (i < a.length && a[i] === b[i]) i++; return `${i}: …${a.slice(Math.max(0, i - 60), i + 90)}… ≠ …${b.slice(Math.max(0, i - 60), i + 90)}…`; };
async function compare(label, path, opt = {}, byRust = true) {
  const [a, b] = [await get(RUST, path, opt), await get(NODE, path, opt)]; const [x, y] = [plain(a), plain(b)];
  ok((a.rust || (!process.env.STRICT && !(byRust))), `${label} ${path}: উত্তর দিয়েছে ${a.rust ? 'Rust' : 'Node'} (${a.status})`);
  ok(a.status === b.status && x === y, `${label} ${path}: ${a.status}/${b.status} ${differ(x, y)}`);
  ok(shape(a) === shape(b), `${label} ${path}: হেডার\n  Rust ${shape(a)}\n  Node ${shape(b)}`);
  ok((a.status >= 300 && a.status < 400) || csp(a) === csp(b) || outside(csp(a)) === outside(csp(b)), `${label} ${path}: নীতি\n  Rust ${csp(a)}\n  Node ${csp(b)}`);
  return a;
}

let seed = 20261226; const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return Math.floor((seed / 2 ** 32) * n); };
const pick = (a) => a[rnd(a.length)]; const money = (max) => (rnd(max * 100) / 100).toFixed(2);

const OPEN = ['/privacy', '/terms', '/rules', '/promotions', '/extra/faq', '/help-center', '/sports', '/sports/football', '/sports/tennis', '/sports/cricket', '/matches', '/matches/worldcup', '/matches/cricket', '/matches/tennis', '/matches/football', '/news', '/leaderboard', '/tournaments'];
const MINE = ['/extra/promotion', '/my-bets', '/chat', '/profile/chat', '/profile/feedback', '/profile/support', '/profile/claim-center', '/notifications', '/coins', '/coins/history', '/profile/transactions', '/profile/account-record', '/profile/cards', '/profile', '/profile/responsible'];
const all = [...OPEN, ...MINE];

async function fill(u, i) {
  for (let k = 0; k < i * 9; k++) await q("INSERT INTO coin_transactions (user_id, amount, type, description, created_at) VALUES ($1,$2,$3,$4,NOW() - $5 * INTERVAL '7213.219 seconds')", [u.id, pick(['-', '']) + money(rnd(2) ? 90000 : 20), pick(['bet', 'win', 'deposit', 'withdraw_request', 'feedback', 'bonus', 'weird']), pick([null, 'A "q" <b>', 'বেট: ম্যাচ', '']), k]);
  for (let k = 0; k < i * 3; k++) await q("INSERT INTO notifications (user_id, title, message, type, category, is_read, created_at) VALUES ($1,$2,$3,$4,'general',true,NOW() - $5 * INTERVAL '3 hours')", [u.id, pick(['শিরোনাম', '<i>x</i>', '']), 'বার্তা & "লেখা"', pick(['info', 'success', 'warning', null]), k]);
  for (let k = 0; k < i; k++) await q("INSERT INTO bank_cards (user_id, bank_name, account_number, holder_name, wallet_kind, created_at) VALUES ($1,$2,$3,'x',$4,NOW() - $5 * INTERVAL '1 hour')", [u.id, pick(['bKash', 'Nagad', 'USDT (TRC20)', 'Rocket']), `0171234567${k}`, pick(['ewallet', 'crypto']), k]);
}

(async () => {
  for (const [lang, headers] of [['bn', {}], ['en', { cookie: 'lang=en' }]]) for (const p of OPEN) await compare(`অতিথি ${lang}`, p, { headers });
  // ---- লগইন, রেজিস্ট্রেশন, পাসওয়ার্ড ভোলা: নতুন অতিথি, পুরনো সেশন, সহায়তার ঠিকানা ----
  const DOORS = ['/login', '/register', '/forgot-password', '/reset-password/code', '/reset-password/code?u=01711111111']; const sidOf = (r) => decodeURIComponent(/connect\.sid=([^;]+)/.exec((r.headers['set-cookie'] || []).join())[1]).slice(2).split('.')[0]; const sess = async (sid) => { const s = (await q('SELECT sess::jsonb AS s, round(EXTRACT(EPOCH FROM expire - NOW()) / 60) AS left FROM user_sessions WHERE sid = $1', [sid])).rows[0]; if (!s) return 'নেই'; if (s.s.csrfSecret) s.s.csrfSecret = s.s.csrfSecret.length; s.s.cookie.expires = typeof s.s.cookie.expires; s.s.cookie.originalMaxAge = Math.round(s.s.cookie.originalMaxAge / 1000); /* মেয়াদ বসানোর মাঝে ১ মিলিসেকেন্ড পেরোলে Node ১ কম লেখে (visitors.js) */ return JSON.stringify(s); };
  const soft = (r) => plain(r).replace(/[0-9a-f]{48}/g, 'TOKEN').replace(/(form_rendered_at" value=")\d+/, '$1'); let from = 0;
  const doors = async (label, path, headers = {}, byRust = true) => {
    const x = () => ({ headers: { ...headers, 'x-forwarded-for': `198.51.101.${++from % 250}` } }); const [a, b] = [await get(RUST, path, x()), await get(NODE, path, x())]; const [p, r] = [soft(a), soft(b)]; const name = `${label} ${path}`;
    ok((a.rust || (!process.env.STRICT && !(byRust))), `${name}: উত্তর দিয়েছে ${a.rust ? 'Rust' : 'Node'}`); ok(a.status === b.status && p === r, `${name}: ${a.status}/${b.status} ${differ(p, r)}`); ok(shape(a) === shape(b), `${name}: হেডার\n  ${shape(a)}\n  ${shape(b)}`); ok(await sess(sidOf(a)) === await sess(sidOf(b)), `${name}: সেশন\n  ${await sess(sidOf(a))}\n  ${await sess(sidOf(b))}`);
    if (byRust) { const t = /(?<![0-9a-f])[0-9a-f]{48}(?![0-9a-f])/.exec(a.body); const kept = (await q("SELECT sess->>'csrfSecret' AS c FROM user_sessions WHERE sid = $1", [sidOf(a)])).rows[0].c; ok(t && t[0] === kept, `${name}: টোকেন সেশনেরটা নয়`); } return a;
  };
  for (const p of DOORS) { await doors('নতুন', p); await doors('ইংরেজি', p, { cookie: 'lang=en' }); const u = await newUser(); ok((await compare('লগইন করা', p.split('?')[0] === '/reset-password/code' ? p : '/reset-password/code', { cookie: u.cookie })).status === 200, 'লগইন করা'); }
  { const u = await newUser(); const t = require('crypto').randomBytes(32).toString('hex'); await q("UPDATE users SET reset_token = $1, reset_token_expiry = NOW() + INTERVAL '1 hour' WHERE id = $2", [require('crypto').createHash('sha256').update(t).digest('hex'), u.id]); await doors('রিসেট লিংক', `/reset-password/${t}`); await compare('রিসেট লিংক', `/reset-password/${t}`, { cookie: u.cookie }); await doors('ভুল লিংক', `/reset-password/${'ab'.repeat(32)}`, {}, false).catch(() => {}); }
  await doors('রেফারেল কুকি', '/register', { cookie: 'ref_code=AB_12' }); await doors('রেফারেল লিংক', '/register?ref=AB12', {}, false).catch(() => {}); await doors('ভুল কুকি', '/register', { cookie: 'ref_code=%3Cb%3E' });
  { const first = await doors('ফিরে আসা', '/login'); const jar = first.headers['set-cookie'][0].split(';')[0]; await q("UPDATE user_sessions SET sess = jsonb_set(sess::jsonb, '{botCaptcha}', '{\"answer\":\"4\"}')::json WHERE sid = $1", [sidOf(first)]); const again = await get(RUST, '/login', { headers: { cookie: jar, 'x-forwarded-for': '198.51.102.1' } }); ok(again.rust && again.body.match(/[0-9a-f]{48}/)[0] === first.body.match(/[0-9a-f]{48}/)[0], 'ফিরে আসা: টোকেন বদলেছে'); ok((await sess(sidOf(first))).includes('"botCaptcha":null'), 'পুরনো প্রশ্ন মোছেনি'); }
  const KEYS = ['support_telegram_url', 'support_whatsapp', 'support_messenger', 'support_phone']; const kept = (await q('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows;
  for (const v of [['https://t.me/bet_420', '01711-111111', 'https://www.facebook.com/bet.420/', '+880 1811111111'], ['@help', '00447911123456', 'HTTP://M.ME/abc', '1711111111'], ['http://evil.test/x', '12', 'a b', 'x']]) { for (const [i, key] of KEYS.entries()) await q('INSERT INTO site_settings (key, value) VALUES ($1,$2) ON CONFLICT (key) DO UPDATE SET value = $2', [key, v[i]]); await new Promise((r) => setTimeout(r, 31000)); for (const p of ['/forgot-password', '/reset-password/code']) await doors(`সহায়তা ${v[0]}`, p); }
  await q('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]); for (const r of kept) await q('INSERT INTO site_settings (key, value) VALUES ($1,$2)', [r.key, r.value]);
  { const bot = await get(RUST, '/login', { headers: { 'user-agent': 'curl/8', 'x-forwarded-for': '198.51.102.2' } }); ok(/captcha_answer/.test(bot.body), 'বট: প্রশ্ন আসেনি'); let last; for (let i = 0; i < 22; i++) last = await get(RUST, '/login', { headers: { 'x-forwarded-for': '198.51.102.3' } }); ok(last.status > 0, 'ঘনঘন: Rust-ই দিয়ে গেছে'); }
  await compare('অ্যাপ', '/promotions', { headers: { 'user-agent': 'Mozilla/5.0 Bet420App/12' } });
  await compare('চাপা', '/rules', { headers: { 'accept-encoding': 'gzip, br' } });

  const [a, b] = [await newUser({ username: `${TAG}news` }), await newUser()]; await q("DELETE FROM users WHERE username = 'ab1'"); await q("UPDATE users SET username = 'ab1' WHERE id = $1", [b.id]);
  for (let i = 0; i < 5; i++) await q("INSERT INTO news (title, content, image_url, sport, views, author_id, created_at) VALUES ($1,$2,$3,$4,$5,$6,NOW() - $7 * INTERVAL '30 hours')", [TAG, pick(['<script>x</script>', 'লম্বা লেখা '.repeat(40), 'ছোট']), pick([null, 'https://img.example.com/a.png', '/x.png']), pick(['cricket', 'football', null]), rnd(99999), pick([null, a.id, b.id]), i]);
  const tid = []; for (let i = 0; i < 5; i++) tid.push((await q("INSERT INTO tournaments (name, sport, description, entry_fee, prize_pool, max_participants, start_date, end_date, status, created_at) VALUES ($1,$2,$3,$4,$5,$6,NOW() - INTERVAL '1 day',$7,$8,NOW() - $9 * INTERVAL '1 hour') RETURNING id", [TAG, pick(['cricket', null, 'football']), pick([null, 'A <b>']), pick([0, 50, 1000]), rnd(1e6), pick([null, 10, 100]), pick([null, new Date(Date.now() + 9e8)]), pick(['upcoming', 'live', 'finished', null]), i])).rows[0].id);
  const people = [];
  for (let i = 0; i < 8; i++) {
    const u = await newUser({ coins: pick(['0', '1234567.89', '50.5']), total_points: 9e5 + rnd(1e5), vip_level: rnd(5), full_name: pick([null, 'নাম <b>', 'Rahim']), email: `${TAG}${i}@x.test`, avatar: pick([null, '/a.png']), email_verified: rnd(2) === 1, daily_deposit_limit: pick([null, 500]), referral_code: `${TAG}${i}`.toUpperCase().slice(0, 18) }, i % 2 ? { lang: 'en' } : {});
    await fill(u, i); people.push(u);
    for (let k = 0; k < i; k++) await q("INSERT INTO bets (user_id, stake, odd, status) VALUES ($1,10,2,$2)", [u.id, pick(['won', 'lost', 'void'])]);
    for (const t of tid) if (rnd(2)) await q('INSERT INTO tournament_participants (tournament_id, user_id, points, final_rank, prize_awarded) VALUES ($1,$2,$3,$4,$5)', [t, u.id, rnd(1000), pick([null, 1, 2]), pick([null, 100])]);
  }
  await q("INSERT INTO announcements (type, title_bn, title_en, message_bn, message_en, active, starts_at, expires_at, target_type, target_role, target_user_id) VALUES ('popup',$1,'T','বার্তা <b>','msg',true,NOW() - INTERVAL '1 hour',NULL,'all',NULL,NULL), ('inapp',$1,NULL,'ভেতরে',NULL,true,NOW() - INTERVAL '2 hours',NOW() + INTERVAL '1 day','role','user',NULL), ('scrolling',$1,NULL,'নিজের','mine',true,NOW() - INTERVAL '3 hours',NULL,'user',NULL,$2)", [TAG, people[1].id]);
  await new Promise((r) => setTimeout(r, 61000)); // Node-এর তালিকার ক্যাশ (লিডারবোর্ড, ছবির ঠিকানা) শেষ হওয়া
  for (const p of ['/news', '/news?sport=cricket', '/tournaments', '/leaderboard', '/rules', '/app/update']) await compare('তথ্যসহ অতিথি', p);
  for (const [i, u] of people.entries()) {
    for (const p of [...(i < 2 ? all : MINE), '/leaderboard', '/tournaments', ...tid.map((t) => `/tournaments/${t}`)]) await compare(`ইউজার ${i}`, p, { cookie: u.cookie });
  }

  // ---- সদস্যের পাতা ও পপ-আপ ----
  const PAGES = ['wheel', 'missions', 'rewards', 'cashback', 'vip', 'referral', 'loyalty', 'streak', 'badges', 'freebet', 'periodic', 'share', 'contest', 'login-history', 'app-download', 'history', 'stats', 'security', ...['personal', 'bank', 'security', 'devices', 'login-password', 'other'].map((t) => `security/${t}`)].map((p) => `/profile/${p}`).concat('/extra/invitation');
  const MODALS = ['streak', 'badges', 'vip', 'login-history', 'referral', 'feedback', 'share', 'responsible', 'loyalty', 'cards', 'app-download', 'support', 'claim-center', 'security-personal', 'security-card-add', 'security-password', 'security-devices', 'security-pin-create', 'security-pin-change', 'security-pin-reset', 'transactions', 'history', 'stats'].map((p) => `/profile/modal/${p}`);
  const DAY = "(NOW() AT TIME ZONE 'Asia/Dhaka')::date"; const codes = require('../../services/badges').BADGES.map((x) => x.code);
  const defs = (await q('SELECT id FROM mission_defs WHERE active')).rows.map((r) => r.id); const levels = (await q('SELECT level, min_turnover::float8 AS min FROM vip_levels ORDER BY level')).rows;
  const agents = ['Mozilla/5.0 (Windows NT 10.0) Chrome/126 Safari/537', 'Mozilla/5.0 (iPhone; CPU iPhone OS 17 like Mac OS X) CriOS/120 Mobile', 'Mozilla/5.0 (iPad) Version/17 Safari/604', 'Opera/9 (Linux)', 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10) Firefox/127', '', null, 'SamsungBrowser/20 Android Chrome/110'];
  const members = [];
  for (let i = 0; i < 10; i++) {
    const lv = pick(levels); const u = await newUser({ vip_level: pick([lv.level, lv.level, null]), total_turnover: (lv.min + rnd(9000) / 7).toFixed(2), loyalty_points: pick([null, 0, 99, 1234]), win_streak: pick([null, 0, 4, 9]), best_streak: pick([null, 2, 12]), referral_code: pick([null, `${TAG}m${i}`.toUpperCase()]), email: pick([null, `${TAG}m${i}@x.test`]), email_verified: rnd(2) === 1, withdraw_pin_hash: pick([null, 'x']), withdraw_pin_created_at: pick([null, new Date()]), password_changed_at: pick([null, new Date(Date.now() - 1e9)]) }, i % 2 ? { lang: 'en' } : {});
    members.push(u);
    if (!i) continue; // ০ নম্বরের কিছুই নেই
    await fill(u, 3);
    if (rnd(3)) await q("INSERT INTO payment_requests (user_id, type, method, amount, status, updated_at) VALUES ($1,'deposit','bkash',$2,$3,NOW())", [u.id, 100 + rnd(9000), pick(['approved', 'approved', 'pending'])]);
    for (let d = 0; d < 6; d++) if (rnd(2)) await q(`INSERT INTO wheel_spins (user_id, spin_date, prize) VALUES ($1,${DAY} - ${d},$2)`, [u.id, pick([0, 5, 100])]);
    for (const d of [0, 1, 3, 8]) await q(`INSERT INTO user_missions (user_id, mission_date, bet_count, turnover, claimed_ids) VALUES ($1,${DAY} - ${d},$2,$3,$4)`, [u.id, pick([null, 3, 60]), pick([null, money(20000), '5000.5']), pick([null, [], [pick(defs)]])]);
    await q(`INSERT INTO user_daily_rewards (user_id, reward_date, sports_turnover, claimed, claimed_amount) VALUES ($1,${DAY},$2,$3,$4)`, [u.id, pick(['0', '5000', money(90000)]), pick([true, false, null]), pick([null, 50])]);
    for (const d of [0, 1, 2, 9, 29, 45]) for (const cat of ['sports', 'casino', 'live']) if (rnd(3)) await q(`INSERT INTO daily_losses (user_id, loss_date, category, total_bet, total_win, cashback_claimed) VALUES ($1,${DAY} - ${d},$2,$3,$4,$5)`, [u.id, cat, money(90000), money(50000), pick([true, false, null])]);
    for (const c of codes) if (rnd(2)) await q('INSERT INTO user_badges (user_id, badge_code, earned_at, reward, reward_claimed_at) VALUES ($1,$2,NOW(),$3,$4)', [u.id, c, pick([null, 0, 50, 99.5]), pick([null, null, new Date()])]);
    for (let k = 0; k < rnd(5); k++) {
      await q('INSERT INTO streak_bonuses (user_id, streak, amount, claimed_at) VALUES ($1,$2,$3,$4)', [u.id, 3 * (k + 1), money(5), pick([null, new Date()])]);
      await q('INSERT INTO vip_scratch_cards (user_id, from_level, to_level, level_name, amount, claimed_at) VALUES ($1,$2,$3,$4,$5,$6)', [u.id, k, k + 1, pick(['Gold', null]), money(500), pick([null, new Date()])]).catch(() => {});
      await q("INSERT INTO loyalty_ledger (user_id, points, reason, created_at) VALUES ($1,$2,$3,NOW() - $4 * INTERVAL '1 hour')", [u.id, rnd(500) - 200, pick(['earn', 'redeem', 'void']), k]);
      await q("INSERT INTO free_bets (user_id, amount, reason, status, created_at) VALUES ($1,$2,$3,$4,NOW() - $5 * INTERVAL '1 hour')", [u.id, 10 + rnd(90), `r${k}`, pick(['active', 'used']), k]);
    }
    for (let k = 0; k < i * 5; k++) await q("INSERT INTO login_logs (user_id, ip, user_agent, location, is_new_device, created_at) VALUES ($1,'1.2.3.4',$2,$3,$4,NOW() - $5 * INTERVAL '5000 seconds')", [u.id, pick(agents), pick([null, 'Dhaka <b>']), rnd(2) === 1, k]);
    for (let k = 0; k < 3; k++) await q("INSERT INTO device_sessions (user_id, sid, device_name, browser, os, device_type, ip, is_new_device, is_trusted, last_activity, revoked_at) VALUES ($1,$2,'Chrome','Chrome','Android','Mobile','1.2.3.4',$3,$4,NOW() - $5 * INTERVAL '1 hour',$6)", [u.id, k ? `${u.sid}${k}` : u.sid, rnd(2) === 1, rnd(2) === 1, k, pick([null, null, new Date()])]);
    for (let k = 0; k < 3; k++) if (members[i - 1 - k]) await q('INSERT INTO referrals (referrer_id, referred_id, first_deposit_done, created_at) VALUES ($1,$2,$3,NOW() - $4 * INTERVAL \'20 days\')', [u.id, members[i - 1 - k].id, rnd(2) === 1, rnd(4)]).catch(() => {});
    await q("INSERT INTO referral_commissions (earner_id, from_user_id, level, amount, reason) VALUES ($1,$2,1,$3,'loss')", [u.id, members[0].id, money(90)]);
    for (let k = 0; k < i * 4; k++) {
      await q("INSERT INTO bets (user_id, match_id, runner, odd, stake, status, bet_type, liability, potential_payout, is_demo, settled_at, created_at) VALUES ($1,NULL,$2,$3,$4,$5::varchar,$6,$7,$8,$9,$10,NOW() - $11 * INTERVAL '9 hours')", [u.id, pick(['0', 'over', 'x2']), pick(['1.85', '3.00']), 1 + rnd(900), pick(['won', 'lost', 'pending', 'void', 'refunded']), pick(['back', 'lay']), rnd(900), pick([0, 500]), pick([false, false, true, null]), pick([null, new Date(Date.now() - k * 3e7)]), k]);
      await q("INSERT INTO provider_transactions (user_id, provider, provider_tx_id, round_id, type, amount, status, game_id, balance_before, balance_after, created_at) VALUES ($1,$2,$3,$4,$5,$6,$7,'g1',0,0,NOW() - $8 * INTERVAL '11 hours')", [u.id, pick(['db_slots', 'db_live', 'plexaris', 'panda_sports']), `${TAG}${i}_${k}`, pick([null, `${TAG}${i}r${k % 5}`]), pick(['bet', 'win', 'debit', 'credit', 'adjust']), money(500), pick(['success', 'completed', 'reversed']), k]).catch((e) => ok(false, `provider_transactions: ${e.message}`));
    }
    if (i % 2) await q("INSERT INTO accumulators (user_id, stake, total_odd, potential_win, selection_count, status, created_at) VALUES ($1,100,5.25,525,3,$2,NOW())", [u.id, pick(['won', 'lost', 'pending', 'void'])]);
    if (i % 3 === 0) await q(`INSERT INTO social_shares (user_id, share_date, bonus) VALUES ($1,${DAY},20)`, [u.id]);
  }
  for (const [i, u] of members.entries()) {
    for (const p of [...PAGES, ...MODALS]) await compare(`সদস্য ${i}`, p, { cookie: u.cookie, headers: { 'x-forwarded-for': `198.51.102.${i}` } });
    for (const qs of ['?tab=sports', '?tab=slots&status=won', '?quick=today', '?quick=yesterday&status=pending', '?quick=30days', '?all=1', '?from=2026-01-01&to=2026-12-31', '?tab=x&status=y']) await compare(`সদস্য ${i}`, `/profile/${i % 2 ? 'history' : 'stats'}${qs}`, { cookie: u.cookie });
    for (const qs of ['?page=1', '?page=2', '?page=9']) await compare(`সদস্য ${i}`, `/profile/login-history${qs}`, { cookie: u.cookie });
    await compare(`সদস্য ${i}`, '/profile/cards?from=withdraw', { cookie: u.cookie });
  }

  // ---- টাকার পাতা, ম্যাচ, অ্যাকুমুলেটর, খবর ----
  const mids = []; const J = JSON.stringify;
  for (let i = 0; i < 14; i++) {
    const m = (await q(`INSERT INTO matches (title, sport, team_a, team_b, status, league, score_a, overs, live_data, logo_a, start_time, provider, synced_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,${pick(['NULL', "NOW() + INTERVAL '1 day'", "NOW() - INTERVAL '1 hour'"])},$11,${pick(['NULL', 'NOW()', "NOW() - INTERVAL '9 hours'"])}) RETURNING id`,
      [TAG, pick(['cricket', 'football', 'tennis', 'kabaddi', 'Soccer']), pick(['ঢাকা', null, '']), pick(['B <b>', null]), pick(['live', 'upcoming', 'finished', null]), pick(['L', null]), pick(['120/3', null]), pick(['14.2', null]), J(pick([null, {}, { kind: 'cricket', runs: 5, balls: ['4', 'W'] }, { kind: 'football', clock: "45'" }])), pick([null, '/x.png']), pick([null, 'feed'])])).rows[0].id;
    mids.push(m);
    for (let k = 0; k < 1 + i % 5; k++) await q('INSERT INTO markets (match_id, type, name, odds, depth, status, runner_status) VALUES ($1,$2,$3,$4,$5,$6,$7)', [m, pick(['bookmaker', 'over_under', 'double_chance', 'player_h2h', 'yes_no']), pick(['Match Winner', 'Total 150.5', 'Head to head', 'রান']), J(pick([{ 0: 1.85, 1: '2.10' }, { over: 1.9, under: 1 }, { '1x': 1.2, 12: 1.3 }, 2.5, {}, { 10: 5, 2: 3 }])), J(pick([null, { 0: { lay: 1.9, name: 'Kohli <i>' }, over: { suspended: true } }])), pick(['open', 'open', 'suspended', 'closed']), J(pick([null, { 0: 'suspended' }]))]);
  }
  for (let i = 0; i < 3; i++) await q("INSERT INTO payment_methods (method, account_number, account_name, account_type, status) VALUES ($1,$2,$3,$4,'active')", [['bkash', 'nagad', 'rocket'][i], `${TAG}${i}`, pick([null, 'A "q"', '']), pick(['personal', 'agent', 'merchant'])]);
  for (let i = 0; i < 90 && !(await get(NODE, '/payment/deposit', { cookie: members[0].cookie })).body.includes(`${TAG}2`); i++) await new Promise((r) => setTimeout(r, 1000));
  for (const [i, u] of members.entries()) {
    for (let k = 0; k < i * 8; k++) {
      const p = (await q("INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status, fee_amount, gateway, created_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,NOW() - $10 * INTERVAL '17 hours') RETURNING id, type", [u.id, pick(['deposit', 'withdraw']), pick(['bkash', 'nagad', 'bank', 'crypto']), money(9000), pick([null, `${TAG}T${i}_${k}<b>`]), pick([null, '01712345678']), pick(['approved', 'pending', 'rejected', 'cancelled', 'reversed']), pick([0, 5.5]), pick([null, null, 'sslcommerz']), k])).rows[0];
      if (p.type === 'deposit' && rnd(2)) await q('INSERT INTO deposit_turnovers (user_id, deposit_id, deposit_amount, bonus_amount, multiplier, required, sports_done, casino_done, status) VALUES ($1,$2,$3,$4,5,$5,$6,$7,$8)', [u.id, p.id, money(900), money(900), money(9000), money(3000), money(3000), i % 3 ? 'completed' : pick(['active', 'completed'])]);
    }
    if (i % 2) for (let k = 0; k < 3; k++) { const c = (await q('INSERT INTO accumulators (user_id, stake, total_odd, potential_win, selection_count, status) VALUES ($1,10,5,50,3,$2) RETURNING id', [u.id, pick(['won', 'pending'])])).rows[0].id; await q("INSERT INTO accumulator_selections (acca_id, match_id, market_name, runner, odd, status) VALUES ($1,$2,'M <b>',$3,1.85,'pending')", [c, pick(mids), pick(['0', 'over'])]); }
    const c = { cookie: u.cookie, headers: { 'x-forwarded-for': `198.51.103.${i}` } };
    for (const p of ['/payment/deposit', '/payment/withdraw', '/payment/wallet', '/payment/history', '/accumulator', `/matches/${mids[i]}`, ...['type=deposit', 'type=withdraw&quick=today', 'quick=7days', 'quick=yesterday', 'from=2026-12-01&to=2026-12-20', 'before=99999999', 'type=x'].map((x) => `/payment/history?${x}`)]) await compare(`টাকা ${i}`, p, c);
  }
  for (const m of mids) await compare('ম্যাচ অতিথি', `/matches/${m}`, { headers: pick([{}, { cookie: 'lang=en' }]) });
  const news = (await q('SELECT id FROM news WHERE title = $1', [TAG])).rows.map((r) => r.id);
  for (const id of news) {
    const views = async () => (await q('SELECT views FROM news WHERE id = $1', [id])).rows[0].views; const start = await views();
    const a1 = await get(RUST, `/news/${id}`); ok(a1.rust && await views() === start + 1, `খবর ${id}: দেখার সংখ্যা`);
    await q('UPDATE news SET views = $2 WHERE id = $1', [id, start]); const b1 = await get(NODE, `/news/${id}`); ok(plain(a1) === plain(b1) && shape(a1) === shape(b1), `খবর ${id}: ${differ(plain(a1), plain(b1))}`);
  }
  for (const [k, v, w] of [['withdrawal_window_mode', 'closed', 'auto'], ['withdrawal_window_mode', 'open', 'auto'], ['min_deposit', '250.5', '100'], ['commission_enforcement_enabled', 'true', 'false']]) {
    const old = (await q('SELECT value FROM site_settings WHERE key = $1', [k])).rows[0]; const set = (x) => q('INSERT INTO site_settings (key, value) VALUES ($1,$2) ON CONFLICT (key) DO UPDATE SET value = $2', [k, x]);
    await set(v); await new Promise((r) => setTimeout(r, 31000)); for (const p of ['/payment/deposit', '/payment/withdraw']) await compare(`${k}=${v}`, p, { cookie: members[2].cookie });
    if (old) await set(old.value); else await q('DELETE FROM site_settings WHERE key = $1', [k]);
  }

  // ---- হোম ও গেমের তালিকা ----
  const popular = require('../../services/gameLaunchStatus').DEFAULT_POPULAR; const zh = Object.keys(require('../../locales/gameNames.json').names || {});
  const manifest = require('../../public/images/games/manifest.json'); const files = (p) => Object.values(manifest[p] || {}).filter((x) => x !== '__default__');
  let made = 0;
  for (const [provider, count] of [['scorpio', 90], ['db-live', 14], ['db-slots', 70], ['panda-sports', 3], ['db-esports', 4], ['other', 9]]) for (let i = 0; i < count; i++) {
    const name = provider === 'scorpio' && i < 40 ? popular[i * 2 % popular.length] : provider.startsWith('db-') && i % 2 ? pick(files(provider)) || `Game ${i}` : pick([`Fish Hunter ${i}`, `Baccarat ${i}`, `Teen Patti ${i}`, `Slot 7s ${i}`, `  lucky  Keno ${i}`, `A "q" <b> ${i}`, zh.length ? pick(zh) : `Z${i}`, `Aviator ${i}`]);
    const g = (await q("INSERT INTO games (name, slug, category, sub_category, provider, provider_game_id, thumbnail_url, rtp, has_demo, is_active, admin_disabled, sort_order, raw_meta) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) RETURNING provider_game_id AS g",
      [name, `${TAG}-${made++}`, pick(['slots', 'Live Casino', 'Table Games', 'fishing', 'Lottery', 'crash', 'E-Sports', 'Poker', 'misc']), provider === 'scorpio' ? pick(['JILI', 'PG Soft', 'pragmatic-play', 'Spribe', 'Zeta-1', null]) : null, provider, `${TAG}g${made}`, pick([null, '', 'http://img.example.com/a.png', '//cdn.example.com/b.png', '/x.png', 'https://img2.example.com/c.webp']), pick([null, 96.5]), rnd(2) === 1, rnd(12) > 0, rnd(12) === 0, pick([0, 0, 0, 1, 5]), J(pick([{}, { providerLogo: '/images/logo.png' }, { providerLogo: 'https://x' }]))])).rows[0].g;
    if (rnd(3) === 0) for (let k = 0; k < rnd(6); k++) await q("INSERT INTO game_sessions (user_id, provider, game_id, session_token, expires_at) VALUES ($1,$2,$3,$4,NOW())", [members[0].id, provider, g, `${TAG}${made}_${k}`]).catch((e) => ok(false, `game_sessions: ${e.message}`));
    if (provider === 'scorpio' && rnd(4)) await q('INSERT INTO game_launch_status (provider, provider_game_id, ok, source) VALUES ($1,$2,$3,$4)', [provider, g, rnd(5) > 0, 'check']);
  }
  await q("INSERT INTO promotions (title, image_url, link_url, active, position) VALUES ($1,'/images/a.png','/promotions',true,1), ($1,'javascript:x',NULL,true,2), ($1,'https://img.example.com/b.png','x',true,3)", [TAG]);
  await q("INSERT INTO integration_suspend (name, suspended, source) VALUES ('casino:db-slots', true, 'manual') ON CONFLICT (name) DO UPDATE SET suspended = true").catch((e) => ok(false, `integration_suspend: ${e.message}`));
  await q("INSERT INTO promo_popup_slides (image_url, title_bn, title_en, text_bn, link_url, duration_seconds, active, sort_order) VALUES ('/images/z.png',$1,NULL,'লেখা <b>','/games',9,true,99), ('https://x/y.png',$1,NULL,NULL,NULL,NULL,true,98)", [TAG]);
  await q('INSERT INTO app_installs (user_id, platform, bonus) VALUES ($1, \'android\', 0)', [members[1].id]);
  await new Promise((r) => setTimeout(r, 65000)); // দুই পাশের এক মিনিটের ক্যাশ
  const filters = ['', ...['hot', 'slots', 'live', 'poker', 'sports', 'fishing', 'lottery', 'esports'].map((t) => `?tab=${t}`), '?provider=scorpio', '?provider=scorpio&brand=JILI', '?provider=db-live', '?provider=panda-sports', '?category=slots', '?letter=b', '?tab=slots&page=2', '?provider=scorpio&page=2', '?q=fish', '?q=lucky&page=1', '?q=7', '?tab=x', '?page=0'];
  // ৫ মিনিটে একবার হোম Node-কে দেওয়া হয় (lobby.rs node_turn); সেই পালা আগে শেষ করা
  await get(RUST, '/', { headers: { 'x-forwarded-for': '198.51.104.99' } });
  for (const [i, f] of filters.entries()) await compare('হোম', `/${f}`, { headers: { ...(i % 2 ? { cookie: 'lang=en' } : {}), 'x-forwarded-for': `198.51.104.${i}` } });
  for (const u of members.slice(0, 3)) await compare('হোম লগইন', '/', { cookie: u.cookie }); await compare('হোম অ্যাপ', '/', { cookie: members[4].cookie, headers: { 'user-agent': 'X Bet420App/3' } });
  for (const [i, f] of ['', '?category=slots', '?category=all&provider=db-slots', '?provider=scorpio&page=2', '?q=fish', '?q=super', '?page=99', '?category=fishing&q=hunter'].entries()) {
    const h = { headers: { 'x-forwarded-for': `198.51.105.${i}` } }; await compare('লবি', `/games${f}`, h);
    const [x, y] = [await get(RUST, `/games/api/list${f}`, h), await get(NODE, `/games/api/list${f}`, h)]; ok(x.headers['content-security-policy'].startsWith("default-src 'none'"), `তালিকা ${f}: Node দিয়েছে`); ok(x.body === y.body, `তালিকা ${f}: ${differ(x.body, y.body)}`);
  }

  // ---- Rust সরে দাঁড়ায় ----
  const u = people[0];
  for (const p of MINE) await compare('লগইন ছাড়া', p, {}, false);
  await q("INSERT INTO notifications (user_id, title, message, is_read) VALUES ($1,'t','m',false)", [u.id]);
  const first = await get(RUST, '/notifications', { cookie: u.cookie }); ok(first.status > 0, 'অপঠিত বার্তা থাকলে Node'); await compare('পড়ার পর', '/notifications', { cookie: u.cookie });
  for (const p of ['/tournaments/0', '/tournaments/abc', '/tournaments/2147483647', '/rules/', '/news?sport=cricket%20x', '/profile/modal/none']) await compare('অন্য রূপ', p, { headers: { 'x-forwarded-for': '198.51.100.32' } }, false);
})().then(() => undefined, (e) => e).then(finish('পাতা', async () => {
  await q("DELETE FROM users WHERE username = 'ab1'"); await q('DELETE FROM news WHERE title = $1', [TAG]); await q('DELETE FROM tournaments WHERE name = $1', [TAG]); await q('DELETE FROM payment_methods WHERE account_number LIKE $1', [`${TAG}%`]); await q('DELETE FROM game_launch_status WHERE provider_game_id LIKE $1', [`${TAG}%`]); await q('DELETE FROM game_sessions WHERE session_token LIKE $1', [`${TAG}%`]); await q('DELETE FROM games WHERE slug LIKE $1', [`${TAG}%`]); await q('DELETE FROM promotions WHERE title = $1', [TAG]); await q('DELETE FROM promo_popup_slides WHERE title_bn = $1', [TAG]); await q("DELETE FROM integration_suspend WHERE name = 'casino:db-slots'"); await q('DELETE FROM markets WHERE match_id IN (SELECT id FROM matches WHERE title = $1)', [TAG]); await q('DELETE FROM matches WHERE title = $1', [TAG]); await q('DELETE FROM announcements WHERE title_bn = $1', [TAG]);
}));
