// সাধারণ ইউজার যে রুটেই যাক, কোনো JSON উত্তরে গোপন ঘর (পাসওয়ার্ড, PIN, 2FA, রিসেট, প্রোভাইডার-কী) বা অন্য ইউজারের ফোন/ইমেইল থাকে না।
jest.mock('express-rate-limit', () => { // এক পরিচয় থেকে শত শত অনুরোধ; সীমাগুলোর নিজের টেস্ট আলাদা
  const pass = () => (req, res, next) => next();
  return Object.assign(pass, jest.requireActual('express-rate-limit'), { rateLimit: pass, default: pass });
});
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const { pool } = require('../../db');
const { capture, hit, register } = require('../helpers/routeIdentity');
const featureFlags = require('../../services/featureFlags');
const ACCESS = require('../fixtures/routeAccess.json');

jest.setTimeout(240000);
jest.spyOn(featureFlags, 'isEnabled').mockResolvedValue(true);
jest.spyOn(console, 'warn').mockImplementation(() => {});
jest.spyOn(console, 'error').mockImplementation(() => {});

const BAD_KEY = /^(password|password_hash|transaction_password|withdraw_pin(_hash)?|totp_secret|totp_backup_codes|reset_token|verification_token|token_hash|code_hash|key_hash|api_key(_hash)?|api_?secret|secret|secret_key|store_passwd|google_id|telegram_user_id)$/i;
const S = (k, id) => `SENTINEL-${k}-${id}`;
const PROVIDER_ENV = { PROVIDER_LEAKTEST_SECRET: S('provider', 1), FEED_API_KEY: `${S('feed', 1)}-0123456789abcdefghijkl`, SMS_API_KEY: S('sms', 1) };
// লগইন, রিসেট ও লগআউট সেশন ভাঙে; সেগুলোর নিজের টেস্ট আছে
const mine = routes.filter((r) => {
  const who = (ACCESS[r.key] || '').split(' ')[0];
  return who === 'login' || (who === 'public' && !/^\/(login|register|logout|auth|forgot-password|reset-password|admin|ag|wallet-callback|telegram-webhook|api\/telegram|csp-report)(\/|$)/.test(r.path));
});

let me; let other; let saved;
beforeAll(async () => {
  saved = Object.fromEntries(Object.keys(PROVIDER_ENV).map((k) => [k, process.env[k]]));
  Object.assign(process.env, PROVIDER_ENV);
  const a = await register('jla'); const b = await register('jlb');
  other = { ...a, email: `jl${a.id}@other.example.test` };
  me = await capture(b.agent, b);
  for (const u of [a, b]) {
    await pool.query(`UPDATE users SET email = $2, transaction_password = $3, withdraw_pin_hash = $4, reset_token = $5, verification_token = $6, google_id = $7, totp_secret = $8 WHERE id = $1`,
      [u.id, u === a ? other.email : `jl${u.id}@me.example.test`, S('txpw', u.id), S('pin', u.id), S('reset', u.id), S('verify', u.id), S('google', u.id), S('totp', u.id)]);
    // দুজন একে অপরের রেফারেল, চ্যাটে আছে, আর লিডারবোর্ডে ওঠার মতো বাজি আছে
    await pool.query('UPDATE users SET referred_by_id = $2 WHERE id = $1', [u.id, u === a ? b.id : a.id]);
  }
});
afterAll(() => { for (const [k, v] of Object.entries(saved)) if (v === undefined) delete process.env[k]; else process.env[k] = v; });

/** উত্তরের যেকোনো গভীরতায় খারাপ নামের ভরা ঘর */
function badKeys(v, at = '') {
  if (!v || typeof v !== 'object') return [];
  return Object.entries(v).flatMap(([k, x]) => [...(BAD_KEY.test(k) && x !== null && x !== '' && typeof x !== 'boolean' ? [`${at}.${k}`] : []), ...badKeys(x, `${at}.${k}`)]);
}
function problems(res) {
  const text = `${res.text || ''} ${JSON.stringify(res.headers)}`;
  const found = [];
  if (/SENTINEL-|\$2[aby]\$\d\d\$/.test(text)) found.push('গোপন মান');
  if (text.includes(other.email)) found.push('অন্যের ইমেইল');
  if (text.includes(other.phone) || text.includes(other.phone.slice(-10))) found.push('অন্যের ফোন');
  if (/json/.test(res.headers['content-type'] || '')) found.push(...badKeys(res.body));
  return found;
}

test('পরীক্ষাটা নিজে ফাঁস ধরতে পারে', () => {
  const headers = { 'content-type': 'application/json' };
  const json = (body) => ({ headers, body, text: JSON.stringify(body) });
  expect(problems(json({ user: { id: 1, totp_secret: 'x' } }))).toEqual(['.user.totp_secret']);
  expect(problems(json([{ contact: other.phone }]))).toEqual(['অন্যের ফোন']);
  expect(problems(json({ has: true, totp_secret: null }))).toEqual([]);
});

test('ইউজারের প্রতিটা রুট: JSON, পেজ ও হেডারে গোপন কিছু নেই', async () => {
  const leaks = []; let json = 0; let ok = 0;
  const send = async (r, id) => {
    const res = await hit(me, r, { vars: { '*': String(id), id: String(id) }, query: { user_id: id, id, userId: id }, body: { user_id: id, userId: id, id, amount: 1 }, headers: { Accept: 'application/json', 'X-Requested-With': 'XMLHttpRequest' } });
    if (/json/.test(res.headers['content-type'] || '')) json += 1;
    if (res.status === 200) ok += 1;
    problems(res).forEach((p) => leaks.push(`${r.key} (${id === other.id ? 'অন্যের id' : 'নিজের id'}): ${p}`));
  };
  for (const r of mine.filter((x) => x.method === 'GET')) for (const id of r.path.includes(':') ? [other.id, me.id] : [other.id]) await send(r, id);
  for (const r of mine.filter((x) => x.method !== 'GET')) await send(r, other.id);
  expect([...new Set(leaks)]).toEqual([]);
  expect(json).toBeGreaterThan(60); // সত্যিই JSON উত্তর এসেছে
  expect(ok).toBeGreaterThan(60);
});
