// সিকিউরিটি সেন্টার Withdraw PIN তৈরি/পরিবর্তন/রিসেট মডাল (security-pin-create|change|reset):
// ফ্র্যাগমেন্ট রেন্ডার, ফর্ম অক্ষত, PIN ফিল্ড type="password", 429/ব্যর্থতার বার্তা, PIN মান কোথাও লিক নয়, history বাড়ে না।
// ডিবি ছাড়াই চলে (jsdom + ejs)।
const fs = require('fs');
const path = require('path');
const ejs = require('ejs');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const src = read('public/js/profile-modal.js');
const tick = async () => { for (let i = 0; i < 6; i++) await new Promise((r) => setImmediate(r)); };
const dictOf = (lang) => JSON.parse(read('locales/' + lang + '.json'));

function renderFrag(name, lang) {
  const dict = dictOf(lang);
  const t = new Proxy(function (k) { return dict[k] !== undefined ? dict[k] : k; }, { get: (o, k) => (typeof k === 'string' ? (dict[k] !== undefined ? dict[k] : k) : undefined) });
  const file = path.join(root, 'views/profile/modals/' + name + '.ejs');
  return ejs.render(fs.readFileSync(file, 'utf8'), { t, lang, csrfToken: 'TOK123', user: { id: 1 } }, { filename: file });
}
const parse = (html) => new JSDOM('<!doctype html><body>' + html + '</body>').window.document;

const PIN_ATTRS = { inputmode: 'numeric', pattern: '\\d{6}', maxlength: '6', minlength: '6', autocomplete: 'off' };
const SPEC = {
  create: { action: '/profile/withdraw-pin/create', names: ['_csrf', 'confirmPin', 'pin'], pins: ['pin', 'confirmPin'], titleKey: 'create_pin_btn', form: 'pinFormcreate' },
  change: { action: '/profile/withdraw-pin/change', names: ['_csrf', 'confirmNewPin', 'currentPin', 'newPin'], pins: ['currentPin', 'newPin', 'confirmNewPin'], titleKey: 'change_pin_btn', form: 'pinFormchange' },
  reset: { action: '/profile/withdraw-pin/reset', names: ['_csrf', 'accountPassword', 'confirmNewPin', 'newPin'], pins: ['newPin', 'confirmNewPin'], titleKey: 'reset_pin_btn', form: 'pinFormreset' }
};
const KINDS = Object.keys(SPEC);

describe('ফ্র্যাগমেন্ট রেন্ডার ও ফর্ম অক্ষত', () => {
  test.each(KINDS.flatMap((k) => [[k, 'en'], [k, 'bn']]))('%s/%s: pm-frag, title, aria-live, কাঁচা কী নেই', (k, lang) => {
    const html = renderFrag('security-pin-' + k, lang);
    const d = parse(html);
    expect(d.querySelector('.pm-frag').getAttribute('data-pm-title').length).toBeGreaterThan(3);
    expect(d.querySelector('.pm-msgs[data-pm-msgs]').getAttribute('aria-live')).toBe('polite');
    expect(html).not.toMatch(/<html|<head|<body/);
    expect(html).not.toMatch(/\b(create|change|reset|current|new|confirm|account)_[a-z_]+\b(?![\"-])/);
  });

  test.each(KINDS)('%s: action/method/নাম/_csrf/data-attr হুবহু', (k) => {
    const s = SPEC[k];
    const f = parse(renderFrag('security-pin-' + k, 'en')).querySelector('form[data-pm-form]');
    expect(f.getAttribute('action')).toBe(s.action);
    expect(f.getAttribute('method')).toBe('POST');
    expect(f.getAttribute('data-pm-reload')).toBe('security-pin-' + k);
    expect(f.hasAttribute('data-pin-submit')).toBe(true);
    expect(f.querySelector('input[name="_csrf"]').value).toBe('TOK123');
    expect(Array.from(f.querySelectorAll('[name]')).map((i) => i.name).sort()).toEqual(s.names);
  });

  test.each(KINDS)('%s: PIN ফিল্ড type="password" ও বাকি অ্যাট্রিবিউট পুরনো ফর্মের হুবহু', (k) => {
    const s = SPEC[k];
    const f = parse(renderFrag('security-pin-' + k, 'en')).querySelector('form[data-pm-form]');
    s.pins.forEach((n) => {
      const i = f.querySelector('input[name="' + n + '"]');
      expect(i.getAttribute('type')).toBe('password');
      expect(i.hasAttribute('required')).toBe(true);
      Object.keys(PIN_ATTRS).forEach((a) => expect(i.getAttribute(a)).toBe(PIN_ATTRS[a]));
      // পুরনো security.ejs-এ একই ফিল্ড একই অ্যাট্রিবিউটে আছে
      expect(read('views/profile/security.ejs')).toContain('type="password" name="' + n + '" inputmode="numeric" pattern="\\d{6}" maxlength="6" minlength="6" required autocomplete="off"');
    });
    expect(f.querySelectorAll('input[type="text"],input[type="number"],input:not([type])').length).toBe(0);
    if (k === 'reset') {
      const pw = f.querySelector('input[name="accountPassword"]');
      expect(pw.getAttribute('type')).toBe('password');
      expect(pw.hasAttribute('required')).toBe(true);
      expect(pw.getAttribute('autocomplete')).toBe('off');
    }
  });

  test('পুরনো ইনলাইন ফর্ম তিনটি ও action অক্ষত; data-confirm নেই (আগেও ছিল না)', () => {
    const old = read('views/profile/security.ejs');
    KINDS.forEach((k) => {
      expect(old).toContain('id="' + SPEC[k].form + '" action="' + SPEC[k].action + '" method="POST" data-pin-submit>');
      expect(parse(renderFrag('security-pin-' + k, 'en')).querySelector('form').hasAttribute('data-confirm')).toBe(false);
    });
  });
});

function env(name, postImpl) {
  const frag = renderFrag(name, 'en');
  const dom = new JSDOM('<!doctype html><html lang="en"><body><button id="o">o</button>' +
    '<script type="application/json" id="pm-labels">{"close":"Close","loading":"Loading","error":"Err"}</script></body></html>',
  { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/profile/security/security' });
  const w = dom.window;
  const posts = [];
  w.fetch = (url, opts) => {
    if (opts && opts.method === 'POST') { posts.push([url, opts]); return postImpl(url, opts); }
    return Promise.resolve({ ok: true, text: () => Promise.resolve(frag) });
  };
  w.requestAnimationFrame = (f) => f();
  w.eval(src);
  return { w, d: w.document, posts };
}
const html = (cls, msg, ok = false) => () => Promise.resolve({ ok, status: ok ? 200 : 400, text: () => Promise.resolve('<html><body><div class="alert ' + cls + '">' + msg + '</div></body></html>') });
const PIN = '482916';
const NEWPIN = '730154';
const fill = (e, k) => {
  const v = { pin: PIN, confirmPin: PIN, currentPin: PIN, newPin: NEWPIN, confirmNewPin: NEWPIN, accountPassword: 'Acc0unt!Pw' };
  SPEC[k].names.filter((n) => n !== '_csrf').forEach((n) => { e.d.querySelector('input[name="' + n + '"]').value = v[n]; });
};
const open = async (e, k) => { e.w.ProfileModal.open('security-pin-' + k); await tick(); };
const submit = async (e, k) => { fill(e, k); e.d.querySelector('form[data-pm-form]').dispatchEvent(new e.w.Event('submit', { bubbles: true, cancelable: true })); await tick(); };

describe.each(KINDS)('%s: জমার আচরণ (আসল ফ্র্যাগমেন্ট + profile-modal.js)', (k) => {
  test('POST একই action, _csrf, XHR হেডার; শিরোনাম', async () => {
    const e = env('security-pin-' + k, html('alert-success', '✅ Saved', true));
    await open(e, k);
    expect(e.d.querySelector('.pm-title').textContent).toContain(dictOf('en')[SPEC[k].titleKey]);
    await submit(e, k);
    expect(e.posts).toHaveLength(1);
    expect(e.posts[0][0]).toBe(SPEC[k].action);
    expect(e.posts[0][1].method).toBe('POST');
    expect(e.posts[0][1].body).toContain('_csrf=TOK123');
    expect(e.posts[0][1].headers['X-Requested-With']).toBe('XMLHttpRequest');
  });

  test('সার্ভার ব্যর্থ (HTML .alert-error) → বার্তা দেখায়', async () => {
    const e = env('security-pin-' + k, html('alert-error', '❌ PIN too weak'));
    await open(e, k); await submit(e, k);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('PIN too weak');
  });

  test('429: JSON (xhr) ও প্লেইন টেক্সট দুই বডিতেই বার্তা, textContent-এ', async () => {
    const j = env('security-pin-' + k, () => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve(JSON.stringify({ success: false, error: 'Too many attempts. Try later.' })) }));
    await open(j, k); await submit(j, k);
    expect(j.d.querySelector('.pm-msg-err').textContent).toContain('Too many attempts. Try later.');
    const p = env('security-pin-' + k, () => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('<b>x</b> slow down') }));
    await open(p, k); await submit(p, k);
    expect(p.d.querySelector('.pm-msg-err').textContent).toContain('slow down');
    expect(p.d.querySelector('.pm-msg-err b')).toBeNull();
  });

  test('নেটওয়ার্ক ত্রুটি → L.error; বাটন আবার চালু', async () => {
    const e = env('security-pin-' + k, () => Promise.reject(new Error('net')));
    await open(e, k); await submit(e, k);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Err');
    expect(e.d.querySelector('button[type="submit"]').disabled).toBe(false);
  });

  test('PIN/পাসওয়ার্ড মান console-এ, URL-এ বা বার্তায় যায় না; সফলে ফিল্ড ফাঁকা', async () => {
    const e = env('security-pin-' + k, html('alert-success', '✅ Saved', true));
    const logs = []; ['log', 'error', 'warn', 'info'].forEach((m) => { e.w.console[m] = (...a) => logs.push(a.join(' ')); });
    await open(e, k); await submit(e, k);
    await new Promise((r) => setTimeout(r, 150));
    expect(e.d.querySelector('.pm-msg-ok')).not.toBeNull();
    [PIN, NEWPIN, 'Acc0unt!Pw'].forEach((sec) => {
      expect(logs.join(' ')).not.toContain(sec);
      expect(e.posts[0][0]).not.toContain(sec);
      expect(e.d.querySelector('.pm-msgs').textContent).not.toContain(sec);
      expect(e.w.location.href).not.toContain(sec);
    });
    e.d.querySelectorAll('input[type="password"]').forEach((i) => expect(i.value).toBe(''));
  });

  test('মডাল খুললে/জমা দিলে/বন্ধ করলে history.length বাড়ে না', async () => {
    const e = env('security-pin-' + k, html('alert-success', 'ok', true));
    const before = e.w.history.length;
    await open(e, k); await submit(e, k);
    await new Promise((r) => setTimeout(r, 150));
    e.d.querySelector('.pm-close').click();
    expect(e.d.querySelector('.pm-overlay')).toBeNull();
    expect(e.w.history.length).toBe(before);
    expect(e.w.location.pathname).toBe('/profile/security/security');
  });
});

describe('ট্রিগার হুক, ফলব্যাক ও নিষিদ্ধ এলাকা', () => {
  test('security.ejs: তিন বাটনে data-pm যোগ; data-pin-form/id বহাল; পুরনো ফর্ম অক্ষত', () => {
    const s = read('views/profile/security.ejs');
    KINDS.forEach((k) => {
      expect(s).toContain('data-pin-form="' + k + '" id="pinToggleBtn-' + k + '" data-pm="security-pin-' + k + '"');
      expect(s).toContain('id="' + SPEC[k].form + '"');
    });
  });
  test('profile-security.js: পপআপ থাকলে ইনলাইন টগল বাদ, নইলে আগের আচরণ', () => {
    const js = read('public/js/profile-security.js');
    expect(js).toContain("if (el.hasAttribute('data-pm') && window.ProfileModal) return;");
    expect(js).toContain("showPinForm(el.getAttribute('data-pin-form'))");
  });
  test('রুট: তিন নতুন এন্ট্রি load: async () => ({}); তিন POST রুট অক্ষত', () => {
    const r = read('routes/profile.js');
    KINDS.forEach((k) => {
      expect(r).toContain("'security-pin-" + k + "': { load: async () => ({}) }");
      expect(r).toContain("router.post('/withdraw-pin/" + k + "', isAuth, accountSecurityLimiter");
    });
  });
});

// ---- ফ্র্যাগমেন্ট-লোড ফেল হলে পেজের ইনলাইন ফর্মে ফেরা (data-pm-inline) ----
function pageEnv(getImpl, { inline = true } = {}) {
  const dom = new JSDOM('<!doctype html><html lang="en"><body>' +
    '<button type="button" id="trg" data-pin-form="create" data-pm="security-pin-create"' + (inline ? ' data-pm-inline="pinFormcreate"' : '') + '>Create</button>' +
    '<form id="pinFormcreate" style="display:none" action="/profile/withdraw-pin/create" method="POST" data-pin-submit>' +
    '<input type="password" name="pin" required><button type="submit">Go</button></form>' +
    '<script type="application/json" id="pm-labels">{"close":"Close","loading":"Loading","error":"Err"}</script></body></html>',
  { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/profile/security/security' });
  const w = dom.window;
  w.fetch = (url) => getImpl(url);
  w.requestAnimationFrame = (f) => f();
  w.eval(src);
  return { w, d: w.document };
}
const click = async (e) => { e.d.getElementById('trg').dispatchEvent(new e.w.MouseEvent('click', { bubbles: true, cancelable: true })); await tick(); };

describe('ফ্র্যাগমেন্ট লোড ফেল → ইনলাইন ফর্মে ফেরা', () => {
  test('500: মডাল বন্ধ, ইনলাইন ফর্ম দৃশ্যমান ও ফোকাসে, history/URL অপরিবর্তিত', async () => {
    const e = pageEnv(() => Promise.resolve({ ok: false, status: 500, text: () => Promise.resolve('') }));
    const before = e.w.history.length;
    await click(e);
    expect(e.d.querySelector('.pm-overlay')).toBeNull();
    const f = e.d.getElementById('pinFormcreate');
    expect(f.style.display).toBe('flex');
    expect(e.d.activeElement).toBe(f.querySelector('input[name="pin"]'));
    expect(f.getAttribute('action')).toBe('/profile/withdraw-pin/create');
    expect(f.querySelector('input[name="pin"]').getAttribute('type')).toBe('password');
    expect(e.w.history.length).toBe(before);
    expect(e.w.location.pathname).toBe('/profile/security/security');
  });

  test('নেটওয়ার্ক ত্রুটি (fetch reject): একই ফলব্যাক', async () => {
    const e = pageEnv(() => Promise.reject(new Error('net')));
    await click(e);
    expect(e.d.querySelector('.pm-overlay')).toBeNull();
    expect(e.d.getElementById('pinFormcreate').style.display).toBe('flex');
  });

  test('সফল লোড: মডাল খোলে, ইনলাইন ফর্ম লুকানোই থাকে', async () => {
    const e = pageEnv(() => Promise.resolve({ ok: true, text: () => Promise.resolve(renderFrag('security-pin-create', 'en')) }));
    await click(e);
    expect(e.d.querySelector('.pm-overlay')).not.toBeNull();
    expect(e.d.getElementById('pinFormcreate').style.display).toBe('none');
  });

  test('মডাল খোলার পর রিলোড ফেল হলে ইনলাইন ফলব্যাক চলে না (শুধু প্রথম খোলায়)', async () => {
    let n = 0;
    const e = pageEnv(() => (++n === 1 ? Promise.resolve({ ok: true, text: () => Promise.resolve(renderFrag('security-pin-create', 'en')) }) : Promise.resolve({ ok: false, status: 500, text: () => Promise.resolve('') })));
    await click(e);
    e.w.ProfileModal.load('/profile/modal/security-pin-create', null); await tick();
    expect(e.d.querySelector('.pm-overlay')).not.toBeNull();
    expect(e.d.getElementById('pinFormcreate').style.display).toBe('none');
  });

  test('data-pm-inline নেই: আগের আচরণ (মডালে ত্রুটি-বার্তা), কোনো ইনলাইন ফর্ম খোলে না', async () => {
    const e = pageEnv(() => Promise.resolve({ ok: false, status: 500, text: () => Promise.resolve('') }), { inline: false });
    await click(e);
    expect(e.d.querySelector('.pm-error').textContent).toBe('Err');
    expect(e.d.getElementById('pinFormcreate').style.display).toBe('none');
  });

  test('profile-security.js: পপআপ না থাকলে (স্ক্রিপ্ট লোড ফেল) ইনলাইন টগল আগের মতো কাজ করে', () => {
    const dom = new JSDOM('<!doctype html><body><button data-pin-form="create" data-pm="security-pin-create" id="b">x</button>' +
      '<form id="pinFormcreate" style="display:none"></form></body>', { runScripts: 'outside-only', url: 'http://localhost/' });
    dom.window.eval(read('public/js/profile-security.js'));
    dom.window.document.getElementById('b').click();
    expect(dom.window.document.getElementById('pinFormcreate').style.display).toBe('flex');
  });
});
