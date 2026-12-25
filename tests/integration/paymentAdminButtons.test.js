// /payment/admin/payments-এর অনুমোদন/বাতিল বাটন: পাতার আসল স্ক্রিপ্ট-ক্রমে চাপলে সত্যিই অনুরোধ যায়, আর সার্ভার JSON-এ ফল জানায়।
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('jsdom');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { confirmAdmin2FA } = require('../helpers/admin2fa');

const PUBLIC = path.join(__dirname, '..', '..', 'public');
const PAGE = '/payment/admin/payments?tab=';
let agent; let userId; let token;
beforeAll(async () => {
  const reg = await getCsrfAgent('/register'); agent = reg.agent; const username = uniqueUsername('pab');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: reg.token });
  const id = (await pool.query("UPDATE users SET role='admin', role_key='super_admin' WHERE username=$1 RETURNING id", [username])).rows[0].id;
  await confirmAdmin2FA(agent, id);
  token = (await agent.get('/csrf-token')).body.token;
  userId = (await pool.query("INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',1000) RETURNING id", [uniqueUsername('pau'), uniquePhone()])).rows[0].id;
});
const make = async (type) => (await pool.query(
  "INSERT INTO payment_requests (user_id, type, method, amount, status, transaction_id) VALUES ($1,$2,'bkash',500,'pending',$3) RETURNING id",
  [userId, type, `T${Date.now()}${Math.random().toString(36).slice(2, 6)}`])).rows[0].id;
const status = async (id) => (await pool.query('SELECT status FROM payment_requests WHERE id = $1', [id])).rows[0].status;
const coins = async () => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [userId])).rows[0].coins);

test.each([['deposit', 'approve'], ['deposit', 'reject'], ['withdraw', 'approve'], ['withdraw', 'reject']])('%s %s: বাটন চাপলে নিশ্চিতকরণ, তারপর অনুরোধ', async (type, action) => {
  const id = await make(type);
  let html = (await agent.get(PAGE + type).set('User-Agent', REALISTIC_UA)).text;
  // স্থানীয় স্ক্রিপ্টগুলো পাতার নিজের ক্রমেই, ফাইলের লেখা বসিয়ে
  html = html.replace(/<script src="(\/js\/[^"?]+)[^"]*"[^>]*><\/script>/g, (m, src) => (/(payment-admin|admin-ui)\.js$/.test(src)
    ? `<script>${fs.readFileSync(path.join(PUBLIC, src), 'utf8').replace(/<\/script/g, '<\\/script')}</script>` : ''));
  const sent = [];
  const dom = new JSDOM(html, { url: `http://localhost${PAGE}${type}`, runScripts: 'dangerously', pretendToBeVisual: true,
    beforeParse(w) {
      w.matchMedia = () => ({ matches: false, addEventListener() {}, addListener() {} });
      w.fetch = (url, init) => { sent.push([url, init.method, init.headers.Accept]); return new Promise(() => {}); };
    } });
  const tick = () => new Promise((r) => setTimeout(r, 80));
  await tick();
  const doc = dom.window.document;
  doc.querySelector(`form[action="/payment/admin/${action}/${id}"] button[type="submit"]`).click();
  await tick();
  const buttons = doc.querySelectorAll('.ui-modal__foot button');
  expect(buttons.length).toBe(2);
  expect(sent).toEqual([]);
  buttons[1].click();
  await tick();
  expect(sent).toEqual([[`/payment/admin/${action}/${id}`, 'POST', 'application/json']]);
  dom.window.close();
});

test('JSON উত্তর: একবারই কাজ হয়, টাকার হিসাব ঠিক; আবার চাপলে পরিষ্কার বার্তা', async () => {
  const send = (action, id) => agent.post(`/payment/admin/${action}/${id}`).set('X-CSRF-Token', token).set('Accept', 'application/json').send({ reason: 'x' });
  const before = await coins();
  const [d1, d2, w1, w2] = [await make('deposit'), await make('deposit'), await make('withdraw'), await make('withdraw')];
  for (const [action, id] of [['approve', d1], ['reject', d2], ['approve', w1], ['reject', w2]]) {
    const r = await send(action, id);
    expect(r.body.success).toBe(true);
    expect(r.body.message).toBeTruthy();
    expect(await status(id)).toBe(action === 'approve' ? 'approved' : 'rejected');
    const again = await send(action, id);
    expect(again.body.success).toBe(false);
    expect(again.body.error).toBeTruthy();
  }
  expect(await coins() - before).toBe(1000); // ডিপোজিট অনুমোদন +৫০০, উইথড্র বাতিলের ফেরত +৫০০
});
