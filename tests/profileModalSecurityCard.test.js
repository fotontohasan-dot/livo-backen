// সিকিউরিটি সেন্টার "কার্ড যোগ" মডাল (security-card-add): ফ্র্যাগমেন্ট রেন্ডার, ফর্ম-আচরণ, 429/ত্রুটি বার্তা, টাইল হুক।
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
function renderFrag(lang) {
  const dict = dictOf(lang);
  const t = new Proxy(function (k) { return dict[k] !== undefined ? dict[k] : k; }, { get: (o, k) => (typeof k === 'string' ? (dict[k] !== undefined ? dict[k] : k) : undefined) });
  const file = path.join(root, 'views/profile/modals/security-card-add.ejs');
  return ejs.render(fs.readFileSync(file, 'utf8'), { t, lang, csrfToken: 'TOK123', user: { id: 1 } }, { filename: file });
}
const parse = (html) => { const dom = new JSDOM('<!doctype html><body>' + html + '</body>'); return dom.window.document; };

describe('ফ্র্যাগমেন্ট রেন্ডার', () => {
  test.each(['en', 'bn'])('%s: pm-frag, data-pm-title, .pm-msgs[aria-live=polite], কাঁচা কী নেই', (lang) => {
    const html = renderFrag(lang);
    const d = parse(html);
    const frag = d.querySelector('.pm-frag');
    expect(frag).not.toBeNull();
    expect(frag.getAttribute('data-pm-title')).toBe('💳 ' + dictOf(lang).add_new_card);
    expect(d.querySelector('.pm-msgs[data-pm-msgs]').getAttribute('aria-live')).toBe('polite');
    expect(html).not.toMatch(/<html|<head|<body/);
    expect(html).not.toMatch(/\b(cw|add|select|account|ui)_[a-z_]+\b(?!["-])/);
  });

  test('ফর্ম: action/method/নাম হুবহু, সার্ভার-রেন্ডার _csrf, reload নাম', () => {
    const f = parse(renderFrag('en')).querySelector('form[data-pm-form]');
    expect(f.getAttribute('action')).toBe('/profile/add-bank-card');
    expect(f.getAttribute('method')).toBe('POST');
    expect(f.getAttribute('data-pm-reload')).toBe('security-card-add');
    expect(f.hasAttribute('data-confirm')).toBe(false);
    expect(f.querySelector('input[name="_csrf"]').value).toBe('TOK123');
    expect(f.querySelector('input[name="wallet_kind"]').value).toBe('ewallet');
    expect(Array.from(f.querySelectorAll('[name]')).map((i) => i.name).sort()).toEqual(['_csrf', 'account_number', 'bank_name', 'wallet_kind']);
  });

  test('কার্ড নম্বর ফিল্ডের type/required/autocomplete/maxlength পুরনো ফর্মের মতোই', () => {
    const d = parse(renderFrag('en'));
    const acc = d.querySelector('input[name="account_number"]');
    expect(acc.getAttribute('type')).toBe('text');
    expect(acc.hasAttribute('required')).toBe(true);
    expect(acc.hasAttribute('autocomplete')).toBe(false);
    expect(acc.hasAttribute('maxlength')).toBe(false);
    const sel = d.querySelector('select[name="bank_name"]');
    expect(sel.hasAttribute('required')).toBe(true);
    expect(Array.from(sel.options).map((o) => o.value)).toEqual(['', 'bKash', 'Nagad', 'Rocket', 'Bank Account']);
    // পুরনো security.ejs ফর্মেরও একই বৈশিষ্ট্য
    const old = read('views/profile/security.ejs');
    expect(old).toContain('<input class="dz71-5" type="text" name="account_number"');
    expect(old).toContain('action="/profile/add-bank-card" method="POST"');
  });
});

describe('জমার আচরণ (আসল ফ্র্যাগমেন্ট + profile-modal.js)', () => {
  function env(postImpl) {
    const frag = renderFrag('en');
    const dom = new JSDOM('<!doctype html><html lang="en"><body><button id="o">o</button>' +
      '<script type="application/json" id="pm-labels">{"close":"Close","loading":"Loading","error":"Err"}</script></body></html>',
    { runScripts: 'outside-only', pretendToBeVisual: true, url: 'http://localhost/profile/security/bank' });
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
  const open = async (e) => { e.w.ProfileModal.open('security-card-add'); await tick(); };
  const fill = (e) => { e.d.querySelector('select[name="bank_name"]').value = 'bKash'; e.d.querySelector('input[name="account_number"]').value = '01711111111'; };
  const submit = async (e) => { fill(e); e.d.querySelector('form[data-pm-form]').dispatchEvent(new e.w.Event('submit', { bubbles: true, cancelable: true })); await tick(); };
  const html = (cls, msg, ok = false) => () => Promise.resolve({ ok, status: ok ? 200 : 400, text: () => Promise.resolve('<html><body><div class="alert ' + cls + '">' + msg + '</div></body></html>') });

  test('POST: একই action, _csrf ও ফিল্ড-নাম; XHR হেডার', async () => {
    const e = env(html('alert-success', '✅ Saved', true));
    await open(e);
    expect(e.d.querySelector('.pm-title').textContent).toContain(dictOf('en').add_new_card);
    await submit(e);
    expect(e.posts[0][0]).toBe('/profile/add-bank-card');
    expect(e.posts[0][1].method).toBe('POST');
    expect(e.posts[0][1].body).toBe('_csrf=TOK123&wallet_kind=ewallet&bank_name=bKash&account_number=01711111111');
    expect(e.posts[0][1].headers['X-Requested-With']).toBe('XMLHttpRequest');
  });

  test('সার্ভার ব্যর্থ (HTML .alert-error) → ইউজার বার্তা দেখে', async () => {
    const e = env(html('alert-error', '❌ Could not save'));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Could not save');
  });

  test('429 প্লেইন টেক্সট বডি → বার্তা দেখা যায়, textContent-এ', async () => {
    const e = env(() => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('  Too many attempts. Please try again shortly.  ') }));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Too many attempts. Please try again shortly.');
    const x = env(() => Promise.resolve({ ok: false, status: 429, text: () => Promise.resolve('<b>x</b> slow') }));
    await open(x); await submit(x);
    expect(x.d.querySelector('.pm-msg-err b')).toBeNull();
  });

  test('নেটওয়ার্ক ত্রুটি → L.error; বাটন আবার চালু', async () => {
    const e = env(() => Promise.reject(new Error('net')));
    await open(e); await submit(e);
    expect(e.d.querySelector('.pm-msg-err').textContent).toContain('Err');
    expect(e.d.querySelector('button[type="submit"]').disabled).toBe(false);
  });

  test('সফল হলে ফ্র্যাগমেন্ট রিলোড হয় (data-pm-reload) ও কার্ড-তথ্য কনসোলে যায় না', async () => {
    const e = env(html('alert-success', '✅ Saved', true));
    const logs = []; e.w.console.log = (...a) => logs.push(a.join(' ')); e.w.console.error = (...a) => logs.push(a.join(' '));
    await open(e); await submit(e);
    await new Promise((r) => setTimeout(r, 150));
    expect(e.d.querySelector('.pm-msg-ok')).not.toBeNull();
    expect(logs.join(' ')).not.toContain('01711111111');
  });

  test('মডাল খুললে/বন্ধ করলে history.length বাড়ে না', async () => {
    const e = env(html('alert-success', 'ok', true));
    const before = e.w.history.length;
    await open(e);
    e.d.querySelector('.pm-close').click();
    expect(e.d.querySelector('.pm-overlay')).toBeNull();
    expect(e.w.history.length).toBe(before);
    expect(e.w.location.pathname).toBe('/profile/security/bank');
  });
});

describe('ট্রিগার হুক, ফলব্যাক ও নিষিদ্ধ এলাকা', () => {
  test('security.ejs: বাটনে data-pm ও href বহাল; পুরনো ফর্ম ও মোছার ফর্ম অক্ষত', () => {
    const s = read('views/profile/security.ejs');
    expect(s).toContain('href="/profile/security/bank" data-pm="security-card-add"');
    expect(s).toContain('<form class="im72-5 pm-old" action="/profile/add-bank-card" method="POST">');
    expect(s).toContain('action="/profile/delete-bank-card/<%= card.id %>" method="POST" data-confirm="<%= t.delete_card_confirm %>" data-confirm-danger>');
    expect(s).not.toMatch(/delete-bank-card[^>]*data-pm/);
    expect(s).toContain("include('../partials/profile-modal-assets')");
  });
  test('রুট: নতুন এন্ট্রি load: async () => ({}), রুট দুটো মোছা হয়নি', () => {
    const r = read('routes/profile.js');
    expect(r).toContain("'security-card-add': { load: async () => ({}) }");
    expect(r).toContain("router.post('/add-bank-card'");
    expect(r).toContain("router.post('/delete-bank-card/:id'");
  });
});
