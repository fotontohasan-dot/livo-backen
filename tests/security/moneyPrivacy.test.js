// A-র ডিপোজিট, উইথড্র, অ্যাকাউন্ট ও KYC-তে চিহ্ন বসিয়ে দেখা হয়: B, অতিথি বা B-র খোলা socket কোথাও তা পায় না; A নিজে পায়।
jest.mock('express-rate-limit', () => { // এক পরিচয় থেকে শত শত অনুরোধ; সীমাগুলোর নিজের টেস্ট আলাদা
  const pass = () => (req, res, next) => next();
  return Object.assign(pass, jest.requireActual('express-rate-limit'), { rateLimit: pass, default: pass });
});
const { io: ioClient } = require('socket.io-client');
const { routes } = require('../helpers/routeInventory'); // app লোডের আগে
const { pool } = require('../../db');
const { capture, hit, register } = require('../helpers/routeIdentity');
const { getCsrfAgent, expressApp } = require('../helpers/app');
const { walletIdOf } = require('../helpers/withdrawUser');
const featureFlags = require('../../services/featureFlags');
const ACCESS = require('../fixtures/routeAccess.json');

jest.setTimeout(240000);
jest.spyOn(featureFlags, 'isEnabled').mockResolvedValue(true);
jest.spyOn(console, 'warn').mockImplementation(() => {});
jest.spyOn(console, 'error').mockImplementation(() => {});

const tag = `${process.pid}${Date.now().toString(36)}`.toUpperCase();
const TRX = `PRIVTRX${tag}`; const DOC = `PRIVDOC${tag}`; const ACCOUNT = `0179${String(Date.now()).slice(-7)}`; const NAME = `PRIVNAME${tag}`;
const MARKS = { TRX, DOC, ACCOUNT, NAME };
const found = (text) => Object.entries(MARKS).filter(([, v]) => String(text).includes(v)).map(([k]) => k);
const reads = routes.filter((r) => r.method === 'GET' && !/^\/(logout|auth|login|register|reset-password|admin|ag)(\/|$)/.test(r.path) && /^(login|public)/.test(ACCESS[r.key] || ''));

let a; let b; let guest; let ids; const sockets = [];
beforeAll(async () => {
  const [ra, rb] = [await register('mpa'), await register('mpb')];
  const card = await walletIdOf(ra.id);
  await pool.query('UPDATE bank_cards SET account_number = $2 WHERE id = $1', [card, ACCOUNT]);
  const pr = (type, amount) => pool.query('INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, account_number, status) VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id',
    [ra.id, type, 'bkash', amount, type === 'deposit' ? TRX : null, ACCOUNT, 'pending']).then((r) => r.rows[0].id);
  ids = [ra.id, Number(card), await pr('deposit', 777), await pr('withdraw', 333)];
  ids.push((await pool.query(`INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status) VALUES ($1, $2, 'nid', $3, 'pending') RETURNING id`, [ra.id, NAME, DOC])).rows[0].id);
  a = await capture(ra.agent, ra); b = await capture(rb.agent, rb); guest = await capture((await getCsrfAgent('/login')).agent);
});
afterAll(() => sockets.forEach((s) => s.close()));

async function sweep(who) {
  const out = [];
  for (const r of reads) {
    for (const id of r.path.includes(':') ? ids : [ids[0]]) {
      const res = await hit(who, r, { vars: { '*': String(id) }, query: { id, user_id: ids[0], userId: ids[0], q: ACCOUNT.slice(0, 5) } });
      const f = found(`${res.text || ''} ${JSON.stringify(res.headers)}`);
      if (f.length) out.push(`${r.key} (${id}): ${f}`);
    }
  }
  return out;
}

test('তুলনা: A নিজের তথ্য দেখতে পায়, তাই চিহ্নগুলো সত্যিই পাতায় আসে', async () => {
  const mine = (await sweep(a)).join('\n');
  expect(mine).toMatch(/payment\/history.*TRX/);
  expect(mine).toMatch(/payment\/withdraw .*ACCOUNT/);
});
test('B ও অতিথি A-র কোনো তথ্য কোথাও পায় না', async () => {
  expect(await sweep(b)).toEqual([]);
  expect(await sweep(guest)).toEqual([]);
});
test('A-র টাকা ও চ্যাটের ঘটনা B বা অতিথির socket-এ যায় না', async () => {
  const server = expressApp.httpServer; // Socket.IO যুক্ত আসল সার্ভার
  if (!server.listening) await new Promise((ok) => server.listen(0, ok));
  const open = (cookie) => new Promise((ok, no) => {
    const s = ioClient(`http://127.0.0.1:${server.address().port}`, { transports: ['websocket'], reconnection: false, extraHeaders: cookie ? { Cookie: cookie } : {} });
    const got = []; sockets.push(s); s.onAny((e, ...x) => got.push(JSON.stringify([e, ...x])));
    s.on('connect', () => ok(got)); s.on('connect_error', no);
  });
  const [ga, gb, gg] = [await open(a.cookie), await open(b.cookie), await open()];
  for (const s of sockets) { s.emit('join_user', ids[0]); s.emit('join_admin'); s.emit('joinUser', { userId: ids[0] }); }
  await new Promise((r) => setTimeout(r, 500));
  const { notifyUser } = require('../../services/notify');
  await notifyUser(ids[0], { title: NAME, message: `${TRX} ${ACCOUNT}`, type: 'success' });
  await require('../../services/notify').notifyAdmins('deposit', { title: NAME, message: `${TRX} ${ACCOUNT}` });
  for (let i = 0; i < 40 && !ga.some((x) => found(x).length); i++) await new Promise((r) => setTimeout(r, 50));
  await new Promise((r) => setTimeout(r, 400));
  expect(found(ga.join())).toEqual(expect.arrayContaining(['TRX', 'ACCOUNT', 'NAME']));
  expect(found(gb.join())).toEqual([]);
  expect(found(gg.join())).toEqual([]);
});
