// services/moneyWatch.js
// দুটো পর্যায়ক্রমিক নজরদারি (services/scheduler.js), দুটোই শুধু পড়ে ও জানায়, টাকায় হাত দেয় না:
//   ১) ব্যালেন্স বনাম লেজার: প্রতি ইউজারে coins − SUM(coin_transactions)। প্রথমবার যা থাকে সেটা ভিত্তি
//      হিসেবে লেখা হয়; পরে এই পার্থক্য বদলালেই বোঝায় লেজারের বাইরে ব্যালেন্স বদলেছে।
//   ২) বারবার ভুল লগইন।
// পাশাপাশি বড় উইথড্রর সতর্কতা (routes/payment.js ডাকে)।
const { pool } = require('../db');

const REPORT_LIMIT = 10;
const DEFAULT_LARGE_WITHDRAW = 20000;
const ADMIN_FAILS = 5;
const ACCOUNT_FAILS = 10;
const TOTAL_FAILS = 100;
const ACCOUNTS_PER_IP = 10; // এক IP থেকে এতগুলো আলাদা অ্যাকাউন্টে ভুল লগইন
const IPS_PER_ACCOUNT = 5;  // এক অ্যাকাউন্টে এতগুলো আলাদা IP থেকে ভুল লগইন
const REPEAT_HOURS = 6;     // একই বিষয়ে এর মধ্যে আবার জানানো হয় না
const SPIKE = 5;            // আগের ২৪ ঘণ্টার গড়ের এত গুণ হলে অস্বাভাবিক

const notify = (opts) => require('./telegramNotifications').notifySecurityEvent(opts);

/** যেসব বিষয়ে সম্প্রতি জানানো হয়নি শুধু সেগুলো ফেরায় (rate_limits টেবিল; মেয়াদ শেষে নিজে মোছে) */
async function onlyNew(keys) {
  if (!keys.length) return [];
  const r = await pool.query(
    `INSERT INTO rate_limits (key, hits, reset_at) SELECT 'alert:' || k, 1, NOW() + make_interval(hours => $2) FROM unnest($1::text[]) k
     ON CONFLICT (key) DO UPDATE SET reset_at = EXCLUDED.reset_at WHERE rate_limits.reset_at <= NOW() RETURNING key`, [[...new Set(keys)], REPEAT_HOURS]);
  return r.rows.map((x) => x.key.slice(6));
}

async function checkBalances() {
  const client = await pool.connect();
  let changed;
  let total;
  let first;
  try {
    await client.query('BEGIN');
    first = (await client.query('SELECT 1 FROM balance_checks LIMIT 1')).rowCount === 0;
    // একটাই statement = একটাই snapshot, তাই চলমান লেনদেনের মাঝামাঝি অবস্থা দেখা যায় না
    const r = await client.query(`
      WITH now_state AS (
        SELECT u.id, COALESCE(u.coins, 0) - COALESCE(t.total, 0) AS diff
          FROM users u
          LEFT JOIN (SELECT user_id, SUM(amount) AS total FROM coin_transactions GROUP BY user_id) t ON t.user_id = u.id
      ), prev AS (
        SELECT n.id, n.diff, COALESCE(b.diff, 0) AS before FROM now_state n LEFT JOIN balance_checks b ON b.user_id = n.id
      ), saved AS (
        INSERT INTO balance_checks (user_id, diff, checked_at)
        SELECT id, diff, NOW() FROM prev WHERE diff <> before
        ON CONFLICT (user_id) DO UPDATE SET diff = EXCLUDED.diff, checked_at = EXCLUDED.checked_at
      )
      SELECT id, diff - before AS moved, COUNT(*) OVER () AS total
        FROM prev WHERE diff <> before ORDER BY ABS(diff - before) DESC LIMIT ${REPORT_LIMIT}`);
    changed = r.rows.map((x) => ({ userId: x.id, moved: Number(x.moved) }));
    total = r.rows[0] ? Number(r.rows[0].total) : 0;
    // ভিত্তি নেওয়া হয়ে গেছে তার চিহ্ন (user_id 0 = কোনো ইউজার নয়)
    await client.query('INSERT INTO balance_checks (user_id, diff, checked_at) VALUES (0, 0, NOW()) ON CONFLICT (user_id) DO UPDATE SET checked_at = NOW()');
    await client.query('COMMIT');
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    throw e;
  } finally {
    client.release();
  }
  if (first) return { baseline: true, mismatches: 0 };
  if (total > 0) {
    await require('./auditLog').logEvent({
      actorType: 'system', actorUsername: 'SYSTEM', action: 'BALANCE_LEDGER_MISMATCH', category: 'financial',
      status: 'failure', riskLevel: 'critical', details: { total, users: changed }
    });
    await notify({
      icon: '🚨', title: 'ব্যালেন্স ও লেজার মিলছে না',
      fields: [['কতজন ইউজার', total], ...changed.map((c) => [`ইউজার #${c.userId}`, `${c.moved > 0 ? '+' : ''}${c.moved} টাকা`])]
    });
  }
  return { baseline: false, mismatches: total };
}

/** শেষ মিলানোর ২৪ ঘণ্টা পার হলে তবেই চালায়, নইলে null */
async function checkBalancesDaily() {
  const recent = await pool.query(`SELECT 1 FROM balance_checks WHERE user_id = 0 AND checked_at > NOW() - INTERVAL '24 hours'`);
  return recent.rowCount ? null : checkBalances();
}

/** শুধু জানায়, কাউকে আটকায় না। ফেরত alert = নতুন কিছু জানানো হয়েছে */
async function checkLogins(minutes = 10) {
  const [admin, accounts, all, ips, spread] = await Promise.all([
    pool.query(`SELECT COUNT(*)::int AS c FROM audit_logs
                 WHERE action IN ('ADMIN_LOGIN_FAILED', 'ADMIN_2FA_FAILED', 'ADMIN_2FA_STEPUP_FAILED') AND created_at > NOW() - make_interval(mins => $1)`, [minutes]),
    pool.query(`SELECT user_id, COUNT(*)::int AS c FROM failed_login_attempts
                 WHERE user_id IS NOT NULL AND created_at > NOW() - make_interval(mins => $1)
                 GROUP BY user_id HAVING COUNT(*) >= $2 ORDER BY 2 DESC LIMIT ${REPORT_LIMIT}`, [minutes, ACCOUNT_FAILS]),
    pool.query('SELECT COUNT(*)::int AS c FROM failed_login_attempts WHERE created_at > NOW() - make_interval(mins => $1)', [minutes]),
    pool.query(`SELECT ip, COUNT(DISTINCT COALESCE(user_id::text, lower(identifier)))::int AS c FROM failed_login_attempts
                 WHERE ip IS NOT NULL AND created_at > NOW() - make_interval(mins => $1)
                 GROUP BY ip HAVING COUNT(DISTINCT COALESCE(user_id::text, lower(identifier))) >= $2 ORDER BY 2 DESC LIMIT 10`, [minutes, ACCOUNTS_PER_IP]),
    pool.query(`SELECT user_id, COUNT(DISTINCT ip)::int AS c FROM failed_login_attempts
                 WHERE user_id IS NOT NULL AND created_at > NOW() - make_interval(mins => $1)
                 GROUP BY user_id HAVING COUNT(DISTINCT ip) >= $2 ORDER BY 2 DESC LIMIT 10`, [minutes, IPS_PER_ACCOUNT])
  ]);
  const out = { admin: admin.rows[0].c, accounts: accounts.rows.length, total: all.rows[0].c, ips: ips.rows.length, spread: spread.rows.length };
  const alert = (await onlyNew([
    ...(out.admin >= ADMIN_FAILS ? ['admin'] : []), ...(out.total >= TOTAL_FAILS ? ['total'] : []),
    ...accounts.rows.map((r) => `account:${r.user_id}`), ...ips.rows.map((r) => `ip:${r.ip}`), ...spread.rows.map((r) => `spread:${r.user_id}`)
  ])).length > 0;
  if (alert) {
    await notify({
      icon: '🚨', title: 'বারবার ভুল লগইন',
      fields: [
        ['সময়কাল', `${minutes} মিনিট`], ['অ্যাডমিন লগইন/2FA ভুল', out.admin], ['মোট ভুল লগইন', out.total],
        ...accounts.rows.map((r) => [`ইউজার #${r.user_id}`, `${r.c} বার`]),
        ...ips.rows.map((r) => [`এক IP থেকে (${r.ip})`, `${r.c}টা আলাদা অ্যাকাউন্টে`]),
        ...spread.rows.map((r) => [`ইউজার #${r.user_id}-এ`, `${r.c}টা আলাদা IP থেকে`])
      ]
    });
  }
  return { ...out, alert };
}

const ACTIVITY = { // কী → [শিরোনাম, অন্তত কতটা হলে অস্বাভাবিক]
  register: ['রেজিস্ট্রেশন', 20], reset: ['পাসওয়ার্ড রিসেট', 10], deposit: ['ডিপোজিট অনুরোধ', 30],
  withdraw: ['উইথড্র অনুরোধ', 20], scanner: ['ফায়ারওয়ালে নতুন ব্লক', 5]
};

/** হঠাৎ বেড়ে যাওয়া কাজ: আগের ২৪ ঘণ্টার গড়ের ৫ গুণ আর ন্যূনতম সংখ্যার বেশি হলে জানায়; কাউকে আটকায় না */
async function checkActivity(minutes = 10) {
  const rows = (await pool.query(`
    SELECT kind, COUNT(*) FILTER (WHERE t > NOW() - make_interval(mins => $1))::int AS now, COUNT(*) FILTER (WHERE t <= NOW() - make_interval(mins => $1))::int AS before
      FROM (SELECT 'register' AS kind, created_at AS t FROM users
            UNION ALL SELECT 'reset', created_at FROM audit_logs WHERE action = 'PASSWORD_RESET_COMPLETED'
            UNION ALL SELECT type, created_at FROM payment_requests WHERE type IN ('deposit', 'withdraw')
            UNION ALL SELECT 'scanner', updated_at FROM firewall_bans) x
     WHERE t > NOW() - INTERVAL '24 hours' GROUP BY kind`, [minutes])).rows;
  const seen = [];
  for (const r of rows) {
    const [title, floor] = ACTIVITY[r.kind];
    const usual = r.before / ((24 * 60 - minutes) / minutes);
    if (r.now >= floor && r.now >= usual * SPIKE) seen.push({ key: r.kind, title, now: r.now, usual: Math.round(usual * 10) / 10 });
  }
  const fresh = new Set(await onlyNew(seen.map((x) => `activity:${x.key}`)));
  const out = seen.filter((x) => fresh.has(`activity:${x.key}`));
  if (out.length) {
    await notify({ icon: '📈', title: 'হঠাৎ অনেক বেশি কাজ', fields: [['সময়কাল', `${minutes} মিনিট`], ...out.map((x) => [x.title, `${x.now}টা (সাধারণত ${x.usual})`])] });
  }
  return { seen: seen.map((x) => x.key), alerted: out.map((x) => x.key) };
}

function largeWithdrawLimit() {
  const n = Number(process.env.LARGE_WITHDRAW_ALERT);
  return Number.isFinite(n) && n > 0 ? n : DEFAULT_LARGE_WITHDRAW;
}

/** কখনো throw করে না; উইথড্র আটকায় না */
function alertLargeWithdraw({ requestId, userId, amount }) {
  if (!(Number(amount) >= largeWithdrawLimit())) return false;
  Promise.resolve(notify({
    icon: '💸', title: 'বড় উইথড্র রিকোয়েস্ট', fields: [['রিকোয়েস্ট', `#${requestId}`], ['ইউজার', `#${userId}`], ['পরিমাণ', `${amount} টাকা`]]
  })).catch(() => {});
  return true;
}

module.exports = { checkBalances, checkBalancesDaily, checkLogins, checkActivity, alertLargeWithdraw, largeWithdrawLimit };
