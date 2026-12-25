// সোনার ডিম লক বার্তা (ইচ্ছাকৃত লক, বাগ নয়) ও দৈনিক টার্নওভার ক্লেইম নাকচের কারণ
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('./helpers/jsdomTrack');
const { pool } = require('../db');
const { getCsrfAgent, uniqueUsername, uniquePhone } = require('./helpers/app');

const root = path.join(__dirname, '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const bn = JSON.parse(read('locales/bn.json'));
const en = JSON.parse(read('locales/en.json'));
jest.setTimeout(60000);

describe('সোনার ডিম: ডিপোজিট ছাড়া লক — স্পষ্ট বার্তা', () => {
  test('locales: বার্তা হুবহু', () => {
    expect(bn.rm_locked_deposit).toBe('আনলক করতে আজ একটি ডিপোজিট করুন');
    expect(en.rm_locked_deposit).toBeTruthy();
  });
  test('পুরোনো পাতার JS: লক হলে বাটনে ও স্ট্যাটাসে নতুন বার্তা, শুধু "লক" নয়', () => {
    const js = read('public/js/views/profile-rewards.js');
    expect(js).toContain("eggBtn.textContent = (LANG_EN ? 'Make a deposit today to unlock' : 'আনলক করতে আজ একটি ডিপোজিট করুন')");
    expect(js).not.toMatch(/eggBtn\.textContent = 'লক'/);
    expect(read('views/profile/rewards.ejs')).toContain('.rw-locked-txt');
  });
  test('মোডালে লক হলে ডিমের বাটন ধূসর, লেখা বার্তাই, ক্লেইম API ডাকে না', async () => {
    const dom = new JSDOM('<!doctype html><html lang="bn"><body><script type="application/json" id="rm-labels">' +
      JSON.stringify(Object.fromEntries(Object.entries(bn).filter(([k]) => k.startsWith('rm_')))) + '</script></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/' });
    const w = dom.window; const calls = [];
    w.setInterval = () => 1; w.clearInterval = () => {}; w.requestAnimationFrame = (cb) => { cb(0); return 1; };
    w.fetch = (u, o) => { calls.push(((o && o.method) || 'GET') + ' ' + u);
      return Promise.resolve({ json: () => Promise.resolve({ ok: true, status: { redPacket: { claimed: false, locked: true }, goldenEgg: { claimed: false, locked: true } } }) }); };
    w.eval(read('public/js/reward-modal.js')); w.eval(read('public/js/reward-flows.js'));
    const card = w.document.createElement('button'); card.setAttribute('data-reward-modal', 'egg'); w.document.body.appendChild(card);
    card.click(); for (let i = 0; i < 6; i++) await new Promise((r) => setImmediate(r));
    const b = w.document.querySelector('.rm-claim');
    expect(b.disabled).toBe(true);
    expect(b.textContent).toBe('আনলক করতে আজ একটি ডিপোজিট করুন');
    expect(w.document.querySelector('[data-rm=reason]').textContent).toBe(bn.rm_locked_deposit);
    b.click();
    expect(calls.some((c) => c.indexOf('POST') === 0)).toBe(false);
  });
});

describe('দৈনিক টার্নওভার: নাকচের কারণ', () => {
  test('API: ডিপোজিট ছাড়া depositOk=false; ডিপোজিটের পর true (ক্লেইমের একই শর্ত)', async () => {
    const { agent, token } = await getCsrfAgent('/register');
    const username = uniqueUsername();
    await agent.post('/register').type('form').send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
    const a = await agent.get('/profile/api/daily-turnover?fresh=1');
    expect(a.body.depositOk).toBe(false);
    await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status) VALUES ($1,'deposit','bkash',1000,$2,'approved')`, [id, 'LR' + Date.now() + Math.random().toString(36).slice(2, 7)]);
    const b = await agent.get('/profile/api/daily-turnover?fresh=1');
    expect(b.body.depositOk).toBe(true);
  });

  async function run(status, afterClaim) {
    const dom = new JSDOM('<!doctype html><html lang="bn"><body><script type="application/json" id="rm-labels">' +
      JSON.stringify(Object.fromEntries(Object.entries(bn).filter(([k]) => k.startsWith('rm_')))) + '</script></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/' });
    const w = dom.window; const calls = [];
    w.setInterval = () => 1; w.clearInterval = () => {}; w.requestAnimationFrame = (cb) => { cb(0); return 1; };
    w.fetch = (u, o) => { calls.push(((o && o.method) || 'GET') + ' ' + String(u).split('?')[0]);
      const body = String(u).indexOf('daily-turnover') >= 0 ? status : { ok: true, secondsLeft: 5 };
      return Promise.resolve({ json: () => Promise.resolve(body) }); };
    w.eval(read('public/js/reward-modal.js')); w.eval(read('public/js/reward-flows.js'));
    const card = w.document.createElement('button'); card.setAttribute('data-reward-modal', 'daily'); w.document.body.appendChild(card);
    card.click(); const f = async () => { for (let i = 0; i < 8; i++) await new Promise((r) => setImmediate(r)); };
    await f();
    if (afterClaim) { w.document.querySelector('.rm-claim').click(); await f(); }
    return { w, calls };
  }
  const base = { ok: true, turnover: 6000, claimed: false, claimedAmount: 0, currentTier: { min: 5000, bonus: 30 }, nextTier: null };

  test('ডিপোজিট নেই → বাটন ধূসর + কারণ "অনুমোদিত ডিপোজিট লাগবে", ক্লেইম ডাকে না', async () => {
    const { w, calls } = await run({ ...base, depositOk: false });
    expect(w.document.querySelector('.rm-claim').disabled).toBe(true);
    expect(w.document.querySelector('[data-rm=reason]').textContent).toBe(bn.rm_reason_deposit);
    w.document.querySelector('.rm-claim').click();
    expect(calls.some((c) => c === 'POST /profile/rewards/claim')).toBe(false);
  });

  test('যোগ্য, কিন্তু সার্ভার নাকচ করলে মোডালে "ক্লেইম করা যায়নি" বার্তা', async () => {
    const { w, calls } = await run({ ...base, depositOk: true }, true);
    expect(calls.filter((c) => c === 'POST /profile/rewards/claim')).toHaveLength(1);
    expect(w.document.querySelector('[data-rm=note]').textContent).toBe(bn.rm_claim_rejected);
  });
});
