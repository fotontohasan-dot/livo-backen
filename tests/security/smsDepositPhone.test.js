// পেমেন্ট ফোনের দরজা: জোড়া লাগানোর কোড, সই, সময়, nonce, বাতিল ফোন, CSRF ছাড়ের সীমা।
const { pool } = require('../../db');
const secretBox = require('../../utils/secretBox');
const { runAs } = require('../../services/dbContext');
const devices = require('../../services/smsDeposit/devices');
const { freshRequest } = require('../helpers/app');
const h = require('../helpers/smsPhone');

const newCode = () => runAs('job', () => devices.createPairCode('phone', null));
const pair = (code) => freshRequest().post('/wallet-callback/sms/pair').send({ code });
beforeEach(h.cleanupSms);
afterAll(h.cleanupSms);

describe('জোড়া লাগানো', () => {
  test('কোড একবারই চলে; কী ২৫৬-bit, ডাটাবেসে এনক্রিপ্ট করা, কোড শুধু ছাপ', async () => {
    const { code } = await newCode();
    const ok = await pair(code.toLowerCase());
    expect(ok.status).toBe(200);
    expect(ok.headers['cache-control']).toBe('no-store');
    expect(ok.body.key).toMatch(/^[0-9a-f]{64}$/);
    const d = (await pool.query('SELECT * FROM sms_devices')).rows[0];
    expect(d.key_enc).not.toContain(ok.body.key);
    expect(secretBox.decrypt(d.key_enc)).toBe(ok.body.key);
    expect((await pool.query('SELECT code_hash FROM sms_pair_codes')).rows[0].code_hash).not.toContain(code.replace(/-/g, ''));
    const again = await pair(code);
    expect([again.status, again.body.error, again.body.key]).toEqual([401, 'INVALID_CODE', undefined]);
  });
  test('একই কোড একসাথে ৫ বার: একটাই ফোন', async () => {
    const { code } = await newCode();
    const out = await Promise.all(Array.from({ length: 5 }, () => pair(code)));
    expect(out.filter((r) => r.status === 200)).toHaveLength(1);
    expect((await pool.query('SELECT 1 FROM sms_devices')).rowCount).toBe(1);
  });
  test('৫ বার ভুলের পরে ঠিক কোডও চলে না; মেয়াদ শেষেও না', async () => {
    const a = await newCode();
    for (let i = 0; i < 5; i++) expect((await pair(a.code.slice(0, 5) + 'AAAA-AAAA')).status).toBe(401);
    expect((await pair(a.code)).status).toBe(401);
    const b = await newCode();
    await pool.query("UPDATE sms_pair_codes SET expires_at = NOW() - INTERVAL '1 second'");
    expect((await pair(b.code)).status).toBe(401);
    expect((await pool.query('SELECT 1 FROM sms_devices')).rowCount).toBe(0);
  });
});

describe('সই', () => {
  let f; let d;
  const send = (over, name = 'event') => h.call(f, name, h.event(f, h.receiveText(f, { amount: 500, trx: d.trx, from: d.from, balance: 1501 })), over);
  beforeEach(async () => { f = await h.newPhone(); d = await h.newDeposit(); });
  const refused = async (res) => {
    expect([res.status, res.body.error]).toEqual([401, 'UNAUTHORIZED']);
    expect(await h.record(d.trx)).toBeUndefined();
    expect(await h.status(d.id)).toBe('pending');
  };
  test('ভুল কী, বদলানো body, অন্য পথের সই, ফাঁকা সই', async () => {
    await refused(await send({ key: 'ab'.repeat(32) }));
    await refused(await send({ signBody: '{}' }));
    await refused(await send({ signPath: '/wallet-callback/sms/heartbeat' }));
    await refused(await send({ sig: 'zz' }));
    await refused(await freshRequest().post('/wallet-callback/sms/event').send({ a: 1 }));
  });
  test('৫ মিনিটের বাইরের সময়, আগে বা পরে', async () => {
    await refused(await send({ ts: Date.now() - 5 * 60 * 1000 - 2000 }));
    await refused(await send({ ts: Date.now() + 5 * 60 * 1000 + 5000 }));
  });
  test('একই nonce দ্বিতীয়বার আটকায়; ভুল সইয়ে nonce জমা হয় না', async () => {
    const nonce = 'n'.repeat(24);
    await refused(await send({ nonce, key: 'ab'.repeat(32) }));
    expect((await h.call(f, 'heartbeat', { sims: [{ id: '1', slot: 0 }] }, { nonce })).status).toBe(200);
    await refused(await send({ nonce }));
  });
  test('বাতিল ফোন: কী মুছে যায়, সব অনুরোধ আটকায়, নাম্বারের অটো বন্ধ', async () => {
    await runAs('job', () => devices.revoke(f.deviceId, null));
    await refused(await send());
    expect((await pool.query('SELECT key_enc, status FROM sms_devices')).rows[0]).toEqual({ key_enc: null, status: 'revoked' });
    expect((await h.account(f)).mode).toBe('off');
  });
  test('ঠিক সই চলে, উত্তরে মিলের ফল বা কারণ থাকে না', async () => {
    const res = await send();
    expect(res.status).toBe(200);
    expect(Object.keys(res.body).sort()).toEqual(['outcome', 'serverTime', 'success']);
  });
  test('৮ KB-র বড় body আটকায়', async () => {
    expect((await h.call(f, 'event', { body: 'x'.repeat(9000) })).status).toBe(413);
  });
});

test('ফোনের অ্যাপ থেকে ব্যালেন্স: নিজের নাম্বারে বসে, heartbeat-এ দেখা যায়, অডিট ও Telegram; অন্য ফোনের নাম্বার, ভুল সই বা ভুল লেখায় নয়', async () => {
  const [f, other] = [await h.newPhone(), await h.newPhone()];
  const beat = async (x) => (await h.call(x, 'heartbeat', { sims: [{ id: '1', slot: 0 }] })).body.accounts;
  expect(await beat(f)).toEqual([{ id: f.accountId, name: `বিকাশ পার্সোনাল …${f.number.slice(-4)}`, balance: '1001.00', mismatch: false }]);
  const set = (x, account_id, balance, over) => h.call(x, 'balance', { account_id, balance }, over);
  expect((await set(f, f.accountId, '2500.75')).status).toBe(200);
  expect((await beat(f))[0].balance).toBe('2500.75');
  const log = (await pool.query("SELECT details FROM audit_logs WHERE action = 'SMS_ACCOUNT_BALANCE_PHONE' ORDER BY id DESC LIMIT 1")).rows[0].details;
  expect(log).toMatchObject({ before: '1001.00', after: '2500.75', deviceId: f.deviceId });
  expect((await pool.query("SELECT 1 FROM sms_alerts WHERE key LIKE $1", [`balance:${f.accountId}:%`])).rowCount).toBe(1);
  for (const [who, id, value] of [[other, f.accountId, '1'], [f, other.accountId, '1'], [f, f.accountId, '-1'], [f, f.accountId, '1e5'], [f, f.accountId, 5], [f, 'x', '5']]) expect((await set(who, id, value)).status).toBe(400);
  expect((await set(f, f.accountId, '9', { key: 'ab'.repeat(32) })).status).toBe(401);
  expect((await beat(f))[0].balance).toBe('2500.75'); expect((await beat(other))[0].balance).toBe('1001.00');
  // বসানোর পরের প্রথম SMS-এ অটো নয়, তারপর চলে
  f.balance = 2500.75;
  const [a, b] = [await h.newDeposit(), await h.newDeposit()];
  await h.sms(f, { amount: 500, trx: a.trx, from: a.from }); expect(await h.status(a.id)).toBe('pending');
  await h.sms(f, { amount: 500, trx: b.trx, from: b.from }); expect(await h.status(b.id)).toBe('approved');
});

describe('অ্যাপের নতুন ভার্সন', () => {
  const crypto = require('crypto');
  const rel = require('../../services/smsDeposit/appRelease');
  const { publicKey, privateKey } = crypto.generateKeyPairSync('ec', { namedCurve: 'P-256' });
  const REAL = rel.PUBLIC_KEY;
  const sha = (b) => crypto.createHash('sha256').update(b).digest('hex');
  const publish = (version, apk, { key = privateKey, sha256 = sha(apk), sign = rel.signedText(version, sha256) } = {}) => freshRequest().post('/wallet-callback/sms/app-release')
    .set({ 'Content-Type': 'application/octet-stream', 'X-App-Version': String(version), 'X-App-Sha256': sha256, 'X-App-Signature': crypto.sign('sha256', Buffer.from(sign), key).toString('base64') }).send(apk);
  const download = (f) => h.call(f, 'app', {}, { binary: true });
  const saved = async () => (await pool.query('SELECT version FROM sms_app_release')).rows.map((r) => r.version);
  const apk = crypto.randomBytes(300 * 1024); // সাধারণ ৮ KB সীমার চেয়ে বড়
  const wipe = () => pool.query('DELETE FROM sms_app_release');
  beforeEach(async () => { await wipe(); rel.PUBLIC_KEY = publicKey.export({ type: 'spki', format: 'pem' }); });
  afterAll(async () => { rel.PUBLIC_KEY = REAL; await wipe(); });

  test('সই ঠিক হলে জমা হয়; ফোন heartbeat-এ খবর পায় ও হুবহু একই ফাইল নামায়', async () => {
    const f = await h.newPhone();
    const beat = async () => (await h.call(f, 'heartbeat', { sims: [{ id: '1', slot: 0 }] })).body.app;
    expect(await beat()).toBeNull();
    expect((await download(f)).status).toBe(404);
    expect((await publish(12, apk)).body.result).toBe('saved');
    expect(await beat()).toEqual({ version: 12, sha256: sha(apk), size: apk.length });
    const got = await download(f);
    expect([got.status, sha(got.body)]).toEqual([200, sha(apk)]);
  });
  test('অন্য চাবি, অন্য ভার্সন বা ফাইলের সই, বদলানো ফাইল: কিছুই জমা হয় না', async () => {
    const other = crypto.generateKeyPairSync('ec', { namedCurve: 'P-256' }).privateKey;
    expect((await publish(12, apk, { key: other })).status).toBe(401);
    expect((await publish(13, apk, { sign: rel.signedText(12, sha(apk)) })).status).toBe(401);
    expect((await publish(12, apk, { sha256: sha('x') })).status).toBe(400);
    expect((await freshRequest().post('/wallet-callback/sms/app-release').send({ a: 1 })).status).toBe(401);
    rel.PUBLIC_KEY = REAL;
    expect((await publish(12, apk)).status).toBe(401);
    expect(await saved()).toEqual([]);
  });
  test('পুরনো বা একই ভার্সন নতুনটাকে সরাতে পারে না', async () => {
    await publish(12, apk);
    for (const v of [11, 12]) expect((await publish(v, Buffer.from('old'))).body.result).toBe('old');
    expect(await saved()).toEqual([12]);
    expect((await publish(13, Buffer.from('new'))).body.result).toBe('saved');
    expect(await saved()).toEqual([13]);
  });
  test('জোড়া না লাগানো বা বাতিল ফোন ফাইল পায় না', async () => {
    const f = await h.newPhone(); await publish(12, apk);
    expect((await freshRequest().post('/wallet-callback/sms/app').send({})).status).toBe(401);
    await runAs('job', () => devices.revoke(f.deviceId, null));
    expect((await download(f)).status).toBe(401);
  });
});

test('CSRF ছাড় শুধু তিনটা ঠিক পথে', () => {
  const src = require('fs').readFileSync(require.resolve('../../middleware/csrf'), 'utf8');
  expect([...src.matchAll(/^\s*'([^']*sms[^']*)'/gm)].map((m) => m[1]).sort()).toEqual(['/wallet-callback/sms/event', '/wallet-callback/sms/heartbeat', '/wallet-callback/sms/pair']);
});
