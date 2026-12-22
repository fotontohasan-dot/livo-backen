// kyc_required_for_withdrawal: ডিফল্ট "লাগবে"; বদলাতে settings_edit + 2FA; লেখা KYC → অ্যাডমিন অনুমোদন → উইথড্র।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, REALISTIC_UA } = require('../helpers/app');
const { admin2faCode, enableAdmin2FA } = require('../helpers/admin2fa');
const { openWithdrawWindow, makeWithdrawUser, withdraw } = require('../helpers/withdrawUser');
const rbac = require('../../services/rbac');
const { KYC_KEY, COOLDOWN_KEY, isKycRequired } = require('../../services/withdrawPolicy');

const setValue = (v) => (v === null
  ? pool.query('DELETE FROM site_settings WHERE key = $1', [KYC_KEY])
  : pool.query(`INSERT INTO site_settings (key, value) VALUES ($1, $2) ON CONFLICT (key) DO UPDATE SET value = $2`, [KYC_KEY, v]));
const stored = async () => { const r = await pool.query('SELECT value FROM site_settings WHERE key = $1', [KYC_KEY]); return r.rows[0] ? r.rows[0].value : null; };
const withdrawals = async (id) => (await pool.query(`SELECT COUNT(*)::int n FROM payment_requests WHERE user_id = $1 AND type = 'withdraw'`, [id])).rows[0].n;
const noKyc = async () => { const u = await makeWithdrawUser(5000); await pool.query('DELETE FROM kyc_requests WHERE user_id = $1', [u.id]); return u; };

async function makeAdmin(permissions) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('kst');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query("UPDATE users SET role = 'admin' WHERE username = $1 RETURNING id", [username])).rows[0].id;
  if (permissions) await rbac.assignUserRole(id, (await rbac.createRole({ name: `R-${uniqueUsername()}`, permissions })).key);
  await enableAdmin2FA(id);
  return { agent, id, token };
}
const save = (a, value, code) => a.agent.post('/admin/settings/withdraw-policy').type('form')
  .send({ [COOLDOWN_KEY]: '0', [KYC_KEY]: value, _csrf: a.token, ...(code ? { twofa_code: code } : {}) });

beforeAll(openWithdrawWindow);
beforeEach(() => setValue(null));
afterAll(() => setValue(null));

test('ডিফল্ট ও অচেনা মানে KYC লাগে; উইথড্র হয় না', async () => {
  for (const v of [null, '1', '', 'false', 'no', '00']) { await setValue(v); expect(await isKycRequired()).toBe(true); }
  const u = await noKyc();
  const res = await withdraw(u, 500);
  expect(res.headers.location).toBe('/extra/kyc');
  expect(await withdrawals(u.id)).toBe(0);
});

test('বন্ধ করলে KYC ছাড়াই উইথড্র হয়; ইমেইল-যাচাই ও PIN তবু লাগে', async () => {
  await setValue('0');
  const u = await noKyc();
  await withdraw(u, 500);
  expect(await withdrawals(u.id)).toBe(1);
  const v = await noKyc();
  await pool.query('UPDATE users SET email = $2, email_verified = false WHERE id = $1', [v.id, `${uniqueUsername('kse')}@example.test`]);
  await withdraw(v, 500);
  expect(await withdrawals(v.id)).toBe(0);
  const w = await noKyc();
  await pool.query('UPDATE users SET withdraw_pin_hash = NULL WHERE id = $1', [w.id]);
  await withdraw(w, 500);
  expect(await withdrawals(w.id)).toBe(0);
});

test('সেটিং: 2FA ছাড়া/ভুল মান/পারমিশন ছাড়া/সাধারণ সেভ দিয়ে বদলায় না; ঠিকভাবে বদলালে অডিট হয়', async () => {
  const adm = await makeAdmin();
  await save(adm, '0');
  expect(await stored()).toBeNull();
  for (const bad of ['false', '2', '']) await save(adm, bad, await admin2faCode(adm.id));
  expect(await stored()).toBeNull();
  await adm.agent.post('/admin/settings/update').type('form').send({ [KYC_KEY]: '0', _csrf: adm.token });
  expect(await stored()).toBeNull();
  const viewer = await makeAdmin({ settings_view: true });
  await save(viewer, '0', await admin2faCode(viewer.id));
  expect(await stored()).toBeNull();
  await save(adm, '0', await admin2faCode(adm.id));
  expect(await stored()).toBe('0');
  const a = await pool.query(`SELECT details FROM audit_logs WHERE action = 'WITHDRAW_POLICY_CHANGED' AND actor_id = $1`, [adm.id]);
  expect(a.rows.map((r) => r.details)).toEqual([expect.objectContaining({ key: KYC_KEY, old: '1', new: '0' })]);
});

test('লেখা KYC জমা → তালিকায় নম্বর ও জন্মতারিখ শুধু kyc_view দেখে → অনুমোদন → উইথড্র', async () => {
  const u = await noKyc();
  const page = await u.agent.get('/extra/kyc');
  const number = `NID-${Date.now()}`;
  await u.agent.post('/extra/kyc').type('form').send({ full_name: 'Rahim Uddin', document_type: 'NID', document_number: number,
    date_of_birth: '1990-05-17', _csrf: extractCsrfToken(page.text) });
  await withdraw(u, 500);
  expect(await withdrawals(u.id)).toBe(0);
  const id = (await pool.query('SELECT id FROM kyc_requests WHERE user_id = $1', [u.id])).rows[0].id;

  const other = await makeAdmin({ users_view: true });
  const denied = await other.agent.get('/admin/kyc');
  expect(denied.status).not.toBe(200);
  expect(denied.text).not.toContain(number);
  expect((await other.agent.get(`/admin/users/${u.id}`)).text).not.toContain(number);
  const viewer = await makeAdmin({ kyc_view: true });
  const list = await viewer.agent.get('/admin/kyc');
  expect(list.text).toContain(number);
  expect(list.text).toContain('1990-05-17');
  await viewer.agent.post(`/admin/kyc/${id}/approve`).set('X-CSRF-Token', viewer.token);
  expect((await pool.query('SELECT status FROM kyc_requests WHERE id = $1', [id])).rows[0].status).toBe('pending');
  const approver = await makeAdmin({ kyc_view: true, kyc_approve: true });
  await approver.agent.post(`/admin/kyc/${id}/approve`).set('X-CSRF-Token', approver.token);
  await withdraw(u, 500);
  expect(await withdrawals(u.id)).toBe(1);
});
