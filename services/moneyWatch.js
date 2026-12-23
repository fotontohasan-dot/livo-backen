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

const notify = (opts) => require('./telegramNotifications').notifySecurityEvent(opts);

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

/** minutes = জবের বিরতির সমান, তাই একই ঘটনায় দুবার অ্যালার্ট যায় না */
async function checkLogins(minutes = 10) {
  const [admin, accounts, all] = await Promise.all([
    pool.query(`SELECT COUNT(*)::int AS c FROM audit_logs
                 WHERE action IN ('ADMIN_LOGIN_FAILED', 'ADMIN_2FA_FAILED', 'ADMIN_2FA_STEPUP_FAILED') AND created_at > NOW() - make_interval(mins => $1)`, [minutes]),
    pool.query(`SELECT user_id, COUNT(*)::int AS c FROM failed_login_attempts
                 WHERE user_id IS NOT NULL AND created_at > NOW() - make_interval(mins => $1)
                 GROUP BY user_id HAVING COUNT(*) >= $2 ORDER BY 2 DESC LIMIT ${REPORT_LIMIT}`, [minutes, ACCOUNT_FAILS]),
    pool.query('SELECT COUNT(*)::int AS c FROM failed_login_attempts WHERE created_at > NOW() - make_interval(mins => $1)', [minutes])
  ]);
  const out = { admin: admin.rows[0].c, accounts: accounts.rows.length, total: all.rows[0].c };
  const alert = out.admin >= ADMIN_FAILS || out.accounts > 0 || out.total >= TOTAL_FAILS;
  if (alert) {
    await notify({
      icon: '🚨', title: 'বারবার ভুল লগইন',
      fields: [
        ['সময়কাল', `${minutes} মিনিট`], ['অ্যাডমিন লগইন/2FA ভুল', out.admin], ['মোট ভুল লগইন', out.total],
        ...accounts.rows.map((r) => [`ইউজার #${r.user_id}`, `${r.c} বার`])
      ]
    });
  }
  return { ...out, alert };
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

module.exports = { checkBalances, checkBalancesDaily, checkLogins, alertLargeWithdraw, largeWithdrawLimit };
