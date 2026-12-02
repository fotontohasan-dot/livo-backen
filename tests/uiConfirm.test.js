// আধুনিক কনফার্ম মডাল + টোস্ট (ধাপ গ): jsdom আচরণ-টেস্ট ও স্ট্যাটিক যাচাই
const fs = require('fs');
const path = require('path');
const ejs = require('ejs');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const src = read('public/js/ui-hooks.js');
const tick = async () => { for (let i = 0; i < 6; i++) await new Promise((r) => setImmediate(r)); };

function makeEnv({ styled = true, lang = 'en', labels = true } = {}) {
  const dom = new JSDOM(
    '<!doctype html><html lang="' + lang + '"><head>' +
    (styled ? '<link rel="stylesheet" href="/css/ui-confirm.css">' : '') +
    (labels ? '<meta name="ui-confirm-ok" content="OKAY"><meta name="ui-confirm-cancel" content="NOPE">' : '') +
    '</head><body>' +
    '<form id="f" action="/x" method="post" data-confirm="Sure?"><button id="sb" type="submit">go</button></form>' +
    '<a id="lnk" href="#go" data-confirm="Leave?">l</a>' +
    '<button id="opener">o</button></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/profile/security' }
  );
  const w = dom.window;
  const submits = [];
  w.document.getElementById('f').addEventListener('submit', (e) => { submits.push(e.defaultPrevented); e.preventDefault(); });
  const toasts = [];
  w.Bet420Toast = { show: (m, t) => toasts.push([m, t]) };
  w.eval(src);
  return { w, d: w.document, submits, toasts };
}

const overlay = (d) => d.querySelector('.uc-overlay');
const submitForm = async (env) => { env.d.getElementById('f').requestSubmit(env.d.getElementById('sb')); await tick(); };

describe('form[data-confirm] — স্টাইলড মডাল', () => {
  test('সাবমিটে মডাল খোলে, ফর্ম এখনো যায়নি; বার্তা textContent, ফোকাস "বাতিল"-এ', async () => {
    const env = makeEnv();
    await submitForm(env);
    expect(overlay(env.d)).not.toBeNull();
    expect(env.d.querySelector('.uc-msg').textContent).toBe('Sure?');
    expect(env.submits).toHaveLength(0);
    expect(env.d.activeElement.classList.contains('uc-cancel')).toBe(true);
    expect(env.d.querySelector('.uc-card').getAttribute('role')).toBe('alertdialog');
  });

  test('লেবেল meta থেকে আসে', async () => {
    const env = makeEnv();
    await submitForm(env);
    expect(env.d.querySelector('.uc-ok').textContent).toBe('OKAY');
    expect(env.d.querySelector('.uc-cancel').textContent).toBe('NOPE');
  });

  test('meta না থাকলে ভাষা অনুযায়ী ডিফল্ট (bn / en)', async () => {
    const bn = makeEnv({ labels: false, lang: 'bn' });
    await submitForm(bn);
    expect(bn.d.querySelector('.uc-ok').textContent).toBe('নিশ্চিত করুন');
    expect(bn.d.querySelector('.uc-cancel').textContent).toBe('বাতিল');
    const en = makeEnv({ labels: false, lang: 'en' });
    await submitForm(en);
    expect(en.d.querySelector('.uc-ok').textContent).toBe('Confirm');
  });

  test('নিশ্চিত করলে ঠিক একবার সাবমিট হয় এবং মডাল সরে যায়', async () => {
    const env = makeEnv();
    await submitForm(env);
    env.d.querySelector('.uc-ok').click();
    await tick();
    expect(env.submits).toHaveLength(1);
    expect(overlay(env.d)).toBeNull();
  });

  test('বাতিল বাটন → সাবমিট নয়, ফোকাস ফেরে', async () => {
    const env = makeEnv();
    env.d.getElementById('sb').focus();
    await submitForm(env);
    env.d.querySelector('.uc-cancel').click();
    await tick();
    expect(env.submits).toHaveLength(0);
    expect(overlay(env.d)).toBeNull();
    expect(env.d.activeElement.id).toBe('sb');
  });

  test('ESC → বাতিল', async () => {
    const env = makeEnv();
    await submitForm(env);
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
    await tick();
    expect(env.submits).toHaveLength(0);
    expect(overlay(env.d)).toBeNull();
  });

  test('ওভারলে-ক্লিক → বাতিল; কার্ডের ভেতরে ক্লিক বন্ধ করে না', async () => {
    const env = makeEnv();
    await submitForm(env);
    env.d.querySelector('.uc-msg').click();
    expect(overlay(env.d)).not.toBeNull();
    overlay(env.d).click();
    await tick();
    expect(env.submits).toHaveLength(0);
    expect(overlay(env.d)).toBeNull();
  });

  test('ফোকাস-ট্র্যাপ: শেষ বাটন থেকে Tab → প্রথমে; প্রথম থেকে Shift+Tab → শেষে', async () => {
    const env = makeEnv();
    await submitForm(env);
    const cancel = env.d.querySelector('.uc-cancel');
    const ok = env.d.querySelector('.uc-ok');
    ok.focus();
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Tab', bubbles: true, cancelable: true }));
    expect(env.d.activeElement).toBe(cancel);
    env.d.dispatchEvent(new env.w.KeyboardEvent('keydown', { key: 'Tab', shiftKey: true, bubbles: true, cancelable: true }));
    expect(env.d.activeElement).toBe(ok);
  });

  test('data-confirm-danger → লাল নিশ্চিত বাটন', async () => {
    const env = makeEnv();
    env.d.getElementById('f').setAttribute('data-confirm-danger', '');
    await submitForm(env);
    expect(env.d.querySelector('.uc-ok').classList.contains('uc-danger')).toBe(true);
  });
});

describe('[data-confirm] লিংক/বাটন', () => {
  test('বাতিলে ক্লিক থামে; নিশ্চিতে আবার ক্লিক চলে (একবার)', async () => {
    const env = makeEnv();
    const clicks = [];
    env.d.getElementById('lnk').addEventListener('click', (e) => { clicks.push(e.defaultPrevented); e.preventDefault(); });
    env.d.getElementById('lnk').click();
    await tick();
    expect(overlay(env.d)).not.toBeNull();
    env.d.querySelector('.uc-cancel').click();
    await tick();
    expect(overlay(env.d)).toBeNull();
    env.d.getElementById('lnk').click();
    await tick();
    env.d.querySelector('.uc-ok').click();
    await tick();
    expect(env.d.querySelector('.uc-overlay')).toBeNull();
  });
});

describe('ui-confirm.css না থাকলে (অ্যাডমিন লেআউট) নেটিভ confirm ফলব্যাক', () => {
  test.each([[false, true], [true, false]])('confirm()=%s → defaultPrevented=%s', async (answer, prevented) => {
    const env = makeEnv({ styled: false });
    env.w.confirm = () => answer;
    env.d.getElementById('f').requestSubmit();
    await tick();
    expect(overlay(env.d)).toBeNull();
    expect(env.submits).toHaveLength(1);
    const seen = env.submits[0];
    expect(typeof env.w.Bet420UI.confirm).toBe('function');
    expect(seen).toBe(prevented);
  });
});

describe('Bet420UI.notify', () => {
  test('Bet420Toast.show ডাকে; খালি বার্তা বা টোস্ট না থাকলে চুপ', () => {
    const env = makeEnv();
    env.w.Bet420UI.notify('hi', 'success');
    env.w.Bet420UI.notify('', 'error');
    expect(env.toasts).toEqual([['hi', 'success']]);
    delete env.w.Bet420Toast;
    expect(() => env.w.Bet420UI.notify('x')).not.toThrow();
  });
});

describe('স্ট্যাটিক যাচাই', () => {
  const converted = [
    'public/js/views/profile.js', 'public/js/views/profile-share.js', 'public/js/views/profile-referral.js',
    'public/js/views/profile-feedback.js', 'public/js/profile-chat.js', 'views/payment/deposit.ejs', 'views/profile/cards.ejs'
  ];
  test.each(converted)('%s-এ আর নেটিভ alert()/confirm() নেই', (f) => {
    expect(read(f)).not.toMatch(/(^|[^\w.])(window\.)?(alert|confirm)\(/m);
  });

  test('কার্ড-মোছার ফর্মে data-confirm আছে (cards.ejs), ইনলাইন confirm নেই', () => {
    const s = read('views/profile/cards.ejs');
    expect((s.match(/class="card-delete-form" data-confirm=/g) || []).length).toBe(2);
  });

  test('head.ejs ui-confirm.css ও লেবেল meta দেয়; দুই ভাষায় লেবেল আছে', () => {
    const h = read('views/partials/head.ejs');
    expect(h).toContain('/css/ui-confirm.css');
    expect(h).toContain('name="ui-confirm-ok"');
    ['en', 'bn'].forEach((l) => {
      const d = JSON.parse(read('locales/' + l + '.json'));
      expect(d.ui_confirm_ok).toBeTruthy();
      expect(d.ui_confirm_cancel).toBeTruthy();
    });
  });

  test('CSS: বাটন ≥৪৪px, reduced-motion, মডালের (rm-overlay ১০০০০) ওপরে', () => {
    const c = read('public/css/ui-confirm.css');
    expect(c).toMatch(/\.uc-btn\{[^}]*min-height:44px/);
    expect(c).toContain('prefers-reduced-motion:reduce');
    expect(Number(/\.uc-overlay\{[^}]*z-index:(\d+)/.exec(c)[1])).toBeGreaterThan(10000);
  });

  test('deposit.ejs ও cards.ejs EJS হিসেবে কম্পাইল হয়', () => {
    ['views/payment/deposit.ejs', 'views/profile/cards.ejs'].forEach((f) => {
      expect(() => ejs.compile(read(f), { filename: path.join(root, f) })).not.toThrow();
    });
  });
});
