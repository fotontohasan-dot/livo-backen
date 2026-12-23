// ইউজারনেম, ফোন ও ইমেইলের নিয়ম: এক ইনপুট সবসময় একই অ্যাকাউন্ট (services/accountLookup.js, utils/identity.js)।
const bcrypt = require('bcryptjs');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone } = require('../helpers/app');
const { isAllowedUsername, normalizePhone } = require('../../utils/identity');
const { findAccount, identifierKey } = require('../../services/accountLookup');
const { applyIdentityRules, listConflicts, PHONE_SQL } = require('../../services/identityAudit');
const codes = require('../../services/passwordResetCodes');
const agents = require('../../services/agents');

const PASSWORD = 'SecurePass123';
async function register(body) {
  const { agent, token } = await getCsrfAgent('/register');
  const res = await agent.post('/register').type('form').send({ password: PASSWORD, confirmPassword: PASSWORD, _csrf: token, ...body });
  return { agent, location: res.headers.location };
}
const insert = async (username, over = {}) => (await pool.query('INSERT INTO users (username, phone, email, password) VALUES ($1, $2, $3, $4) RETURNING id',
  [username, over.phone || null, over.email || null, await bcrypt.hash(PASSWORD, 4)])).rows[0].id;
const count = async (sql, v) => (await pool.query(sql, [v])).rowCount;

test.each(['01712345678', '8801712345678', '12345678', '1.2_3', 'o1712345678', '0l712345678', '017.1234.5678', 'ab', 'a b c', ''])('ইউজারনেম "%s" বাতিল', (u) => {
  expect(isAllowedUsername(u)).toBe(false);
});
test.each(['rahim', 'a12', 'user_2024', 'Rahim.01712', 'player12345678'])('ইউজারনেম "%s" চলে', (u) => expect(isAllowedUsername(u)).toBe(true));

test('ফোনের সব লেখার ধরন এক ফরম্যাটে আসে, SQL ও JS একই ফল দেয়', async () => {
  const forms = ['01712345678', '+8801712345678', '8801712345678', '008801712345678', '+880 1712-345678', '1712345678'];
  expect([...new Set(forms.map(normalizePhone))]).toEqual(['01712345678']);
  for (const f of [...forms, '+971501234567', '00971 50 1234567']) {
    expect((await pool.query(`SELECT ${PHONE_SQL} AS p FROM (SELECT $1::text AS phone) x`, [f])).rows[0].p).toBe(normalizePhone(f));
  }
});

test('রেজিস্ট্রেশন, প্রোফাইল ও এজেন্ট কোথাও ফোনের মতো ইউজারনেম হয় না', async () => {
  const phone = uniquePhone();
  expect((await register({ username: phone, phone: uniquePhone() })).location).toBe('/register');
  const name = uniqueUsername('ai');
  const { agent } = await register({ username: name, phone: uniquePhone() });
  const page = await agent.get('/profile/security/personal');
  const csrf = (/name="csrf-token" content="([^"]*)"/.exec(page.text) || [])[1];
  await agent.post('/profile/update').set('X-CSRF-Token', csrf).type('form').send({ username: phone });
  await expect(agents.createAgentUser(1, { username: phone, password: PASSWORD })).rejects.toThrow('agent_err_username_format');
  await expect(agents.createAgent({ username: phone, password: 'LongStaffPass123!' })).rejects.toThrow('agent_err_username_format');
  expect(await count('SELECT 1 FROM users WHERE username = $1', phone)).toBe(0);
  expect(await count('SELECT 1 FROM users WHERE username = $1', name)).toBe(1);
});

test('একই ফোনে (আলাদা লেখায়) একসাথে দুটো রেজিস্ট্রেশনের একটাই হয়', async () => {
  const phone = uniquePhone();
  const res = await Promise.all([register({ username: uniqueUsername('r1'), phone }), register({ username: uniqueUsername('r2'), phone: `+88${phone}` })]);
  expect(res.map((r) => r.location).sort()).toEqual(['/', '/register']);
  expect(await count('SELECT 1 FROM users WHERE phone = $1', phone)).toBe(1);
});

test('একই ইউজারনেম বড় হাতের অক্ষরে নেওয়া যায় না', async () => {
  const name = uniqueUsername('ci');
  expect((await register({ username: name, phone: uniquePhone() })).location).toBe('/');
  expect((await register({ username: name.toUpperCase(), phone: uniquePhone() })).location).toBe('/register');
});

test('পুরোনো ফোন-নামের অ্যাকাউন্ট থাকলেও ফোনে লগইন ও রিসেট আসল মালিকেরটাই ধরে', async () => {
  const phone = uniquePhone();
  const squatter = await insert(phone);
  expect(await findAccount(phone)).toBeNull();
  const owner = await insert(uniqueUsername('ow'), { phone });
  for (const form of [phone, `+88${phone}`, ` 88${phone} `]) {
    expect((await findAccount(form)).id).toBe(owner);
    expect(await codes.resolveAccountId(form)).toBe(owner);
  }
  expect((await codes.findUserByIdentifier(phone)).id).toBe(owner);
  await codes.directReset({ identifier: phone, passwordHash: 'changed' });
  const pw = async (id) => (await pool.query('SELECT password FROM users WHERE id = $1', [id])).rows[0].password;
  expect(await pw(owner)).toBe('changed');
  expect(await pw(squatter)).not.toBe('changed');
  expect((await listConflicts()).find((g) => g.field === 'numeric').users.map((u) => u.id)).toContain(squatter);
});

test('রেট-লিমিট কী: এক অ্যাকাউন্টের সব লেখার ধরনে একই', () => {
  expect(new Set(['01712345678', '+8801712345678', '8801712345678'].map(identifierKey)).size).toBe(1);
  expect(identifierKey(' Rahim ')).toBe(identifierKey('rahim'));
  expect(identifierKey('A@x.com')).toBe(identifierKey('a@X.com'));
  expect([undefined, '', {}, ['a']].map(identifierKey)).toEqual(['', '', '', '']);
});

test('ডুপ্লিকেট থাকলে index বসে না, কেউ মোছে না, তালিকায় দেখায়; মিটলে বসে', async () => {
  const phone = uniquePhone();
  const has = async (n) => (await count('SELECT 1 FROM pg_indexes WHERE indexname = $1', n)) === 1;
  expect([await has('uq_users_phone'), await has('uq_users_email_lower'), await has('uq_users_username_lower')]).toEqual([true, true, true]);
  await pool.query('DROP INDEX uq_users_phone');
  const a = await insert(uniqueUsername('da'), { phone });
  const b = await insert(uniqueUsername('db'), { phone: `+88${phone}` });
  const single = uniquePhone();
  const c = await insert(uniqueUsername('dc'), { phone: `+88${single}` });
  try {
    expect((await applyIdentityRules()).skipped).toEqual(['phone']);
    expect(await has('uq_users_phone')).toBe(false);
    expect((await listConflicts()).filter((g) => g.field === 'phone').map((g) => g.users.map((u) => u.id))).toContainEqual([a, b]);
    expect((await pool.query('SELECT phone FROM users WHERE id = ANY($1) ORDER BY id', [[a, b, c]])).rows.map((r) => r.phone)).toEqual([phone, `+88${phone}`, single]);
    expect((await pool.query('SELECT old_value FROM identity_changes WHERE user_id = $1', [c])).rows[0].old_value).toBe(`+88${single}`);
  } finally {
    await pool.query('UPDATE users SET phone = NULL WHERE id = $1', [b]);
    await applyIdentityRules();
  }
  expect(await has('uq_users_phone')).toBe(true);
});
