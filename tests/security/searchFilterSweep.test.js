// সার্চ, ফিল্টার, রিপোর্ট ও এক্সপোর্ট পেজে উদ্ভট মান: ভাঙে না, SQL-এ কাঁচা যায় না, ভেতরের এরর দেখায় না।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');

const ADMIN_PAGES = `/admin/activity /admin/activity/export.csv /admin/agents /admin/api-logs /admin/api-logs/export.csv /admin/api/analytics
 /admin/api/bets-live /admin/api/palette/transactions /admin/api/notification-feed /admin/audit-logs /admin/audit-logs/export.csv /admin/audit-logs/export.xlsx
 /admin/bets /admin/bonuses /admin/bot-logs /admin/bot-monitoring /admin/bot-monitoring/ip-rules /admin/cron-jobs /admin/dashboard /admin/deposits
 /admin/duplicate-accounts /admin/fraud-logs /admin/fraud-monitoring /admin/games /admin/kyc /admin/leaderboard /admin/leaderboard/contest/history
 /admin/leaderboard/contest/payouts /admin/localization /admin/login-history /admin/matches /admin/news /admin/notifications /admin/password-resets /admin/queues
 /admin/referrals /admin/reports /admin/stuck-rounds /admin/support /admin/tickets /admin/transactions /admin/user-roles /admin/users /admin/vip
 /admin/vip/history /admin/withdrawals /api/admin/db-gaming/casino-effects-check /api/admin/db-gaming/transfers /api/live-casino/admin/bad-debts
 /api/live-casino/admin/transfers /payment/admin/deposits /payment/admin/payments /payment/admin/summary`.split(/\s+/);
const USER_PAGES = `/chat/history /coins/history /games /games/api/list /leaderboard /matches /matches/api/my-bets /my-bets /news /notifications
 /payment/history /profile/account-record /profile/api/daily-turnover /profile/history /profile/login-history /profile/referral /profile/transactions
 /tickets /tournaments /tournaments/api/list /api/v1/matches /api/live-casino/bets`.split(/\s+/);

const NAMES = ['q', 'search', 'status', 'type', 'types', 'method', 'provider', 'category', 'state', 'tab', 'view', 'mode', 'activityType', 'u', 'ref', 'device'];
const DATES = ['from', 'to', 'start', 'end', 'startDate', 'endDate', 'date'];
const NUMBERS = ['page', 'limit', 'offset', 'before', 'days', 'months', 'minutes', 'size'];
const fill = (text, date, number) => new URLSearchParams([
  ...NAMES.map((n) => [n, text]), ...DATES.map((n) => [n, date]), ...NUMBERS.map((n) => [n, number])
]).toString();
const QUERIES = [
  fill(`x' OR '1'='1`, `2026-02-31`, '-1'),
  fill(`%_\\"; --`, `' OR 1=1`, `1;SELECT 1`),
  fill('a\0b', '2026-01-01\0', '1\0'),
  fill('9'.repeat(40), '9999-99-99', '9'.repeat(30)),
  NAMES.concat(DATES, NUMBERS).map((n) => `${n}[a]=1&${n}[b]=2`).join('&'),
  NAMES.concat(DATES, NUMBERS).map((n) => `${n}=a&${n}=b`).join('&')
];

const SQL_ERROR = /syntax error|invalid input syntax|out of range|unterminated|must not be negative|operator does not exist|invalid byte sequence|could not determine data type|is not a function|Cannot read prop/i;
const LEAK = /syntax error at|invalid input syntax|node_modules|\bat [A-Z]\w+\.\w+ \(/;

async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('sfs');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  return { agent, id: (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id };
}

async function sweep(agent, pages) {
  const bad = [];
  const real = console.error;
  let current = '';
  console.error = (...a) => { const s = a.map((x) => (x && x.stack) || String(x)).join(' '); if (SQL_ERROR.test(s)) bad.push(`${current}: ${s.slice(0, 160)}`); };
  try {
    for (const page of pages) {
      for (let i = 0; i < QUERIES.length; i++) {
        current = `${page} #${i}`;
        const res = await agent.get(`${page}?${QUERIES[i]}`).set('User-Agent', REALISTIC_UA);
        if (res.status >= 500 && res.status !== 503) bad.push(`${current}: status ${res.status}`);
        if (LEAK.test(res.text || '')) bad.push(`${current}: leak`);
        if (/\/login/.test(res.headers.location || '')) bad.push(`${current}: logged out`);
      }
    }
  } finally { console.error = real; }
  return bad;
}

test('অ্যাডমিন পেজ', async () => {
  const a = await makeUser();
  await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [a.id]);
  await confirmAdmin2FA(a.agent, a.id);
  expect(await sweep(a.agent, ADMIN_PAGES)).toEqual([]);
}, 240000);

test('ইউজার পেজ', async () => {
  expect(await sweep((await makeUser()).agent, USER_PAGES)).toEqual([]);
}, 120000);
