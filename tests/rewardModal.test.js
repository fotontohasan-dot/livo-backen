// পুরস্কার মোডাল: আচরণ-টেস্ট (jsdom) — বন্ধ/ESC, সার্ভার-সেকেন্ড কাউন্টডাউন, ধূসর ক্লেইম, তিন পুরস্কারের ফল
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const modalSrc = fs.readFileSync(path.join(root, 'public/js/reward-modal.js'), 'utf8');
const flowsSrc = fs.readFileSync(path.join(root, 'public/js/reward-flows.js'), 'utf8');
const cssSrc = fs.readFileSync(path.join(root, 'public/css/reward-modal.css'), 'utf8');
const en = JSON.parse(fs.readFileSync(path.join(root, 'locales/en.json'), 'utf8'));
const bn = JSON.parse(fs.readFileSync(path.join(root, 'locales/bn.json'), 'utf8'));

const flush = async () => { for (let i = 0; i < 8; i++) await new Promise((r) => setImmediate(r)); };

function labelsOf(loc) {
  const o = {};
  Object.keys(loc).filter((k) => k.indexOf('rm_') === 0).forEach((k) => { o[k] = loc[k]; });
  return o;
}

function makeEnv({ lang = 'en', routes = {} } = {}) {
  const dom = new JSDOM(
    '<!doctype html><html lang="' + lang + '"><body><button id="opener">x</button>' +
    '<script type="application/json" id="rm-labels">' + JSON.stringify(labelsOf(lang === 'en' ? en : bn)) + '</script></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/' }
  );
  const w = dom.window;
  // হাতে-চালানো ঘড়ি: ডিভাইসের ঘড়ি/রিয়াল টাইমার ব্যবহার হয় না
  const intervals = [];
  w.setInterval = (fn) => { intervals.push(fn); return intervals.length; };
  w.clearInterval = (id) => { intervals[id - 1] = null; };
  w.tick = (n = 1) => { for (let i = 0; i < n; i++) intervals.slice().forEach((f) => f && f()); };
  w.requestAnimationFrame = (cb) => { cb(w.performance.now() + 100000); return 1; };
  w.matchMedia = () => ({ matches: true });
  w.HTMLCanvasElement.prototype.getContext = () => ({
    clearRect() {}, beginPath() {}, moveTo() {}, arc() {}, closePath() {}, fill() {}, stroke() {},
    save() {}, translate() {}, rotate() {}, fillText() {}, restore() {},
    setTransform() {}, createRadialGradient() { return { addColorStop() {} }; }
  });
  const calls = [];
  w.fetch = (url, opts) => {
    const method = (opts && opts.method) || 'GET';
    calls.push(method + ' ' + String(url).split('?')[0]);
    const key = method + ' ' + String(url).split('?')[0];
    const h = routes[key];
    const body = typeof h === 'function' ? h() : h;
    return Promise.resolve({ ok: true, json: () => Promise.resolve(body === undefined ? { ok: false } : body) });
  };
  w.eval(modalSrc);
  return { dom, w, doc: w.document, calls };
}
const loadFlows = (env) => env.w.eval(flowsSrc);
const setHidden = (w, v) => {
  Object.defineProperty(w.document, 'hidden', { configurable: true, get: () => v });
  w.document.dispatchEvent(new w.Event('visibilitychange'));
};
const press = (w, key) => w.document.dispatchEvent(new w.KeyboardEvent('keydown', { key, bubbles: true }));

describe('RewardModal — কাঠামো ও বন্ধ করা', () => {
  test('ফাইল লোড হয় ও API আছে; লেবেল locales-এ বাংলা/ইংরেজি দুই ভাষায় আছে', () => {
    const { w } = makeEnv();
    expect(typeof w.RewardModal.open).toBe('function');
    expect(typeof w.RewardModal.close).toBe('function');
    expect(Object.keys(labelsOf(en)).length).toBeGreaterThan(20);
    expect(Object.keys(labelsOf(en)).sort()).toEqual(Object.keys(labelsOf(bn)).sort());
  });

  test('role=dialog, aria-modal, স্পষ্ট বন্ধ (X) বাটন; ফোকাস বন্ধ বাটনে; স্ক্রল লক', () => {
    const { w, doc } = makeEnv();
    w.RewardModal.open({ title: 'T' });
    const card = doc.querySelector('.rm-card');
    expect(card.getAttribute('role')).toBe('dialog');
    expect(card.getAttribute('aria-modal')).toBe('true');
    const x = doc.querySelector('.rm-close');
    expect(x.getAttribute('aria-label')).toBeTruthy();
    expect(doc.activeElement).toBe(x);
    expect(doc.body.classList.contains('rm-lock')).toBe(true);
  });

  test('CSS: বন্ধ বাটন ৪৪px+, কার্ড ৯০% চওড়া ও ভেতরে স্ক্রল, reduced-motion আছে, বাইরের লিংক নেই', () => {
    expect(cssSrc).toMatch(/\.rm-close\{[^}]*min-width:44px;min-height:44px/);
    expect(cssSrc).toMatch(/\.rm-card\{[^}]*width:90%/);
    expect(cssSrc).toMatch(/\.rm-card\{[^}]*overflow-y:auto/);
    expect(cssSrc).toMatch(/prefers-reduced-motion:reduce/);
    expect(cssSrc).toMatch(/backdrop-filter:blur/);
    expect(cssSrc + modalSrc + flowsSrc).not.toMatch(/https?:\/\//);
  });

  test('X বাটন, ESC ও ওভারলেতে চাপ — তিনভাবেই বন্ধ; স্ক্রল-লক ফেরে', () => {
    const { w, doc } = makeEnv();
    w.RewardModal.open({ title: 'A' });
    doc.querySelector('.rm-close').click();
    expect(doc.querySelector('.rm-overlay')).toBeNull();
    expect(doc.body.classList.contains('rm-lock')).toBe(false);

    w.RewardModal.open({ title: 'B' });
    press(w, 'Escape');
    expect(doc.querySelector('.rm-overlay')).toBeNull();

    w.RewardModal.open({ title: 'C' });
    doc.querySelector('.rm-overlay').dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
    expect(doc.querySelector('.rm-overlay')).toBeNull();
  });

  test('কার্ডের ভেতরে চাপ দিলে বন্ধ হয় না; ফোকাস ট্র্যাপ Tab ঘোরায়', () => {
    const { w, doc } = makeEnv();
    w.RewardModal.open({ title: 'A' });
    doc.querySelector('.rm-card').dispatchEvent(new w.MouseEvent('click', { bubbles: true }));
    expect(doc.querySelector('.rm-overlay')).not.toBeNull();
    w.RewardModal.setClaim(true, '', 'Go');
    doc.querySelector('.rm-claim').focus();
    press(w, 'Tab');
    expect(doc.activeElement.classList.contains('rm-close')).toBe(true);
  });

  test('বন্ধ করলে ফোকাস আগের এলিমেন্টে ফেরে', () => {
    const { w, doc } = makeEnv();
    doc.getElementById('opener').focus();
    w.RewardModal.open({ title: 'A' });
    w.RewardModal.close();
    expect(doc.activeElement.id).toBe('opener');
  });
});

describe('RewardModal — সার্ভার-সেকেন্ডের কাউন্টডাউন', () => {
  const texts = (doc) => Array.from(doc.querySelectorAll('.rm-count span')).map((s) => s.firstChild.textContent);

  test('৩৬৬১ সেকেন্ড → ০১:০১:০১, প্রতি সেকেন্ডে কমে (শূন্য-প্যাডিংসহ)', () => {
    const { w, doc } = makeEnv();
    w.RewardModal.open({ title: 'T', countdownSeconds: 3661 });
    expect(texts(doc)).toEqual(['01', '01', '01']);
    w.tick(1);
    expect(texts(doc)).toEqual(['01', '01', '00']);
    w.tick(60);
    expect(texts(doc)).toEqual(['01', '00', '00']);
  });

  test('বাংলা ভাষায় বাংলা অঙ্ক', () => {
    const { w, doc } = makeEnv({ lang: 'bn' });
    w.RewardModal.open({ title: 'T', countdownSeconds: 3661 });
    expect(texts(doc)).toEqual(['০১', '০১', '০১']);
  });

  test('শূন্য হলে "আবার ক্লেইম করা যাবে" দেখায় ও onZero (স্ট্যাটাস আবার আনা) ডাকে', () => {
    const { w, doc } = makeEnv();
    const onZero = jest.fn();
    w.RewardModal.open({ title: 'T', countdownSeconds: 2, onZero });
    w.tick(2);
    expect(onZero).toHaveBeenCalledTimes(1);
    expect(doc.querySelector('[data-rm=note]').textContent).toBe(bn.rm_can_claim_again); // flows লোড ছাড়া ডিফল্ট লেবেল (বাংলা)
    w.tick(5);
    expect(onZero).toHaveBeenCalledTimes(1); // টাইমার থেমে গেছে
  });

  test('ট্যাব লুকানো থাকলে থামে; ফিরলে সার্ভার থেকে সিঙ্ক (onResync)', () => {
    const { w, doc } = makeEnv();
    const onResync = jest.fn();
    w.RewardModal.open({ title: 'T', countdownSeconds: 100, onResync });
    w.tick(3);
    const before = texts(doc).join(':');
    setHidden(w, true);
    w.tick(10);
    expect(texts(doc).join(':')).toBe(before);
    setHidden(w, false);
    expect(onResync).toHaveBeenCalledTimes(1);
  });
});

describe('RewardModal — ক্লেইম বাটন ও প্রগ্রেস', () => {
  test('ধূসর থাকলে চাপে API/onClaim ডাকে না, কারণ লেখা দেখায়', () => {
    const { w, doc } = makeEnv();
    const onClaim = jest.fn();
    w.RewardModal.open({ title: 'T', onClaim });
    w.RewardModal.setClaim(false, 'reason-text', 'Claim');
    const b = doc.querySelector('.rm-claim');
    expect(b.disabled).toBe(true);
    b.click();
    expect(onClaim).not.toHaveBeenCalled();
    expect(doc.querySelector('[data-rm=reason]').textContent).toBe('reason-text');
    w.RewardModal.setClaim(true);
    b.click();
    expect(onClaim).toHaveBeenCalledTimes(1);
  });

  test('প্রগ্রেস: সংখ্যা ও শতাংশসহ লেখা', () => {
    const { w, doc } = makeEnv();
    w.RewardModal.open({ title: 'T', progress: { current: 4000, total: 5000 } });
    expect(doc.querySelector('.rm-bar-txt').textContent).toBe('4,000 / 5,000 (80%)');
    expect(doc.querySelector('.rm-bar i').style.width).toBe('80%');
  });
});

describe('পুরস্কার প্রবাহ — ফল সার্ভারের উত্তরের সঙ্গে হুবহু মেলে', () => {
  test('লাল খাম: সার্ভারের অঙ্কই দেখায়, ক্লেইম API ঠিক একবার', async () => {
    const env = makeEnv({
      routes: {
        'GET /profile/daily-rewards/status': { ok: true, status: { redPacket: { claimed: false, locked: false }, goldenEgg: { claimed: false, locked: false } } },
        'POST /profile/daily-rewards/red-packet/claim': { ok: true, amount: 17 },
        'GET /profile/api/reward-reset': { ok: true, secondsLeft: 3600 }
      }
    });
    loadFlows(env);
    const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', 'red'); env.doc.body.appendChild(card);
    card.click(); await flush();
    const btn = env.doc.querySelector('.rm-claim');
    expect(btn.disabled).toBe(false);
    btn.click(); await flush();
    expect(env.doc.querySelector('.rm-big-n').textContent).toContain('17');
    expect(env.doc.querySelector('[data-rm=body]').textContent).toBe('You won ৳17');
    expect(env.calls.filter((c) => c === 'POST /profile/daily-rewards/red-packet/claim')).toHaveLength(1);
    expect(env.doc.querySelector('.rm-claim').disabled).toBe(true); // দ্বিতীয়বার চাপা যায় না
  });

  test('লাল খাম লক (ডিপোজিট লাগবে): ধূসর বাটন, বার্তা, ক্লেইম API ডাকে না', async () => {
    const env = makeEnv({
      routes: { 'GET /profile/daily-rewards/status': { ok: true, status: { redPacket: { claimed: false, locked: true }, goldenEgg: { claimed: false, locked: true } } } }
    });
    loadFlows(env);
    const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', 'red'); env.doc.body.appendChild(card);
    card.click(); await flush();
    const btn = env.doc.querySelector('.rm-claim');
    expect(btn.disabled).toBe(true);
    expect(env.doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_locked_deposit);
    btn.click(); await flush();
    expect(env.calls.some((c) => c.indexOf('POST') === 0)).toBe(false);
  });

  test('সোনার ডিম: ৯টি ডিম, চাপলে pickedIndex সহ বিদ্যমান API, ফল সার্ভারের অঙ্ক', async () => {
    const env = makeEnv({
      routes: {
        'GET /profile/daily-rewards/status': { ok: true, status: { redPacket: { claimed: true, locked: false }, goldenEgg: { claimed: false, locked: false } } },
        'POST /profile/daily-rewards/golden-egg/claim': { ok: true, amount: 50 },
        'GET /profile/api/reward-reset': { ok: true, secondsLeft: 100 }
      }
    });
    let sent = null;
    const orig = env.w.fetch;
    env.w.fetch = (u, o) => { if (o && o.body) sent = JSON.parse(o.body); return orig(u, o); };
    loadFlows(env);
    const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', 'egg'); env.doc.body.appendChild(card);
    card.click(); await flush();
    const eggs = env.doc.querySelectorAll('.rm-egg');
    expect(eggs).toHaveLength(9);
    expect(env.doc.querySelector('.rm-skin .rm-skin-img').getAttribute('src')).toBe('/img/rewards/egg-skin-en.webp'); // ইউজারের PNG স্কিন
    expect(env.doc.querySelector('.rm-skin [data-rm=progress] .rm-bar-pct').textContent).toBe('0.00%');
    eggs[3].click(); await flush();
    expect(sent).toEqual({ pickedIndex: 3 });
    expect(env.doc.querySelector('.rm-big-n').textContent).toContain('50');
    expect(env.doc.querySelector('[data-rm=body]').textContent).toBe('You won ৳50');
    expect(env.calls.filter((c) => c === 'POST /profile/daily-rewards/golden-egg/claim')).toHaveLength(1);
    expect(env.doc.querySelectorAll('.rm-count span').length).toBe(3); // কাউন্টডাউন চালু
  });

  test('লাকি হুইল: স্পিন → বিদ্যমান spin API → result API; ফল সার্ভারের prize', async () => {
    const env = makeEnv({
      routes: {
        'GET /profile/api/wheel-status': { ok: true, segments: [0, 5, 10, 20, 0, 5, 10, 50], canSpin: true, locked: false },
        'POST /profile/wheel/spin': { success: true, index: 7 },
        'GET /profile/wheel/result': { success: true, prize: 50, message: 'ignored' },
        'GET /profile/api/reward-reset': { ok: true, secondsLeft: 100 }
      }
    });
    loadFlows(env);
    const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', 'wheel'); env.doc.body.appendChild(card);
    card.click(); await flush();
    const go = env.doc.querySelector('.rm-go');
    expect(go.disabled).toBe(false);
    go.click(); await flush();
    expect(env.doc.querySelector('.rm-result').textContent).toBe('You won ৳50');
    expect(env.calls.filter((c) => c === 'POST /profile/wheel/spin')).toHaveLength(1);
    expect(env.calls).toContain('GET /profile/wheel/result');
  });

  test('হুইল: আজ ডিপোজিট লাগলে GO ধূসর ও স্পিন API ডাকে না', async () => {
    const env = makeEnv({
      routes: { 'GET /profile/api/wheel-status': { ok: true, segments: [0, 5], canSpin: false, locked: true } }
    });
    loadFlows(env);
    const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', 'wheel'); env.doc.body.appendChild(card);
    card.click(); await flush();
    const go = env.doc.querySelector('.rm-go');
    expect(go.disabled).toBe(true);
    go.click(); await flush();
    expect(env.calls.some((c) => c === 'POST /profile/wheel/spin')).toBe(false);
    expect(env.doc.querySelector('[data-rm=reason]').textContent).toBe(en.rm_locked_deposit);
  });

  test('দৈনিক টার্নওভার: ৪,০০০ হয়েছে ১,০০০ বাকি + প্রগ্রেস; যোগ্য না হলে ক্লেইম ধূসর', async () => {
    const env = makeEnv({
      routes: {
        'GET /profile/api/daily-turnover': { ok: true, turnover: 4000, claimed: false, claimedAmount: 0, currentTier: null, nextTier: { min: 5000, bonus: 30 } },
        'GET /profile/api/reward-reset': { ok: true, secondsLeft: 100 }
      }
    });
    loadFlows(env);
    const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', 'daily'); env.doc.body.appendChild(card);
    card.click(); await flush();
    expect(env.doc.querySelector('[data-rm=body]').textContent).toContain("Today's turnover 4,000, 1,000 to go");
    expect(env.doc.querySelector('.rm-bar-txt').textContent).toBe('4,000 / 5,000 (80%)');
    expect(env.doc.querySelector('.rm-claim').disabled).toBe(true);
  });

  test('VIP: বর্তমান টার্নওভার ও বাকি দেখায়', async () => {
    const env = makeEnv({
      routes: { 'GET /profile/api/vip-progress': { success: true, progress: 400, totalTurnover: 2000, toNext: 3000, isMax: false } }
    });
    loadFlows(env);
    const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', 'vip'); env.doc.body.appendChild(card);
    card.click(); await flush();
    const body = env.doc.querySelector('[data-rm=body]').textContent;
    expect(body).toContain('Current turnover: 2,000');
    expect(body).toContain('Left for next level: 3,000');
    expect(env.doc.querySelector('.rm-bar-txt').textContent).toBe('2,000 / 5,000 (40%)');
  });

  test('অ্যাচিভমেন্ট: ক্লিকে মডাল খোলে, অর্জিত ব্যাজ ও প্রোগ্রেস দেখায়; কোনো API/টাকার কল নেই', async () => {
    const env = makeEnv({ routes: {} });
    const data = env.doc.createElement('script'); data.type = 'application/json'; data.id = 'rw-ach-data';
    data.textContent = JSON.stringify({ title: 'Achievements', viewAll: 'View all', empty: 'none', earnedCount: 2, totalCount: 8,
      earned: [{ icon: 'A', name: 'First bet', desc: 'd1' }, { icon: 'B', name: 'Streak', desc: 'd2' }] });
    env.doc.body.appendChild(data);
    loadFlows(env);
    const card = env.doc.createElement('a'); card.setAttribute('data-reward-modal', 'achievements'); env.doc.body.appendChild(card);
    card.click(); await flush();
    expect(env.doc.querySelector('.rm-overlay')).not.toBeNull();
    expect(env.doc.querySelector('#rmTitle').textContent).toBe('Achievements');
    expect(env.doc.querySelectorAll('.rm-ach-cell').length).toBe(2);
    expect(env.doc.querySelector('[data-rm=body]').textContent).toBe('2 / 8');
    expect(env.doc.querySelector('.rm-bar-txt').textContent).toBe('2 / 8 (25%)');
    expect(env.doc.querySelector('[data-rm=claim]').textContent).toBe('View all');
    expect(env.calls).toEqual([]); // শুধু প্রদর্শন: কোনো নেটওয়ার্ক কল নেই
    press(env.w, 'Escape');
    expect(env.doc.querySelector('.rm-overlay')).toBeNull();
  });

  test('প্রতিটি পুরস্কার-মোডালে বন্ধ (X) বাটন আছে ও ESC-এ বন্ধ হয়', async () => {
    for (const kind of ['wheel', 'egg', 'red', 'daily', 'vip']) {
      const env = makeEnv({ routes: {} });
      loadFlows(env);
      const card = env.doc.createElement('button'); card.setAttribute('data-reward-modal', kind); env.doc.body.appendChild(card);
      card.click(); await flush();
      expect(env.doc.querySelector('.rm-close')).not.toBeNull();
      press(env.w, 'Escape');
      expect(env.doc.querySelector('.rm-overlay')).toBeNull();
    }
  });
});
