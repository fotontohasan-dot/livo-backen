// লগইন ছাড়া সেশন: শুধু ফর্ম থাকা পাতায়, ২ ঘণ্টা; লগইনের পর ৩০ দিন; মেয়াদ শেষ সারি মোছে।
process.env.REDIS_ENABLED = 'false';
process.env.SESSION_STORE_TYPE = 'postgres';
const { pool } = require('../../db');
const { freshRequest, getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { JOB_DEFINITIONS } = require('../../services/scheduler');

const HOURS = (r) => (new Date(r.expire) - Date.now()) / 3600000;
const sidOf = (res) => {
  const c = [].concat(res.headers['set-cookie'] || []).find((x) => x.startsWith('connect.sid='));
  return c ? decodeURIComponent(c.split(';')[0].slice('connect.sid='.length)).slice(2).split('.')[0] : null;
};
const row = async (sid) => (await pool.query('SELECT sess, expire FROM user_sessions WHERE sid = $1', [sid])).rows[0];

test('ফর্ম ছাড়া পাতা, JSON ও ভুল POST: অনেক অনুরোধেও সেশন হয় না, পাতায় টোকেনও থাকে না', async () => {
  const paths = ['/', '/terms', '/privacy', '/games', '/matches', '/promotions', '/lang/en', '/health', '/profile', '/no-such-page'];
  for (const p of paths) {
    for (let i = 0; i < 3; i++) {
      const res = await freshRequest().get(p).set('User-Agent', REALISTIC_UA);
      expect([p, sidOf(res)]).toEqual([p, null]);
      const meta = /name="csrf-token" content="([^"]*)"/.exec(res.text || '');
      if (meta) expect([p, meta[1]]).toEqual([p, '']);
    }
  }
  const bad = await freshRequest().post('/login').type('form').send({ identifier: 'x', password: 'y' });
  expect([bad.status, sidOf(bad)]).toEqual([403, null]);
});

test('ফর্ম থাকা পাতায় ২ ঘণ্টার সেশন; লগইনের পর ৩০ দিন', async () => {
  const page = await freshRequest().get('/login').set('User-Agent', REALISTIC_UA);
  const guest = await row(sidOf(page));
  expect(guest.sess.csrfSecret).toBe(/name="csrf-token" content="([^"]+)"/.exec(page.text)[1]);
  expect(HOURS(guest)).toBeGreaterThan(1.9); expect(HOURS(guest)).toBeLessThan(2.01);

  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('gs');
  const res = await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const { rows: [s] } = await pool.query(`SELECT sess, expire FROM user_sessions WHERE sess->'user'->>'username' = $1`, [username]);
  expect(HOURS(s)).toBeGreaterThan(24 * 29.9);
  const cookie = [].concat(res.headers['set-cookie']).find((x) => x.startsWith('connect.sid='));
  expect((new Date(/Expires=([^;]+)/.exec(cookie)[1]) - Date.now()) / 86400000).toBeGreaterThan(29.9);
  expect((await agent.get('/profile')).status).toBe(200);
});

test('/csrf-token দরকার হলে সেশন ও টোকেন দেয়, আর সেই টোকেনে POST চলে', async () => {
  const { agent } = await getCsrfAgent('/terms');
  const { token } = (await agent.get('/csrf-token')).body;
  expect(token).toMatch(/^[0-9a-f]{48}$/);
  const r = await agent.post('/announcements/1/dismiss').set('X-CSRF-Token', token).send({});
  expect(r.status).toBe(200);
});

test('অতিথির ভাষা কুকিতে থাকে, লগইনের পর সেশনে যায়', async () => {
  const { agent } = await getCsrfAgent('/terms');
  await agent.get('/lang/en');
  const page = await agent.get('/login').set('User-Agent', REALISTIC_UA);
  expect(page.text).toMatch(/<html[^>]*lang="en"/);
  const username = uniqueUsername('gl');
  const token = /name="csrf-token" content="([^"]+)"/.exec(page.text)[1];
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  await agent.get('/profile');
  const { rows: [s] } = await pool.query(`SELECT sess FROM user_sessions WHERE sess->'user'->>'username' = $1`, [username]);
  expect(s.sess.lang).toBe('en');
});

test('পরিষ্কারের কাজ: মেয়াদ শেষ সারি মোছে, পুরনো অতিথি সেশনের মেয়াদ কমায়, লগইন করা সেশন থাকে', async () => {
  const add = (sid, sess, days) => pool.query(
    `INSERT INTO user_sessions (sid, sess, expire) VALUES ($1, $2, NOW() + make_interval(days => $3))`, [sid, JSON.stringify({ cookie: {}, ...sess }), days]);
  const id = `gs-${Date.now()}`;
  await add(`${id}-old`, { user: { id: 1 } }, -1);
  await add(`${id}-guest`, { csrfSecret: 'x' }, 30);
  await add(`${id}-user`, { user: { id: 1 } }, 30);
  await JOB_DEFINITIONS.session_cleanup.handler();
  expect(await row(`${id}-old`)).toBeUndefined();
  expect(HOURS(await row(`${id}-guest`))).toBeLessThan(2.01);
  expect(HOURS(await row(`${id}-user`))).toBeGreaterThan(24 * 29);
  await pool.query('DELETE FROM user_sessions WHERE sid LIKE $1', [`${id}%`]);
});
