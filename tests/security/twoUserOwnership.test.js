// দুই ইউজার: B, A-র id/ref পাঠালে প্রতিটা রুট ব্যর্থ হয় এবং A-র সারি ও B-র ব্যালেন্স বদলায় না।
// (কার্ড, ডিভাইস, ফ্রি বেট: authorizationBoundary.test.js; এজেন্টের ইউজার: agentUsers.test.js)
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');

async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('own');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const id = (await pool.query('UPDATE users SET coins = 5000 WHERE username = $1 RETURNING id', [username])).rows[0].id;
  return { agent, id, post: (path) => agent.post(path).set('X-CSRF-Token', token).type('form').send({}) };
}
const one = async (sql, p) => (await pool.query(sql, p)).rows[0];
// কাজ/রিওয়ার্ড টাকা ছাড়া শুধু এই পরীক্ষার ধরনগুলোর লেজার সারি
const ledger = async (id) => Number((await one(
  "SELECT COUNT(*) n FROM coin_transactions WHERE user_id = $1 AND (type ILIKE '%ticket%' OR type ILIKE '%vip%' OR type ILIKE '%scratch%' OR type ILIKE '%streak%')", [id])).n);

let A, B, tag;
beforeAll(async () => { [A, B] = [await makeUser(), await makeUser()]; tag = `own${A.id}`; });

test('ডিপোজিট বাতিল', async () => {
  const { id } = await one("INSERT INTO payment_requests (user_id, type, method, amount, status) VALUES ($1,'deposit','bkash',500,'pending') RETURNING id", [A.id]);
  await B.post(`/payment/deposit/${id}/cancel`);
  expect((await one('SELECT status FROM payment_requests WHERE id = $1', [id])).status).toBe('pending');
  await A.post(`/payment/deposit/${id}/cancel`);
  expect((await one('SELECT status FROM payment_requests WHERE id = $1', [id])).status).toBe('cancelled');
});

test('টিকেট অর্ডার দেখা ও পরিশোধ', async () => {
  const ev = await one("INSERT INTO ticket_events (title, event_date) VALUES ($1, NOW() + INTERVAL '9 days') RETURNING id", [`EV-${tag}`]);
  const cat = await one("INSERT INTO ticket_categories (event_id, name, price, total_qty) VALUES ($1,'C',100,10) RETURNING id", [ev.id]);
  await pool.query(`INSERT INTO ticket_orders (order_ref, user_id, event_id, category_id, qty, unit_price, total, reserved_until)
    VALUES ($1,$2,$3,$4,1,100,100,NOW() + INTERVAL '1 hour')`, [tag, A.id, ev.id, cat.id]);
  const view = await B.agent.get(`/tickets/checkout/${tag}`);
  expect(view.status).toBe(302);
  const pay = await B.post(`/tickets/checkout/${tag}/pay`);
  expect(pay.status).not.toBe(200);
  expect((await one('SELECT status FROM ticket_orders WHERE order_ref = $1', [tag])).status).toBe('reserved');
  expect((await A.agent.get(`/tickets/checkout/${tag}`)).status).toBe(200);
  expect((await B.agent.get('/tickets/my-tickets')).text).not.toContain(tag);
});

test('VIP স্ক্র্যাচ কার্ড ও স্ট্রিক বোনাস', async () => {
  const card = await one("INSERT INTO vip_scratch_cards (user_id, to_level, level_name, amount) VALUES ($1, 97, 'x', 700) RETURNING id", [A.id]);
  const streak = await one('INSERT INTO streak_bonuses (user_id, streak, amount) VALUES ($1, 97, 700) RETURNING id', [A.id]);
  expect((await B.post(`/profile/vip/scratch/${card.id}`)).status).toBe(404);
  await B.post(`/profile/streak/claim/${streak.id}`);
  expect((await one('SELECT claimed_at FROM vip_scratch_cards WHERE id = $1', [card.id])).claimed_at).toBeNull();
  expect((await one('SELECT claimed_at FROM streak_bonuses WHERE id = $1', [streak.id])).claimed_at).toBeNull();
  expect(await ledger(B.id)).toBe(0);
});

test('লাইভ ক্যাসিনো ট্রান্সফার', async () => {
  await pool.query(`INSERT INTO live_wallet_transfers (transfer_no, user_id, login_name, direction, amount, status) VALUES ($1,$2,'x','in',10,'success')`, [tag, A.id]);
  const other = await B.agent.get(`/api/live-casino/transfers/${tag}`).set('Accept', 'application/json');
  expect(other.status).toBe(404);
  expect((await A.agent.get(`/api/live-casino/transfers/${tag}`)).body.transfer).toBeTruthy();
  const list = await B.agent.get('/api/live-casino/transfers').set('Accept', 'application/json');
  expect(list.text).not.toContain(tag);
  await pool.query('DELETE FROM live_wallet_transfers WHERE transfer_no = $1', [tag]);
});

test('বাজির অনুরোধ: ইউজারপ্রতি আলাদা সীমা', async () => {
  const codes = [];
  for (let i = 0; i < 65; i++) codes.push((await B.post('/matches/999999999/bet')).status);
  expect(codes[0]).not.toBe(429);
  expect(codes.at(-1)).toBe(429);
  expect((await A.post('/matches/999999999/bet')).status).not.toBe(429);
});
