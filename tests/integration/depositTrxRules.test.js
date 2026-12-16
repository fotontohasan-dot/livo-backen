// ডিপোজিটের TrxID নিয়ম (মালিকের সিদ্ধান্ত, ডিসেম্বর ২০২৬):
//   • জমা দেওয়ার পর ইউজার ডিপোজিট এডিট করতে পারবে না (এডিট রুট নেই)।
//   • অ্যাডমিন বাতিল (rejected) বা ইউজার নিজে বাতিল (cancelled) করলে একই TrxID আবার দেওয়া যায়।
//   • একটা TrxID মোট ৩ বারের বেশি জমা দেওয়া যায় না; approved বা pending থাকলে আর কখনো নয়।
//   • অন্য ইউজারের TrxID কখনো নয়।
//   • মোবাইল ওয়ালেটে (bKash/Nagad/Rocket/Upay) অ্যাকাউন্ট নাম্বার বৈধ বাংলাদেশি নাম্বার হতে হবে।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');

async function register() {
  const a = await getCsrfAgent('/register');
  const username = uniqueUsername('dtr');
  await a.agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: a.token });
  return { agent: a.agent, id: (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id };
}
async function token(agent) {
  const res = await agent.get('/payment/deposit').set('User-Agent', REALISTIC_UA);
  const m = /<meta name="csrf-token" content="([^"]*)"/.exec(res.text || '');
  return m ? m[1] : '';
}
async function submit(agent, o = {}) {
  return agent.post('/payment/deposit').set('User-Agent', REALISTIC_UA).type('form').send({
    method: o.method || 'bkash', amount: o.amount || '500', transaction_id: o.trx,
    account_number: o.account || '01712345678', want_bonus: 'no', _csrf: await token(agent)
  });
}
const rows = (trx) => pool.query(
  `SELECT id, user_id, status FROM payment_requests WHERE type = 'deposit' AND UPPER(BTRIM(transaction_id)) = UPPER($1) ORDER BY id`, [trx]
).then((r) => r.rows);
const setStatus = (id, s) => pool.query('UPDATE payment_requests SET status = $1 WHERE id = $2', [s, id]);
let n = 0;
const newTrx = () => `R${Date.now().toString(36).toUpperCase()}${(n++).toString(36).toUpperCase()}Z`;

let me; let other;
// প্রতি টেস্টে নতুন ইউজার — ডিপোজিট রুটের রেট-লিমিট (ইউজার-প্রতি) টেস্টগুলোর মধ্যে না জমে
beforeAll(async () => { other = await register(); });
beforeEach(async () => { me = await register(); });
afterEach(() => pool.query(`UPDATE payment_requests SET status = 'rejected' WHERE user_id = ANY($1) AND status = 'pending'`, [[me.id, other.id]]));

test('এডিট রুট নেই: GET/POST /payment/deposit/:id/edit কিছু বদলায় না', async () => {
  const trx = newTrx();
  await submit(me.agent, { trx });
  const [row] = await rows(trx);
  expect((await me.agent.get(`/payment/deposit/${row.id}/edit`).set('User-Agent', REALISTIC_UA)).status).toBe(404);
  await me.agent.post(`/payment/deposit/${row.id}/edit`).set('User-Agent', REALISTIC_UA).type('form')
    .send({ transaction_id: newTrx(), account_number: '01800000000', amount: '900', _csrf: await token(me.agent) });
  const after = await pool.query('SELECT transaction_id, amount FROM payment_requests WHERE id = $1', [row.id]);
  expect(after.rows[0]).toMatchObject({ transaction_id: trx });
  expect(Number(after.rows[0].amount)).toBe(500);
});

test('বাতিলের পর একই TrxID আবার দেওয়া যায়, কিন্তু মোট ৩ বারের বেশি নয়', async () => {
  const trx = newTrx();
  await submit(me.agent, { trx });
  await setStatus((await rows(trx))[0].id, 'rejected');      // অ্যাডমিন বাতিল
  await submit(me.agent, { trx });
  await setStatus((await rows(trx))[1].id, 'cancelled');     // ইউজার নিজে বাতিল
  await submit(me.agent, { trx });
  expect((await rows(trx)).length).toBe(3);
  await setStatus((await rows(trx))[2].id, 'rejected');
  const fourth = await submit(me.agent, { trx });
  expect(fourth.headers.location).toBe('/payment/deposit');
  expect((await rows(trx)).length).toBe(3);
});

test('pending বা approved থাকলে একই TrxID আর নয়; অন্য ইউজারের TrxID কখনো নয়', async () => {
  const trx = newTrx();
  await submit(me.agent, { trx });
  await submit(me.agent, { trx });                           // pending থাকতে
  expect((await rows(trx)).length).toBe(1);
  await setStatus((await rows(trx))[0].id, 'approved');
  await submit(me.agent, { trx });
  expect((await rows(trx)).length).toBe(1);
  const t2 = newTrx();
  await submit(me.agent, { trx: t2 });
  await setStatus((await rows(t2))[0].id, 'rejected');
  await submit(other.agent, { trx: t2 });                    // অন্য ইউজার
  expect((await rows(t2)).map((r) => r.user_id)).toEqual([me.id]);
});

test('মোবাইল ওয়ালেটে ভুল অ্যাকাউন্ট নাম্বার নেওয়া হয় না; +880 রূপ শুদ্ধ করে রাখা হয়', async () => {
  const bad = newTrx();
  const res = await submit(me.agent, { trx: bad, account: '12345' });
  expect(res.headers.location).toBe('/payment/deposit');
  expect((await rows(bad)).length).toBe(0);
  const good = newTrx();
  await submit(me.agent, { trx: good, account: '+880 1812-345678' });
  const r = await pool.query('SELECT account_number FROM payment_requests WHERE transaction_id = $1', [good]);
  expect(r.rows[0].account_number).toBe('01812345678');
});

test('একসাথে সর্বোচ্চ ৩টা pending ডিপোজিট', async () => {
  const u = await register();
  for (let i = 0; i < 3; i += 1) await submit(u.agent, { trx: newTrx() });
  const t = newTrx();
  const res = await submit(u.agent, { trx: t });
  expect(res.headers.location).toBe('/payment/deposit');
  expect((await rows(t)).length).toBe(0);
  await pool.query(`UPDATE payment_requests SET status = 'rejected' WHERE user_id = $1`, [u.id]);
});
