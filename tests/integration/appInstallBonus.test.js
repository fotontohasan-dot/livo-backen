// হোমের উপরের বার্তা ও নিচের অ্যাপ পপ-আপ; অ্যাপ থেকে প্রথমবার ঢুকলে একবারের বোনাস।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, freshRequest } = require('../helpers/app');

const APP_UA = `${REALISTIC_UA} Bet420App/7`;
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) AppleWebKit/605.1.15 Version/18.0 Mobile/15E148 Safari/604.1';
async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register'); const username = uniqueUsername('apb');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const u = (await pool.query('UPDATE users SET coins = 0 WHERE username = $1 RETURNING id', [username])).rows[0];
  return { agent, token: (await agent.get('/csrf-token')).body.token, id: u.id };
}
const installed = (u, ua = APP_UA, body = {}, cookie = null) => {
  const r = u.agent.post('/app/installed').set('User-Agent', ua).set('X-CSRF-Token', u.token);
  if (cookie) r.set('Cookie', cookie);
  return r.send(body);
};
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);

test('অ্যাপ থেকে প্রথমবার: ৩০ টাকা একবারই, লেজার ও ৫x টার্নওভারসহ; ব্রাউজার থেকে কিছু হয় না', async () => {
  const u = await makeUser();
  expect((await installed(u, REALISTIC_UA)).body).toEqual({ success: false });
  expect((await installed(u, IPHONE)).body).toEqual({ success: false });
  expect(await coins(u.id)).toBe(0);
  const all = await Promise.all([installed(u), installed(u), installed(u)]);
  expect(all.map((r) => r.body.bonus).sort()).toEqual([0, 0, 30]);
  expect(await coins(u.id)).toBe(30);
  const tx = await pool.query("SELECT amount FROM coin_transactions WHERE user_id = $1 AND type = 'app_install'", [u.id]);
  expect(tx.rows.map((r) => Number(r.amount))).toEqual([30]);
  const tn = await pool.query("SELECT required FROM deposit_turnovers WHERE user_id = $1 AND source = 'app_install'", [u.id]);
  expect(tn.rows.map((r) => Number(r.required))).toEqual([150]);
});

test('একই ফোনে অন্য অ্যাকাউন্ট বোনাস পায় না; iPhone-এর Home Screen অ্যাপ পায়; লগইন ছাড়া কিছু নয়', async () => {
  const first = await makeUser();
  const cookie = (await installed(first)).headers['set-cookie'].find((c) => c.startsWith('bet420_app=')).split(';')[0];
  const second = await makeUser();
  const own = second.agent.get('/csrf-token'); const session = own.request().getHeader('Cookie'); await own;
  expect((await installed(second, APP_UA, {}, `${session}; ${cookie}`)).body).toMatchObject({ success: true, bonus: 0 });
  expect(await coins(second.id)).toBe(0);
  const apple = await makeUser();
  expect((await installed(apple, IPHONE, { standalone: true })).body.bonus).toBe(30);
  const guest = await getCsrfAgent('/login');
  expect((await guest.agent.post('/app/installed').set('User-Agent', APP_UA).set('X-CSRF-Token', guest.token).send({})).body.bonus).toBeUndefined();
});

test('একই Android ডিভাইসে (কুকি মুছলেও, নতুন অ্যাকাউন্টেও) আর বোনাস নয়; অন্য ডিভাইসে পায়', async () => {
  const rnd = () => require('crypto').randomBytes(16).toString('hex'); // প্রতি রানে আলাদা ডিভাইস, শেয়ার করা টেস্ট DB-তে দূষণ এড়াতে
  const ua = `${APP_UA} Dev/${rnd()}`;
  const first = await makeUser();
  expect((await installed(first, ua)).body.bonus).toBe(30); // এই ফোনে প্রথমবার
  const second = await makeUser(); // ডিলিট-ইনস্টল: কুকি নেই, কিন্তু ডিভাইস-আইডি এক
  expect((await installed(second, ua)).body).toMatchObject({ success: true, bonus: 0 });
  expect(await coins(second.id)).toBe(0);
  const other = await makeUser(); // অন্য ফোন → আবার পায়
  expect((await installed(other, `${APP_UA} Dev/${rnd()}`)).body.bonus).toBe(30);
  // একই ফোনে প্রথম অ্যাকাউন্ট আবার নামালেও (অ্যাকাউন্ট-স্তরে আগেই আছে) কিছু হয় না
  expect((await installed(first, ua)).body.bonus).toBe(0);
});

test('পপ-আপে লেখা অঙ্ক আর দেওয়া অঙ্ক এক; দুটো বোতাম আছে; অ্যাপ থাকলে আর দেখায় না', async () => {
  const home = async (agent, ua = REALISTIC_UA) => (await agent.get('/').set('User-Agent', ua)).text;
  const u = await makeUser();
  expect(await home(u.agent)).toMatch(/id="appPop"[\s\S]*৩০ টাকা[\s\S]*href="\/app\/bet420\.apk"[\s\S]*href="\/app\/update#iphone"[\s\S]*hp-skip/);
  expect(await home(u.agent, APP_UA)).not.toContain('id="appPop"');
  expect((await installed(u)).body.bonus).toBe(30);
  expect(await home(u.agent)).not.toContain('id="appPop"'); // সাধারণ ব্রাউজারেও আর নয়
  expect((await freshRequest().get('/?tab=slots').set('User-Agent', REALISTIC_UA)).text).not.toContain('id="appPop"');
});

test('উপরের বার্তা: অ্যাডমিনের সময়ের ভেতরের বার্তা দেখায়', async () => {
  const text = `বার্তা ${Date.now()}`;
  const id = (await pool.query("INSERT INTO announcements (type, message_bn, target_type, active, starts_at) VALUES ('inapp', $1, 'all', true, NOW() + INTERVAL '1 hour') RETURNING id", [text])).rows[0].id;
  const home = async () => (await freshRequest().get('/').set('User-Agent', REALISTIC_UA)).text;
  try {
    expect(await home()).not.toContain(text);
    await pool.query("UPDATE announcements SET starts_at = NOW() - INTERVAL '1 minute' WHERE id = $1", [id]);
    expect(await home()).toMatch(new RegExp(`id="msgPop"[^>]*data-ready[\\s\\S]*${text}`));
  } finally { await pool.query('DELETE FROM announcements WHERE id = $1', [id]); }
});
