// K8 — wallet_kind ↔ bank_name মিল: দুই লেখার পথে ভুল জোড়া সংরক্ষিত হয় না; শুধু-পড়া গণনা স্ক্রিপ্ট।
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { walletKindMatchesName, isCryptoName } = require('../../utils/walletKind');

const ROUTES = [
  { path: '/profile/add-bank-card', back: '/profile/security/bank' },
  { path: '/profile/cards/add', back: '/profile/cards' },
];

async function makeUser() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const u = await pool.query('SELECT id FROM users WHERE username = $1', [username]);
  return { agent, token, userId: u.rows[0].id };
}
const post = (u, p, body) => u.agent.post(p).set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA).type('form').send({ account_number: '01712345678', ...body });
const cards = async (id) => (await pool.query('SELECT bank_name, wallet_kind FROM bank_cards WHERE user_id = $1 ORDER BY id', [id])).rows;

describe('walletKindMatchesName (ইউনিট)', () => {
  test.each([
    ['ewallet', 'bKash', true], ['ewallet', 'Nagad', true], ['ewallet', 'Bank Account', true], ['ewallet', 'Local Bank', true],
    ['ewallet', 'USDT (TRC20)', false], ['ewallet', 'Bitcoin', false], ['ewallet', 'usdt', false], ['ewallet', 'Tether', false],
    ['crypto', 'USDT (TRC20)', true], ['crypto', 'USDT (BEP20)', true], ['crypto', 'Bitcoin', true],
    ['crypto', 'bKash', false], ['crypto', 'Bank Account', false],
    ['ewallet', '', false], ['ewallet', undefined, false], ['ewallet', ['bKash'], false], ['crypto', null, false],
    ['other', 'bKash', false], [null, 'bKash', false],
  ])('%s + %j → %s', (kind, name, expected) => {
    expect(walletKindMatchesName(kind, name)).toBe(expected);
  });
  test('"Bank" ও "Bkash" ভুল করে ক্রিপ্টো ধরা হয় না', () => {
    expect(isCryptoName('Bank Account')).toBe(false);
    expect(isCryptoName('bKash')).toBe(false);
  });
});

describe.each(ROUTES)('লেখার পথ $path', ({ path: route, back }) => {
  test.each([['ewallet', 'bKash'], ['ewallet', 'Nagad'], ['crypto', 'USDT (TRC20)'], ['crypto', 'Bitcoin']])('মিল: %s + %s → সংরক্ষিত', async (kind, name) => {
    const u = await makeUser();
    const r = await post(u, route, { wallet_kind: kind, bank_name: name });
    expect(r.status).toBe(302);
    expect(r.headers.location).toBe(back);
    expect(await cards(u.userId)).toEqual([{ bank_name: name, wallet_kind: kind }]);
  });

  test.each([['ewallet', 'USDT (TRC20)'], ['ewallet', 'Bitcoin'], ['crypto', 'bKash'], ['crypto', 'Bank Account']])('অমিল: %s + %s → সংরক্ষিত হয় না', async (kind, name) => {
    const u = await makeUser();
    const r = await post(u, route, { wallet_kind: kind, bank_name: name });
    expect(r.status).toBe(302);
    expect(r.headers.location).toBe(back);
    expect(await cards(u.userId)).toEqual([]);
  });

  test('bank_name অনুপস্থিত/অ্যারে হলে সংরক্ষিত হয় না', async () => {
    const u = await makeUser();
    await post(u, route, { wallet_kind: 'ewallet', bank_name: undefined });
    await u.agent.post(route).set('X-CSRF-Token', u.token).set('User-Agent', REALISTIC_UA).type('form')
      .send('wallet_kind=ewallet&bank_name=bKash&bank_name=Nagad&account_number=01712345678');
    expect(await cards(u.userId)).toEqual([]);
  });
});

describe('locale বার্তা', () => {
  test.each(['bn', 'en'])('%s-এ profile_msg_wallet_name_mismatch আছে', (l) => {
    const j = JSON.parse(fs.readFileSync(path.join(__dirname, '../../locales', `${l}.json`), 'utf8'));
    expect(j.profile_msg_wallet_name_mismatch).toBeTruthy();
  });
});

describe('scripts/countWrongWalletKind.js — শুধু-পড়া', () => {
  const src = fs.readFileSync(path.join(__dirname, '../../scripts/countWrongWalletKind.js'), 'utf8');
  test('কোনো UPDATE/INSERT/DELETE/DROP/ALTER নেই', () => {
    const code = src.split('\n').filter((l) => !l.trim().startsWith('//')).join('\n');
    expect(code).not.toMatch(/\b(UPDATE|INSERT|DELETE|DROP|ALTER|TRUNCATE)\b/);
  });
  test('ভুল-জোড়া সারি গোনে, ডেটা বদলায় না', async () => {
    const u = await makeUser();
    await pool.query(`INSERT INTO bank_cards (user_id, bank_name, account_number, wallet_kind) VALUES ($1,'USDT (TRC20)','x1','ewallet'),($1,'bKash','x2','crypto'),($1,'Nagad','x3','ewallet')`, [u.userId]);
    const before = await pool.query('SELECT id, bank_name, wallet_kind FROM bank_cards WHERE user_id = $1 ORDER BY id', [u.userId]);
    const out = execFileSync('node', ['scripts/countWrongWalletKind.js'], { cwd: path.join(__dirname, '../..'), env: process.env, encoding: 'utf8' });
    const m1 = out.match(/ক্রিপ্টো-নাম: (\d+)/); const m2 = out.match(/ক্রিপ্টো-নাম নয়: (\d+)/);
    expect(Number(m1[1])).toBeGreaterThanOrEqual(1);
    expect(Number(m2[1])).toBeGreaterThanOrEqual(1);
    expect(out).not.toMatch(/x1|x2|x3/);
    const after = await pool.query('SELECT id, bank_name, wallet_kind FROM bank_cards WHERE user_id = $1 ORDER BY id', [u.userId]);
    expect(after.rows).toEqual(before.rows);
  });
});
