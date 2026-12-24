// অ্যাডমিনের SMS ডিপোজিট পাতা: চালু ও টাকার বদলে 2FA, বন্ধ করতে নয়; অডিট; পেমেন্ট পাতায় মিলের ফল; ইউজারের আসল জমা।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, extractCsrfToken } = require('../helpers/app');
const { enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const { cleanupUsers } = require('../helpers/cleanup');
const h = require('../helpers/smsPhone');

const PAGE = '/payment/admin/sms-deposit';
const ids = [];
async function login(admin) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('smsadm');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query(admin ? "UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE username = $1 RETURNING id" : 'SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
  ids.push(id);
  if (admin) await enableAdmin2FA(id);
  return { agent, id, username };
}
let a; let f;
const page = async (path = PAGE) => (await a.agent.get(path).set('User-Agent', REALISTIC_UA)).text;
/** code: true = ঠিক 2FA কোড, নইলে যা দেওয়া হয় */
async function post(path, body = {}, code = null) {
  const _csrf = extractCsrfToken(await page());
  return a.agent.post(PAGE + path).set('User-Agent', REALISTIC_UA).type('form').send({ ...body, _csrf, ...(code ? { twofa_code: code === true ? await admin2faCode(a.id) : code } : {}) });
}
const audits = async (action) => (await pool.query('SELECT details FROM audit_logs WHERE action = $1 AND actor_id = $2', [action, a.id])).rows;
beforeAll(async () => { a = await login(true); });
beforeEach(async () => { await h.cleanupSms(); f = await h.newPhone({ mode: 'off' }); });
afterAll(async () => { await h.cleanupSms(); await cleanupUsers(ids); });

test('2FA ছাড়া বা ভুল কোডে কোনো সংবেদনশীল বদল হয় না', async () => {
  await pool.query(`UPDATE sms_devices SET sims = '[{"id":"1","slot":0}]'`); // SIM চেনা থাকে, তাই নাম্বার জোড়া আটকায় শুধু 2FA
  const main = a; a = await login(true); // ভুল কোডে এই অ্যাডমিন সাময়িক আটকাতে পারে
  const before = JSON.stringify([await h.account(f), (await pool.query('SELECT * FROM sms_settings')).rows]);
  const calls = [['/pair-code', { device_name: 'x' }], [`/accounts/${f.accountId}/mode`, { mode: 'on' }], [`/accounts/${f.accountId}/balance`, { balance: '9' }],
    ['/limits', { max_per_deposit: '9', max_user_day: '9', max_total_day: '9' }], ['/senders', { senders_bkash: 'Evil' }], ['/accounts', { sim: `${f.deviceId}|1`, payment_method_id: f.methodId }]];
  for (const [p, b] of calls) for (const code of [null, '000000']) await post(p, b, code);
  await pool.query('DELETE FROM sms_formats');
  await post('/formats/confirm', { format_key: 'bkash.receive', record_id: 1 });
  expect(JSON.stringify([await h.account(f), (await pool.query('SELECT * FROM sms_settings')).rows])).toBe(before);
  expect((await pool.query('SELECT 1 FROM sms_formats')).rowCount).toBe(0);
  expect((await pool.query('SELECT 1 FROM sms_pair_codes WHERE used_at IS NULL')).rowCount).toBe(0);
  a = main;
});
test('2FA সহ: চালু, ব্যালেন্স, সীমা, sender, ফরম্যাট; অডিটে আগের ও পরের মান', async () => {
  await post(`/accounts/${f.accountId}/mode`, { mode: 'on' }, true);
  expect((await h.account(f)).mode).toBe('on');
  expect((await audits('SMS_ACCOUNT_MODE')).at(-1).details).toMatchObject({ before: 'off', after: 'on', secondFactor: 'totp' });
  await post(`/accounts/${f.accountId}/balance`, { balance: '4321.50' }, true);
  expect(await h.account(f)).toMatchObject({ balance: '4321.50', links: 0 });
  await post(`/accounts/${f.accountId}/balance`, { balance: '-5' }, true);
  expect((await h.account(f)).balance).toBe('4321.50');
  await post('/limits', { max_per_deposit: '3000', max_user_day: '9000', max_total_day: '50000' }, true);
  await post('/senders', { senders_bkash: 'bKash, bKash2', senders_nagad: 'NAGAD', senders_rocket: '16216', senders_upay: 'upay' }, true);
  await post('/senders', { senders_bkash: '01700000001' }, true); // ফোন নাম্বার sender হতে পারে না
  const s = (await pool.query('SELECT * FROM sms_settings')).rows[0];
  expect(Number(s.max_per_deposit)).toBe(3000); expect(s.senders.bkash).toEqual(['bKash', 'bKash2']);
  await pool.query("DELETE FROM sms_formats WHERE format_key = 'bkash.receive'");
  const rec = (await pool.query("SELECT id FROM sms_records WHERE format_key = 'bkash.receive'")).rows[0];
  await post('/formats/confirm', { format_key: 'bkash.send_money', record_id: rec.id }, true); // অন্য ফরম্যাটের SMS দিয়ে নয়
  await post('/formats/confirm', { format_key: 'bkash.receive', record_id: rec.id }, true);
  expect((await pool.query("SELECT record_id FROM sms_formats WHERE format_key = 'bkash.receive'")).rows[0].record_id).toBe(rec.id);
  await pool.query("UPDATE sms_settings SET senders = jsonb_set(senders, '{bkash}', '[\"bKash\"]')");
});
test('বন্ধ করতে 2FA লাগে না: এক নাম্বার, সব একসাথে, ফোন বাতিল', async () => {
  const on = () => pool.query("UPDATE sms_accounts SET mode = 'on'");
  await on(); await post(`/accounts/${f.accountId}/off`); expect((await h.account(f)).mode).toBe('off');
  await on(); await post('/stop-all'); expect((await h.account(f)).mode).toBe('off');
  expect((await audits('SMS_AUTO_STOP_ALL')).at(-1).details.stopped).toBe(1);
  await on(); await post(`/devices/${f.deviceId}/revoke`); expect((await h.account(f)).mode).toBe('off');
});
test('ব্যালেন্স না বসালে চালু হয় না; আবার জুড়লে অটো বন্ধ ও ব্যালেন্স মোছে', async () => {
  await h.call(f, 'heartbeat', { sims: [{ id: '1', slot: 0, label: 'GP' }, { id: '2', slot: 1 }] });
  await pool.query("UPDATE sms_accounts SET mode = 'on'");
  await post('/accounts', { sim: `${f.deviceId}|2`, payment_method_id: f.methodId }, true);
  expect(await h.account(f)).toMatchObject({ sim_id: '2', mode: 'off', balance: null });
  await post(`/accounts/${f.accountId}/mode`, { mode: 'on' }, true);
  expect((await h.account(f)).mode).toBe('off');
});
test('কোড শুধু ওই উত্তরেই দেখা যায়, অডিটে নেই; পাতায় মূল লেখা ও পড়া তথ্য পাশাপাশি', async () => {
  const res = await post('/pair-code', { device_name: 'দোকানের ফোন' }, true);
  const code = /<strong class="u-mono">([A-Z0-9-]{14})<\/strong>/.exec(res.text)[1];
  expect(res.headers['cache-control']).toBe('no-store');
  const html = await page();
  expect(html).not.toContain(code);
  expect(JSON.stringify(await audits('SMS_PAIR_CODE_CREATED'))).not.toContain(code);
  expect(html).toContain('You have received Tk 1.00 from 01700000001');
  expect(html).toContain('bkash.receive');
  await h.call(f, 'event', h.event(f, '<img src=x onerror=1> strange'));
  expect(await page()).not.toContain('<img src=x');
});
test('পেমেন্ট পাতা ও JSON-এ মিলের ফল; সাধারণ ইউজার পাতা পায় না', async () => {
  const d = await h.newDeposit(); await h.sms(f, { amount: 499, trx: d.trx, from: d.from });
  const json = (await a.agent.get('/payment/admin/payments?tab=deposit&format=json').set('User-Agent', REALISTIC_UA)).body.requests.find((r) => r.id === d.id);
  expect(json.sms.ok).toBe(false);
  expect(json.sms.checks.filter((c) => !c.ok)).toHaveLength(1);
  expect(await page('/payment/admin/payments')).toContain('smsd-checks');
  const u = await login(false);
  expect((await u.agent.get(PAGE).set('User-Agent', REALISTIC_UA)).status).not.toBe(200);
});
test('ইউজারের ফর্ম দিয়ে জমা: SMS আগে থাকলে সাথে সাথে অ্যাপ্রুভ, না মিললে সাধারণ বার্তা, কারণ নেই', async () => {
  await pool.query("UPDATE sms_accounts SET mode = 'on'");
  const u = await login(false);
  const submit = async (body) => {
    const _csrf = extractCsrfToken((await u.agent.get('/payment/deposit').set('User-Agent', REALISTIC_UA)).text);
    const res = await u.agent.post('/payment/deposit').set('User-Agent', REALISTIC_UA).type('form').send({ method: 'bkash', want_bonus: 'no', _csrf, ...body });
    expect(res.headers.location).toBe('/payment/history');
    return (await u.agent.get('/payment/history').set('User-Agent', REALISTIC_UA)).text;
  };
  const [ok, bad] = [h.rnd(), h.rnd()]; const [n1, n2] = [uniquePhone(), uniquePhone()];
  await h.sms(f, { amount: 500, trx: ok, from: n1 }); await h.sms(f, { amount: 501, trx: bad, from: n2 });
  await submit({ amount: '500', transaction_id: ok, account_number: n1 });
  const html = await submit({ amount: '500', transaction_id: bad, account_number: n2 });
  const st = async (t) => (await pool.query("SELECT status FROM payment_requests WHERE trx_key = $1", [t])).rows[0].status;
  expect([await st(ok), await st(bad)]).toEqual(['approved', 'pending']);
  expect(await h.coins(u.id)).toBeGreaterThanOrEqual(500);
  expect(html).not.toMatch(/অটো হয়নি|মেলেনি/);
});
test('মার্চেন্ট নাম্বার: সেবা ও ডাটাবেস নেয়, ডিপোজিট পাতায় টাইল আছে', async () => {
  const pm = require('../../services/paymentMethods');
  expect(pm.ACCOUNT_TYPES).toContain('merchant');
  const m = (await pool.query('SELECT * FROM payment_methods WHERE id = $1', [f.methodId])).rows[0];
  await pm.update(m.id, { method: m.method, accountNumber: m.account_number, accountType: 'merchant', status: 'active' }, a.id);
  const u = await login(false);
  const html = (await u.agent.get('/payment/deposit').set('User-Agent', REALISTIC_UA)).text;
  expect(html).toMatch(/data-method="bkash" data-type="merchant"/);
  expect(html).toContain('"accountType":"merchant"');
});
