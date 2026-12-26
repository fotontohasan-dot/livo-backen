// tests/regression/auditFixes.test.js
// ---------------------------------------------------------------------------
// অডিটে (২০২৬-১১-০১) ধরা পড়া বাগগুলো যেন আর ফিরে না আসে।
//   ১) উইথড্র রুটে ইমেইল-ভেরিফিকেশন + rate-limit গার্ড (bd8b1b2 কমিটে হারিয়েছিল)
//   ২) routes/admin.js-এ scheduler require না থাকায় /admin/cron-jobs ভাঙা ছিল
//   ৩) partials-floating-promo.js-এ পুরনো ডুপ্লিকেট ফাংশন নতুনটাকে ওভাররাইড করত
// ---------------------------------------------------------------------------
const fs = require('fs');
const path = require('path');

const root = path.join(__dirname, '..', '..');
const read = (p) => fs.readFileSync(path.join(root, p), 'utf8');
describe('উইথড্র গার্ড', () => {
  test('রুট ডিফিনিশনে ইমেইল-ভেরিফাই ও rate-limit দুটোই আছে', () => {
    const line = read('routes/payment.js').split('\n').find((l) => l.includes("router.post('/withdraw'"));
    expect(line).toBeDefined();
    expect(line).toMatch(/requireVerifiedEmail/);
    expect(line).toMatch(/paymentLimiter/);
  });
});

describe('/admin/cron-jobs — scheduler ইম্পোর্ট', () => {
  test('admin.js যেসব scheduler.* ব্যবহার করে তার require আছে', () => {
    const src = read('routes/admin.js');
    expect(/\bscheduler\./.test(src)).toBe(true);
    expect(src).toMatch(/const scheduler = require\('\.\.\/services\/scheduler'\)/);
  });

  test('admin.js যেসব scheduler মেথড ডাকে সেগুলো scheduler.js export করে', () => {
    const scheduler = require('../../services/scheduler');
    const used = [...read('routes/admin.js').matchAll(/\bscheduler\.([A-Za-z_]+)/g)].map((m) => m[1]);
    expect(used.length).toBeGreaterThan(0);
    for (const name of new Set(used)) expect(scheduler[name]).toBeDefined();
  });
});

describe('ফ্লোটিং প্রোমো JS', () => {
  const src = read('public/js/views/partials-floating-promo.js');

  test('একই নামে ডুপ্লিকেট ফাংশন ডিক্লেয়ারেশন নেই', () => {
    const names = [...src.matchAll(/^\s*function\s+([A-Za-z_$][\w$]*)\s*\(/gm)].map((m) => m[1]);
    const dups = names.filter((n, i) => names.indexOf(n) !== i);
    expect(dups).toEqual([]);
  });

  test('অস্তিত্বহীন LP_IMG ভ্যারিয়েবলের রেফারেন্স নেই', () => {
    expect(src).not.toMatch(/\bLP_IMG\b/);
  });
});

describe('ইনভাইট পেজ JS (extra-invitation.js) — ফ্র্যাগমেন্ট নয়, পূর্ণ ফাইল', () => {
  const vm = require('vm');
  const src = read('public/js/views/extra-invitation.js');

  test('"এটা সম্পূর্ণ ফাইল নয়" টাইপের প্যাচ-নোট নেই', () => {
    expect(src).not.toMatch(/সম্পূর্ণ ফাইল নয়|fragment|সঠিক জায়গায় বসান|আগে ছিল:/);
  });

  function run(cfg) {
    const listeners = {};
    const shareEls = ['whatsapp', 'facebook', 'messenger', 'viber', 'imo', 'instagram'].map((key) => ({
      key, href: undefined, clicks: [],
      getAttribute: () => key, addEventListener(ev, fn) { this.clicks.push([ev, fn]); }
    }));
    const copyBtn = { clicks: [], addEventListener(ev, fn) { this.clicks.push([ev, fn]); } };
    const written = [];
    const sandbox = {
      document: {
        getElementById: () => ({ textContent: JSON.stringify(cfg) }),
        querySelectorAll: (sel) => (sel === '[data-share]' ? shareEls : sel === '[data-copy-ref]' ? [copyBtn] : []),
        addEventListener: (ev, fn) => { listeners[ev] = fn; }
      },
      navigator: { clipboard: { writeText: (t) => { written.push(t); return Promise.resolve(); } } },
      alert: () => {}, window: { location: {} }, encodeURIComponent, JSON, console
    };
    vm.runInNewContext(src, sandbox);   // কোনো ReferenceError হলে এখানেই ফেটে যাবে
    listeners.DOMContentLoaded();
    return { shareEls, copyBtn, written };
  }

  test('DOMContentLoaded-এ কপি বাটন ও শেয়ার লিংক যুক্ত হয়', () => {
    const { shareEls, copyBtn, written } = run({ referralCode: 'ABC123', referralLink: 'https://x.test/r?c=ABC123', copied: 'ok' });
    expect(copyBtn.clicks.length).toBe(1);
    copyBtn.clicks[0][1]();
    // কোড একা নয়, লিংকও সাথে যায়
    expect(written).toHaveLength(1);
    expect(written[0]).toContain('ABC123');
    expect(written[0]).toContain('https://x.test/r?c=ABC123');
    const byKey = Object.fromEntries(shareEls.map((e) => [e.key, e]));
    expect(byKey.whatsapp.href).toMatch(/^https:\/\/wa\.me\/\?text=/);
    expect(byKey.facebook.href).toContain(encodeURIComponent('https://x.test/r?c=ABC123'));
    expect(byKey.viber.href).toMatch(/^viber:\/\/forward/);
    expect(byKey.instagram.clicks.length).toBe(1);
  });

  test('referralLink না থাকলে শেয়ার লিংক বসে না কিন্তু কপি বাটন চলে', () => {
    const { shareEls, copyBtn } = run({ referralCode: 'ABC123' });
    expect(shareEls.every((e) => e.href === undefined)).toBe(true);
    expect(copyBtn.clicks.length).toBe(1);
  });
});
