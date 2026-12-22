// সিকিউরিটি সেন্টার "ব্যক্তিগত তথ্য" মডাল (security-personal): ফ্র্যাগমেন্ট রেন্ডার, ফর্ম-আচরণ, 429/ত্রুটি বার্তা, টাইল হুক।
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
function renderFrag(lang, user) {
  const dict = dictOf(lang);
  const t = new Proxy(function (k) { return dict[k] !== undefined ? dict[k] : k; }, { get: (o, k) => (typeof k === 'string' ? (dict[k] !== undefined ? dict[k] : k) : undefined) });
  const file = path.join(root, 'views/profile/modals/security-personal.ejs');
  return ejs.render(fs.readFileSync(file, 'utf8'), { t, lang, csrfToken: 'TOK123', user }, { filename: file });
}
const USER = { id: 1, username: 'alice', email: 'a@x.com', full_name: 'Alice A', phone: '01711111111' };
const parse = (html) => { const dom = new JSDOM('<!doctype html><body>' + html + '</body>'); return dom.window.document; };

describe('ফ্র্যাগমেন্ট রেন্ডার', () => {
  test.each(['en', 'bn'])('%s: pm-frag, data-pm-title, .pm-msgs[aria-live=polite], কাঁচা কী নেই', (lang) => {
    const html = renderFrag(lang, USER);
    const d = parse(html);
    const frag = d.querySelector('.pm-frag');
    expect(frag).not.toBeNull();
    expect(frag.getAttribute('data-pm-title')).toBe('🪪 ' + dictOf(lang).sec_personal_info_title);
    const msgs = d.querySelector('.pm-msgs[data-pm-msgs]');
    expect(msgs.getAttribute('aria-live')).toBe('polite');
    expect(html).not.toMatch(/<html|<head|<body/);
    expect(html).not.toMatch(/\b(sec|pf2|username|full_name)_[a-z_]+\b(?![\"-])/);
  });

  test('ফর্ম: action/method/নাম হুবহু, সার্ভার-রেন্ডার _csrf, autocomplete', () => {
    const d = parse(renderFrag('en', USER));
    const f = d.querySelector('form[data-pm-form]');
    expect(f.getAttribute('action')).toBe('/profile/update-personal');
    expect(f.getAttribute('method')).toBe('POST');
    expect(f.getAttribute('data-pm-reload')).toBe('security-personal');
    expect(f.querySelector('input[name="_csrf"]').value).toBe('TOK123');
    const fn = f.querySelector('input[name="full_name"]');
    const ph = f.querySelector('input[name="phone"]');
    expect(fn.value).toBe('Alice A');
    expect(fn.getAttribute('autocomplete')).toBe('name');
    expect(ph.value).toBe('01711111111');
    expect(ph.getAttribute('autocomplete')).toBe('tel');
    expect(Array.from(f.querySelectorAll('input[name]')).map((i) => i.name).sort()).toEqual(['_csrf', 'current_password', 'full_name', 'phone']);
  });

  test('username/email ইনপুট disabled ও নামহীন', () => {
    const d = parse(renderFrag('en', USER));
    const dis = Array.from(d.querySelectorAll('input[disabled]'));
    expect(dis).toHaveLength(2);
    dis.forEach((i) => { expect(i.hasAttribute('name')).toBe(false); });
    expect(dis.map((i) => i.value)).toEqual(['alice', 'a@x.com']);
  });

  test('ইউজার-ডেটা এস্কেপ হয় (XSS নয়)', () => {
    const html = renderFrag('en', { ...USER, full_name: '"><img src=x onerror=alert(1)>' });
    expect(html).not.toContain('<img src=x');
  });
});

describe('জমার আচরণ (আসল ফ্র্যাগমেন্ট + profile-modal.js)', () => {
  function env(postImpl) {
    const frag = renderFrag('en', USER);
    const dom = new JSDOM('<!doctype html><html lang="en"><body><button id="o">o</button>' +
      '<script type="application/json" id="pm-labels">{"close":"Close","loading":"Loading","error":"Err"}</script></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/profile/security' });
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
  const submit = async (e) => { e.d.querySelector('form[data-pm-form]').dispatchEvent(new e.w.Event('submit', { bubbles: true, cancelable: true })); await tick(); };
  const open = async (e) => { e.w.ProfileModal.open('security-personal'); await tick(); };
  const html = (cls, msg, ok = false) => () => Promise.resolve({ ok, status: ok ? 200 : 400, text: () => Promise.resolve('<html><body><div class="alert ' + cls + '">' + msg + '</div></body></html>') });

  test('POST: একই action, _csrf ও ফিল্ড-নাম; XHR হেডার', async () => {
    const e = env(html('alert-success', '✅ Saved', true));
    await open(e);
    expect(e.d.querySelector('.pm-title').textContent).toContain(dictOf('en').sec_personal_info_title);
    await submit(e);
    expect(e.posts[0][0]).toBe('/profile/update-personal');
    expect(e.posts[0][1].method).toBe('POST');
    expect(e.posts[0][1].body).toBe('_csrf=TOK123&full_name=Alice+A&phone=01711111111&current_password=');
    expect(e.posts[0][1].headers['X-Requested-With']).toBe('XMLHttpRequest');
  });

  test('সার্ভার ব্যর্থ (HTML .alert-error) → ইউজার বার্তা দেখে', async () => {
    const e = env(html('alert-error', '❌ Could not save'));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Could not save');
  });

  test('সার্ভার ব্যর্থ (JSON message) → বার্তা দেখে', async () => {
    const e = env(() => Promise.resolve({ ok: false, status: 400, text: () => Promise.resolve(JSON.stringify({ ok: false, message: 'JSON failure' })) }));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('JSON failure');
  });

  test('429 প্লেইন টেক্সট বডি → বার্তা দেখা যায়', async () => {
    const e = env(() => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('  Too many attempts. Please try again shortly.  ') }));
    await open(e); await submit(e);
    const m = e.d.querySelector('.pm-msg-err');
    expect(m.textContent).toContain('Too many attempts. Please try again shortly.');
    expect(m.textContent).not.toContain('Err');
  });

  test('429 বডি ~200 অক্ষরে কাটা; ফাঁকা বডিতে L.error', async () => {
    const long = env(() => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('x'.repeat(500)) }));
    await open(long); await submit(long);
    expect(long.d.querySelector('.pm-msg-err').textContent).toContain('x'.repeat(200));
    expect(long.d.querySelector('.pm-msg-err').textContent).not.toContain('x'.repeat(201));
    const empty = env(() => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('   ') }));
    await open(empty); await submit(empty);
    expect(empty.d.querySelector('.pm-msg-err').textContent).toContain('Err');
  });

  test('429 বডির ট্যাগ রেন্ডার হয় না (textContent)', async () => {
    const e = env(() => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('<b>x</b> slow down') }));
    await open(e); await submit(e);
    const m = e.d.querySelector('.pm-msg-err');
    expect(m.querySelector('b')).toBeNull();
    expect(m.textContent).toContain('<b>x</b> slow down');
  });

  test('নেটওয়ার্ক ত্রুটি → L.error', async () => {
    const e = env(() => Promise.reject(new Error('net')));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Err');
    expect(e.d.querySelector('button[type="submit"]').disabled).toBe(false);
  });

  test('মডাল খুললে/বন্ধ করলে history.length বাড়ে না', async () => {
    const e = env(html('alert-success', 'ok', true));
    const before = e.w.history.length;
    await open(e);
    e.d.querySelector('.pm-close').click();
    expect(e.d.querySelector('.pm-overlay')).toBeNull();
    expect(e.w.history.length).toBe(before);
    expect(e.w.location.pathname).toBe('/profile/security');
  });
});

describe('টাইল হুক ও ফলব্যাক href', () => {
  test('প্রোফাইল হোম টাইল: data-pm আছে, href বহাল; profile-modal-assets লোড হয়', () => {
    const idx = read('views/profile/index.ejs');
    expect(idx).toContain('<a href="/profile/security/personal" class="mc-tile" data-pm="security-personal">');
    expect(idx).toContain("include('../partials/profile-modal-assets')");
  });
  test('সিকিউরিটি চেকলিস্ট সারি: data-pm শুধু personal-এ, href বহাল', () => {
    const s = read('views/profile/security.ejs');
    expect(s).toContain('href="/profile/security/<%= it.target %>" class="sc-check-row"');
    expect(s).toContain("it.target === 'personal' ? ' data-pm=\"security-personal\"' : ''");
    expect(s).toContain("include('../partials/profile-modal-assets')");
  });
  test('/profile/update-personal রুট ও পুরনো ট্যাব ফর্ম মোছা হয়নি', () => {
    expect(read('views/profile/security.ejs')).toContain('action="/profile/update-personal" method="POST"');
    expect(read('routes/profile.js')).toContain("router.post('/update-personal'");
  });
});
