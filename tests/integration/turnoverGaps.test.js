// টার্নওভারের ফাঁক: (ক) ডিপোজিটের আগে বসানো বেট নতুন ডিপোজিটের টার্নওভারে ঢোকে না;
// (খ) স্ট্যাটাস পড়লে ব্যালেন্স কাটে না — কাটা হয় ক্রনে (expireAllDue) ও উইথড্র গেটে, ঠিক একবার।
const { pool } = require('../../db');
const turnover = require('../../services/turnover');

const user = async (coins = 0) => (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',$2) RETURNING id`, [`tg_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`, coins])).rows[0].id;
const entry = (u, o) => pool.query(
  `INSERT INTO deposit_turnovers (user_id, source, deposit_amount, bonus_amount, multiplier, required, status, created_at, expires_at)
   VALUES ($1,'deposit',$2,$3,2,$4,'active',$5,$6) RETURNING id`,
  [u, o.deposit || 100, o.bonus || 0, o.required || 1000, o.createdAt || new Date(), o.expiresAt || null]).then((r) => r.rows[0].id);
const done = async (id) => { const r = (await pool.query('SELECT sports_done, casino_done, status FROM deposit_turnovers WHERE id=$1', [id])).rows[0]; return { done: Number(r.sports_done) + Number(r.casino_done), status: r.status }; };
const coins = async (u) => Number((await pool.query('SELECT coins FROM users WHERE id=$1', [u])).rows[0].coins);

test('(ক) placedAt-এর পরে তৈরি এন্ট্রিতে বেট গোনা হয় না; আগের এন্ট্রিতে হয়', async () => {
  const u = await user();
  const placedAt = new Date(Date.now() - 3600e3);
  const older = await entry(u, { createdAt: new Date(Date.now() - 7200e3) });
  const newer = await entry(u, { createdAt: new Date() });
  await turnover.addTurnover(u, 'casino', 300, { ref: `t:${u}:1`, placedAt });
  expect((await done(older)).done).toBe(300);
  expect((await done(newer)).done).toBe(0);
});

test('(ক) শুধু নতুন এন্ট্রি থাকলে পুরনো বেট কিছুই গোনে না', async () => {
  const u = await user();
  const newer = await entry(u, { createdAt: new Date() });
  const r = await turnover.addTurnover(u, 'casino', 300, { ref: `t:${u}:2`, placedAt: new Date(Date.now() - 3600e3) });
  expect(r.counted).toBe(0);
  expect((await done(newer)).done).toBe(0);
});

test('(খ) getTurnoverStatus পড়লে ব্যালেন্স কাটে না; মেয়াদোত্তীর্ণ এন্ট্রি তালিকায় নেই', async () => {
  const u = await user(500);
  const id = await entry(u, { bonus: 200, expiresAt: new Date(Date.now() - 60e3) });
  const st = await turnover.getTurnoverStatus(u);
  expect(st.items).toHaveLength(0);
  expect(await coins(u)).toBe(500);
  expect((await done(id)).status).toBe('active');
});

test('(খ) expireAllDue কাটে একবার; দ্বিতীয়বার কিছু করে না', async () => {
  const u = await user(500);
  const id = await entry(u, { bonus: 200, expiresAt: new Date(Date.now() - 60e3) });
  await turnover.expireAllDue();
  expect(await coins(u)).toBe(300);
  expect((await done(id)).status).toBe('expired');
  await turnover.expireAllDue();
  expect(await coins(u)).toBe(300);
});

test('(খ) উইথড্র গেট (client সহ canWithdraw) মেয়াদোত্তীর্ণ বোনাস ঠিক একবার কাটে', async () => {
  const u = await user(500);
  await entry(u, { bonus: 200, expiresAt: new Date(Date.now() - 60e3) });
  for (let i = 0; i < 2; i++) {
    const c = await pool.connect();
    try {
      await c.query('BEGIN');
      await c.query('SELECT id FROM users WHERE id=$1 FOR UPDATE', [u]);
      expect((await turnover.canWithdraw(u, c)).allowed).toBe(true);
      await c.query('COMMIT');
    } finally { c.release(); }
  }
  expect(await coins(u)).toBe(300);
});
