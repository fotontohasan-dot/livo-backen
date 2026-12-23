// tests/render/adminDashboardOperational.test.js
// ---------------------------------------------------------------------------
// ড্যাশবোর্ডের অপারেশনাল উপযোগিতা (Phase 6) ও পরিসংখ্যান নির্ভুলতা।
//
// যে বাগগুলো এই টেস্ট লক করছে — দুটোই নীরব ছিল, কারণ `|| 0` fallback
// অনুপস্থিত ভেরিয়েবলকে বৈধ শূন্য বানিয়ে দিচ্ছিল:
//
//   ১. views/admin/dashboard.ejs `stats.pending_kyc` ও `stats.pending_total`
//      পড়ত, কিন্তু রুট সেগুলো কখনো পাঠাত না → "Review Pending KYC (0)"
//      সবসময় ০ দেখাত, এমনকি ডজন ডজন KYC অপেক্ষমাণ থাকলেও।
//   ২. ভিউ `stats.total_deposits_all_time` / `total_withdrawals_all_time`
//      পড়ত, রুট পাঠাত `total_deposit_all` / `total_withdraw_all` →
//      লাইফটাইম কার্ড দুটো সবসময় ৳0 দেখাত।
// ---------------------------------------------------------------------------

const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const { cleanupUsers } = require('../helpers/cleanup');

const createdUserIds = [];

// এই suite ইচ্ছাকৃতভাবে pending KYC ও পেমেন্ট সারি তৈরি করে (ড্যাশবোর্ডের
// সংখ্যা যাচাই করতে)। সেগুলো রেখে গেলে পরে চলা গণনা-নির্ভর suite ভুল সংখ্যা
// দেখত, তাই শেষে পরিষ্কার করা হয়।
afterAll(async () => { await cleanupUsers(createdUserIds); });

async function makeAdminAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('dash');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123',
            confirmPassword: 'SecurePass123', _csrf: token });
  const row = (await pool.query(
    "UPDATE users SET role='admin', role_key = 'super_admin' WHERE username=$1 RETURNING id", [username])).rows[0];
  createdUserIds.push(row.id);
  return { agent, username, userId: row.id };
}

describe('অ্যাডমিন ড্যাশবোর্ড — পরিসংখ্যান নির্ভুলতা', () => {
  let admin;
  beforeAll(async () => { admin = await makeAdminAgent(); });

  const bn = require('../../locales/bn.json');
  const fmt = (n) => Number(n).toLocaleString('en-US');

  test('পেন্ডিং KYC সংখ্যা আসল DB সংখ্যার সাথে মেলে (Action Center)', async () => {
    await pool.query(
      "INSERT INTO kyc_requests (user_id, full_name, status) VALUES ($1,'Dash Test','pending')",
      [admin.userId]);
    const actual = (await pool.query(
      "SELECT COUNT(*)::int c FROM kyc_requests WHERE status='pending'")).rows[0].c;
    expect(actual).toBeGreaterThan(0);

    const res = await admin.agent.get('/admin');
    expect(res.status).toBe(200);
    expect(res.text).toContain(bn.adash_ac_kyc.replace('{n}', fmt(actual)));
    expect(res.text).toContain('href="/admin/kyc"');
  });

  test('লাইফটাইম ডিপোজিট শূন্য নয় যখন অনুমোদিত ডিপোজিট আছে', async () => {
    await pool.query(
      "INSERT INTO payment_requests (user_id, type, amount, status) VALUES ($1,'deposit',7500,'approved')",
      [admin.userId]);
    const total = Number((await pool.query(
      "SELECT COALESCE(SUM(amount),0) t FROM payment_requests WHERE type='deposit' AND status='approved'")).rows[0].t);
    expect(total).toBeGreaterThan(0);

    const res = await admin.agent.get('/admin');
    expect(res.text).toContain(bn.adash_kpi_lifetime.replace('{v}', '৳' + fmt(total)));
  });

  test('Action Center-এ ডিপোজিট ও উত্তোলনের অপেক্ষমাণ সংখ্যা DB-র সাথে মেলে', async () => {
    await pool.query(
      "INSERT INTO payment_requests (user_id, type, amount, status) VALUES ($1,'withdraw',300,'pending'), ($1,'deposit',400,'pending')",
      [admin.userId]);
    const res = await admin.agent.get('/admin');
    const [d, w] = await Promise.all([
      pool.query("SELECT COUNT(*)::int c FROM payment_requests WHERE type='deposit' AND status='pending'"),
      pool.query("SELECT COUNT(*)::int c FROM payment_requests WHERE type='withdraw' AND status='pending'")
    ]);
    expect(res.text).toContain(bn.adash_ac_deposits.replace('{n}', fmt(d.rows[0].c)));
    expect(res.text).toContain(bn.adash_ac_withdrawals.replace('{n}', fmt(w.rows[0].c)));
  });
});

describe('অ্যাডমিন ড্যাশবোর্ড — তিন প্রশ্নের উত্তর (রিডিজাইন)', () => {
  let admin, html;
  const bn = require('../../locales/bn.json');
  beforeAll(async () => {
    admin = await makeAdminAgent();
    html = (await admin.agent.get('/admin')).text;
  });

  test('শুভেচ্ছা লাইন ও তারিখ বাছাই (আজ, ৭ দিন, ৩০ দিন, নিজের মতো)', () => {
    expect(html).toMatch(/id="adash-greet"/);
    for (const k of ['aui_range_today', 'aui_range_7d', 'aui_range_30d', 'adash_range_custom']) expect(html).toContain(bn[k]);
  });

  test('৪টা KPI — লাভ (বড়, গ্রেডিয়েন্ট সীমানা), ডিপোজিট, উত্তোলন, সক্রিয় ইউজার', () => {
    for (const k of ['adash_kpi_profit', 'adash_kpi_deposit', 'adash_kpi_withdraw', 'adash_kpi_active']) expect(html).toContain(bn[k]);
    expect(html).toMatch(/ui-card ui-kpi ui-card--hero ui-kpi--hero[\s\S]*?আজকের লাভ\/ক্ষতি/);
    expect((html.match(/data-countup=/g) || []).length).toBe(4);
  });

  test('বড় চার্ট (ডিপোজিট বনাম উত্তোলন + নিট) আর নতুন ইউজারের চার্ট; Chart.js নিজেদের সার্ভার থেকে', () => {
    expect(html).toContain('id="adash-revenue"');
    expect(html).toContain('id="adash-users"');
    expect(html).toMatch(/<script src="\/js\/vendor\/chart\.umd\.min\.js(\?v=[^"]*)?"><\/script>/);
    const data = JSON.parse(html.match(/id="adash-chart-data">([\s\S]*?)<\/script>/)[1]);
    expect(data.days.length).toBe(30);
    expect(data.days.every((d) => /^\d{4}-\d{2}-\d{2}$/.test(d))).toBe(true);
  });

  test('সর্বশেষ লেনদেন আর ঝুঁকির সারাংশ (উচ্চ/মাঝারি/নিম্ন)', () => {
    expect(html).toContain('id="adash-recent"');
    for (const k of ['adash_risk_fraud', 'adash_risk_dup', 'adash_risk_high', 'adash_risk_medium', 'adash_risk_low']) expect(html).toContain(bn[k]);
  });

  test('সিস্টেম স্ট্রিপে সব উপাদান, অবস্থা শুধু রঙে নয় — লেখাতেও', () => {
    for (const k of ['ash_comp_server', 'ash_comp_database', 'ash_comp_redis', 'ash_comp_queue', 'ash_comp_backup']) expect(html).toContain(bn[k]);
    const states = [bn.ash_status_ok, bn.ash_status_warn, bn.ash_status_down, bn.ash_status_unknown];
    expect(states.some((v) => html.includes(v))).toBe(true);
    expect(html).toMatch(/class="ui-dot ui-dot--(ok|warn|down|unknown)"/);
  });

  test('কোনো হেক্স কোড বা inline style নেই', () => {
    const main = html.slice(html.indexOf('id="adm-content"'), html.indexOf('</main>'));
    expect(main).not.toMatch(/\sstyle=/);
    expect(main.replace(/<script[\s\S]*?<\/script>/g, '')).not.toMatch(/#[0-9a-fA-F]{6}\b/);
  });

  test('Action Center-এর প্রতিটা লিংক আসল রুটে যায় — কোনো ডেড লিংক নেই', async () => {
    for (const href of ['/payment/admin/payments?tab=deposit', '/payment/admin/payments?tab=withdraw', '/admin/kyc',
                        '/admin/support', '/admin/games/providers', '/admin/fraud-monitoring']) {
      const r = await admin.agent.get(href);
      expect(r.status).toBe(200);
    }
  });
});
