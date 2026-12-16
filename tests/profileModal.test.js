// ProfileModal (স্তর ১): jsdom আচরণ + ফ্র্যাগমেন্ট রেন্ডার + স্ট্যাটিক হুক-তালিকা। ডিবি ছাড়াই চলে।
const fs = require('fs');
const path = require('path');
const ejs = require('ejs');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const src = read('public/js/profile-modal.js');
const tick = async () => { for (let i = 0; i < 6; i++) await new Promise((r) => setImmediate(r)); };

function makeEnv({ fetchImpl } = {}) {
  const dom = new JSDOM(
    '<!doctype html><html lang="en"><body>' +
    '<a id="t" href="/profile/streak#fb" data-pm="streak">s</a>' +
    '<button id="o">o</button>' +
    '<script type="application/json" id="pm-labels">{"close":"Close","loading":"Loading","error":"Err"}</script>' +
    '</body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/profile' }
  );
  const w = dom.window;
  const calls = [];
  w.fetch = fetchImpl || ((url, opts) => { calls.push([url, opts]); return Promise.resolve({ ok: true, text: () => Promise.resolve('<div class="pm-frag" data-pm-title="T1"><p id="c">hi</p><a id="nx" href="/profile/modal/login-history?page=2" data-pm-nav>n</a><div class="pm-bar"><i data-pm-w="40"></i></div></div>') }); });
  w.requestAnimationFrame = (f) => f();
  w.eval(src);
  return { w, d: w.document, calls };
}
const click = (w, el, init) => { const ev = new w.MouseEvent('click', Object.assign({ bubbles: true, cancelable: true, button: 0 }, init || {})); el.dispatchEvent(ev); return ev; };

describe('ProfileModal — আচরণ', () => {
  test('[data-pm] ক্লিক → ফ্র্যাগমেন্ট আনে, শিরোনাম ও কনটেন্ট বসে, ডিফল্ট বন্ধ, XHR হেডার', async () => {
    const env = makeEnv();
    const ev = click(env.w, env.d.getElementById('t'));
    await tick();
    expect(ev.defaultPrevented).toBe(true);
    expect(env.calls[0][0]).toBe('/profile/modal/streak');
    expect(env.calls[0][1].headers['X-Requested-With']).toBe('XMLHttpRequest');
    expect(env.d.querySelector('.pm-title').textContent).toBe('T1');
    expect(env.d.getElementById('c').textContent).toBe('hi');
    expect(env.d.querySelector('.pm-card').getAttribute('role')).toBe('dialog');
    expect(env.d.querySelector('.pm-close').getAttribute('aria-label')).toBe('Close');
    expect(env.d.body.classList.contains('pm-lock')).toBe(true);
    expect(env.d.querySelector('.pm-bar i').style.width).toBe('40%');
  });

  test('ইতিহাসে নতুন এন্ট্রি যোগ হয় না', async () => {
    const env = makeEnv();
    const before = env.w.history.length;
    click(env.w, env.d.getElementById('t'));
    await tick();
    expect(env.w.history.length).toBe(before);
    expect(env.w.location.pathname).toBe('/profile');
  });

  test('ESC, ✕, ওভারলে-ক্লিকে বন্ধ; ফোকাস ফেরে; কার্ডের ভেতরে ক্লিকে নয়', async () => {
    const env = makeEnv();
    const o = env.d.getElementById('o'); o.focus();
    const open = async () => { env.w.ProfileModal.open('streak'); await tick(); };
    await open();
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
    expect(env.d.activeElement).toBe(o);
    await open();
    env.d.querySelector('.pm-close').click();
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
    await open();
    env.d.getElementById('c').click();
    expect(env.d.querySelector('.pm-overlay')).not.toBeNull();
    env.d.querySelector('.pm-overlay').click();
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
    expect(env.d.body.classList.contains('pm-lock')).toBe(false);
  });

  test('ESC উপরের কনফার্ম/রিওয়ার্ড মডাল থাকলে ProfileModal বন্ধ করে না', async () => {
    const env = makeEnv();
    env.w.ProfileModal.open('streak'); await tick();
    const uc = env.d.createElement('div'); uc.className = 'uc-overlay'; env.d.body.appendChild(uc);
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    expect(env.d.querySelector('.pm-overlay')).not.toBeNull();
  });

  test('ফোকাস-ট্র্যাপ: শেষ থেকে Tab → প্রথমে, প্রথম থেকে Shift+Tab → শেষে', async () => {
    const env = makeEnv();
    env.w.ProfileModal.open('streak'); await tick();
    const f = Array.prototype.slice.call(env.d.querySelectorAll('.pm-card a[href],.pm-card button'));
    expect(f.length).toBeGreaterThan(1);
    // jsdom-এ offsetParent নেই; ট্র্যাপ যুক্তি যাচাইয়ে সব দৃশ্যমান ধরা হয়
    Object.defineProperty(env.w.HTMLElement.prototype, 'offsetParent', { get() { return this.parentNode; }, configurable: true });
    f[f.length - 1].focus();
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true }));
    expect(env.d.activeElement).toBe(f[0]);
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true }));
    expect(env.d.activeElement).toBe(f[f.length - 1]);
  });

  test('মডিফায়ার-ক্লিক (নতুন ট্যাব) ও আগে-থেকে-বাতিল ক্লিকে হস্তক্ষেপ নয়', async () => {
    const env = makeEnv();
    const ev = click(env.w, env.d.getElementById('t'), { ctrlKey: true });
    await tick();
    expect(ev.defaultPrevented).toBe(false);
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
    expect(env.calls).toHaveLength(0);
  });

  test('ফ্র্যাগমেন্ট ব্যর্থ হলে href ফলব্যাকে যায়, মডাল সরে যায়', async () => {
    const env = makeEnv({ fetchImpl: () => Promise.resolve({ ok: false, status: 500, text: () => Promise.resolve('') }) });
    env.w.ProfileModal.open('streak', { fallback: '#fb' });
    await tick();
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
    expect(env.w.location.hash).toBe('#fb');
  });

  test('ফ্র্যাগমেন্ট ব্যর্থ + ফলব্যাক নেই → মডালে ত্রুটি বার্তা', async () => {
    const env = makeEnv({ fetchImpl: () => Promise.reject(new Error('net')) });
    env.w.ProfileModal.open('streak');
    await tick();
    expect(env.d.querySelector('.pm-error').textContent).toBe('Err');
  });

  test('[data-pm-nav] ক্লিক একই মডালে নতুন পেজ আনে', async () => {
    const env = makeEnv();
    env.w.ProfileModal.open('login-history'); await tick();
    click(env.w, env.d.getElementById('nx'));
    await tick();
    expect(env.calls.map((c) => c[0])).toEqual(['/profile/modal/login-history', '/profile/modal/login-history?page=2']);
    expect(env.d.querySelectorAll('.pm-overlay')).toHaveLength(1);
  });

  test('একটার পর আরেকটা খুললে আগেরটা সরে যায় (একসাথে একটাই)', async () => {
    const env = makeEnv();
    env.w.ProfileModal.open('streak'); await tick();
    env.w.ProfileModal.open('badges'); await tick();
    expect(env.d.querySelectorAll('.pm-overlay')).toHaveLength(1);
  });
});

describe('ফ্র্যাগমেন্ট টেমপ্লেট রেন্ডার (bn + en)', () => {
  const stub = (lang) => {
    const dict = JSON.parse(read('locales/' + lang + '.json'));
    const t = new Proxy(function (k) { return dict[k] !== undefined ? dict[k] : k; }, { get: (o, k) => (typeof k === 'string' ? (dict[k] !== undefined ? dict[k] : k) : undefined) });
    return { t, lang, dict };
  };
  const evil = '<img src=x onerror=alert(1)>';
  const data = {
    streak: { streak: { current: 3, best: 5, nextMilestone: 7, nextMultiplier: 2, milestones: [{ streak: 3, multiplier: 1.5 }, { streak: 7, multiplier: 2 }], history: [{ description: evil, created_at: new Date(), amount: 10 }] } },
    badges: { badges: [{ icon: '🏅', name: evil, desc: 'd', earned: true, reward: 5 }, { icon: '🔒', name: 'n2', desc: 'd2', earned: false, reward: 9 }] },
    vip: { vip: { level: 1, current: { name: 'Bronze' }, next: { name: 'Silver' }, progress: 250, totalTurnover: 1000, toNext: 500, levels: [{ level: 1, name: 'Bronze', min_turnover: 0, upgrade_bonus: 0 }, { level: 2, name: 'Silver', min_turnover: 5000, upgrade_bonus: 50 }] } },
    'login-history': { logins: [{ deviceType: 'Mobile', browser: evil, os: 'Android', ip: '1.1.1.1', location: 'X', created_at: new Date(), is_new_device: true }], page: 2, hasMore: true },
    'app-download': {}, support: {}, 'claim-center': {}, feedback: {},
    responsible: { rg: { daily_deposit_limit: 500, self_exclude_until: null } },
    loyalty: { loyalty: { points: 700, coinValue: 70, minRedeem: 100, history: [{ reason: 'earn', points: 5, created_at: new Date() }, { reason: 'redeem', points: -100, created_at: new Date() }] }, vip: { level: 1, current: { name: 'Bronze' }, next: { name: 'Silver' }, progress: 40, toNext: 500 } },
    share: { share: { bonus: 20, claimed: false }, baseUrl: 'http://x', user: { referral_code: 'ABC' } },
    referral: { stats: { totalEarnings: 120, totalReferrals: 3, successfulReferrals: 2, pendingReferrals: 1, nextBonus: 50, nextStep: { state: 'first', needDeposit: 500, bonus: 50 }, program: { mode: 'slab', slabs: [{ min: 100, max: 499, amount: 20 }, { min: 500, max: null, amount: 50 }], minDeposit: 100, turnover: { sports: 1, casino: 2 } }, history: [{ reason: 'signup', amount: 10, from_username: '<b>x</b>', created_at: new Date(), level: 1 }], team: [{ username: '<i>u</i>', created_at: new Date(), signup_bonus_paid: true, bonus_held: false }] }, funnel: { clicks: 5, signups: 3, deposits: 2 }, share: { link: 'http://x/register?ref=ABC', whatsapp: 'http://w', telegram: 'http://t', facebook: 'http://f', messenger: 'http://m' } }
  };
  const names = Object.keys(data);

  test.each(names.flatMap((n) => [[n, 'en'], [n, 'bn']]))('%s (%s): রেন্ডার হয়, শিরোনাম আছে, কাঁচা কী নেই, লেআউট নেই', (n, lang) => {
    const { t } = stub(lang);
    const html = ejs.render(read('views/profile/modals/' + n + '.ejs'), { ...data[n], t, lang, user: { id: 1 } }, { filename: path.join(root, 'views/profile/modals/' + n + '.ejs') });
    expect(html).toMatch(/class="pm-frag" data-pm-title="[^"]+"/);
    expect(html).not.toMatch(/<html|<head|<body/);
    expect(html).not.toMatch(/\b(stk|bdg|vip|app|cc|faq|login)_[a-z_]+\b(?!["-])/);
  });

  test.each(['streak', 'badges', 'login-history'])('%s: ইউজার-ডেটা এস্কেপ হয় (XSS নয়)', (n) => {
    const { t } = stub('en');
    const html = ejs.render(read('views/profile/modals/' + n + '.ejs'), { ...data[n], t, lang: 'en', user: { id: 1 } }, { filename: 'x.ejs' });
    expect(html).not.toContain('<img src=x');
    expect(html).toContain('&lt;img');
  });

  test('লগইন-হিস্ট্রি পেজিং লিংক data-pm-nav ও ফ্র্যাগমেন্ট-URL; VIP বারে data-pm-w (inline style নয়)', () => {
    const { t } = stub('en');
    const lh = ejs.render(read('views/profile/modals/login-history.ejs'), { ...data['login-history'], t, lang: 'en', user: {} }, { filename: 'x.ejs' });
    expect(lh).toContain('href="/profile/modal/login-history?page=1" data-pm-nav');
    expect(lh).toContain('href="/profile/modal/login-history?page=3" data-pm-nav');
    const vip = ejs.render(read('views/profile/modals/vip.ejs'), { ...data.vip, t, lang: 'en', user: {} }, { filename: 'x.ejs' });
    expect(vip).toContain('data-pm-w="25"');
    expect(vip).not.toMatch(/style=/);
  });

  test('রেফারেল: ৪ ট্যাব-প্যানেল, কপি/শেয়ার হুক, ইউজার-ডেটা এস্কেপড, ফর্ম নেই', () => {
    const { t } = stub('en');
    const html = ejs.render(read('views/profile/modals/referral.ejs'), { ...data.referral, t, lang: 'en', user: {} }, { filename: 'x.ejs' });
    ['overview', 'goal', 'team', 'history'].forEach((k) => { expect(html).toContain('data-pm-tab="' + k + '"'); expect(html).toContain('data-pm-panel="' + k + '"'); });
    expect(html).toContain('data-pm-copy="http://x/register?ref=ABC"');
    expect(html).toContain('data-pm-share="http://x/register?ref=ABC"');
    expect(html).not.toContain('<b>x</b>');
    expect(html).not.toContain('<i>u</i>');
    expect(html).not.toMatch(/<form/);
  });

  test('ব্যাজ তালিকায় অর্জিত ও বাকি দুটোই আসে', () => {
    const { t } = stub('en');
    const html = ejs.render(read('views/profile/modals/badges.ejs'), { ...data.badges, t, lang: 'en', user: {} }, { filename: 'x.ejs' });
    expect((html.match(/class="pm-badge( pm-on)?"/g) || []).length).toBe(2);
    expect(html).toContain('1 / 2');
  });
});

describe('স্ট্যাটিক: হুক-তালিকা ও ওয়্যারিং', () => {
  const routeKeys = () => {
    const s = read('routes/profile.js');
    const block = s.slice(s.indexOf('const PM_FRAGMENTS = {'), s.indexOf("router.get('/modal/:name'"));
    return Array.from(block.matchAll(/^\s{2}(?:'([a-z-]+)'|([a-z]+)):\s*\{/gm)).map((m) => m[1] || m[2]).sort();
  };
  const walk = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? walk(path.join(d, e.name)) : [path.join(d, e.name)]));

  test('রুটের ফ্র্যাগমেন্ট-তালিকা (সর্টেড)', () => {
    // history / stats / transactions নতুন — তিনটেই শুধু-পড়া সারাংশ ফ্র্যাগমেন্ট
    // (নিজ নিজ পেজের একই SELECT, ফিল্টার ছাড়া ও ছোট LIMIT-এ)। কোনো লেখা/ক্লেইম নেই।
    expect(routeKeys()).toEqual(['app-download', 'badges', 'cards', 'claim-center', 'feedback', 'history', 'login-history', 'loyalty', 'referral', 'responsible', 'security-card-add', 'security-devices', 'security-password', 'security-personal', 'security-pin-change', 'security-pin-create', 'security-pin-reset', 'share', 'stats', 'streak', 'support', 'transactions', 'vip']);
  });

  test('ভিউয়ের প্রতিটা data-pm মান রুটে আছে; প্রতিটা ফ্র্যাগমেন্টের টেমপ্লেট আছে', () => {
    const keys = routeKeys();
    const used = new Set();
    walk(path.join(root, 'views')).filter((f) => f.endsWith('.ejs')).forEach((f) => {
      Array.from(fs.readFileSync(f, 'utf8').matchAll(/data-pm="([a-z-]+)"/g)).forEach((m) => used.add(m[1]));
    });
    used.forEach((u) => expect(keys).toContain(u));
    keys.forEach((k) => expect(fs.existsSync(path.join(root, 'views/profile/modals/' + k + '.ejs'))).toBe(true));
  });

  test('হুক সঠিক পেজে: রিওয়ার্ড (স্ট্রিক, ক্লেইম-সেন্টার), হোম (VIP, অ্যাপ), সিকিউরিটি (লগইন হিস্ট্রি); href ফলব্যাক অপরিবর্তিত', () => {
    const rw = read('views/profile/rewards.ejs');
    expect(rw).toContain('href="/profile/streak" data-pm="streak"');
    expect(rw).not.toContain('href="/profile/claim-center" data-pm="claim-center"'); // মালিকের সিদ্ধান্তে বোতাম সরানো
    const idx = read('views/profile/index.ejs');
    expect(idx).toContain('href="/profile/vip" class="mc-tile" data-pm="vip"');
    expect(idx).toContain('href="/profile/app-download" class="mc-tile" data-pm="app-download"');
    expect(read('views/profile/security.ejs')).toContain('href="/profile/login-history" data-pm="login-history"');
    ['rewards', 'index', 'security'].forEach((v) => expect(read('views/profile/' + v + '.ejs')).toContain("partials/profile-modal-assets"));
  });

  test('/promotions-এ কোনো মডাল-হুক ঢোকেনি', () => {
    const promo = fs.existsSync(path.join(root, 'views/promotions.ejs')) ? read('views/promotions.ejs') : '';
    expect(promo).not.toContain('data-pm=');
  });

  test('অ্যাচিভমেন্ট মডালের "সব দেখুন" ProfileModal-এ ব্যাজ খোলে (ফলব্যাক href সহ)', () => {
    const f = read('public/js/reward-flows.js');
    expect(f).toContain("w.ProfileModal.open('badges', { fallback: '/profile/badges' })");
  });

  test('ফ্র্যাগমেন্ট রুট শুধু-পড়া (GET), হোয়াইটলিস্টেড, স্ট্যাটিক ফাইল innerHTML-এ সার্ভার-রেন্ডার ছাড়া কিছু নেই', () => {
    const s = read('routes/profile.js');
    expect(s).toContain("router.get('/modal/:name', isAuth,");
    expect(s).not.toMatch(/router\.post\('\/modal/);
    expect(src).not.toMatch(/innerHTML\s*[+]?=\s*[^;]*(location|search|hash|params)/i);
  });

  test('CSS: ✕ ও বাটন ≥৪৪px, reduced-motion, কনফার্মের (১০০৫০) নিচে, রিওয়ার্ড মডালের সমান স্তরে', () => {
    const c = read('public/css/profile-modal.css');
    expect(c).toMatch(/\.pm-close\{[^}]*width:44px;height:44px/);
    expect(c).toMatch(/\.pm-btn\{[^}]*min-height:44px/);
    expect(c).toContain('prefers-reduced-motion:reduce');
    // স্ট্যাকিং ক্রম (floating-promo.ejs এখন সব প্রধান পেজে বসে):
    //   #lpPromo 9990 < #lpPanel 10005 < #lpPopup 10010 < .dr-overlay 10020
    //   < ProfileModal/RewardModal 10025 < .lpFrame-overlay 10030 < .uc-overlay 10050
    // অর্থাৎ ইউজার নিজে যে পপআপ খোলে সেটা অ্যাডমিনের স্বয়ংক্রিয় প্রোমো পপআপের
    // ওপরে আসে, কিন্তু নিশ্চিতকরণ মডাল সবার ওপরেই থাকে।
    const pmZ = Number(/\.pm-overlay\{[^}]*z-index:(\d+)/.exec(c)[1]);
    const rmZ = Number(/\.rm-overlay\{[^}]*z-index:(\d+)/.exec(read('public/css/reward-modal.css'))[1]);
    const ucZ = Number(/\.uc-overlay\{[^}]*z-index:(\d+)/.exec(read('public/css/ui-confirm.css'))[1]);
    expect(pmZ).toBe(10025);
    expect(rmZ).toBe(pmZ);
    expect(pmZ).toBeGreaterThan(10010); // #lpPopup (অ্যাডমিন প্রোমো পপআপ)
    expect(ucZ).toBeGreaterThan(pmZ);
  });
});

describe('সারির বিস্তারিত মডাল (data-pm-row)', () => {
  const payload = JSON.stringify({ title: 'Match <b>A</b>', tone: 'won', rows: [['Stake', '৳100'], ['Selection', '<img src=x onerror=alert(1)>']] });
  function rowEnv() {
    const env = makeEnv();
    const row = env.d.createElement('div');
    row.id = 'row'; row.setAttribute('role', 'button'); row.setAttribute('tabindex', '0'); row.setAttribute('data-pm-row', payload);
    row.innerHTML = '<span id="in">x</span><a id="lk" href="#z">e</a><form id="fm"><button id="bt" type="button">c</button></form>';
    env.d.body.appendChild(row);
    return env;
  }
  test('সারিতে ক্লিক → বিস্তারিত, কোনো ফেচ নয়, মান textContent (XSS নয়)', () => {
    const env = rowEnv();
    click(env.w, env.d.getElementById('in'));
    expect(env.calls).toHaveLength(0);
    expect(env.d.querySelector('.pm-title').textContent).toBe('Match <b>A</b>');
    const dds = env.d.querySelectorAll('.pm-kv dd');
    expect(dds[0].textContent).toBe('৳100');
    expect(dds[1].textContent).toBe('<img src=x onerror=alert(1)>');
    expect(env.d.querySelector('.pm-kv img')).toBeNull();
    expect(env.d.querySelector('.pm-kv').className).toContain('pm-tone-won');
  });
  test('সারির ভেতরের লিংক/বাটন/ফর্মে ক্লিক বিস্তারিত খোলে না', () => {
    const env = rowEnv();
    ['lk', 'bt'].forEach((id) => click(env.w, env.d.getElementById(id)));
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
  });
  test('কীবোর্ড Enter/Space দিয়ে খোলে; ESC-এ বন্ধ', () => {
    const env = rowEnv();
    const row = env.d.getElementById('row'); row.focus();
    row.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }));
    expect(env.d.querySelector('.pm-overlay')).not.toBeNull();
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
    row.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: ' ', bubbles: true, cancelable: true }));
    expect(env.d.querySelector('.pm-overlay')).not.toBeNull();
  });
  test('ভাঙা JSON চুপচাপ উপেক্ষিত', () => {
    const env = rowEnv();
    env.d.getElementById('row').setAttribute('data-pm-row', '{bad');
    click(env.w, env.d.getElementById('in'));
    expect(env.d.querySelector('.pm-overlay')).toBeNull();
  });
  test('কপি/শেয়ার হুক: কপি → clipboard + টোস্ট', async () => {
    const env = makeEnv();
    const copied = []; env.w.navigator.clipboard = { writeText: (t) => { copied.push(t); return Promise.resolve(); } };
    env.w.ProfileModal.open('referral'); await tick();
    env.d.querySelector('.pm-body').innerHTML = '<div class="pm-frag" data-pm-title="R"><button id="cp" data-pm-copy="http://x/y" data-pm-copied="OK!">c</button></div>';
    click(env.w, env.d.getElementById('cp'));
    await tick();
    expect(copied).toEqual(['http://x/y']);
  });
});

describe('স্ট্যাটিক: তালিকা-পেজ ও রেফারেল ওয়্যারিং', () => {
  // মালিকের সিদ্ধান্ত: বাজির ইতিহাস, লাভ-লস ও লেনদেন ইতিহাসের ভেতরে পপআপ নেই (সব তথ্য সারিতেই দেখায়)
  test.each(['views/profile/history.ejs', 'views/profile/transactions.ejs'])('%s: ভেতরে সারি-পপআপ নেই', (f) => {
    expect(read(f)).not.toContain('data-pm-row');
  });
  test.each(['views/payment/history.ejs'])('%s: data-pm-row, কীবোর্ড-অ্যাক্সেস, অ্যাসেট', (f) => {
    const s = read(f);
    expect(s).toContain('data-pm-row="<%= JSON.stringify(');
    expect(s).toContain('role="button" tabindex="0"');
    expect(s).toContain("partials/profile-modal-assets");
  });
  test('ফিল্টার ফর্ম পেজেই আছে (GET), সারি-মডালের জন্য সরানো হয়নি', () => {
    expect(read('views/profile/history.ejs')).toContain('method="GET" action="/profile/history"');
    expect(read('views/profile/history.ejs')).toContain('method="GET" action="/profile/stats"');
    expect(read('views/payment/history.ejs')).toContain('action="/payment/history"');
  });
  test('transactions.ejs-এ লুপ ভেরিয়েবল অনুবাদ-ফাংশন t ঢাকে না', () => {
    expect(read('views/profile/transactions.ejs')).not.toMatch(/forEach\(t\s*=>/);
  });
  test('রেফারেল হুক: রিওয়ার্ড ও হোম; নতুন কী দুই ভাষায়', () => {
    expect(read('views/profile/rewards.ejs')).toContain('href="/profile/referral" data-pm="referral"');
    expect(read('views/profile/index.ejs')).toContain('href="/profile/referral" class="mc-tile" data-pm="referral"');
    ['en', 'bn'].forEach((l) => {
      const d = JSON.parse(read('locales/' + l + '.json'));
      ['ref_link_copied', 'ref_share_title', 'pm_tab_overview', 'pm_tab_bonus', 'pm_tab_team', 'pm_tab_history'].forEach((k) => expect(d[k]).toBeTruthy());
    });
  });
});

describe('ফর্ম-মডাল (form[data-pm-form])', () => {
  const FRAG = '<div class="pm-frag" data-pm-title="F"><div data-pm-msgs></div><form id="pf" action="/profile/feedback" method="POST" data-pm-form data-pm-reset><input type="hidden" name="_csrf" value="TOK"><textarea id="ta" name="message" data-pm-filter></textarea><button id="sb" type="submit">go</button></form></div>';
  function formEnv(postImpl) {
    const posts = [];
    const env = makeEnv({
      fetchImpl: (url, opts) => {
        if (opts && opts.method === 'POST') { posts.push([url, opts]); return postImpl(url, opts); }
        env.getCalls.push(url);
        return Promise.resolve({ ok: true, text: () => Promise.resolve(url.indexOf('/share') > -1 ? '<div class="pm-frag" data-pm-title="S"><p>new</p></div>' : FRAG) });
      }
    });
    env.getCalls = []; env.posts = posts;
    return env;
  }
  const flashRes = (cls, msg, ok = true) => () => Promise.resolve({ ok, text: () => Promise.resolve('<html><body><div class="alert ' + cls + '">' + msg + '</div></body></html>') });
  const submit = async (env) => { env.d.getElementById('pf').dispatchEvent(new env.w.Event('submit', { bubbles: true, cancelable: true })); await tick(); };
  const open = async (env) => { env.w.ProfileModal.open('feedback'); await tick(); env.d.getElementById('ta').value = 'hello'; };

  test('সফল: একই action/method, _csrf ও ফিল্ড-নাম সহ POST; সার্ভারের সফল বার্তা মডালের ভেতরে; ফর্ম রিসেট', async () => {
    const env = formEnv(flashRes('alert-success', '✅ Thanks!'));
    await open(env); await submit(env);
    expect(env.posts).toHaveLength(1);
    expect(env.posts[0][0]).toBe('/profile/feedback');
    expect(env.posts[0][1].method).toBe('POST');
    expect(env.posts[0][1].body).toBe('_csrf=TOK&message=hello');
    expect(env.posts[0][1].headers['X-Requested-With']).toBe('XMLHttpRequest');
    expect(env.d.querySelector('.pm-msg-ok').textContent).toContain('Thanks!');
    expect(env.d.getElementById('ta').value).toBe('');
    expect(env.d.querySelector('.pm-overlay')).not.toBeNull();
  });

  test('সার্ভারের ব্যর্থতার বার্তা ইউজার দেখতে পায়', async () => {
    const env = formEnv(flashRes('alert-error', '❌ Could not save'));
    await open(env); await submit(env);
    expect(env.d.querySelector('.pm-msg-err').textContent).toContain('Could not save');
    expect(env.d.getElementById('ta').value).toBe('hello');
    expect(env.d.getElementById('sb').disabled).toBe(false);
  });

  test('ফ্ল্যাশ ছাড়া non-ok (যেমন CSRF 403) → সাধারণ ত্রুটি; নেটওয়ার্ক ব্যর্থতাও', async () => {
    const e1 = formEnv(() => Promise.resolve({ ok: false, text: () => Promise.resolve('Forbidden') }));
    await open(e1); await submit(e1);
    expect(e1.d.querySelector('.pm-msg-err').textContent).toContain('Err');
    const e2 = formEnv(() => Promise.reject(new Error('net')));
    await open(e2); await submit(e2);
    expect(e2.d.querySelector('.pm-msg-err')).not.toBeNull();
    expect(e2.d.getElementById('sb').disabled).toBe(false);
  });

  test('JSON ত্রুটি-বডির বার্তা দেখায়', async () => {
    const env = formEnv(() => Promise.resolve({ ok: false, text: () => Promise.resolve(JSON.stringify({ ok: false, message: 'Rate limited' })) }));
    await open(env); await submit(env);
    expect(env.d.querySelector('.pm-msg-err').textContent).toContain('Rate limited');
  });

  test('কনটেন্ট-ফিল্টার খারাপ বললে POST যায় না, সতর্কবার্তা মডালে', async () => {
    const env = formEnv(flashRes('alert-success', 'x'));
    env.w.contentFilterIsBad = () => true;
    await open(env); await submit(env);
    expect(env.posts).toHaveLength(0);
    expect(env.d.querySelector('.pm-msg-err').textContent).toContain('Inappropriate');
  });

  test('চলমান জমার সময় বাটন ডিসেবল ও ডাবল-সাবমিট নয়', async () => {
    let release; const gate = new Promise((r) => { release = r; });
    const env = formEnv(() => gate.then(() => ({ ok: true, text: () => Promise.resolve('<div class="alert alert-success">ok</div>') })));
    await open(env);
    const f = env.d.getElementById('pf');
    f.dispatchEvent(new env.w.Event('submit', { bubbles: true, cancelable: true }));
    f.dispatchEvent(new env.w.Event('submit', { bubbles: true, cancelable: true }));
    expect(env.posts).toHaveLength(1);
    expect(env.d.getElementById('sb').disabled).toBe(true);
    release(); await tick();
    expect(env.d.getElementById('sb').disabled).toBe(false);
  });

  test('data-pm-reload: সফলের পর ফ্র্যাগমেন্ট নতুন করে আসে এবং বার্তা দেখায়', async () => {
    const env = formEnv(flashRes('alert-success', '✅ Bonus added'));
    env.w.ProfileModal.open('share'); await tick();
    env.d.querySelector('.pm-body').innerHTML = '<div class="pm-frag" data-pm-title="S"><div data-pm-msgs></div><form id="pf" action="/profile/share/claim" method="POST" data-pm-form data-pm-reload="share"><button id="sb" type="submit">c</button></form></div>';
    env.d.getElementById('pf').dispatchEvent(new env.w.Event('submit', { bubbles: true, cancelable: true }));
    for (let i = 0; i < 8; i++) await new Promise((r) => setTimeout(r, 40));
    expect(env.posts[0][0]).toBe('/profile/share/claim');
    expect(env.getCalls.filter((u) => u === '/profile/modal/share').length).toBeGreaterThanOrEqual(2);
    expect(env.d.querySelector('.pm-msg-ok').textContent).toContain('Bonus added');
  });

  test('মডালের বাইরের ফর্মে হস্তক্ষেপ নেই', async () => {
    const env = formEnv(flashRes('alert-success', 'x'));
    const f = env.d.createElement('form'); f.setAttribute('data-pm-form', ''); env.d.body.appendChild(f);
    const ev = new env.w.Event('submit', { bubbles: true, cancelable: true }); f.dispatchEvent(ev);
    expect(ev.defaultPrevented).toBe(false);
  });
});

describe('স্ট্যাটিক: ফিডব্যাক/শেয়ার ওয়্যারিং', () => {
  test('ফর্ম হুবহু একই action/method/name/_csrf ধরে রেখেছে', () => {
    const fb = read('views/profile/modals/feedback.ejs');
    expect(fb).toContain('action="/profile/feedback" method="POST"');
    expect(fb).toContain('name="_csrf"');
    expect(fb).toContain('name="message"');
    const sh = read('views/profile/modals/share.ejs');
    expect(sh).toContain('action="/profile/share/claim" method="POST"');
    expect(sh).toContain('name="_csrf"');
  });
  test('পুরনো POST রুট অপরিবর্তিত (মডাল রুটে POST নেই)', () => {
    const s = read('routes/profile.js');
    expect(s).toContain("router.post('/feedback', isAuth, async");
    expect(s).toContain("router.post('/share/claim', isAuth, claimLimiter");
  });
  test('হুক: হোম (ফিডব্যাক, শেয়ার), সাপোর্ট ফ্র্যাগমেন্ট (ফিডব্যাক); কনটেন্ট-ফিল্টার ও লেবেল অ্যাসেটে', () => {
    const idx = read('views/profile/index.ejs');
    expect(idx).toContain('href="/profile/feedback" class="mc-tile" data-pm="feedback"');
    expect(idx).toContain('href="/profile/share" class="mc-tile" data-pm="share"');
    expect(read('views/profile/modals/support.ejs')).toContain('data-pm="feedback"');
    const a = read('views/partials/profile-modal-assets.ejs');
    expect(a).toContain('/js/content-filter.js');
    expect(a).toContain("filterBad: t('filter_warning')");
  });
});

describe('স্ট্যাটিক: দায়িত্বশীল গেমিং ও লয়্যালটি ওয়্যারিং (স্তর ৩ক)', () => {
  test('ফর্ম হুবহু একই action/method/name/_csrf; পাসওয়ার্ড/টাকার ব্যাকএন্ড রুট অপরিবর্তিত', () => {
    const rg = read('views/profile/modals/responsible.ejs');
    expect(rg).toContain('action="/profile/responsible/deposit-limit" method="POST"');
    expect(rg).toContain('action="/profile/responsible/self-exclude" method="POST"');
    expect(rg).toContain('name="limit"');
    expect(rg).toContain('name="days"');
    expect((rg.match(/name="_csrf"/g) || []).length).toBe(2);
    const ly = read('views/profile/modals/loyalty.ejs');
    expect((ly.match(/action="\/profile\/loyalty\/redeem" method="POST"/g) || []).length).toBe(2);
    expect((ly.match(/name="_csrf"/g) || []).length).toBe(2);
    expect(ly).toContain('name="points"');
    const r = read('routes/profile.js');
    expect(r).toContain("router.post('/responsible/deposit-limit', isAuth, async");
    expect(r).toContain("router.post('/responsible/self-exclude', isAuth, async");
    expect(r).toContain("router.post('/loyalty/redeem', isAuth, claimLimiter, async");
  });
  test('সেলফ-এক্সক্লুশন সাধারণ জমা (সেশন শেষ হয়) ও data-confirm সহ; ডিপোজিট-লিমিট/রিডিম data-pm-form + reload', () => {
    const rg = read('views/profile/modals/responsible.ejs');
    expect(rg).toMatch(/self-exclude" method="POST" data-confirm=/);
    expect(rg).not.toMatch(/self-exclude"[^>]*data-pm-form/);
    expect(rg).toMatch(/deposit-limit" method="POST" data-pm-form data-pm-reload="responsible"/);
    expect(read('views/profile/modals/loyalty.ejs')).toMatch(/redeem" method="POST" data-pm-form data-pm-reload="loyalty"/);
  });
  test('হুক: হোম (দায়িত্বশীল গেমিং), VIP ফ্র্যাগমেন্ট (লয়্যালটি); href ফলব্যাক অপরিবর্তিত', () => {
    expect(read('views/profile/index.ejs')).toContain('href="/profile/responsible" class="mc-tile" data-pm="responsible"');
    expect(read('views/profile/modals/vip.ejs')).toContain('href="/profile/loyalty" data-pm="loyalty"');
  });
  test('নতুন ক্লাস CSS-এ আছে', () => {
    const css = read('public/css/profile-modal.css');
    ['.pm-btn-danger', '.pm-pos', '.pm-neg', '.pm-center'].forEach((c) => expect(css).toContain(c));
  });
});

describe('কার্ড/ওয়ালেট পপআপ ফ্র্যাগমেন্ট', () => {
  const ejsR = require('ejs');
  const en = JSON.parse(read('locales/en.json'));
  const t = (k) => en[k] || k;
  Object.keys(en).forEach((k) => { t[k] = en[k]; });
  const render = (data) => ejsR.render(read('views/profile/modals/cards.ejs'), { t, lang: 'en', user: {}, csrfToken: 'TOK', ...data }, { filename: 'x.ejs' });

  test('তালিকা: ই-ওয়ালেট ও ক্রিপ্টো, মোছার ফর্ম পুরনো রুটে, CSRF সহ', () => {
    const html = render({ cards: [{ id: 7, bank_name: 'bKash', account_number: '017' }], cryptoCards: [{ id: 9, bank_name: 'Bitcoin', account_number: 'bc1x' }] });
    expect(html).toContain('action="/profile/cards/delete/7"');
    expect(html).toContain('action="/profile/cards/delete/9"');
    expect(html).toContain('/images/bkash.png');
    expect((html.match(/name="_csrf" value="TOK"/g) || []).length).toBeGreaterThanOrEqual(4);
    expect(html).toContain('data-pm-reload="cards"');
  });

  test('যোগ ফর্ম: action, wallet_kind ও bank_name/account_number নাম অপরিবর্তিত', () => {
    const html = render({ cards: [], cryptoCards: [] });
    expect((html.match(/action="\/profile\/cards\/add" method="POST"/g) || []).length).toBe(2);
    expect(html).toContain('name="wallet_kind" value="ewallet"');
    expect(html).toContain('name="wallet_kind" value="crypto"');
    expect((html.match(/name="bank_name"/g) || []).length).toBe(2);
    expect((html.match(/name="account_number"/g) || []).length).toBe(2);
  });

  test('ব্যবহারকারীর ডেটা এস্কেপড; লোড-ব্যর্থ হলে ত্রুটি বার্তা, ফর্ম নয়', () => {
    const html = render({ cards: [{ id: 1, bank_name: '<img src=x onerror=1>', account_number: '1' }], cryptoCards: [] });
    expect(html).not.toContain('<img src=x');
    const bad = render({ cards: [], cryptoCards: [], loadError: true });
    expect(bad).toContain('role="alert"');
    expect(bad).not.toContain('/profile/cards/add');
  });

  test('হোমের হুক ও ফলব্যাক href', () => {
    expect(read('views/profile/index.ejs')).toContain('href="/profile/cards" data-pm="cards"');
  });
});
