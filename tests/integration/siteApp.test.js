// খেলোয়াড়দের Android অ্যাপ নামানো ও নতুন ভার্সন দেওয়া (routes/siteApp.js)
const crypto = require('crypto');
const { pool } = require('../../db');
const { freshRequest } = require('../helpers/app');
const rel = require('../../services/smsDeposit/appRelease');
const siteApp = require('../../routes/siteApp');

const ANDROID = 'Mozilla/5.0 (Linux; Android 14; SM-A155F) Chrome/130.0 Mobile Safari/537.36';
const IPHONE = 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X) Safari/604.1';
const { publicKey, privateKey } = crypto.generateKeyPairSync('ec', { namedCurve: 'P-256' });
const REAL = rel.PUBLIC_KEY;
const apk = crypto.randomBytes(200 * 1024);
const sha = (b) => crypto.createHash('sha256').update(b).digest('hex');
const publish = (version, name, signedAs = name) => freshRequest().post('/wallet-callback/sms/app-release').set({
  'Content-Type': 'application/octet-stream', 'X-App-Name': name, 'X-App-Version': String(version), 'X-App-Sha256': sha(apk),
  'X-App-Signature': crypto.sign('sha256', Buffer.from(rel.signedText(version, sha(apk), signedAs)), privateKey).toString('base64')
}).send(apk);
const get = (path, ua = ANDROID) => freshRequest().get(path).set('User-Agent', ua);
const wipe = async () => { await pool.query('DELETE FROM site_app_release'); await pool.query('DELETE FROM sms_app_release'); siteApp._reset(); };

beforeEach(async () => { await wipe(); rel.PUBLIC_KEY = publicKey.export({ type: 'spki', format: 'pem' }); });
afterAll(async () => { rel.PUBLIC_KEY = REAL; await wipe(); });

test('অ্যাপ না থাকলে APP বোতাম নিয়মের পাতায় নেয়, নামানোর লিংক থাকে না', async () => {
  for (const p of ['/app/download', '/app/bet420.apk']) expect((await get(p)).headers.location).toBe('/app/update');
  const page = await get('/app/update');
  expect(page.status).toBe(200);
  expect(page.text).not.toContain('href="/app/bet420.apk');
});
test('অ্যাপ থাকলে Android-এ চাপলেই ফাইল নামে, iPhone নিয়মের পাতা পায়', async () => {
  expect((await publish(3, 'bet420')).body.result).toBe('saved');
  expect((await get('/app/download')).headers.location).toBe('/app/bet420.apk?v=3');
  const file = await get('/app/bet420.apk').responseType('blob');
  expect([file.status, sha(file.body), file.headers['content-disposition']]).toEqual([200, sha(apk), 'attachment; filename="Bet420.apk"']);
  expect((await get('/app/download', IPHONE)).headers.location).toBe('/app/update');
  expect((await get('/app/update')).text).toContain('href="/app/bet420.apk?v=3"');
});
test('এক অ্যাপের সই আরেক অ্যাপে চলে না, অচেনা নামও না; দুই অ্যাপ আলাদা থাকে', async () => {
  expect((await publish(5, 'bet420', 'sms-bridge')).status).toBe(401);
  expect((await publish(5, 'users')).status).toBe(401);
  await publish(5, 'bet420');
  expect(await rel.latest()).toBeNull();
  expect((await rel.latest('bet420')).version).toBe(5);
});
test('নিজেদের অ্যাপের ভেতরে APP বোতাম ও Google লগইন নেই', async () => {
  const inApp = `${ANDROID} Bet420App/3`;
  expect((await get('/')).text).toContain('href="/app/download"');
  expect((await get('/', inApp)).text).not.toContain('href="/app/download"');
  expect((await get('/login')).text).toContain('href="/auth/google"');
  expect((await get('/login', inApp)).text).not.toContain('href="/auth/google"');
});
