// অ্যাডমিন ও এজেন্টের প্রতিটা পাতা ও JSON উত্তরে পাসওয়ার্ড, PIN, 2FA, রিসেট, প্রোভাইডার বা ওয়েবহুকের গোপন মান থাকে না।
jest.mock('express-rate-limit', () => { // এক পরিচয় থেকে শত শত অনুরোধ; সীমাগুলোর নিজের টেস্ট আলাদা
  const pass = () => (req, res, next) => next();
  return Object.assign(pass, jest.requireActual('express-rate-limit'), { rateLimit: pass, default: pass });
});
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const { pool } = require('../../db');
const { capture, hit, register, makeAgent } = require('../helpers/routeIdentity');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const featureFlags = require('../../services/featureFlags');
const ACCESS = require('../fixtures/routeAccess.json');

jest.setTimeout(240000);
jest.spyOn(featureFlags, 'isEnabled').mockResolvedValue(true);
jest.spyOn(console, 'warn').mockImplementation(() => {});
jest.spyOn(console, 'error').mockImplementation(() => {});

const COLS = ['password', 'transaction_password', 'withdraw_pin_hash', 'reset_token', 'verification_token', 'google_id', 'totp_secret'];
const mark = (c, id) => `SENTINEL-${c}-${id}`;
const ENV = Object.fromEntries(['PROVIDER_LEAKTEST_SECRET', 'SMS_API_KEY', 'DB_SLOTS_SECRET_KEY', 'TELEGRAM_BOT_TOKEN', 'SSLCZ_STORE_PASSWD'].map((k) => [k, mark(k, 1)]));
const isStaff = (who) => who !== 'agent' && !/^(login|public|provider|metrics)$/.test(who);
const reads = (test) => routes.filter((r) => r.method === 'GET' && ACCESS[r.key] && test(ACCESS[r.key].split(' ')[0]) && !/logout/.test(r.path));

let admin; let agent; let target; let saved;
beforeAll(async () => {
  saved = Object.fromEntries(Object.keys(ENV).map((k) => [k, process.env[k]]));
  Object.assign(process.env, ENV);
  target = await register('sjt');
  const u = await register('sja');
  await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [u.id]);
  await confirmAdmin2FA(u.agent, u.id);
  admin = await capture(u.agent, u);
  agent = await makeAgent();
  await pool.query(`UPDATE users SET ${COLS.map((c, i) => `${c} = $${i + 2}`).join(', ')}, agent_id = $${COLS.length + 2} WHERE id = $1`, [target.id, ...COLS.map((c) => mark(c, target.id)), agent.agentId]);
});
afterAll(() => { for (const [k, v] of Object.entries(saved)) if (v === undefined) delete process.env[k]; else process.env[k] = v; });

const leak = (res) => [...new Set((`${res.text || ''} ${JSON.stringify(res.headers)}`).match(/SENTINEL-\w+|\$2[aby]\$\d\d\$|\$argon2id\$/g) || [])];
async function sweep(who, list, vars) {
  const bad = []; let ok = 0; let shown = 0;
  for (const r of list) {
    const res = await hit(who, r, { vars, query: { q: target.username, search: target.username } });
    if (res.status === 200) ok += 1;
    if ((res.text || '').includes(target.username)) shown += 1;
    leak(res).forEach((l) => bad.push(`${r.key}: ${l}`));
  }
  return { bad, ok, shown };
}

test('পরীক্ষাটা নিজে ফাঁস ধরতে পারে', () => {
  expect(leak({ text: `x ${mark('totp_secret', 5)} $argon2id$v=19`, headers: {} })).toEqual(['SENTINEL-totp_secret', '$argon2id$']);
});
test('অ্যাডমিনের প্রতিটা পাতা ও JSON', async () => {
  const r = await sweep(admin, reads(isStaff), { '*': String(target.id) });
  expect(r.bad).toEqual([]);
  expect(r.ok).toBeGreaterThan(80);
  expect(r.shown).toBeGreaterThan(3); // ওই ইউজার সত্যিই পাতায় এসেছে
});
test('এজেন্টের প্রতিটা পাতা', async () => {
  const r = await sweep(agent, reads((w) => w === 'agent'), { '*': String(target.id), code: agent.code });
  expect(r.bad).toEqual([]);
  expect(r.ok).toBe(2); // প্যানেল ও একজন ইউজারের পাতা
  expect(r.shown).toBeGreaterThan(0);
});
