// pm-js: profile-modal.js লোড হলে <html>-এ pm-js; CSS শুধু মডালে-আসা ছয়টার পুরনো ইনলাইন ফর্ম লুকায়।
// pm-js না থাকলে (JS বন্ধ/লোড-ফেল) সব দৃশ্যমান; মডাল ফর্ম অক্ষত; অমডালীকৃত ফর্ম সবসময় দৃশ্যমান।
// ডিবি ছাড়াই চলে (jsdom)।
const fs = require('fs');
const path = require('path');
const { JSDOM } = require('./helpers/jsdomTrack');

const root = path.join(__dirname, '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
const js = read('public/js/profile-modal.js');
const css = read('public/css/profile-modal.css');
const sec = read('views/profile/security.ejs');
const tick = async () => { for (let i = 0; i < 6; i++) await new Promise((r) => setImmediate(r)); };

// পুরনো ফর্ম (action → ক্লাস-মার্কার)। এই ছয়টাই মডালে এসেছে।
const OLD = [
  '/profile/update-personal', '/profile/add-bank-card', '/profile/change-password', '/profile/devices/logout-all-others',
];
// PIN তিনটি আগে থেকেই ডিফল্টে লুকানো (.dz71-23) ও data-pm-inline ফলব্যাকে; সেগুলো pm-old নয়।
const PIN = ['pinFormcreate', 'pinFormchange', 'pinFormreset'];

function page() {
  return '<!doctype html><html><body>'
    + '<div class="sec"><h3>Personal</h3><a class="pm-btn pm-only" data-pm="security-personal" href="/profile/security/personal">Open</a>'
    + '<form class="pm-old" action="/profile/update-personal" method="POST"><input name="x"></form></div>'
    + '<form class="pm-old" action="/profile/add-bank-card" method="POST"></form>'
    + '<form class="pm-old" action="/profile/change-password" method="POST"></form>'
    + '<form class="pm-old" action="/profile/devices/logout-all-others" method="POST"></form>'
    + '<form id="pinFormcreate" class="dz71-23" action="/profile/withdraw-pin/create" method="POST"></form>'
    + '<form id="feedbackInline" action="/profile/feedback" method="POST"></form>'
    + '</body></html>';
}
function boot({ withJs, hash }) {
  const dom = new JSDOM(page(), { runScripts: 'outside-only', pretendToBeVisual: true, url: 'https://x.test/profile/security/personal' + (hash || '') });
  const style = dom.window.document.createElement('style');
  style.textContent = css + '\n.dz71-23{display:none}';
  dom.window.document.head.appendChild(style);
  if (withJs) dom.window.eval(js);
  return dom;
}
const shown = (dom, sel) => dom.window.getComputedStyle(dom.window.document.querySelector(sel)).display !== 'none';

describe('pm-js ক্লাস ও CSS', () => {
  test('স্ক্রিপ্ট লোড হলে <html>-এ pm-js বসে; না লোড হলে নেই', () => {
    expect(boot({ withJs: true }).window.document.documentElement.classList.contains('pm-js')).toBe(true);
    expect(boot({ withJs: false }).window.document.documentElement.classList.contains('pm-js')).toBe(false);
  });

  test('pm-js থাকলে পুরনো চার ফর্ম লুকানো, ট্রিগার দৃশ্যমান', () => {
    const dom = boot({ withJs: true });
    OLD.forEach((a) => expect(shown(dom, 'form[action="' + a + '"]')).toBe(false));
    expect(shown(dom, '.pm-only')).toBe(true);
  });

  test('pm-js না থাকলে (JS বন্ধ/লোড-ফেল) সব ফর্ম দৃশ্যমান, মৃত ট্রিগার লুকানো', () => {
    const dom = boot({ withJs: false });
    OLD.forEach((a) => expect(shown(dom, 'form[action="' + a + '"]')).toBe(true));
    expect(shown(dom, '.pm-only')).toBe(false);
  });

  test('অমডালীকৃত ফর্ম সবসময় দৃশ্যমান (pm-js থাকুক বা না থাকুক)', () => {
    [true, false].forEach((withJs) => expect(shown(boot({ withJs }), '#feedbackInline')).toBe(true));
  });

  test('PIN ফর্ম ডিফল্টে লুকানো থাকে এবং pm-old ক্লাস নেই (ফলব্যাক অক্ষত)', () => {
    PIN.forEach((id) => { expect(sec).toContain('id="' + id + '"'); expect(sec).not.toMatch(new RegExp('id="' + id + '"[^>]*pm-old')); });
    expect(shown(boot({ withJs: true }), '#pinFormcreate')).toBe(false);
  });

  test('URL-এ #pm-off থাকলে pm-js বসে না (ফলব্যাক পেজে ফর্ম দৃশ্যমান)', () => {
    const dom = boot({ withJs: true, hash: '#pm-off' });
    expect(dom.window.document.documentElement.classList.contains('pm-js')).toBe(false);
    OLD.forEach((a) => expect(shown(dom, 'form[action="' + a + '"]')).toBe(true));
  });
});

describe('লোড-ফেলে পুরনো ফর্ম ফেরে', () => {
  test('ফ্র্যাগমেন্ট ফেল + ফলব্যাক = একই পেজ → pm-js সরে, রিলোড নয়, ফর্ম দৃশ্যমান', async () => {
    const dom = boot({ withJs: false });
    dom.window.fetch = () => Promise.reject(new Error('net'));
    dom.window.eval(js);
    const w = dom.window;
    expect(w.document.documentElement.classList.contains('pm-js')).toBe(true);
    w.document.querySelector('[data-pm]').dispatchEvent(new w.MouseEvent('click', { bubbles: true, cancelable: true }));
    await tick();
    expect(w.document.documentElement.classList.contains('pm-js')).toBe(false);
    expect(shown(dom, 'form[action="/profile/update-personal"]')).toBe(true);
    expect(w.document.querySelector('.pm-overlay')).toBeNull();
  });
});

describe('মার্কআপ অক্ষত (কিছু মোছা হয়নি)', () => {
  test.each(OLD)('security.ejs-এ %s ফর্ম আছে এবং pm-old চিহ্নিত', (a) => {
    expect(sec).toMatch(new RegExp('<form[^>]*class="[^"]*pm-old[^"]*"[^>]*action="' + a.replace(/\//g, '\\/') + '"'));
  });
  test('ছয় ট্রিগার (personal/card-add/password/devices/pin x3) আগের মতো', () => {
    ['security-personal', 'security-card-add', 'security-password', 'security-devices', 'security-pin-create', 'security-pin-change', 'security-pin-reset']
      .forEach((n) => expect(sec).toContain('data-pm="' + n + '"'));
    ['pinFormcreate', 'pinFormchange', 'pinFormreset'].forEach((id) => expect(sec).toContain('data-pm-inline="' + id + '"'));
    expect(sec).toContain('<noscript>');
  });
});
