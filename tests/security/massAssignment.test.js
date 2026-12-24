// ফর্মের বাড়তি ঘর (role, role_key, coins, is_banned, user_id, status …) কোনো রুটেই মানা হয় না।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');

const EXTRA = (victim) => ({
  role: 'admin', role_key: 'super_admin', coins: '999999', balance: '999999', is_banned: 'true', status: 'approved', id: victim, user_id: victim, userId: victim,
  kyc_status: 'approved', email_verified: 'true', vip_level: '5', total_deposited: '99999', loyalty_points: '9999', agent_id: '1',
  withdraw_pin_hash: 'x', transaction_password: 'x', password_changed_at: '2000-01-01', deleted_at: '2020-01-01'
});
const GUARDED = `role, role_key, coins, is_banned, kyc_status, COALESCE(email_verified,false) AS email_verified, vip_level, total_deposited, loyalty_points, agent_id, withdraw_pin_hash, transaction_password`;
const guarded = async (id) => (await pool.query(`SELECT ${GUARDED} FROM users WHERE id=$1`, [id])).rows[0];

async function register(extra = {}) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('ma');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token, ...extra });
  const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  return { agent, id, username, post: (path, body) => agent.post(path).set('X-CSRF-Token', token).set('User-Agent', REALISTIC_UA).type('form').send({ _csrf: token, ...body }) };
}

require('../helpers/kycSetting').useKycRequired();

test('রেজিস্ট্রেশন', async () => {
  const plain = await register(); const evil = await register(EXTRA(plain.id));
  expect(await guarded(evil.id)).toEqual(await guarded(plain.id));
  expect((await guarded(evil.id)).role).toBe('user');
});

const USER_ROUTES = [
  ['/profile/update', { username: () => uniqueUsername('mb') }],
  ['/profile/update-personal', { full_name: 'New Name', phone: '' , current_password: 'SecurePass123' }],
  ['/profile/add-bank-card', { wallet_kind: 'ewallet', bank_name: 'bKash', account_number: '01711111111' }],
  ['/profile/cards/add', { wallet_kind: 'ewallet', bank_name: 'Nagad', account_number: '01711111112' }],
  ['/profile/update-avatar', { avatar: 'https://i.pravatar.cc/300?img=12' }],
  ['/profile/responsible/deposit-limit', { limit: '5000' }],
  ['/profile/feedback', { message: 'hi' }],
  ['/extra/kyc', { full_name: 'Rahim Uddin', document_type: 'NID', document_number: 'NID-1234', date_of_birth: '1990-01-01' }],
  ['/payment/deposit', { method: 'bkash', amount: '500', account_number: '01711111111', transaction_id: () => `MA${Date.now()}` }]
];
test.each(USER_ROUTES)('%s: নিজের বা অন্যের সংরক্ষিত ঘর বদলায় না', async (path, body) => {
  const me = await register(); const victim = await register();
  const before = [await guarded(me.id), await guarded(victim.id)];
  const values = Object.fromEntries(Object.entries(body).map(([k, v]) => [k, typeof v === 'function' ? v() : v]));
  const r = await me.post(path, { ...EXTRA(victim.id), ...values });
  expect(r.status).toBeLessThan(400);
  const after = [await guarded(me.id), await guarded(victim.id)];
  if (path === '/extra/kyc') { expect(after[0].kyc_status).toBe('pending'); after[0].kyc_status = before[0].kyc_status; } // জমা দিলে pending হওয়াই স্বাভাবিক
  expect(after).toEqual(before);
  for (const t of ['bank_cards', 'kyc_requests', 'payment_requests', 'coin_transactions']) {
    expect((await pool.query(`SELECT 1 FROM ${t} WHERE user_id=$1`, [victim.id])).rowCount).toBe(0);
  }
  expect((await pool.query(`SELECT status FROM payment_requests WHERE user_id=$1 UNION ALL SELECT status FROM kyc_requests WHERE user_id=$1`, [me.id])).rows.every((x) => x.status === 'pending')).toBe(true);
});

test('অ্যাডমিনের প্রোফাইল-এডিট ও নোট: শুধু নির্ধারিত ঘর বদলায়', async () => {
  const admin = await register(); await pool.query(`UPDATE users SET role='admin', role_key = 'super_admin' WHERE id=$1`, [admin.id]);
  await confirmAdmin2FA(admin.agent, admin.id, { 'User-Agent': REALISTIC_UA });
  const target = await register(); const other = await register();
  const before = [await guarded(target.id), await guarded(other.id)];
  const name = uniqueUsername('mc').slice(0, 20);
  await admin.post(`/admin/users/${target.id}/edit-profile`, { ...EXTRA(other.id), username: name });
  await admin.post(`/admin/users/${target.id}/note`, { ...EXTRA(other.id), note: 'n' });
  expect((await pool.query('SELECT username FROM users WHERE id=$1', [target.id])).rows[0].username).toBe(name);
  expect([await guarded(target.id), await guarded(other.id)]).toEqual(before);
});

test('স্টাফ অ্যাকাউন্টের প্রোফাইল শুধু roles_manage-ওয়ালা এডিট করতে পারে', async () => {
  const rbac = require('../../services/rbac');
  const editor = await register(); const boss = await register(); const player = await register();
  await pool.query(`UPDATE users SET role='admin', role_key = 'super_admin' WHERE id = ANY($1)`, [[editor.id, boss.id]]);
  for (const a of [editor, boss]) await confirmAdmin2FA(a.agent, a.id, { 'User-Agent': REALISTIC_UA });
  await rbac.assignUserRole(editor.id, (await rbac.createRole({ name: `R-${uniqueUsername()}`, permissions: { users_edit: true, users_view: true } })).key);
  const email = async (id) => (await pool.query('SELECT email FROM users WHERE id=$1', [id])).rows[0].email;
  await editor.post(`/admin/users/${boss.id}/edit-profile`, { email: 'taken@example.test' });
  expect(await email(boss.id)).not.toBe('taken@example.test');
  const mail = `${player.username}@example.test`;
  await editor.post(`/admin/users/${player.id}/edit-profile`, { email: mail });
  expect(await email(player.id)).toBe(mail);
  await boss.post(`/admin/users/${editor.id}/edit-profile`, { email: `b${mail}` });
  expect(await email(editor.id)).toBe(`b${mail}`);
});
