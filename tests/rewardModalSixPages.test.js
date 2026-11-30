// ছয় পাতার পুরস্কার মোডাল: শুধু-পড়া স্ট্যাটাস রুট (সার্ভিসের সঙ্গে হুবহু মিল), jsdom আচরণ
// (ESC/X, ধূসর বাটনে API নেই, ডাবল-ক্লিক আটকানো, ব্যর্থ হলে পুরোনো পাতা), এবং ছয় পাতায় তার জোড়া।
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('jsdom');
const { pool } = require('../db');
const { getMissions } = require('../services/missions');
const { getCashbackStatus } = require('../services/cashback');
const { getWeeklyStatus, getMonthlyStatus } = require('../services/periodicReward');
const { getCsrfAgent, uniqueUsername, uniquePhone, freshRequest } = require('./helpers/app');

jest.setTimeout(60000);

const root = path.join(__dirname, '..');
const modalSrc = fs.readFileSync(path.join(root, 'public/js/reward-modal.js'), 'utf8');
const flowsSrc = fs.readFileSync(path.join(root, 'public/js/reward-flows.js'), 'utf8');
const bn = JSON.parse(fs.readFileSync(path.join(root, 'locales/bn.json'), 'utf8'));
const en = JSON.parse(fs.readFileSync(path.join(root, 'locales/en.json'), 'utf8'));

const PAGES = [
  { file: 'wheel', kind: 'wheel' }, { file: 'vip', kind: 'vip' }, { file: 'missions', kind: 'missions' },
  { file: 'freebet', kind: 'freebet' }, { file: 'cashback', kind: 'cashback' }, { file: 'periodic', kind: 'periodic' }
];

async function makeUserAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').type('form').send({
    username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token
  });
  const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  return { agent, id };
}

describe('ছয় পাতা — শুধু-পড়া স্ট্যাটাস রুট', () => {
  test.each(['missions', 'freebet', 'cashback', 'periodic'])('লগইন ছাড়া /profile/api/reward-status/%s ডেটা দেয় না', async (k) => {
    const res = await freshRequest().get('/profile/api/reward-status/' + k);
    expect([301, 302, 401, 403]).toContain(res.status);
  });

  test('missions: আইটেম ও অঙ্ক getMissions()-এর সঙ্গে হুবহু', async () => {
    const { agent, id } = await makeUserAgent();
    const res = await agent.get('/profile/api/reward-status/missions');
    expect(res.status).toBe(200);
    expect(res.body.ok).toBe(true);
    const m = await getMissions(id);
    const expected = [];
    ['daily', 'weekly', 'special'].forEach((g) => (m[g] || []).forEach((x) => expected.push({ key: String(x.id), group: g, current: Number(x.progress), total: Number(x.target) })));
    expect(res.body.items.map((i) => ({ key: i.key, group: i.group, current: i.progress.current, total: i.progress.total }))).toEqual(expected);
    res.body.items.forEach((i) => expect(['claimable', 'pending', 'claimed']).toContain(i.state));
  });

  test('freebet: সক্রিয় ফ্রি-বেট claimable, ব্যবহৃত claimed; সংখ্যা ডাটাবেসের সঙ্গে মিল', async () => {
    const { agent, id } = await makeUserAgent();
    await pool.query("INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1, 50, 'rm-test-a', 'active')", [id]);
    await pool.query("INSERT INTO free_bets (user_id, amount, reason, status) VALUES ($1, 20, 'rm-test-b', 'used')", [id]);
    const res = await agent.get('/profile/api/reward-status/freebet');
    expect(res.body.ok).toBe(true);
    expect(res.body.items).toHaveLength(2);
    expect(res.body.claimable).toBe(1);
    expect(res.body.items.filter((i) => i.state === 'claimable')).toHaveLength(1);
    expect(res.body.items.filter((i) => i.state === 'claimed')).toHaveLength(1);
  });

  test('cashback: তিন ক্যাটাগরি, অবস্থা getCashbackStatus()-এর সঙ্গে হুবহু', async () => {
    const { agent, id } = await makeUserAgent();
    const res = await agent.get('/profile/api/reward-status/cashback');
    expect(res.body.ok).toBe(true);
    const cb = await getCashbackStatus(id);
    expect(res.body.items.map((i) => i.key)).toEqual(['sports', 'casino', 'live']);
    res.body.items.forEach((i) => {
      const c = cb.byCategory[i.key];
      expect(i.state).toBe(c.claimed ? 'claimed' : (c.available ? 'claimable' : 'pending'));
      if (i.state === 'pending') expect(i.reason).toBeTruthy(); // ধূসর বাটনের কারণ
    });
  });

  test('periodic: weekly/monthly অবস্থা সার্ভিসের সঙ্গে মিল', async () => {
    const { agent, id } = await makeUserAgent();
    const res = await agent.get('/profile/api/reward-status/periodic');
    expect(res.body.ok).toBe(true);
    const w = await getWeeklyStatus(id); const mo = await getMonthlyStatus(id);
    const byKey = Object.fromEntries(res.body.items.map((i) => [i.key, i]));
    expect(byKey.weekly.state).toBe(w.claimed ? 'claimed' : (w.available ? 'claimable' : 'pending'));
    expect(byKey.monthly.state).toBe(mo.claimed ? 'claimed' : (mo.available ? 'claimable' : 'pending'));
  });

  test('রুটগুলো কিছু লেখে না (coins অপরিবর্তিত)', async () => {
    const { agent, id } = await makeUserAgent();
    const before = (await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0];
    for (const k of ['missions', 'freebet', 'cashback', 'periodic']) await agent.get('/profile/api/reward-status/' + k);
    const after = (await pool.query('SELECT coins FROM users WHERE id=$1', [id])).rows[0];
    expect(after).toEqual(before);
  });
});

describe('ছয় পাতা — পাতায় মোডাল জোড়া', () => {
  test.each(PAGES)('/profile/$file: বাটন + reward-modal.css/js + অটো-ওপেন; পুরোনো কন্টেন্ট থাকে', async ({ file, kind }) => {
    const { agent } = await makeUserAgent();
    const res = await agent.get('/profile/' + file);
    if (res.status !== 200) return; // ফিচার-গেটে বন্ধ থাকলে পাতাই নেই
    expect(res.text).toContain('data-reward-modal="' + kind + '"');
    expect(res.text).toContain('data-rm-auto="' + kind + '"');
    expect(res.text).toContain('/css/reward-modal.css');
    expect(res.text).toContain('/js/reward-modal.js');
    expect(res.text).toContain('/js/reward-flows.js');
    expect(res.text).toContain('id="rm-labels"');
  });

  test('নতুন লেবেল দুই ভাষাতেই আছে', () => {
    ['rm_empty', 'msn_title', 'fb_title', 'cb_title', 'per_title', 'msn_daily', 'msn_weekly', 'msn_special'].forEach((k) => {
      expect(bn[k]).toBeTruthy(); expect(en[k]).toBeTruthy();
    });
  });

  test('ছয় পাতার ফাইল ও মোডাল কোডে বাইরের লিংক নেই', () => {
    const files = ['public/js/reward-flows.js', 'public/css/reward-modal.css', 'views/partials/reward-trigger.ejs', 'views/partials/reward-modal-assets.ejs'];
    files.forEach((f) => expect(fs.readFileSync(path.join(root, f), 'utf8')).not.toMatch(/https?:\/\//));
  });
});

// ---------------- jsdom আচরণ ----------------
const flush = async () => { for (let i = 0; i < 10; i++) await new Promise((r) => setImmediate(r)); };
function makeEnv({ lang = 'bn', routes = {}, kind = 'missions' } = {}) {
  const loc = lang === 'en' ? en : bn;
  const labels = {};
  Object.keys(loc).forEach((k) => { if (k.indexOf('rm_') === 0 || /^(msn|fb|cb|per)_/.test(k)) labels[k] = loc[k]; });
  const dom = new JSDOM(
    '<!doctype html><html lang="' + lang + '"><body><button id="opener" data-reward-modal="' + kind + '" data-rm-auto="' + kind + '">x</button>' +
    '<script type="application/json" id="rm-labels">' + JSON.stringify(labels) + '</script></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/' }
  );
  const w = dom.window;
  const intervals = [];
  w.setInterval = (fn) => { intervals.push(fn); return intervals.length; };
  w.clearInterval = (id) => { intervals[id - 1] = null; };
  w.requestAnimationFrame = (cb) => { cb(w.performance.now() + 100000); return 1; };
  w.matchMedia = () => ({ matches: true });
  const calls = [];
  w.fetch = (url, opts) => {
    const method = (opts && opts.method) || 'GET';
    const key = method + ' ' + String(url).split('?')[0];
    calls.push(key);
    const h = routes[key];
    const body = typeof h === 'function' ? h() : h;
    if (body === 'THROW') return Promise.reject(new Error('net'));
    return Promise.resolve({ ok: true, json: () => Promise.resolve(body === undefined ? { ok: false } : body) });
  };
  w.eval(modalSrc);
  w.eval(flowsSrc);
  return { w, doc: w.document, calls };
}
const press = (w, key) => w.document.dispatchEvent(new w.KeyboardEvent('keydown', { key, bubbles: true }));

const MISSIONS = {
  ok: true, kind: 'missions', claimable: 1,
  items: [
    { key: '7', group: 'daily', title: 'বেট করুন', amountText: '+৫ 🪙', progress: { current: 0, total: 70000 }, state: 'pending', reason: 'চলমান' },
    { key: '8', group: 'daily', title: 'লগইন', amountText: '+২ 🪙', progress: { current: 1, total: 1 }, state: 'claimable', reason: '' },
    { key: '9', group: 'weekly', title: 'সাপ্তাহিক', amountText: '+১০ 🪙', progress: { current: 5, total: 5 }, state: 'claimed', reason: '' }
  ]
};

describe('ছয় পাতা — মোডাল আচরণ (jsdom)', () => {
  test('পাতা খুললে অটো-ওপেন; সার্ভারের অঙ্ক "০ / ৭০,০০০" ও প্রগ্রেস বার; লাল ডট আলাদা', async () => {
    const e = makeEnv({ routes: { 'GET /profile/api/reward-status/missions': MISSIONS, 'GET /profile/api/reward-reset': { ok: true, secondsLeft: 3661 } } });
    await flush();
    expect(e.doc.querySelector('.rm-overlay')).not.toBeNull();
    expect(e.doc.querySelector('.rm-row-txt').textContent).toBe('০ / ৭০,০০০');
    expect(e.doc.querySelectorAll('.rm-row-bar').length).toBe(3);
    expect(e.doc.querySelector('[data-rm=count]').textContent.replace(/\s/g, '')).toContain('০১');
  });

  test('ধূসর বাটন disabled, কারণ দেখায়, ক্লিকে কোনো API কল নেই', async () => {
    const e = makeEnv({ routes: { 'GET /profile/api/reward-status/missions': MISSIONS, 'GET /profile/api/reward-reset': { ok: true, secondsLeft: 10 } } });
    await flush();
    const grey = e.doc.querySelectorAll('.rm-row-claim')[0];
    expect(grey.disabled).toBe(true);
    expect(e.doc.querySelector('.rm-row-reason').textContent).toBe('চলমান');
    const before = e.calls.length;
    grey.click(); await flush();
    expect(e.calls.length).toBe(before);
  });

  test('ক্লেইম-যোগ্য বাটনে ডাবল-ক্লিক করলে POST একবারই; তারপর স্ট্যাটাস আবার আনে', async () => {
    let status = 0;
    const e = makeEnv({
      routes: {
        'GET /profile/api/reward-status/missions': () => { status++; return MISSIONS; },
        'POST /profile/missions/claim/8': { ok: true },
        'GET /profile/api/reward-reset': { ok: true, secondsLeft: 10 }
      }
    });
    await flush();
    const go = e.doc.querySelectorAll('.rm-row-claim')[1];
    expect(go.disabled).toBe(false);
    go.click(); go.click(); await flush();
    expect(e.calls.filter((c) => c === 'POST /profile/missions/claim/8')).toHaveLength(1);
    expect(status).toBeGreaterThanOrEqual(2);
  });

  test('X ও ESC দুটোতেই বন্ধ হয়', async () => {
    const e = makeEnv({ routes: { 'GET /profile/api/reward-status/missions': MISSIONS, 'GET /profile/api/reward-reset': { ok: true, secondsLeft: 10 } } });
    await flush();
    e.doc.querySelector('.rm-close').click();
    expect(e.doc.querySelector('.rm-overlay')).toBeNull();
    e.doc.getElementById('opener').click(); await flush();
    expect(e.doc.querySelector('.rm-overlay')).not.toBeNull();
    press(e.w, 'Escape');
    expect(e.doc.querySelector('.rm-overlay')).toBeNull();
  });

  test.each([['স্ট্যাটাস ok:false', { ok: false }], ['নেটওয়ার্ক ব্যর্থ', 'THROW']])('%s হলে মোডাল বন্ধ হয়ে পুরোনো পাতায় ফেরে', async (_n, body) => {
    const e = makeEnv({ routes: { 'GET /profile/api/reward-status/missions': body } });
    await flush();
    expect(e.doc.querySelector('.rm-overlay')).toBeNull();
  });

  test('cashback: ক্লেইমে সঠিক রুট + category বডি; periodic: শুধু weekly/monthly', async () => {
    const CB = { ok: true, kind: 'cashback', claimable: 1, items: [{ key: 'sports', group: '', title: 'স্পোর্টস', amountText: '৳১০', meta: 'x', progress: null, state: 'claimable', reason: '' }] };
    const e = makeEnv({ kind: 'cashback', routes: { 'GET /profile/api/reward-status/cashback': CB, 'POST /profile/cashback/claim': { ok: true }, 'GET /profile/api/reward-reset': { ok: true, secondsLeft: 5 } } });
    await flush();
    e.doc.querySelector('.rm-row-claim').click(); await flush();
    expect(e.calls).toContain('POST /profile/cashback/claim');
    const PER = { ok: true, kind: 'periodic', claimable: 1, items: [{ key: 'weekly', title: 'w', amountText: '৳1', progress: null, state: 'claimable', reason: '' }, { key: '../evil', title: 'x', amountText: '', progress: null, state: 'claimable', reason: '' }] };
    const p = makeEnv({ kind: 'periodic', routes: { 'GET /profile/api/reward-status/periodic': PER, 'POST /profile/periodic/weekly': { ok: true } } });
    await flush();
    const btns = p.doc.querySelectorAll('.rm-row-claim');
    btns[1].click(); await flush(); // অচেনা key → কোনো POST নয়
    expect(p.calls.filter((c) => c.indexOf('POST') === 0)).toHaveLength(0);
    btns[0].click(); await flush();
    expect(p.calls).toContain('POST /profile/periodic/weekly');
  });
});
