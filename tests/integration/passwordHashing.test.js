// পাসওয়ার্ড, PIN ও ব্যাকআপ কোডের hash: পুরনো ও নতুন দুটোই চলে, সফল লগইনে চুপচাপ নতুন হয়, একসাথে চলার সীমা আছে।
const fs = require('node:fs');
const path = require('node:path');
const bcrypt = require('bcryptjs');
const request = require('supertest');
const argon2 = require('@node-rs/argon2');
const { pool } = require('../../db');
const ph = require('../../services/passwordHash');
const { app, wrapAgentWithIp, fakeIp, extractCsrfToken, uniqueUsername, uniquePhone } = require('../helpers/app');
const agents = require('../../services/agents');
const twofactor = require('../../services/twofactor');
const { verifyPin } = require('../../services/withdrawPin');

const PW = 'Kdwmqzpx127490';
const PIN = '907341';
const write = (on) => { process.env.ARGON2_WRITE = on ? 'true' : ''; };
afterEach(() => { delete process.env.ARGON2_WRITE; });
const make = async (role = 'user') => (await pool.query(
  'INSERT INTO users (username, phone, password, role, withdraw_pin_hash) VALUES ($1,$2,$3,$4,$5) RETURNING id, username',
  [uniqueUsername('ph'), uniquePhone(), await bcrypt.hash(PW, 4), role, await bcrypt.hash(PIN, 4)])).rows[0];
const row = async (id) => (await pool.query('SELECT password, withdraw_pin_hash, must_reset_password FROM users WHERE id=$1', [id])).rows[0];
async function login(page, username, password) {
  const agent = wrapAgentWithIp(request.agent(app), fakeIp());
  const html = await agent.get(page);
  const t = Date.now();
  const res = await agent.post(page).type('form').send({ identifier: username, username, password, _csrf: extractCsrfToken(html.text) });
  return { to: res.headers.location, ms: Date.now() - t };
}

test('নতুন hash-এর মান: Argon2id, 19 MiB, 2, 1; ভুল, ভাঙা বা খালি hash কখনো মেলে না', async () => {
  write(true);
  const h = await ph.hash(PW);
  expect(h).toMatch(/^\$argon2id\$v=19\$m=19456,t=2,p=1\$/);
  expect(await ph.verify(PW, h)).toBe(true);
  for (const [p, s] of [['x', h], [PW, h.slice(0, -4)], [PW, '$argon2id$'], [PW, ''], [PW, null], [undefined, h], [{}, h], [PW, '!deleted!']]) expect(await ph.verify(p, s)).toBe(false);
});

test('প্রথম ধাপ (লেখা বন্ধ): লেখা হয় bcrypt, কিন্তু দুই ধরনের hash দিয়েই লগইন চলে, কিছু বদলায় না', async () => {
  write(false);
  expect(await ph.hash(PW, 4)).toMatch(/^\$2[ab]\$/);
  for (const h of [await bcrypt.hash(PW, 4), await argon2.hash(PW, ph.ARGON)]) {
    const u = await make(); await pool.query('UPDATE users SET password=$2 WHERE id=$1', [u.id, h]);
    expect((await login('/login', u.username, PW)).to).not.toBe('/login');
    expect((await row(u.id)).password).toBe(h);
  }
});

test('ইউজার: সফল লগইনে চুপচাপ নতুন hash, ভুলে নয়; রিসেট চায় না, পরের লগইনও চলে', async () => {
  write(true);
  const u = await make(); const old = (await row(u.id)).password;
  expect((await login('/login', u.username, 'wrong-' + PW)).to).toBe('/login');
  expect((await row(u.id)).password).toBe(old);
  expect((await login('/login', u.username, PW)).to).not.toBe('/login');
  const after = await row(u.id);
  expect(ph.isArgon(after.password)).toBe(true);
  expect(after.must_reset_password).not.toBe(true);
  expect((await login('/login', u.username, PW)).to).not.toBe('/login');
  expect((await row(u.id)).password).toBe(after.password);
  write(false); // Argon2id লেখা বন্ধ করলেও কেউ আটকায় না
  expect((await login('/login', u.username, PW)).to).not.toBe('/login');
});

test('অ্যাডমিন: নতুন hash হয় এবং লগইনের মাঝের 2FA ধাপ বাতিল হয় না', async () => {
  write(true);
  const a = await make('admin');
  const agent = wrapAgentWithIp(request.agent(app), fakeIp());
  const html = await agent.get('/admin/login');
  const res = await agent.post('/admin/login').type('form').send({ username: a.username, password: ` ${PW} `, _csrf: extractCsrfToken(html.text) });
  expect(res.headers.location).toBe('/admin/2fa/mandatory-setup');
  const h = (await row(a.id)).password;
  expect(ph.isArgon(h) && await ph.verify(PW, h)).toBe(true);
  expect((await agent.get('/admin/2fa/mandatory-setup')).status).toBe(200);
});

test('এজেন্ট, এজেন্টের ইউজার, PIN ও ব্যাকআপ কোড', async () => {
  write(false);
  const name = uniqueUsername('ag');
  const made = await agents.createAgent({ username: name, password: PW, adminId: null });
  const g = (await pool.query('SELECT id, link_code, user_link_code, password_hash FROM agents WHERE id=$1', [made.id])).rows[0];
  const uname = uniqueUsername('au');
  await agents.createAgentUser(g.id, { username: uname, password: PW });
  const oldCodes = await twofactor.hashBackupCodes(['AAAAA-11111', 'BBBBB-22222']);
  write(true);
  expect(g.password_hash).toMatch(/^\$2/);
  await expect(agents.authenticate(g.link_code, name, 'wrong')).rejects.toThrow('agent_err_bad_login');
  await agents.authenticate(g.link_code, name, PW);
  expect(ph.isArgon((await pool.query('SELECT password_hash h FROM agents WHERE id=$1', [g.id])).rows[0].h)).toBe(true);
  await agents.authenticate(g.link_code, name, PW);
  const au = await agents.authenticateAgentUser(g.user_link_code, uname, PW);
  expect(ph.isArgon((await row(au.id)).password)).toBe(true);

  const u = await make();
  expect((await verifyPin(u.id, '907342', '127.0.0.1')).success).toBe(false);
  expect(ph.isArgon((await row(u.id)).withdraw_pin_hash)).toBe(false);
  expect((await verifyPin(u.id, PIN, '127.0.0.1')).success).toBe(true);
  expect(ph.isArgon((await row(u.id)).withdraw_pin_hash)).toBe(true);
  expect((await verifyPin(u.id, PIN, '127.0.0.1')).success).toBe(true);

  for (const stored of [oldCodes, await twofactor.hashBackupCodes(['AAAAA-11111', 'BBBBB-22222'])]) {
    const used = await twofactor.verifyAndConsumeBackupCode(stored, 'bbbbb-22222');
    expect([used.valid, JSON.parse(used.remainingJson).length]).toEqual([true, 1]);
    expect((await twofactor.verifyAndConsumeBackupCode(used.remainingJson, 'BBBBB-22222')).valid).toBe(false);
  }
});

test('এর মধ্যে পাসওয়ার্ড বদলে গেলে পুরনোটার নতুন hash সেটাকে চাপা দেয় না', async () => {
  write(true);
  const u = await make(); const old = (await row(u.id)).password;
  const changed = await bcrypt.hash('Another-Pass-998', 4);
  await pool.query('UPDATE users SET password=$2 WHERE id=$1', [u.id, changed]);
  expect(await ph.upgrade('user', u.id, PW, old)).toBe(old);
  expect((await row(u.id)).password).toBe(changed);
});

test('সময় দেখে অ্যাকাউন্ট আছে কি না বোঝা যায় না: নেই, পুরনো hash ও নতুন hash তিনটাই অন্তত ৪০০ ms', async () => {
  write(true);
  for (const stored of [null, await bcrypt.hash(PW, 4), await ph.hash(PW)]) {
    const t = Date.now();
    expect(await ph.verifyLogin('wrong', stored)).toBe(false);
    expect(Date.now() - t).toBeGreaterThanOrEqual(395);
  }
});

test('একসাথে ৫০ লগইন: সবাই ঠিক ফল পায়, memory বাঁধা থাকে, শেষে সীমা আটকে থাকে না', async () => {
  write(true);
  const h = await ph.hash(PW);
  const base = process.memoryUsage().rss; let peak = base;
  const iv = setInterval(() => { peak = Math.max(peak, process.memoryUsage().rss); }, 2);
  const t = Date.now();
  const out = await Promise.all(Array.from({ length: 50 }, (_, i) => ph.verify(i % 5 ? PW : 'wrong', h)));
  clearInterval(iv);
  const mb = Math.round((peak - base) / 1048576);
  process.stdout.write(`\n[argon2] 50 logins: ${Date.now() - t} ms, +${mb} MiB\n`);
  expect(out.filter(Boolean)).toHaveLength(40);
  expect(mb).toBeLessThan(150); // সীমা ছাড়া ৫০×১৯ = ৯৫০ MiB পর্যন্ত লাগতে পারে
  await Promise.all(Array.from({ length: 6 }, () => ph.verify(PW, 'x').then(() => ph.verify(PW, '$argon2id$broken'))));
  expect(await ph.verify(PW, h)).toBe(true);
});

test('hash বানানো ও মেলানো শুধু services/passwordHash.js-এ', () => {
  const root = path.join(__dirname, '..', '..');
  const found = [];
  for (const dir of ['routes', 'services', 'middleware', 'utils']) {
    for (const f of fs.readdirSync(path.join(root, dir), { recursive: true })) {
      if (String(f).endsWith('.js') && /require\(['"](bcrypt|bcryptjs|argon2|@node-rs\/argon2)['"]\)/.test(fs.readFileSync(path.join(root, dir, f), 'utf8'))) found.push(`${dir}/${f}`);
    }
  }
  expect(found).toEqual(['services/passwordHash.js']);
});
