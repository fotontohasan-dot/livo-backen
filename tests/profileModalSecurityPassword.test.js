// সিকিউরিটি সেন্টার "পাসওয়ার্ড পরিবর্তন" (security-password) ও "সব অন্য ডিভাইস লগআউট" (security-devices) মডাল:
// ফ্র্যাগমেন্ট রেন্ডার, ফর্ম-আচরণ, 429/ত্রুটি বার্তা, কনফার্ম, টাইল হুক। ডিবি ছাড়াই চলে (jsdom + ejs)।
const fs = require('fs');
const path = require('path');
const ejs = require('ejs');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const src = read('public/js/profile-modal.js');
const hooks = read('public/js/ui-hooks.js');
const tick = async () => { for (let i = 0; i < 6; i++) await new Promise((r) => setImmediate(r)); };

const dictOf = (lang) => JSON.parse(read('locales/' + lang + '.json'));
function renderFrag(name, lang) {
  const dict = dictOf(lang);
  const t = new Proxy(function (k) { return dict[k] !== undefined ? dict[k] : k; }, { get: (o, k) => (typeof k === 'string' ? (dict[k] !== undefined ? dict[k] : k) : undefined) });
  const file = path.join(root, 'views/profile/modals/' + name + '.ejs');
  return ejs.render(fs.readFileSync(file, 'utf8'), { t, lang, csrfToken: 'TOK123', user: { id: 1 } }, { filename: file });
}
const parse = (html) => { const dom = new JSDOM('<!doctype html><body>' + html + '</body>'); return dom.window.document; };

describe('ফ্র্যাগমেন্ট রেন্ডার', () => {
  test.each([['security-password', 'en'], ['security-password', 'bn'], ['security-devices', 'en'], ['security-devices', 'bn']])('%s/%s: pm-frag, data-pm-title, aria-live, কাঁচা কী নেই', (name, lang) => {
    const html = renderFrag(name, lang);
    const d = parse(html);
    const frag = d.querySelector('.pm-frag');
    expect(frag).not.toBeNull();
    expect(frag.getAttribute('data-pm-title').length).toBeGreaterThan(3);
    expect(d.querySelector('.pm-msgs[data-pm-msgs]').getAttribute('aria-live')).toBe('polite');
    expect(html).not.toMatch(/<html|<head|<body/);
    expect(html).not.toMatch(/\b(change|current|new|confirm|logout)_[a-z_]+\b(?!["-])/);
  });

  test('পাসওয়ার্ড ফর্ম: action/method/নাম/type হুবহু, _csrf, reload নাম, autocomplete পুরনোর মতোই (নেই)', () => {
    const d = parse(renderFrag('security-password', 'en'));
    const f = d.querySelector('form[data-pm-form]');
    expect(f.getAttribute('action')).toBe('/profile/change-password');
    expect(f.getAttribute('method')).toBe('POST');
    expect(f.getAttribute('data-pm-reload')).toBe('security-password');
    expect(f.hasAttribute('data-confirm')).toBe(false);
    expect(f.querySelector('input[name="_csrf"]').value).toBe('TOK123');
    expect(Array.from(f.querySelectorAll('[name]')).map((i) => i.name).sort()).toEqual(['_csrf', 'confirmPassword', 'currentPassword', 'newPassword']);
    ['currentPassword', 'newPassword', 'confirmPassword'].forEach((n) => {
      const i = f.querySelector('input[name="' + n + '"]');
      expect(i.getAttribute('type')).toBe('password');
      expect(i.hasAttribute('required')).toBe(true);
      expect(i.hasAttribute('autocomplete')).toBe(false);
      expect(i.hasAttribute('maxlength')).toBe(false);
      expect(i.hasAttribute('pattern')).toBe(false);
    });
    const old = read('views/profile/security.ejs');
    expect(old).toContain('action="/profile/change-password" method="POST"');
    ['currentPassword', 'newPassword', 'confirmPassword'].forEach((n) => expect(old).toContain('<input class="ix71-15" type="password" name="' + n + '" required>'));
  });

  test('ডিভাইস ফর্ম: action/method/data-confirm হুবহু, _csrf, reload নাম', () => {
    const f = parse(renderFrag('security-devices', 'en')).querySelector('form[data-pm-form]');
    expect(f.getAttribute('action')).toBe('/profile/devices/logout-all-others');
    expect(f.getAttribute('method')).toBe('POST');
    expect(f.getAttribute('data-pm-reload')).toBe('security-devices');
    expect(f.getAttribute('data-confirm')).toBe(dictOf('en').logout_all_confirm);
    expect(f.querySelector('input[name="_csrf"]').value).toBe('TOK123');
    expect(Array.from(f.querySelectorAll('[name]')).map((i) => i.name)).toEqual(['_csrf']);
    expect(read('views/profile/security.ejs')).toContain('action="/profile/devices/logout-all-others" data-confirm="<%= t.logout_all_confirm %>"');
  });
});

function env(name, postImpl, { withHooks = false, confirmAnswer = true, styled = false } = {}) {
  const frag = renderFrag(name, 'en');
  const dom = new JSDOM('<!doctype html><html lang="en">' + (styled ? '<head><link rel="stylesheet" href="/css/ui-confirm.css"></head>' : '') + '<body><button id="o">o</button>' +
    '<script type="application/json" id="pm-labels">{"close":"Close","loading":"Loading","error":"Err"}</script></body></html>',
  { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/profile/security/security' });
  const w = dom.window;
  const posts = []; const confirms = [];
  w.fetch = (url, opts) => {
    if (opts && opts.method === 'POST') { posts.push([url, opts]); return postImpl(url, opts); }
    return Promise.resolve({ ok: true, text: () => Promise.resolve(frag) });
  };
  w.confirm = (m) => { confirms.push(m); return confirmAnswer; };
  w.requestAnimationFrame = (f) => f();
  if (withHooks) w.eval(hooks);
  w.eval(src);
  return { w, d: w.document, posts, confirms };
}
const html = (cls, msg, ok = false) => () => Promise.resolve({ ok, status: ok ? 200 : 400, text: () => Promise.resolve('<html><body><div class="alert ' + cls + '">' + msg + '</div></body></html>') });
const SECRET = 'S3cretOld!9';
const NEWSECRET = 'N3wSecret!77';

describe('পাসওয়ার্ড: জমার আচরণ (আসল ফ্র্যাগমেন্ট + profile-modal.js)', () => {
  const open = async (e) => { e.w.ProfileModal.open('security-password'); await tick(); };
  const submit = async (e) => {
    e.d.querySelector('input[name="currentPassword"]').value = SECRET;
    e.d.querySelector('input[name="newPassword"]').value = NEWSECRET;
    e.d.querySelector('input[name="confirmPassword"]').value = NEWSECRET;
    e.d.querySelector('form[data-pm-form]').dispatchEvent(new e.w.Event('submit', { bubbles: true, cancelable: true }));
    await tick();
  };

  test('POST: একই action, _csrf ও ফিল্ড-নাম; XHR হেডার', async () => {
    const e = env('security-password', html('alert-success', '✅ Saved', true));
    await open(e);
    expect(e.d.querySelector('.pm-title').textContent).toContain(dictOf('en').change_password_title);
    await submit(e);
    expect(e.posts[0][0]).toBe('/profile/change-password');
    expect(e.posts[0][1].method).toBe('POST');
    expect(e.posts[0][1].body).toBe('_csrf=TOK123&currentPassword=' + SECRET.replace('!', '%21') + '&newPassword=' + NEWSECRET.replace('!', '%21') + '&confirmPassword=' + NEWSECRET.replace('!', '%21'));
    expect(e.posts[0][1].headers['X-Requested-With']).toBe('XMLHttpRequest');
  });

  test('সার্ভার ব্যর্থ (HTML .alert-error) → ইউজার বার্তা দেখে', async () => {
    const e = env('security-password', html('alert-error', '❌ Wrong password'));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Wrong password');
  });

  test('429 প্লেইন টেক্সট বডি → বার্তা দেখা যায়, textContent-এ', async () => {
    const e = env('security-password', () => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('  Too many attempts. Please try again shortly.  ') }));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Too many attempts. Please try again shortly.');
    const x = env('security-password', () => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('<b>x</b> slow') }));
    await open(x); await submit(x);
    expect(x.d.querySelector('.pm-msg-err b')).toBeNull();
  });

  test('নেটওয়ার্ক ত্রুটি → L.error; বাটন আবার চালু', async () => {
    const e = env('security-password', () => Promise.reject(new Error('net')));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Err');
    expect(e.d.querySelector('button[type="submit"]').disabled).toBe(false);
  });

  test('পাসওয়ার্ড মান console-এ, URL-এ বা পেজের বার্তায় যায় না', async () => {
    const e = env('security-password', html('alert-success', '✅ Saved', true));
    const logs = []; ['log', 'error', 'warn', 'info'].forEach((k) => { e.w.console[k] = (...a) => logs.push(a.join(' ')); });
    await open(e); await submit(e);
    await new Promise((r) => setTimeout(r, 150));
    expect(e.d.querySelector('.pm-msg-ok')).not.toBeNull();
    expect(logs.join(' ')).not.toContain(SECRET);
    expect(logs.join(' ')).not.toContain(NEWSECRET);
    expect(e.posts[0][0]).not.toContain(SECRET);
    expect(e.d.querySelector('.pm-msgs').textContent).not.toContain(NEWSECRET);
    expect(e.w.location.href).not.toContain(NEWSECRET);
  });

  test('মডাল খুললে/বন্ধ করলে history.length বাড়ে না', async () => {
    const e = env('security-password', html('alert-success', 'ok', true));
    const before = e.w.history.length;
    await open(e);
    e.d.querySelector('.pm-close').click();
    expect(e.d.querySelector('.pm-overlay')).toBeNull();
    expect(e.w.history.length).toBe(before);
    expect(e.w.location.pathname).toBe('/profile/security/security');
  });
});

describe('ডিভাইস লগআউট: কনফার্ম আগে, জমা পরে', () => {
  const open = async (e) => { e.w.ProfileModal.open('security-devices'); await tick(); };
  const submit = async (e) => { e.d.querySelector('form[data-pm-form]').dispatchEvent(new e.w.SubmitEvent('submit', { bubbles: true, cancelable: true })); await tick(); };
  const settle = () => new Promise((r) => setTimeout(r, 150));

  test('আসল পেজের পথ (ui-confirm.css আছে): "নিশ্চিত" চাপলে POST যায়, তার আগে নয়', async () => {
    const e = env('security-devices', html('alert-success', '✅ Done', true), { withHooks: true, styled: true });
    await open(e); await submit(e);
    expect(e.posts).toHaveLength(0);
    expect(e.d.querySelector('.uc-msg').textContent).toBe(dictOf('en').logout_all_confirm);
    e.d.querySelector('.uc-ok').click();
    await tick(); await settle();
    expect(e.posts).toHaveLength(1);
    expect(e.posts[0][0]).toBe('/profile/devices/logout-all-others');
    expect(e.posts[0][1].body).toBe('_csrf=TOK123');
    expect(e.d.querySelector('.pm-msg-ok')).not.toBeNull();
  });

  test('আসল পেজের পথ: "বাতিল" চাপলে কোনো POST যায় না', async () => {
    const e = env('security-devices', html('alert-success', '✅ Done', true), { withHooks: true, styled: true });
    await open(e); await submit(e);
    e.d.querySelector('.uc-cancel').click();
    await tick(); await settle();
    expect(e.posts).toHaveLength(0);
  });

  test('নেটিভ confirm ফলব্যাক: "হ্যাঁ" → POST, কনফার্ম বার্তা পুরনো কী-ই', async () => {
    const e = env('security-devices', html('alert-success', '✅ Done', true), { withHooks: true, confirmAnswer: true });
    await open(e); await submit(e); await settle();
    expect(e.confirms).toEqual([dictOf('en').logout_all_confirm]);
    expect(e.posts).toHaveLength(1);
    expect(e.posts[0][1].body).toBe('_csrf=TOK123');
    expect(e.d.querySelector('.pm-msg-ok')).not.toBeNull();
  });

  test('নেটিভ confirm ফলব্যাক: "না" → কোনো POST যায় না', async () => {
    const e = env('security-devices', html('alert-success', '✅ Done', true), { withHooks: true, confirmAnswer: false });
    await open(e); await submit(e); await settle();
    expect(e.confirms).toHaveLength(1);
    expect(e.posts).toHaveLength(0);
  });

  test('সার্ভার ব্যর্থ ও 429 বার্তা দেখা যায়', async () => {
    const e = env('security-devices', html('alert-error', '❌ Failed'), { withHooks: true });
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Failed');
    const x = env('security-devices', () => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('Slow down please') }), { withHooks: true });
    await open(x); await submit(x);
    expect(x.d.querySelector('.pm-msg-err').textContent).toContain('Slow down please');
  });

  test('মডাল খুললে/বন্ধ করলে history.length বাড়ে না', async () => {
    const e = env('security-devices', html('alert-success', 'ok', true), { withHooks: true });
    const before = e.w.history.length;
    await open(e);
    e.d.querySelector('.pm-close').click();
    expect(e.w.history.length).toBe(before);
  });
});

describe('ট্রিগার হুক, ফলব্যাক ও নিষিদ্ধ এলাকা', () => {
  test('security.ejs: টাইলে data-pm ও href বহাল; পুরনো ফর্ম ও ডিভাইস-লুপ অক্ষত', () => {
    const s = read('views/profile/security.ejs');
    expect(s).toContain('href="/profile/security/login-password" data-pm="security-password"');
    expect(s).toContain('href="/profile/security/devices" data-pm="security-devices"');
    expect(s).toContain('<form class="im72-4 pm-old" action="/profile/change-password" method="POST">');
    expect(s).toContain('<form class="dz71-29 pm-old" method="POST" action="/profile/devices/logout-all-others" data-confirm="<%= t.logout_all_confirm %>">');
    expect(s).toContain('action="/profile/devices/<%= d.id %>/logout" data-confirm="<%= t.logout_device_confirm %>" data-confirm-danger');
    expect(s).not.toMatch(/devices\/<%= d\.id %>\/logout[^>]*data-pm/);
  });
  test('রুট: নতুন দুই এন্ট্রি load: async () => ({}); তিন রুট মোছা হয়নি', () => {
    const r = read('routes/profile.js');
    expect(r).toContain("'security-password': { load: async () => ({}) }");
    expect(r).toContain("'security-devices': { load: async () => ({}) }");
    expect(r).toContain("router.post('/change-password'");
    expect(r).toContain("router.post('/devices/:id/logout'");
    expect(r).toContain("router.post('/devices/logout-all-others'");
  });
});
