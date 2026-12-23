// সেটিংস, টুর্নামেন্ট, টিকেট, VIP, বাল্ক কাজ ও প্রোফাইল: অবৈধ সংখ্যা/ফরম্যাট কখনো জমা হয় না।
// অনেক রিকোয়েস্ট একসাথে যায়, তাই রেট-লিমিট এই ফাইলে বন্ধ
jest.mock('express-rate-limit', () => {
  const real = jest.requireActual('express-rate-limit');
  const off = () => (req, res, next) => next();
  return Object.assign(off, real, { rateLimit: off, default: off });
});
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');
const { parseNumber, checkNumericSettings } = require('../../utils/numberRules');

const BAD = ['-1', 'abc', 'NaN', 'Infinity', '1e9', '0x10', '1,000', '5 5'];
async function makeUser(admin) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('nr');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query("UPDATE users SET role = $2::text, role_key = CASE WHEN $2::text = 'admin' THEN 'super_admin' END WHERE username = $1 RETURNING id", [username, admin ? 'admin' : 'user'])).rows[0].id;
  if (admin) await confirmAdmin2FA(agent, id);
  return { agent, id, username, json: (path, body) => agent.post(path).set('X-CSRF-Token', token).send(body), post: (path, body) => agent.post(path).set('X-CSRF-Token', token).type('form').send({ _csrf: token, ...body }) };
}
const setting = async (k) => { const r = await pool.query('SELECT value FROM site_settings WHERE key=$1', [k]); return r.rows[0] ? r.rows[0].value : null; };
const count = async (sql, a) => Number((await pool.query(sql, a)).rows[0].n);
let admin; let user; const saved = {};
const KEYS = ['min_bet', 'max_bet', 'min_deposit', 'max_deposit', 'min_withdraw', 'max_daily_bets', 'deposit_commission_percent', 'withdraw_commission_percent', 'max_login_attempts'];
beforeAll(async () => { for (const k of KEYS) saved[k] = await setting(k); admin = await makeUser(true); user = await makeUser(false); });
afterAll(async () => {
  for (const k of KEYS) {
    if (saved[k] === null) await pool.query('DELETE FROM site_settings WHERE key=$1', [k]);
    else await pool.query('INSERT INTO site_settings (key,value) VALUES ($1,$2) ON CONFLICT (key) DO UPDATE SET value=$2', [k, saved[k]]);
  }
  await require('../../services/settings').invalidateSettingsCache();
});

test('parseNumber: শুধু সাধারণ সংখ্যা, সীমা ও দশমিক ঘর মেনে', () => {
  for (const v of [...BAD, '', ' ', null, undefined, ['1'], {}, true, '11']) expect(parseNumber(v, { max: 10 })).toBeNull();
  expect(parseNumber('1.25', { max: 10, decimals: 1 })).toBeNull();
  expect([parseNumber(' 7 ', { max: 10 }), parseNumber('7.00', { max: 10 }), parseNumber(3, { max: 10 }), parseNumber('0', { max: 10 })]).toEqual([7, 7, 3, 0]);
});

describe('POST /admin/settings/update', () => {
  test.each(KEYS)('%s: অবৈধ মান জমা হয় না, একই ফর্মের অন্য ঘরও না', async (key) => {
    const before = await setting(key); const nameBefore = await setting('site_name');
    for (const bad of [...BAD, '99999999999']) {
      const r = await admin.post('/admin/settings/update', { [key]: bad, site_name: 'ShouldNotSave' });
      expect(r.headers.location).toBe('/admin/settings?error=1');
    }
    expect([await setting(key), await setting('site_name')]).toEqual([before, nameBefore]);
  });
  test('min > max হলে জমা হয় না — শুধু একটা পাঠালেও; ঠিক মান স্বাভাবিক রূপে জমা হয়', async () => {
    await admin.post('/admin/settings/update', { min_bet: '20', max_bet: '3000.00' });
    expect([await setting('min_bet'), await setting('max_bet')]).toEqual(['20', '3000']);
    await admin.post('/admin/settings/update', { min_bet: '3001' });
    await admin.post('/admin/settings/update', { max_bet: '19' });
    await admin.post('/admin/settings/update', { min_deposit: '900', max_deposit: '800' });
    expect([await setting('min_bet'), await setting('max_bet')]).toEqual(['20', '3000']);
    expect(await setting('min_deposit')).toBe(saved.min_deposit);
  });
  test('ফাঁকা ঘর: আগে মান না থাকলে উপেক্ষিত, থাকলে প্রত্যাখ্যাত', () => {
    expect(checkNumericSettings({ min_deposit: '' }, {})).toEqual({ values: {}, bad: [], skip: ['min_deposit'] });
    expect(checkNumericSettings({ min_deposit: '' }, { min_deposit: '100' }).bad).toEqual(['min_deposit']);
  });
});

test('টুর্নামেন্ট: অবৈধ ফি/পুরস্কার/সংখ্যা/তারিখ জমা হয় না', async () => {
  const name = `NR ${Date.now()}`; const n = () => count('SELECT COUNT(*) n FROM tournaments WHERE name=$1', [name]);
  for (const field of ['entry_fee', 'prize_pool', 'max_participants']) for (const bad of [...BAD, '1.5', '9999999999']) await admin.post('/admin/tournaments/add', { name, [field]: bad });
  await admin.post('/admin/tournaments/add', { name, max_participants: '0' });
  await admin.post('/admin/tournaments/add', { name, start_date: 'yesterday' });
  await admin.post('/admin/tournaments/add', { name, start_date: '2030-01-02T10:00', end_date: '2030-01-01T10:00' });
  await admin.post('/admin/tournaments/add', { name: ' ' });
  expect(await n()).toBe(0);
  await admin.post('/admin/tournaments/add', { name, entry_fee: '50', prize_pool: '', max_participants: '10', start_date: '2030-01-01T10:00', end_date: '2030-01-02T10:00' });
  expect((await pool.query('SELECT entry_fee, prize_pool, max_participants FROM tournaments WHERE name=$1', [name])).rows).toEqual([{ entry_fee: 50, prize_pool: 0, max_participants: 10 }]);
});

test('টিকেট ক্যাটাগরি: অবৈধ দাম/সংখ্যা/সীমা জমা হয় না', async () => {
  const id = (await pool.query(`INSERT INTO ticket_events (title, venue, event_date) VALUES ('NR','S',NOW()) RETURNING id`)).rows[0].id;
  const add = (b) => admin.post(`/admin/tickets/events/${id}/categories`, { name: 'G', price: '100', total_qty: '10', ...b });
  for (const f of ['price', 'total_qty', 'max_per_user']) for (const bad of [...BAD, '99999999']) await add({ [f]: bad });
  await add({ total_qty: '1.5' }); await add({ price: '1.234' }); await add({ max_per_user: '0' });
  expect(await count('SELECT COUNT(*) n FROM ticket_categories WHERE event_id=$1', [id])).toBe(0);
  await add({ price: '99.50' });
  expect((await pool.query('SELECT price, total_qty, max_per_user FROM ticket_categories WHERE event_id=$1', [id])).rows).toEqual([{ price: '99.50', total_qty: 10, max_per_user: 4 }]);
});

test('VIP: অবৈধ সংখ্যা জমা হয় না, আগের মান থাকে', async () => {
  const level = 7000 + Math.floor(Math.random() * 1000);
  await admin.post('/admin/vip/save', { level, name: 'NR', min_turnover: '1000', upgrade_bonus: '50' });
  for (const f of ['min_turnover', 'upgrade_bonus', 'cashback_percent', 'deposit_bonus_percent', 'daily_bonus']) for (const bad of [...BAD, '9999999999999']) await admin.post('/admin/vip/save', { level, name: 'NR2', min_turnover: '1000', upgrade_bonus: '50', [f]: bad });
  expect((await pool.query('SELECT name, min_turnover, upgrade_bonus FROM vip_levels WHERE level=$1', [level])).rows).toEqual([{ name: 'NR', min_turnover: '1000.00', upgrade_bonus: 50 }]);
  await pool.query('DELETE FROM vip_levels WHERE level=$1', [level]);
});

describe('বাল্ক কাজ', () => {
  const ids = (n) => Array.from({ length: n }, (_, i) => 900000000 + i);
  test('সীমার বেশি আইডি এলে পুরোটাই প্রত্যাখ্যাত (চুপচাপ কেটে ফেলা নয়)', async () => {
    for (const p of ['/payment/admin/payments/bulk-approve', '/payment/admin/payments/bulk-reject']) expect((await admin.post(p, { ids: ids(101) })).status).toBe(400);
    expect((await admin.json('/admin/games/sort', { order: ids(5001) })).status).toBe(400);
  });
  async function kyc() {
    const u = (await pool.query(`INSERT INTO users (username, phone, password) VALUES ($1,$2,'x') RETURNING id`, [uniqueUsername('nk'), uniquePhone()])).rows[0].id;
    return { u, id: (await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status) VALUES ($1,'N','nid','1','pending') RETURNING id`, [u])).rows[0].id };
  }
  const state = async (k) => (await pool.query('SELECT k.status, u.kyc_status FROM kyc_requests k JOIN users u ON u.id = k.user_id WHERE k.id = $1', [k.id])).rows[0];
  test.each([['approve', 'approved'], ['reject', 'rejected']])('KYC bulk-%s: এক ট্রানজেকশন — মাঝপথে ত্রুটি হলে কিছুই বদলায় না', async (op, done) => {
    const [a, b] = [await kyc(), await kyc()]; const before = [await state(a), await state(b)];
    const fn = `nr_fail_${op}_${b.u}`;
    await pool.query(`CREATE FUNCTION ${fn}() RETURNS trigger LANGUAGE plpgsql AS $$ BEGIN IF NEW.id = ${b.u} THEN RAISE EXCEPTION 'test'; END IF; RETURN NEW; END $$`);
    await pool.query(`CREATE TRIGGER ${fn} BEFORE UPDATE ON users FOR EACH ROW EXECUTE FUNCTION ${fn}()`);
    try {
      expect((await admin.post(`/admin/kyc/bulk-${op}`, { ids: [a.id, b.id], reason: 'x' })).status).toBe(500);
      expect([await state(a), await state(b)]).toEqual(before);
    } finally { await pool.query(`DROP FUNCTION ${fn}() CASCADE`); }
    const r = await admin.post(`/admin/kyc/bulk-${op}`, { ids: [a.id, b.id, 999999999], reason: 'x' });
    expect([r.body.succeeded, r.body.failed]).toEqual([2, 1]);
    expect([await state(a), await state(b)]).toEqual(Array(2).fill({ status: done, kyc_status: done }));
  });
  test('গেম সর্ট: অবৈধ আইডি থাকলে কোনো ক্রমই বদলায় না; ঠিক হলে সব বদলায়', async () => {
    const g = [];
    for (let i = 0; i < 3; i++) g.push((await pool.query(`INSERT INTO games (name, slug, provider, provider_game_id, category, sort_order) VALUES ('NR',$1,'nr',$1,'slots',77) RETURNING id`, [`nr${Date.now()}${i}`])).rows[0].id);
    const orders = async () => (await pool.query('SELECT sort_order FROM games WHERE id = ANY($1) ORDER BY id', [g])).rows.map((r) => r.sort_order);
    expect((await admin.json('/admin/games/sort', { order: [g[0], 'x', g[1]] })).status).toBe(400);
    expect((await admin.json('/admin/games/sort', { order: [g[0], g[0]] })).status).toBe(400);
    expect(await orders()).toEqual([77, 77, 77]);
    expect((await admin.json('/admin/games/sort', { order: [g[2], g[0], g[1]] })).body).toEqual({ ok: true });
    expect(await orders()).toEqual([1, 2, 0]);
    await pool.query('DELETE FROM games WHERE id = ANY($1)', [g]);
  });
});

describe('প্রোফাইল', () => {
  const cards = () => count('SELECT COUNT(*) n FROM bank_cards WHERE user_id=$1', [user.id]);
  test.each(['/profile/cards/add', '/profile/add-bank-card'])('%s: ফরম্যাট, ডুপ্লিকেট ও সর্বোচ্চ ২০টা (একসাথে এলেও)', async (path) => {
    await pool.query('DELETE FROM bank_cards WHERE user_id=$1', [user.id]);
    const add = (b) => user.post(path, { wallet_kind: 'ewallet', bank_name: 'bKash', account_number: '01711111111', ...b });
    for (const bad of ['', '12', '<b>1234</b>', 'x'.repeat(101), "1' OR '1'='1"]) await add({ account_number: bad });
    for (const bad of ['', 'x', '<script>', 'b'.repeat(61)]) await add({ bank_name: bad });
    expect(await cards()).toBe(0);
    await Promise.all([1, 2, 3, 4].map(() => add({})));
    expect(await cards()).toBe(1);
    await pool.query(`INSERT INTO bank_cards (user_id, bank_name, account_number) SELECT $1,'Bank', 'A' || g FROM generate_series(1000, 1017) g`, [user.id]);
    await Promise.all([1, 2, 3, 4].map((i) => add({ account_number: `0181111111${i}` })));
    expect(await cards()).toBe(20);
  });
  test('ইউজারনেম/ফোন: ফরম্যাট ও অনন্যতা', async () => {
    const row = () => pool.query('SELECT username, phone FROM users WHERE id=$1', [user.id]).then((r) => r.rows[0]);
    const before = await row();
    for (const bad of ['ab', 'a b c', '<x>', 'x'.repeat(31), admin.username]) await user.post('/profile/update', { username: bad });
    const adminPhone = (await pool.query('SELECT phone FROM users WHERE id=$1', [admin.id])).rows[0].phone;
    for (const bad of ['123', 'abcdefghi', adminPhone]) await user.post('/profile/update-personal', { full_name: 'N', phone: bad, current_password: 'SecurePass123' });
    expect(await row()).toEqual(before);
  });
  test('দৈনিক ডিপোজিট সীমা ও স্ব-বিরতি: আধা-সংখ্যা ("5abc") নেওয়া হয় না', async () => {
    const limit = async () => (await pool.query('SELECT daily_deposit_limit l, self_exclude_until s FROM users WHERE id=$1', [user.id])).rows[0];
    await user.post('/profile/responsible/deposit-limit', { limit: '5000' });
    for (const bad of [...BAD, '5abc', '10.5']) await user.post('/profile/responsible/deposit-limit', { limit: bad });
    expect(Number((await limit()).l)).toBe(5000);
    for (const bad of [...BAD, '0', '7days', '99999']) await user.post('/profile/responsible/self-exclude', { days: bad });
    expect((await limit()).s).toBeNull();
    await user.post('/profile/responsible/deposit-limit', { limit: '0' });
    expect((await limit()).l).toBeNull();
  });
});
