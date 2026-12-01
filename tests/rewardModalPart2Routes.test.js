// মোডাল ২য় ভাগের শুধু-পড়া রুট: লগইন লাগে, বিদ্যমান সার্ভিসের উত্তরের সঙ্গে হুবহু মিল, কিছু লেখে না
const { pool } = require('../db');
const businessTime = require('../utils/businessTime');
const { getCashbackStatus } = require('../services/cashback');
const { getWeeklyStatus, getMonthlyStatus } = require('../services/periodicReward');
const { getMissions } = require('../services/missions');
const { getAllFreeBets } = require('../services/freebet');
const { getLeaderboard } = require('../services/contest');
const { getCsrfAgent, freshRequest, uniqueUsername, uniquePhone } = require('./helpers/app');

jest.setTimeout(60000);

async function makeUserAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  return { agent, id };
}
const MODAL = ['cashback', 'periodic', 'missions', 'freebet', 'contest'].map((k) => '/profile/api/modal/' + k);

describe('মোডাল ২য় ভাগের রুট: লগইন ছাড়া ডেটা নেই', () => {
  test.each(MODAL)('%s', async (url) => {
    const res = await freshRequest().get(url);
    expect([301, 302, 401, 403]).toContain(res.status);
    expect(res.body && res.body.ok).not.toBe(true);
  });
  test.each(['/tournaments/api/1/summary', '/tournaments/api/list'])('টুর্নামেন্ট %s লগইন ছাড়া ডেটা দেয় না', async (url) => {
    const res = await freshRequest().get(url);
    expect([301, 302, 401, 403]).toContain(res.status);
    expect(res.body && res.body.ok).not.toBe(true);
  });
});

describe('সার্ভিসের সঙ্গে হুবহু মিল', () => {
  test('ক্যাশব্যাক: অঙ্ক/যোগ্যতা getCashbackStatus-এর সমান; বাকি সেকেন্ড (০, ৮৬৪০০]', async () => {
    const { agent, id } = await makeUserAgent();
    const y = businessTime.addDays(businessTime.today(), -1);
    await pool.query(`INSERT INTO daily_losses (user_id, loss_date, category, total_bet, total_win) VALUES ($1,$2,'sports',1000,0)`, [id, y]);
    const res = await agent.get('/profile/api/modal/cashback?fresh=1');
    const st = await getCashbackStatus(id);
    expect(res.status).toBe(200); expect(res.body.ok).toBe(true);
    expect(res.body.categories.map((c) => [c.key, c.amount, c.available, c.claimed])).toEqual(
      Object.keys(st.byCategory).map((k) => [k, st.byCategory[k].amount, st.byCategory[k].available, st.byCategory[k].claimed]));
    expect(res.body.categories.find((c) => c.key === 'sports').amount).toBeGreaterThan(0);
    expect(res.body.secondsLeft).toBeGreaterThan(0); expect(res.body.secondsLeft).toBeLessThanOrEqual(86400);
  });

  test('সাপ্তাহিক/মাসিক: getWeeklyStatus/getMonthlyStatus-এর সমান; ডিপোজিটের পর depositOk true', async () => {
    const { agent, id } = await makeUserAgent();
    const a = await agent.get('/profile/api/modal/periodic?fresh=1');
    const wk = await getWeeklyStatus(id); const mo = await getMonthlyStatus(id);
    expect(a.body.ok).toBe(true); expect(a.body.depositOk).toBe(false);
    expect(a.body.weekly).toMatchObject({ amount: wk.amount, available: wk.available, claimed: wk.claimed });
    expect(a.body.monthly).toMatchObject({ turnover: mo.turnover, bonus: mo.bonus, available: mo.available, claimed: mo.claimed });
    expect(a.body.weekly.secondsLeft).toBeGreaterThan(0); expect(a.body.weekly.secondsLeft).toBeLessThanOrEqual(7 * 86400);
    expect(a.body.monthly.secondsLeft).toBeGreaterThan(0); expect(a.body.monthly.secondsLeft).toBeLessThanOrEqual(31 * 86400);
    await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bkash',1000,$2,'approved')`,
      [id, 'RP' + Date.now() + Math.random().toString(36).slice(2, 8)]);
    const b = await agent.get('/profile/api/modal/periodic?fresh=1');
    expect(b.body.depositOk).toBe(true);
  });

  test('মিশন: getMissions-এর সঙ্গে সারি-ধরে মিল', async () => {
    const { agent, id } = await makeUserAgent();
    const res = await agent.get('/profile/api/modal/missions?fresh=1');
    const m = await getMissions(id);
    expect(res.body.ok).toBe(true);
    ['daily', 'weekly', 'special'].forEach((k) => {
      expect(res.body[k].map((x) => [x.id, x.title, x.reward, x.target, x.progress, x.done, x.claimed])).toEqual(
        m[k].map((x) => [x.id, x.title, Number(x.reward), Number(x.target), Number(x.progress), x.done, x.claimed]));
    });
    expect(res.body.secondsLeft).toBeGreaterThan(0);
  });

  test('ফ্রি বেট: শুধু active সারি; অঙ্ক getAllFreeBets-এর সমান; ১০ সেকেন্ড ক্যাশ, ?fresh=1 ক্যাশ ভাঙে', async () => {
    const { agent, id } = await makeUserAgent();
    const a = await agent.get('/profile/api/modal/freebet');
    expect(a.body.active).toEqual([]);
    await pool.query(`INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1, 77, 'test_a', 'active'), ($1, 5, 'test_b', 'used')`, [id]);
    const cached = await agent.get('/profile/api/modal/freebet');
    expect(cached.body.active).toEqual([]); // ক্যাশ
    const fresh = await agent.get('/profile/api/modal/freebet?fresh=1');
    const rows = await getAllFreeBets(id);
    expect(fresh.body.active.map((f) => f.amount)).toEqual(rows.filter((f) => f.status === 'active').map((f) => Number(f.amount)));
    expect(fresh.body.active[0].amount).toBe(77);
    expect(fresh.body.usedCount).toBe(1);
  });

  test('কনটেস্ট: শীর্ষ ৫ getLeaderboard-এর সমান; আমার রেফারেল ০', async () => {
    const { agent, id } = await makeUserAgent();
    const res = await agent.get('/profile/api/modal/contest?fresh=1');
    const c = await getLeaderboard(id);
    expect(res.body.ok).toBe(true);
    expect(res.body.top.map((l) => [l.rank, l.username, l.referrals])).toEqual(c.leaders.slice(0, 5).map((l) => [l.rank, l.username, l.referrals]));
    expect(res.body.me.referrals).toBe(0);
    expect(res.body.monthName).toBe(c.monthName);
    expect(res.body.secondsLeft).toBeGreaterThan(0);
  });

  test('টুর্নামেন্ট: তালিকা ও সারাংশের অঙ্ক টেবিলের সমান; end_date থেকে বাকি সেকেন্ড; ডেটা না থাকলে ok:false', async () => {
    const { agent } = await makeUserAgent();
    const ins = await pool.query(
      `INSERT INTO tournaments (name, sport, entry_fee, prize_pool, max_participants, end_date, status)
       VALUES ('RM Cup ' || floor(random()*1e6)::text, 'cricket', 100, 9999, 10, (now() AT TIME ZONE 'Asia/Dhaka') + interval '2 hours', 'upcoming') RETURNING id, name`);
    const t = ins.rows[0];
    const s = await agent.get('/tournaments/api/' + t.id + '/summary');
    expect(s.body.ok).toBe(true);
    expect(s.body.item).toMatchObject({ id: t.id, name: t.name, entryFee: 100, prizePool: 9999, max: 10, participants: 0, joined: false });
    expect(Math.abs(s.body.item.secondsLeft - 7200)).toBeLessThanOrEqual(15);
    const l = await agent.get('/tournaments/api/list');
    expect(l.body.ok).toBe(true);
    expect(Array.isArray(l.body.items)).toBe(true);
    const none = await agent.get('/tournaments/api/999999999/summary');
    expect(none.body.ok).toBe(false);
  });
});

describe('কিছু লেখে না', () => {
  test('সব রুট ডাকার পর users.coins ও ক্লেইম/লেনদেনের সারি অপরিবর্তিত', async () => {
    const { agent, id } = await makeUserAgent();
    const snap = async () => ({
      u: (await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0],
      c: (await pool.query('SELECT COUNT(*)::int AS n FROM coin_transactions WHERE user_id=$1', [id])).rows[0].n,
      p: (await pool.query('SELECT COUNT(*)::int AS n FROM periodic_claims WHERE user_id=$1', [id])).rows[0].n,
      m: (await pool.query('SELECT COUNT(*)::int AS n FROM mission_claims WHERE user_id=$1', [id])).rows[0].n,
      f: (await pool.query('SELECT COUNT(*)::int AS n FROM free_bets WHERE user_id=$1', [id])).rows[0].n,
      b: (await pool.query('SELECT COUNT(*)::int AS n FROM user_bonuses WHERE user_id=$1', [id]).catch(() => ({ rows: [{ n: 0 }] }))).rows[0].n
    });
    const before = await snap();
    for (const url of MODAL) await agent.get(url + '?fresh=1');
    await agent.get('/tournaments/api/list');
    expect(await snap()).toEqual(before);
  });
});

describe('পাতা ও পুরোনো রুট', () => {
  test('/profile/rewards: প্রতিটি পুরস্কার নিজের নির্দিষ্ট সারিতে মোডাল হুক নিয়ে বসেছে', async () => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/rewards');
    expect(res.status).toBe(200);
    const rm2 = (res.text.match(/data-rm2="([a-z]+)"/g) || []).map((s) => s.slice(10, -1)).sort();
    expect(rm2).toEqual(['cashback', 'contest', 'freebet', 'missions', 'monthly', 'tournaments', 'weekly']);
    // প্রতিটি হুক তার আগের পাতার লিংক ধরে রেখেছে (JS বন্ধ থাকলে সেই পাতায় যায়)
    ['/profile/freebet', '/profile/cashback', '/profile/periodic', '/profile/missions', '/profile/contest', '/tournaments']
      .forEach((h) => expect(res.text).toContain('href="' + h + '"'));
    expect(res.text).toContain('/js/reward-flows2.js');
    expect(res.text).toContain('id="rm-labels"');
    expect(res.text).toContain('rm_fb_title');
  });
  test('/promotions-এ flows2 হুক নেই', async () => {
    const res = await freshRequest().get('/promotions');
    expect((res.text.match(/data-rm2=/g) || []).length).toBe(0);
  });
  test('/tournaments-এ মোডাল বাটন ও স্ক্রিপ্ট; লগইন করা ইউজারের /tournaments/api/list HTML নয়, JSON', async () => {
    const res = await freshRequest().get('/tournaments');
    expect(res.status).toBe(200);
    expect(res.text).toContain('data-rm2="tournaments"');
    expect(res.text).toContain('/js/reward-flows2.js');
    expect(res.text).toContain('data-login="1"'); // লগইন ছাড়া বাটন লগইনে পাঠায়
    const { agent } = await makeUserAgent();
    const j = await agent.get('/tournaments/api/list');
    expect(j.headers['content-type']).toMatch(/json/);
  });
  test('টুর্নামেন্ট বিস্তারিত পাতায় (লগইন করা) মোডাল বাটন ও স্ক্রিপ্ট; জয়েন বাটন আগের মতো', async () => {
    const { agent } = await makeUserAgent();
    const ins = await pool.query(`INSERT INTO tournaments (name, max_participants, status) VALUES ('RM Page Cup', 10, 'upcoming') RETURNING id`);
    const res = await agent.get('/tournaments/' + ins.rows[0].id);
    expect(res.status).toBe(200);
    expect(res.text).toContain('data-rm2="tournament"');
    expect(res.text).toContain('data-id="' + ins.rows[0].id + '"');
    expect(res.text).toContain('/js/reward-flows2.js');
    expect(res.text).toContain('data-join-tournament');
  });
  test.each(['/profile/freebet', '/profile/cashback', '/profile/periodic', '/profile/missions', '/profile/contest', '/tournaments'])(
    'পুরোনো পাতা %s এখনও আছে (৪০৪ নয়)', async (url) => {
      const res = await freshRequest().get(url);
      expect(res.status).not.toBe(404);
    });
});
