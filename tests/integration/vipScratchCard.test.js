// VIP আপগ্রেড বোনাস — স্ক্র্যাচ কার্ড (মালিকের সিদ্ধান্ত, ডিসেম্বর ২০২৬):
//   লেভেল পূরণ হলে টাকা সাথে সাথে নয়; একটা লুকানো কার্ড তৈরি হয় (পরিমাণ পেজে দেখায় না)।
//   ইউজার কার্ড ঘষলে (claim) তখন টাকা ব্যালেন্সে যায় — ঠিক একবার, শুধু কার্ডের মালিক।
const { pool } = require('../../db');
const vip = require('../../services/vip');

const LVL = 9201;
// শুধু অক্ষর: নামে অঙ্ক থাকলে নিচের "পরিমাণ (75) নেই" যাচাই নামের সাথেই মিলে যেত
const PFX = 'vsc' + Date.now().toString(36).slice(-5).replace(/\d/g, (d) => 'ghijklmnop'[d]);
let userId; let otherId;

beforeAll(async () => {
  const mk = async (s) => (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',0) RETURNING id`, [`${PFX}_${s}`])).rows[0].id;
  userId = await mk('u'); otherId = await mk('o');
  await vip.upsertVipLevel({ level: LVL, name: PFX + 'L', min_turnover: 1000, upgrade_bonus: 75, is_active: true });
  await pool.query(`UPDATE users SET vip_level = $1, total_turnover = 0 WHERE id = ANY($2)`, [LVL - 1, [userId, otherId]]);
});
afterAll(async () => {
  await pool.query(`DELETE FROM vip_levels WHERE level = $1`, [LVL]);
});

const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);

test('লেভেল পূরণে টাকা নয়, লুকানো কার্ড; নোটিফিকেশনে পরিমাণ নেই', async () => {
  await Promise.all([1, 2, 3].map(() => vip.addVipTurnover(userId, 600)));
  expect(await coins(userId)).toBe(0);
  const cards = await vip.listScratchCards(userId);
  expect(cards).toHaveLength(1);
  expect(cards[0]).toMatchObject({ to_level: LVL, claimed: false });
  expect(cards[0].amount).toBeUndefined(); // ঘষার আগে পরিমাণ বাইরে যায় না
  const n = await pool.query(`SELECT message FROM notifications WHERE user_id = $1 ORDER BY id DESC LIMIT 1`, [userId]);
  expect(n.rows[0].message).not.toContain('75');
  const ct = await pool.query(`SELECT 1 FROM coin_transactions WHERE user_id = $1 AND type = 'vip_upgrade'`, [userId]);
  expect(ct.rowCount).toBe(0);
});

test('ঘষলে টাকা ঠিক একবার জমা হয় (একসাথে অনেকবার চাপলেও); অন্য কেউ ঘষতে পারে না', async () => {
  const [card] = await vip.listScratchCards(userId);
  expect((await vip.claimScratchCard(otherId, card.id)).success).toBe(false);
  const results = await Promise.all([1, 2, 3, 4].map(() => vip.claimScratchCard(userId, card.id)));
  expect(results.every((r) => r.success && r.amount === 75)).toBe(true);
  expect(results.filter((r) => !r.alreadyClaimed)).toHaveLength(1);
  expect(await coins(userId)).toBe(75);
  const ct = await pool.query(`SELECT amount FROM coin_transactions WHERE user_id = $1 AND type = 'vip_upgrade'`, [userId]);
  expect(ct.rows.map((r) => Number(r.amount))).toEqual([75]);
  const rw = await pool.query(`SELECT amount FROM vip_reward_history WHERE user_id = $1 AND reward_type = 'upgrade_bonus'`, [userId]);
  expect(rw.rows.map((r) => Number(r.amount))).toEqual([75]);
  const to = await pool.query(`SELECT bonus_amount FROM deposit_turnovers WHERE user_id = $1`, [userId]);
  expect(to.rows.map((r) => Number(r.bonus_amount))).toEqual([75]); // বোনাসের টার্নওভার আগের নিয়মেই
  const [after] = await vip.listScratchCards(userId);
  expect(after).toMatchObject({ claimed: true, amount: 75 });
});

describe('পেজ ও রুট', () => {
  const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
  test('পপআপে কার্ড দেখায় কিন্তু পরিমাণ নয়; ঘষার রুট টাকা জমা দেয়', async () => {
    const a = await getCsrfAgent('/register');
    const username = uniqueUsername('vscr');
    await a.agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: a.token });
    const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
    await pool.query(`UPDATE users SET vip_level = $1, total_turnover = 0 WHERE id = $2`, [LVL - 1, id]);
    await vip.addVipTurnover(id, 2000);
    const [card] = await vip.listScratchCards(id);

    const modal = await a.agent.get('/profile/modal/vip').set('User-Agent', REALISTIC_UA);
    expect(modal.status).toBe(200);
    expect(modal.text).toContain(`data-vsc-id="${card.id}"`);
    expect(modal.text).not.toContain('৳৭৫');

    const page = await a.agent.get('/profile/vip').set('User-Agent', REALISTIC_UA);
    const token = (/<meta name="csrf-token" content="([^"]*)"/.exec(page.text || '') || [])[1] || '';
    const res = await a.agent.post(`/profile/vip/scratch/${card.id}`).set('User-Agent', REALISTIC_UA)
      .set('Accept', 'application/json').set('X-CSRF-Token', token).send({});
    expect(res.status).toBe(200);
    expect(res.body).toMatchObject({ success: true, amount: 75, alreadyClaimed: false });
    expect(await coins(id)).toBe(75);
  });
});
