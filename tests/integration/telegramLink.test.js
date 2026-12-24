// /admin/telegram/my-link: অ্যাডমিন শুধু নিজের Telegram ID যুক্ত করে; 2FA লাগে; একই ID দুজনের হয় না।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { admin2faCode, enableAdmin2FA } = require('../helpers/admin2fa');
const rbac = require('../../services/rbac');

async function makeUser(admin = true) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('tl');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  if (admin) {
    await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [id]);
    await rbac.assignUserRole(id, (await rbac.createRole({ name: `R-${uniqueUsername()}`, permissions: { payments_approve: true } })).key);
    await enableAdmin2FA(id);
  }
  return { agent, id, token };
}
const save = (a, value, code, extra = {}) => a.agent.post('/admin/telegram/my-link').type('form').send({ telegram_user_id: value, _csrf: a.token, ...(code ? { twofa_code: code } : {}), ...extra });
const linked = async (id) => (await pool.query('SELECT telegram_user_id t FROM users WHERE id = $1', [id])).rows[0].t;

test('যুক্ত, ভুল মান, 2FA ছাড়া, ডুপ্লিকেট, সরানো', async () => {
  const tg = String(Date.now()).slice(-10).replace(/^0/, '9');
  const a = await makeUser(); const b = await makeUser(); const user = await makeUser(false);
  await save(a, tg);
  expect(await linked(a.id)).toBeNull();
  for (const bad of ['abc', '-100123', '12', '0123456', '1e9']) await save(a, bad, await admin2faCode(a.id));
  expect(await linked(a.id)).toBeNull();
  await save(user, tg, '123456');
  expect(await linked(user.id)).toBeNull();
  await save(a, tg, await admin2faCode(a.id), { user_id: b.id, id: b.id });
  expect([await linked(a.id), await linked(b.id)]).toEqual([tg, null]);
  expect((await a.agent.get('/admin/telegram/my-link')).text).toContain(tg);
  await save(b, tg, await admin2faCode(b.id));
  expect(await linked(b.id)).toBeNull();
  const log = await pool.query(`SELECT 1 FROM audit_logs WHERE action = 'TELEGRAM_ACCOUNT_LINKED' AND actor_id = ANY($1)`, [[a.id, b.id]]);
  expect(log.rowCount).toBe(1);
});
test('ফাঁকা দিলে সংযোগ সরে, তবে 2FA কোড ছাড়া নয়', async () => {
  const a = await makeUser();
  await pool.query('UPDATE users SET telegram_user_id = $1 WHERE id = $2', [`8${Date.now()}`, a.id]);
  await save(a, '');
  expect(await linked(a.id)).not.toBeNull();
  await save(a, '', await admin2faCode(a.id));
  expect(await linked(a.id)).toBeNull();
});
