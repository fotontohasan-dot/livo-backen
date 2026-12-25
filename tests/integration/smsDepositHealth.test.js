// অ্যাডমিন পাতার "ফোনের অবস্থা": কোড কোথায় আটকে, কোন অনুমতি বাকি, অটো কেন চলছে না, কোন ডিপোজিট কেন অটো হয়নি।
const { pool } = require('../../db');
const { freshRequest, getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { enableAdmin2FA } = require('../helpers/admin2fa');
const { cleanupUsers } = require('../helpers/cleanup');
const { runAs } = require('../../services/dbContext');
const devices = require('../../services/smsDeposit/devices');
const { overview } = require('../../services/smsDeposit/health');
const h = require('../helpers/smsPhone');

const read = () => runAs('job', overview);
const CHECKS = { sms: true, phone: true, notes: true, battery: true, updates: true, unused: true, autostart: false, model: 'Test Phone 1', android: '14' };
const beat = (p, checks, over = {}) => h.call(p, 'heartbeat', { battery: 80, charging: true, app_version: '1.0.0', queue: 0, permissions_ok: true, sims: [{ id: '1', slot: 0, label: 'GP' }], checks, ...over });
const state = (steps) => Object.fromEntries(steps.map((s) => [s.key, s.state]));
const newCode = () => runAs('job', () => devices.createPairCode('Shop phone', null));
const tryCode = (code) => freshRequest().post('/wallet-callback/sms/pair').send({ code, app_version: '1.0.0' });
const ids = [];

beforeEach(async () => { await h.cleanupSms(); await pool.query('UPDATE sms_settings SET unknown_code_at = NULL'); });
afterAll(async () => { await h.cleanupSms(); await pool.query('UPDATE sms_settings SET unknown_code_at = NULL'); await cleanupUsers(ids); });

test('কোডের অবস্থা: অপেক্ষায় → ভুল → বাতিল; অচেনা কোড আলাদা; ফোন সব ক্ষেত্রে একই উত্তর পায়', async () => {
  const { code } = await newCode();
  expect((await read()).codes[0]).toMatchObject({ name: 'Shop phone', state: 'waiting' });
  const wrong = code.slice(0, -1) + (code.endsWith('A') ? 'B' : 'A');
  const first = await tryCode(wrong);
  expect((await read()).codes[0]).toMatchObject({ state: 'wrong', attempts: 1 });
  for (let i = 0; i < 4; i++) await tryCode(wrong);
  expect((await read()).codes[0]).toMatchObject({ state: 'locked', attempts: 5 });
  const right = await tryCode(code);
  expect([right.status, right.body.error]).toEqual([first.status, first.body.error]);
  expect((await read()).unknownCodeAt).toBeNull();
  await tryCode('ZZZZ-ZZZZ-ZZZZ');
  expect((await read()).unknownCodeAt).not.toBeNull();
});

test('মেয়াদ শেষে ঠিক কোড: "দেরিতে দিয়েছে", জোড়া লাগে না; নতুন কোডে লাগলে পুরনো কোডের খবর যায়', async () => {
  const { code } = await newCode();
  await pool.query("UPDATE sms_pair_codes SET expires_at = NOW() - INTERVAL '1 minute'");
  expect((await read()).codes[0].state).toBe('over');
  expect((await tryCode(code)).status).toBe(401);
  expect((await read()).codes[0].state).toBe('late');
  expect((await tryCode((await newCode()).code)).status).toBe(200);
  const o = await read();
  expect(o.codes).toEqual([]);
  expect(state(o.phones[0].steps)).toMatchObject({ contact_never: 'bad', no_number: 'bad' });
  expect(o.phones[0].ready).toBe(false);
});

test('কোন অনুমতি বন্ধ আলাদা করে দেখা যায়; সব ঠিক হলে অটো চলছে', async () => {
  const p = await h.newPhone({ mode: 'on' });
  expect((await beat(p, { ...CHECKS, sms: false, battery: false, autostart: true, evil: '<b>', model: '<i>X' }, { permissions_ok: false })).status).toBe(200);
  let ph = (await read()).phones[0];
  expect(state(ph.steps)).toMatchObject({ contact: 'ok', sms: 'bad', phone: 'ok', power: 'warn', autostart: 'look' });
  expect([ph.ready, ph.left, ph.model]).toEqual([false, 1, 'iX']);
  await beat(p, CHECKS);
  ph = (await read()).phones[0];
  expect([ph.ready, ph.left]).toEqual([true, 0]);
  await pool.query("UPDATE sms_devices SET last_seen_at = NOW() - INTERVAL '16 minutes'");
  await pool.query("UPDATE sms_accounts SET mode = 'watch', balance = NULL");
  await pool.query('DELETE FROM sms_formats');
  ph = (await read()).phones[0];
  expect(state(ph.steps).contact).toBe('bad');
  expect(state(ph.numbers[0].steps)).toMatchObject({ mode_watch: 'bad', balance: 'bad', format: 'bad' });
});

test('আগের ভার্সনের অ্যাপ (তালিকা পাঠায় না): শুধু বলা যায় কোনো একটা অনুমতি বন্ধ', async () => {
  const p = await h.newPhone();
  await beat(p, undefined, { permissions_ok: false });
  expect(state((await read()).phones[0].steps)).toMatchObject({ perms_old: 'bad' });
});

test('অটো না হওয়া ডিপোজিটের কারণ; অটো হওয়াটা তালিকায় নেই', async () => {
  const p = await h.newPhone({ mode: 'on' });
  const done = await h.newDeposit({ amount: 500 });
  await h.sms(p, { amount: 500, trx: done.trx, from: done.from });
  expect(await h.status(done.id)).toBe('approved');
  const short = await h.newDeposit({ amount: 700 });
  await h.sms(p, { amount: 600, trx: short.trx, from: short.from });
  const none = await h.newDeposit({ method: 'nagad' });
  const missed = new Map((await read()).missed.map((m) => [m.id, m]));
  expect(missed.has(done.id)).toBe(false);
  expect(missed.get(short.id)).toMatchObject({ status: 'pending', reasons: ['amount'] });
  expect(missed.get(none.id).reasons).toEqual(['not_on']);
});

test('পাতার অংশ শুধু অনুমতি থাকা অ্যাডমিন পায়; দুই ভাষায় কোনো কাঁচা কী বা {ঘর} থাকে না', async () => {
  const p = await h.newPhone({ mode: 'off' });
  await beat(p, { ...CHECKS, sms: false, phone: false, notes: false, battery: false, updates: false, unused: false, autostart: true }, { battery: 9, charging: false, queue: 3, permissions_ok: false });
  await h.newDeposit();
  const login = async () => {
    const { agent, token } = await getCsrfAgent('/register');
    const username = uniqueUsername('smsh');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    const id = (await pool.query('SELECT id FROM users WHERE username = $1', [username])).rows[0].id;
    ids.push(id);
    return { agent, id };
  };
  const status = (who) => who.agent.get('/payment/admin/sms-deposit/status').set('User-Agent', REALISTIC_UA).redirects(0);
  expect((await status(await login())).text || '').not.toContain('smsh-phone');
  const admin = await login();
  await pool.query("UPDATE users SET role = 'admin', role_key = 'super_admin' WHERE id = $1", [admin.id]);
  await enableAdmin2FA(admin.id);
  for (const lang of ['bn', 'en']) {
    await admin.agent.get('/lang/' + lang).set('User-Agent', REALISTIC_UA);
    const res = await status(admin);
    expect(res.status).toBe(200);
    expect(res.text).toContain('data-step="sms"');
    expect(res.text).not.toMatch(/>\s*sms[hrd]_\w+|\{\w+\}/);
    if (lang === 'en') expect(res.text.replace(/৳/g, '')).not.toMatch(/[\u0980-\u09FF]/);
  }
});

test('সব ধাপ ও কারণের লেখা দুই ভাষায় আছে', () => {
  const src = require('fs').readFileSync(require.resolve('../../services/smsDeposit/health'), 'utf8');
  const { REASON_TEXT } = require('../../services/smsDeposit/match');
  for (const lang of ['bn', 'en']) {
    const l = require('../../locales/' + lang + '.json');
    for (const k of [...Object.keys(REASON_TEXT), 'returned', 'mode_off', 'mode_watch', 'not_on', 'by_hand', 'soon']) expect([k, typeof l['smsr_' + k]]).toEqual([k, 'string']);
    for (const m of src.matchAll(/add\('(\w+)', '(ok|bad|warn|look)'/g)) expect([m[1], typeof l['smsh_' + m[1] + (m[2] === 'ok' ? '' : '_no')]]).toEqual([m[1], 'string']);
  }
});
