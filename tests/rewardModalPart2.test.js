// পুরস্কার মোডাল ২য় ভাগ (jsdom): ফ্রি বেট, ক্যাশব্যাক, সাপ্তাহিক/মাসিক, মিশন, রেফারেল কনটেস্ট, টুর্নামেন্ট
// মোডাল লোড, সার্ভার-সেকেন্ড কাউন্টডাউন, বন্ধ/ESC, ধূসর বাটনে API কল নেই, সার্ভারের অঙ্কের সঙ্গে হুবহু মিল
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const modalSrc = fs.readFileSync(path.join(root, 'public/js/reward-modal.js'), 'utf8');
const flows2Src = fs.readFileSync(path.join(root, 'public/js/reward-flows2.js'), 'utf8');
const en = JSON.parse(fs.readFileSync(path.join(root, 'locales/en.json'), 'utf8'));
const bn = JSON.parse(fs.readFileSync(path.join(root, 'locales/bn.json'), 'utf8'));
const flush = async () => { for (let i = 0; i < 12; i++) await new Promise((r) => setImmediate(r)); };
const labelsOf = (loc) => { const o = {}; Object.keys(loc).filter((k) => k.indexOf('rm_') === 0).forEach((k) => { o[k] = loc[k]; }); return o; };

function makeEnv({ routes = {}, extraBody = '' } = {}) {
  const dom = new JSDOM(
    '<!doctype html><html lang="en"><body>' + extraBody +
    '<script type="application/json" id="rm-labels">' + JSON.stringify(labelsOf(en)) + '</script></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/' }
  );
  const w = dom.window;
  const intervals = [];
  w.setInterval = (fn) => { intervals.push(fn); return intervals.length; };
  w.clearInterval = (id) => { intervals[id - 1] = null; };
  w.tick = (n = 1) => { for (let i = 0; i < n; i++) intervals.slice().forEach((f) => f && f()); };
  w.requestAnimationFrame = (cb) => { cb(w.performance.now() + 100000); return 1; };
  const calls = []; const bodies = [];
  w.fetch = (url, opts) => {
    const method = (opts && opts.method) || 'GET';
    const key = method + ' ' + String(url).split('?')[0];
    calls.push(key); bodies.push({ key, body: opts && opts.body });
    const h = routes[key];
    const body = typeof h === 'function' ? h() : h;
    return Promise.resolve({ ok: true, json: () => Promise.resolve(body === undefined ? { ok: false } : body) });
  };
  w.eval(modalSrc); w.eval(flows2Src);
  return { w, doc: w.document, calls, bodies };
}
const click = (w, el) => el.dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
const opener = (doc, key, extra = '') => { const b = doc.createElement('button'); b.setAttribute('data-rm2', key); if (extra) { const [k, v] = extra.split('='); b.setAttribute(k, v); } doc.body.appendChild(b); return b; };
const claimBtn = (doc) => doc.querySelector('[data-rm=claim]');
const posts = (calls) => calls.filter((c) => c.indexOf('POST ') === 0);

describe('লেবেল', () => {
  test('rm_ লেবেল বাংলা ও ইংরেজিতে হুবহু একই কী-তালিকা', () => {
    expect(Object.keys(labelsOf(en)).sort()).toEqual(Object.keys(labelsOf(bn)).sort());
  });
  test('flows2-এ ব্যবহৃত প্রতিটি tx(\'rm_...\') কী দুই locales-এ আছে', () => {
    const keys = Array.from(new Set((flows2Src.match(/tx\('(rm_[a-z0-9_]+)'/g) || []).map((s) => s.slice(4, -1))));
    expect(keys.length).toBeGreaterThan(15);
    keys.forEach((k) => { expect(en[k]).toBeTruthy(); expect(bn[k]).toBeTruthy(); });
  });
});

describe('ফ্রি বেট মোডাল', () => {
  const R = () => ({
    'GET /profile/api/modal/freebet': { ok: true, active: [{ id: 7, amount: 12345 }], usedCount: 1 },
    'POST /profile/freebet/claim/7': {}
  });
  test('খোলে, সার্ভারের অঙ্ক হুবহু দেখায়, বাটন সক্রিয়', async () => {
    const { w, doc } = makeEnv({ routes: R() });
    click(w, opener(doc, 'freebet')); await flush();
    expect(doc.querySelector('.rm-card[role=dialog]')).toBeTruthy();
    expect(doc.querySelector('.rm-rows').textContent).toContain('12,345');
    expect(claimBtn(doc).disabled).toBe(false);
  });
  test('ডাবল-ক্লিকে ক্লেইম একবারই; পরে তালিকা ফাঁকা হলে বাটন ধূসর ও কারণসহ', async () => {
    const routes = R();
    const { w, doc, calls } = makeEnv({ routes });
    click(w, opener(doc, 'freebet')); await flush();
    // সার্ভার ক্লেইম নেওয়ার পর তালিকা ফাঁকা হয়
    routes['POST /profile/freebet/claim/7'] = () => { routes['GET /profile/api/modal/freebet'] = { ok: true, active: [], usedCount: 2 }; return {}; };
    click(w, claimBtn(doc)); click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual(['POST /profile/freebet/claim/7']);
    expect(claimBtn(doc).disabled).toBe(true);
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_nothing_to_claim);
  });
});

describe('ক্যাশব্যাক মোডাল', () => {
  const data = (avail) => ({ ok: true, secondsLeft: 3725, categories: [
    { key: 'sports', label: 'Sports', amount: 0, available: false, claimed: true, netLoss: 0 },
    { key: 'casino', label: 'Casino', amount: 50, available: avail, claimed: false, netLoss: 1000 }
  ] });
  test('কাউন্টডাউন সার্ভারের সেকেন্ড থেকে (৩৭২৫ = ০১:০২:০৫); টিক করলে কমে', async () => {
    const { w, doc } = makeEnv({ routes: { 'GET /profile/api/modal/cashback': data(true) } });
    click(w, opener(doc, 'cashback')); await flush();
    const txt = () => doc.querySelector('.rm-count').textContent;
    expect(txt()).toContain('01'); expect(txt()).toContain('02'); expect(txt()).toContain('05');
    w.tick(5);
    expect(txt()).toContain('00');
  });
  test('ক্লেইম বাটন প্রথম যোগ্য ক্যাটাগরি (casino) পাঠায়', async () => {
    const { w, doc, bodies } = makeEnv({ routes: { 'GET /profile/api/modal/cashback': data(true), 'POST /profile/cashback/claim': {} } });
    click(w, opener(doc, 'cashback')); await flush();
    click(w, claimBtn(doc)); await flush();
    const p = bodies.filter((b) => b.key === 'POST /profile/cashback/claim');
    expect(p.length).toBe(1);
    expect(p[0].body).toBe('category=casino');
  });
  test('কিছু যোগ্য না হলে ধূসর বাটন; ক্লিকে কোনো API কল নেই', async () => {
    const { w, doc, calls } = makeEnv({ routes: { 'GET /profile/api/modal/cashback': data(false) } });
    click(w, opener(doc, 'cashback')); await flush();
    expect(claimBtn(doc).disabled).toBe(true);
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_cb_none);
    click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual([]);
  });
});

describe('সাপ্তাহিক / মাসিক মোডাল', () => {
  const per = (o = {}) => Object.assign({
    ok: true, depositOk: true,
    weekly: { amount: 321, netLoss: 5000, available: true, claimed: false, secondsLeft: 90000 },
    monthly: { turnover: 12000, bonus: 0, available: false, claimed: false, nextTier: { min: 50000, bonus: 500 }, secondsLeft: 500000 }
  }, o);
  test('সাপ্তাহিক: অঙ্ক ও কাউন্টডাউন সার্ভারের; ক্লেইমে /profile/periodic/weekly একবার', async () => {
    const { w, doc, calls } = makeEnv({ routes: { 'GET /profile/api/modal/periodic': per(), 'POST /profile/periodic/weekly': {} } });
    click(w, opener(doc, 'weekly')); await flush();
    expect(doc.querySelector('.rm-art').textContent).toContain('321');
    expect(doc.querySelector('.rm-count').textContent).toContain('25'); // ৯০০০০ সেকেন্ড = ২৫ ঘণ্টা
    click(w, claimBtn(doc)); click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual(['POST /profile/periodic/weekly']);
  });
  test('ডিপোজিট না থাকলে ধূসর + কারণ; API কল নেই', async () => {
    const { w, doc, calls } = makeEnv({ routes: { 'GET /profile/api/modal/periodic': per({ depositOk: false }) } });
    click(w, opener(doc, 'weekly')); await flush();
    expect(claimBtn(doc).disabled).toBe(true);
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_reason_deposit);
    click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual([]);
  });
  test('মাসিক: প্রগ্রেস বার "১২,০০০ / ৫০,০০০" সংখ্যাসহ; বোনাস ০ হলে ধূসর', async () => {
    const { w, doc } = makeEnv({ routes: { 'GET /profile/api/modal/periodic': per() } });
    click(w, opener(doc, 'monthly')); await flush();
    expect(doc.querySelector('.rm-bar-txt').textContent).toContain('12,000 / 50,000 (24%)');
    expect(claimBtn(doc).disabled).toBe(true);
  });
});

describe('মিশন মোডাল', () => {
  const ms = (o = {}) => Object.assign({ ok: true, depositOk: true, secondsLeft: 4000,
    daily: [{ id: 3, title: 'Bet 70k', reward: 80, period: 'daily', target: 70000, progress: 0, done: false, claimed: false }],
    weekly: [], special: [] }, o);
  test('প্রগ্রেস "০ / ৭০,০০০", বোনাস-পিল, মিশন অসম্পূর্ণ হলে ধূসর বাটন', async () => {
    const { w, doc, calls } = makeEnv({ routes: { 'GET /profile/api/modal/missions': ms() } });
    click(w, opener(doc, 'missions')); await flush();
    expect(doc.querySelector('.rm-bar-txt').textContent).toContain('0 / 70,000 (0%)');
    expect(doc.querySelector('.rm-pill').textContent).toContain('80');
    expect(claimBtn(doc).disabled).toBe(true);
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_ms_not_done);
    click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual([]);
  });
  test('পূর্ণ মিশন: ক্লেইম সেই মিশনের আইডিতে একবার', async () => {
    const done = ms({ daily: [{ id: 9, title: 'Done', reward: 50, period: 'daily', target: 3, progress: 3, done: true, claimed: false }] });
    const { w, doc, calls } = makeEnv({ routes: { 'GET /profile/api/modal/missions': done, 'POST /profile/missions/claim/9': {} } });
    click(w, opener(doc, 'missions')); await flush();
    expect(claimBtn(doc).disabled).toBe(false);
    click(w, claimBtn(doc)); click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual(['POST /profile/missions/claim/9']);
  });
  test('পূর্ণ মিশন কিন্তু ডিপোজিট নেই: ধূসর + কারণ', async () => {
    const done = ms({ depositOk: false, daily: [{ id: 9, title: 'Done', reward: 50, period: 'daily', target: 3, progress: 3, done: true, claimed: false }] });
    const { w, doc } = makeEnv({ routes: { 'GET /profile/api/modal/missions': done } });
    click(w, opener(doc, 'missions')); await flush();
    expect(claimBtn(doc).disabled).toBe(true);
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_reason_deposit);
  });
});

describe('রেফারেল কনটেস্ট মোডাল', () => {
  test('লিডারবোর্ড, আমার সংখ্যা, মাস-শেষের কাউন্টডাউন; ক্লেইম ধূসর (অ্যাডমিন প্রাইজ দেয়), API কল নেই', async () => {
    const routes = { 'GET /profile/api/modal/contest': { ok: true, monthName: 'November', secondsLeft: 7200, me: { rank: 2, referrals: 4 },
      top: [{ rank: 1, username: 'alpha', referrals: 9, isMe: false, prize: 'P' }, { rank: 2, username: 'me', referrals: 4, isMe: true, prize: null }] } };
    const { w, doc, calls } = makeEnv({ routes });
    click(w, opener(doc, 'contest')); await flush();
    expect(doc.querySelector('.rm-body').textContent).toContain('4');
    expect(doc.querySelector('.rm-rows').textContent).toContain('alpha');
    expect(doc.querySelector('.rm-bar-txt').textContent).toContain('4 / 9');
    expect(claimBtn(doc).disabled).toBe(true);
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_ct_no_claim);
    click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual([]);
  });
});

describe('টুর্নামেন্ট মোডাল (শুধু দেখানো)', () => {
  const routes = () => ({
    'GET /tournaments/api/list': { ok: true, items: [{ id: 5, name: 'Cup', sport: 'cricket', entryFee: 100, prizePool: 9999, max: 10, status: 'upcoming', participants: 3, secondsLeft: 100 }] },
    'GET /tournaments/api/5/summary': { ok: true, item: { id: 5, name: 'Cup', sport: 'cricket', entryFee: 100, prizePool: 9999, max: 10, status: 'upcoming', participants: 3, joined: false, secondsLeft: 3600 } }
  });
  test('তালিকা খোলে; সারিতে চাপলে বিস্তারিত মোডাল, জয়েন/ফি-র কোনো POST নেই', async () => {
    const { w, doc, calls } = makeEnv({ routes: routes() });
    click(w, opener(doc, 'tournaments')); await flush();
    expect(doc.querySelector('.rm-rows').textContent).toContain('9,999');
    click(w, doc.querySelector('[data-tn-id="5"]')); await flush();
    expect(doc.querySelector('.rm-bar-txt').textContent).toContain('3 / 10');
    expect(claimBtn(doc).disabled).toBe(true);
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_tn_join_page);
    expect(doc.querySelector('a.rm-old').getAttribute('href')).toBe('/tournaments/5');
    click(w, claimBtn(doc)); await flush();
    expect(posts(calls)).toEqual([]);
  });
  test('বিস্তারিত পাতার বাটন (data-id) সরাসরি বিস্তারিত মোডাল খোলে', async () => {
    const { w, doc } = makeEnv({ routes: routes() });
    click(w, opener(doc, 'tournament', 'data-id=5')); await flush();
    expect(doc.querySelector('.rm-body').textContent).toContain('Cup');
    expect(doc.querySelector('.rm-count').textContent).toContain('01'); // ৩৬০০ সেকেন্ড = ১ ঘণ্টা
  });
});

describe('ব্যর্থতা, বন্ধ করা, লাল ডট', () => {
  test.each([['freebet', '/profile/freebet'], ['cashback', '/profile/cashback'], ['weekly', '/profile/periodic'], ['monthly', '/profile/periodic'], ['missions', '/profile/missions'], ['contest', '/profile/contest']])(
    '%s: সার্ভার ব্যর্থ হলে ত্রুটি + পুরোনো পাতার লিংক; ক্লেইম ধূসর', async (key, href) => {
      const { w, doc } = makeEnv({ routes: {} });
      click(w, opener(doc, key)); await flush();
      expect(doc.querySelector('.rm-body').textContent).toBe(en.rm_error);
      expect(doc.querySelector('a.rm-old').getAttribute('href')).toBe(href);
      expect(claimBtn(doc).disabled).toBe(true);
    });

  test('X বাটন ও ESC দুটোতেই বন্ধ; স্ক্রল-লক খোলে', async () => {
    const { w, doc } = makeEnv({ routes: { 'GET /profile/api/modal/freebet': { ok: true, active: [], usedCount: 0 } } });
    click(w, opener(doc, 'freebet')); await flush();
    expect(doc.body.classList.contains('rm-lock')).toBe(true);
    click(w, doc.querySelector('.rm-close'));
    expect(doc.querySelector('.rm-overlay')).toBeNull();
    expect(doc.body.classList.contains('rm-lock')).toBe(false);
    click(w, doc.querySelector('[data-rm2=freebet]')); await flush();
    doc.dispatchEvent(new w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
    expect(doc.querySelector('.rm-overlay')).toBeNull();
  });

  test('কার্ডের লাল ডট: যোগ্য হলে দেখায়, নইলে লুকানো', async () => {
    const body = ['freebet', 'cashback', 'missions', 'weekly', 'monthly'].map((k) => '<i data-rf-dot2="' + k + '" hidden></i>').join('');
    const routes = {
      'GET /profile/reward-badges': { ok: true, items: { freeBet: 2, cashback: 0, missions: 1 } },
      'GET /profile/api/modal/periodic': { ok: true, depositOk: true, weekly: { available: true }, monthly: { available: false } }
    };
    const { doc } = makeEnv({ routes, extraBody: body });
    await flush();
    const hid = (k) => doc.querySelector('[data-rf-dot2="' + k + '"]').hidden;
    expect([hid('freebet'), hid('cashback'), hid('missions'), hid('weekly'), hid('monthly')]).toEqual([false, true, false, false, true]);
  });
});
