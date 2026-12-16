// ব্যাক-নেভিগেশন: [data-back] রেফারার একই origin হলে history.back(), নইলে href ফলব্যাক
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const src = fs.readFileSync(path.join(root, 'public/js/back-nav.js'), 'utf8');

function makeEnv({ referrer, url = 'http://localhost/profile/streak', historyLength = 3 }) {
  const dom = new JSDOM(
    '<!doctype html><html><body><a id="b" href="/profile" data-back><i id="ic">←</i></a></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url, referrer: referrer || undefined }
  );
  const w = dom.window;
  let backCalls = 0;
  Object.defineProperty(w.history, 'length', { value: historyLength, configurable: true });
  w.history.back = () => { backCalls++; };
  w.eval(src);
  return { w, backCount: () => backCalls };
}

function click(w, id) {
  const ev = new w.MouseEvent('click', { bubbles: true, cancelable: true, button: 0 });
  w.document.getElementById(id).dispatchEvent(ev);
  return ev;
}

describe('back-nav.js', () => {
  test('একই origin রেফারার + ইতিহাস আছে → history.back(), ডিফল্ট বন্ধ', () => {
    const { w, backCount } = makeEnv({ referrer: 'http://localhost/profile/rewards' });
    const ev = click(w, 'b');
    expect(backCount()).toBe(1);
    expect(ev.defaultPrevented).toBe(true);
  });

  test('ভেতরের আইকনে ক্লিক করলেও কাজ করে', () => {
    const { w, backCount } = makeEnv({ referrer: 'http://localhost/profile/rewards' });
    click(w, 'ic');
    expect(backCount()).toBe(1);
  });

  test('একই origin কিন্তু রেফারার নেই → href ফলব্যাক', () => {
    const { w, backCount } = makeEnv({ referrer: '' });
    const ev = click(w, 'b');
    expect(backCount()).toBe(0);
    expect(ev.defaultPrevented).toBe(false);
  });

  test('ভিন্ন origin রেফারার → href ফলব্যাক', () => {
    const { w, backCount } = makeEnv({ referrer: 'https://example.com/x' });
    const ev = click(w, 'b');
    expect(backCount()).toBe(0);
    expect(ev.defaultPrevented).toBe(false);
  });

  test('একই origin রেফারার কিন্তু ইতিহাস ১ (নতুন ট্যাব) → href ফলব্যাক', () => {
    const { w, backCount } = makeEnv({ referrer: 'http://localhost/profile/rewards', historyLength: 1 });
    const ev = click(w, 'b');
    expect(backCount()).toBe(0);
    expect(ev.defaultPrevented).toBe(false);
  });

  test('রেফারার একই পেজ (ফর্ম POST → redirect) → href ফলব্যাক', () => {
    const { w, backCount } = makeEnv({ referrer: 'http://localhost/profile/streak' });
    const ev = click(w, 'b');
    expect(backCount()).toBe(0);
    expect(ev.defaultPrevented).toBe(false);
  });

  test('মডিফায়ার কী চাপা থাকলে (নতুন ট্যাব) হস্তক্ষেপ নয়', () => {
    const { w, backCount } = makeEnv({ referrer: 'http://localhost/profile/rewards' });
    const ev = new w.MouseEvent('click', { bubbles: true, cancelable: true, button: 0, ctrlKey: true });
    w.document.getElementById('b').dispatchEvent(ev);
    expect(backCount()).toBe(0);
    expect(ev.defaultPrevented).toBe(false);
  });
});

describe('ভিউতে data-back', () => {
  const views = [
    'profile/streak', 'profile/loyalty', 'profile/badges', 'profile/referral', 'profile/share',
    'profile/vip', 'profile/wheel', 'profile/history', 'profile/transactions', 'profile/freebet',
    'profile/missions', 'profile/periodic', 'profile/contest', 'profile/feedback', 'profile/support',
    'profile/app-download', 'profile/responsible', 'profile/cards', 'profile/claim-center',
    'profile/login-history', 'payment/deposit', 'payment/withdraw', 'payment/wallet'
  ];
  const fallback = { 'profile/claim-center': '/promotions', 'profile/login-history': '/profile/security' };

  test.each(views)('%s: ব্যাক-লিংকে data-back আছে এবং href ফলব্যাক অপরিবর্তিত', (v) => {
    const s = fs.readFileSync(path.join(root, 'views', v + '.ejs'), 'utf8');
    const href = fallback[v] || '/profile';
    expect(s).toContain('href="' + href + '" data-back');
  });

  test('head.ejs back-nav.js লোড করে এবং ফাইলটি আছে', () => {
    const head = fs.readFileSync(path.join(root, 'views/partials/head.ejs'), 'utf8');
    expect(head).toMatch(/src="\/js\/back-nav\.js/);
  });
});
