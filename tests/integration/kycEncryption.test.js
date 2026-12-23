// KYC নম্বর ও জন্মতারিখ at-rest এনক্রিপশন: নতুন জমা, দুই রকম সারি পড়া, ভুল কী, ব্যাচ বোতাম।
process.env.FIREWALL_URL_SCAN = 'false';
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, REALISTIC_UA } = require('../helpers/app');
const { admin2faCode, enableAdmin2FA } = require('../helpers/admin2fa');
const rbac = require('../../services/rbac');
const kycCrypto = require('../../utils/kycCrypto');
const kycEncryption = require('../../services/kycEncryption');

const KEY_A = 'kyc-test-key-A-'.padEnd(40, 'a');
const KEY_B = 'kyc-test-key-B-'.padEnd(40, 'b');
const DOB = '1990-05-17';
let seq = 0;
const docNo = () => `TESTDOC${Date.now()}${++seq}`;
const row = async (userId) => (await pool.query('SELECT *, date_of_birth::text AS dob FROM kyc_requests WHERE user_id = $1 ORDER BY id DESC LIMIT 1', [userId])).rows[0];
const useKey = (k) => { if (k) process.env.KYC_ENCRYPTION_KEY = k; else delete process.env.KYC_ENCRYPTION_KEY; };

async function register(role) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('kye');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const id = (await pool.query('UPDATE users SET role = $2 WHERE username = $1 RETURNING id', [username, role || 'user'])).rows[0].id;
  return { agent, id, username, token };
}
async function makeAdmin(permissions) {
  const a = await register('admin');
  if (permissions) await rbac.assignUserRole(a.id, (await rbac.createRole({ name: `R-${uniqueUsername()}`, permissions })).key);
  else await rbac.assignUserRole(a.id, 'super_admin');
  await enableAdmin2FA(a.id);
  return a;
}
const submit = async (u, number) => {
  const token = extractCsrfToken((await u.agent.get('/extra/kyc')).text);
  return u.agent.post('/extra/kyc').set('User-Agent', REALISTIC_UA).type('form')
    .send({ full_name: 'Test Person', document_type: 'NID', document_number: number, date_of_birth: DOB, _csrf: token });
};
const plainRow = async (number, dob = DOB) => {
  const id = (await pool.query(`INSERT INTO users (username, phone, password) VALUES ($1,$2,'x') RETURNING id`, [uniqueUsername('kyp'), uniquePhone()])).rows[0].id;
  await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_number, date_of_birth, status) VALUES ($1,'Test Person',$2,$3,'approved')`, [id, number, dob]);
  return id;
};
const press = (a, code) => a.agent.post('/admin/settings/kyc-encrypt').type('form').send({ _csrf: a.token, ...(code ? { twofa_code: code } : {}) });

beforeAll(() => pool.query('DELETE FROM kyc_requests'));
beforeEach(() => useKey(KEY_A));
afterAll(async () => { useKey(null); await pool.query('DELETE FROM kyc_requests'); });

test('কী থাকলে নতুন জমা এনক্রিপ্ট হয়ে বসে; ইউজার ও অ্যাডমিন ঠিকই পড়ে, তালিকায় শেষ ৪', async () => {
  const u = await register();
  const number = docNo();
  await submit(u, number);
  const r = await row(u.id);
  expect(r).toMatchObject({ document_number: null, dob: null, document_number_last4: number.slice(-4), enc_key_version: kycCrypto.keyVersion() });
  expect(JSON.stringify(r)).not.toContain(number);
  expect(JSON.stringify(r)).not.toContain(DOB);
  expect((await u.agent.get('/extra/kyc')).text).toContain(number);

  const a = await makeAdmin({ kyc_view: true });
  const list = (await a.agent.get('/admin/kyc')).text;
  expect(list).not.toContain(number);
  expect(list).toContain(`••••${number.slice(-4)}`);
  expect(list).toContain('••••-05-17');
  const detail = (await a.agent.get(`/admin/kyc/${r.id}`)).text;
  expect(detail).toContain(number);
  expect(detail).toContain(DOB);
});

test.each([['নেই', null], ['ছোট (৩১ অক্ষর)', 'x'.repeat(31)]])('কী %s: আজকের মতো সাধারণ কলামে বসে ও পড়া যায়', async (_n, key) => {
  useKey(key);
  const u = await register();
  const number = docNo();
  await submit(u, number);
  expect(await row(u.id)).toMatchObject({ document_number: number, dob: DOB, document_number_enc: null, date_of_birth_enc: null, enc_key_version: null });
  expect((await u.agent.get('/extra/kyc')).text).toContain(number);
});

test('ভুল কী বা কী হারালে: মান দেখায় না, পেজ ভাঙে না, লগে কিছু যায় না', async () => {
  const u = await register();
  const number = docNo();
  await submit(u, number);
  const { id } = await row(u.id);
  const a = await makeAdmin({ kyc_view: true });
  const logged = [];
  const spies = ['log', 'warn', 'error'].map((m) => jest.spyOn(console, m).mockImplementation((...x) => logged.push(x.join(' '))));
  for (const key of [KEY_B, null]) {
    useKey(key);
    const detail = await a.agent.get(`/admin/kyc/${id}`);
    expect(detail.status).toBe(200);
    expect(detail.text).toContain('data-kyc-undecryptable');
    expect(detail.text).toContain(`••••${number.slice(-4)}`);
    expect(detail.text).not.toContain(number);
    expect((await a.agent.get('/admin/kyc')).status).toBe(200);
    const own = await u.agent.get('/extra/kyc');
    expect(own.status).toBe(200);
    expect(own.text).not.toContain(number);
  }
  spies.forEach((s) => s.mockRestore());
  expect(logged.join('\n')).not.toContain(number);
});

test('এক ইউজারের এনক্রিপ্ট করা মান অন্য ইউজারের সারিতে খোলে না', () => {
  const c = kycCrypto.toColumns({ userId: 1, documentNumber: 'ABC123456', birthDate: DOB });
  expect(kycCrypto.readRow({ ...c, user_id: 1 })).toMatchObject({ document_number: 'ABC123456', date_of_birth: DOB, kyc_undecryptable: false });
  expect(kycCrypto.readRow({ ...c, user_id: 2 })).toMatchObject({ document_number: null, date_of_birth: null, kyc_undecryptable: true });
  expect(kycCrypto.toColumns({ userId: 1, documentNumber: '123', birthDate: null }).document_number_last4).toBeNull();
});

describe('ব্যাচ বোতাম', () => {
  test('settings_edit ও 2FA ছাড়া চলে না', async () => {
    const id = await plainRow(docNo());
    const weak = await makeAdmin({ kyc_view: true });
    await press(weak, await admin2faCode(weak.id));
    const a = await makeAdmin({ settings_edit: true, settings_view: true });
    await press(a);
    await press(a, '000000');
    expect((await row(id)).document_number).not.toBeNull();
  });

  test('২০০ করে এগোয়, আবার চাপলে কিছু নষ্ট হয় না, অডিটে শুধু সংখ্যা', async () => {
    await pool.query('DELETE FROM kyc_requests');
    const number = docNo();
    const first = await plainRow(number);
    const noDob = await plainRow(docNo(), null);
    await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_number, date_of_birth, status)
      SELECT $1, 'Test Person', 'BULK' || g, '1985-01-02', 'rejected' FROM generate_series(1, 248) g`, [first]);
    const a = await makeAdmin();
    const page = (await a.agent.get('/admin/settings')).text;
    expect(page).toContain('data-kyc-encrypt');

    await press(a, await admin2faCode(a.id));
    expect(await kycEncryption.counts()).toMatchObject({ total: 250, plain: 50, encrypted: 200 });
    expect(await kycEncryption.encryptBatch()).toEqual({ ok: true, done: 50, remaining: 0 });
    const before = (await pool.query('SELECT md5(string_agg(document_number_enc, id::text ORDER BY id)) h FROM kyc_requests')).rows[0].h;
    expect(await kycEncryption.encryptBatch()).toEqual({ ok: true, done: 0, remaining: 0 });
    expect((await pool.query('SELECT md5(string_agg(document_number_enc, id::text ORDER BY id)) h FROM kyc_requests')).rows[0].h).toBe(before);

    const all = (await pool.query(`SELECT ${kycCrypto.columns('k')} FROM kyc_requests k ORDER BY id`)).rows.map(kycCrypto.readRow);
    expect(all[0]).toMatchObject({ document_number: number, date_of_birth: DOB });
    expect(all[249]).toMatchObject({ document_number: 'BULK248', date_of_birth: '1985-01-02' });
    expect(all.find((r) => r.user_id === noDob)).toMatchObject({ date_of_birth: null, kyc_undecryptable: false });

    const audit = (await pool.query(`SELECT * FROM audit_logs WHERE action = 'KYC_ENCRYPT_BATCH' AND actor_id = $1`, [a.id])).rows;
    expect(audit).toHaveLength(1);
    expect(JSON.stringify(audit)).toMatch(/"done":\s*200/);
    expect(JSON.stringify(audit)).not.toContain(number);
  });

  test('একসাথে দুই চাপ: কোনো সারি দুইবার বা ভুলভাবে লেখা হয় না', async () => {
    await pool.query('DELETE FROM kyc_requests');
    const id = await plainRow('PAR0');
    await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_number, status) SELECT $1, 'T', 'PAR' || g, 'rejected' FROM generate_series(1, 99) g`, [id]);
    const out = await Promise.all([1, 2, 3, 4].map(() => kycEncryption.encryptBatch({ limit: 30 })));
    expect(out.reduce((s, o) => s + o.done, 0)).toBe(100);
    const all = (await pool.query(`SELECT ${kycCrypto.columns('k')} FROM kyc_requests k ORDER BY id`)).rows.map(kycCrypto.readRow);
    expect(all.map((r) => r.document_number)).toEqual(Array.from({ length: 100 }, (_, i) => `PAR${i}`));
  });

  test('কী না থাকলে বা অন্য কী-র সারি থাকলে কিছু বদলায় না', async () => {
    const id = await plainRow(docNo());
    useKey(null);
    expect(await kycEncryption.encryptBatch()).toEqual({ ok: false, reason: 'no_key', done: 0 });
    useKey(KEY_B);
    expect(await kycEncryption.encryptBatch()).toEqual({ ok: false, reason: 'other_key', done: 0 });
    expect((await row(id)).document_number).not.toBeNull();
  });
});

test('স্টার্টআপ সতর্কতা: কী না থাকলে বা ছোট হলে warning, কখনো error নয়', () => {
  const { validateEnv } = require('../../services/envValidator');
  const env = process.env.NODE_ENV;
  process.env.NODE_ENV = 'production';
  try {
    for (const [key, warns] of [[null, true], ['short', true], [KEY_A, false]]) {
      useKey(key);
      const { errors, warnings } = validateEnv();
      expect(errors.some((e) => e.includes('KYC_ENCRYPTION_KEY'))).toBe(false);
      expect(warnings.some((w) => w.includes('KYC_ENCRYPTION_KEY'))).toBe(warns);
    }
  } finally { process.env.NODE_ENV = env; }
});
