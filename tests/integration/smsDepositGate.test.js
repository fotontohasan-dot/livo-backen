// ছদ্মবেশী অনুবাদ অ্যাপের গেট পিন: অ্যাডমিন সেট করে (2FA), হ্যাশ জমা হয়, অ্যাপের pair/heartbeat-এ হ্যাশ যায়, প্লেইন পিন কোথাও নয়।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA, freshRequest, extractCsrfToken } = require('../helpers/app');
const { enableAdmin2FA, admin2faCode } = require('../helpers/admin2fa');
const { cleanupUsers } = require('../helpers/cleanup');
const { runAs } = require('../../services/dbContext');
const devices = require('../../services/smsDeposit/devices');
const config = require('../../services/smsDeposit/config');
const h = require('../helpers/smsPhone');

const PAGE = '/payment/admin/sms-deposit';
const ids = [];
async function admin() {
  const { agent, token } = await getCsrfAgent('/register');
  const u = uniqueUsername('gate');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username: u, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query("UPDATE users SET role='admin', role_key='super_admin' WHERE username=$1 RETURNING id", [u])).rows[0].id;
  ids.push(id); await enableAdmin2FA(id);
  return { agent, id };
}
const page = (a) => a.agent.get(PAGE).set('User-Agent', REALISTIC_UA).then((r) => r.text);
async function setPin(a, pin, code) {
  const _csrf = extractCsrfToken(await page(a));
  return a.agent.post(PAGE + '/gate-pin').set('User-Agent', REALISTIC_UA).type('form').send({ pin, _csrf, ...(code ? { twofa_code: code === true ? await admin2faCode(a.id) : code } : {}) });
}
beforeEach(async () => { await h.cleanupSms(); await pool.query('UPDATE sms_settings SET gate_pin_hash = NULL'); });
afterAll(async () => { await h.cleanupSms(); await pool.query('UPDATE sms_settings SET gate_pin_hash = NULL'); await cleanupUsers(ids); });

test('2FA ছাড়া বা ভুল কোডে পিন বসে না; সঠিক 2FA-তে হ্যাশ বসে, প্লেইন পিন কোথাও নেই', async () => {
  const a = await admin();
  for (const code of [null, '000000']) await setPin(a, '246813', code);
  expect(await config.getGatePinHash()).toBeNull();
  await setPin(a, '246813', true);
  expect(await config.getGatePinHash()).toBe(config.gatePinHash('246813'));
  const log = (await pool.query("SELECT details FROM audit_logs WHERE action='SMS_GATE_PIN_SET' AND actor_id=$1 ORDER BY id DESC LIMIT 1", [a.id])).rows[0];
  expect(JSON.stringify(log.details)).not.toContain('246813');
});

test('ভুল দৈর্ঘ্যের পিন বাতিল', async () => {
  const a = await admin();
  for (const bad of ['123', '123456789', '12a456', '']) await setPin(a, bad, true);
  expect(await config.getGatePinHash()).toBeNull();
});

test('অ্যাপের pair ও heartbeat উত্তরে gate_pin হ্যাশ যায় (সেট থাকলে)', async () => {
  await runAs('job', () => config.setGatePin('778899', null));
  const { code } = await runAs('job', () => devices.createPairCode('phone', null));
  const paired = await freshRequest().post('/wallet-callback/sms/pair').send({ code, app_version: '1.0.0' });
  expect(paired.body.gate_pin).toBe(config.gatePinHash('778899'));
  const phone = await h.newPhone({ mode: 'off' });
  const hb = await h.call(phone, 'heartbeat', { battery: 80, charging: true, app_version: '1.0.0', queue: 0, permissions_ok: true, sims: [{ id: '1', slot: 0 }] });
  expect(hb.body.gate_pin).toBe(config.gatePinHash('778899'));
});

test('পিন সেট না থাকলে gate_pin যায় না (অ্যাপের ডিফল্ট চলে)', async () => {
  const { code } = await runAs('job', () => devices.createPairCode('phone', null));
  const paired = await freshRequest().post('/wallet-callback/sms/pair').send({ code, app_version: '1.0.0' });
  expect(paired.body.gate_pin == null || paired.body.gate_pin === '').toBe(true);
});
