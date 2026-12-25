const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8');
const count = (src, re) => (src.match(re) || []).length;
const HANDLER_RE = /\son(?:click|change|submit|input|load|error|focus|blur|keyup|keydown|mouseover)=/g;

function walk(dir, out = []) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) walk(full, out);
    else if (entry.name.endsWith('.ejs')) out.push(full);
  }
  return out;
}

const VIEWS = walk(path.join(ROOT, 'views'));

// ==================== CSRF ইনজেক্টর ====================
// একই CSRF-ইনজেকশন কোড হুবহু ১০টা টেমপ্লেটে কপি করা ছিল। একটা কপিতে বাগ
// ঠিক করে বাকি ন'টা ভুলে যাওয়ার ঝুঁকি ছিল — CSRF-এ সেটা নীরব ছিদ্র।
// এখন public/js/csrf-inject.js একটাই উৎস।

describe('CSRF ইনজেক্টর — একটাই কপি', () => {
  test('কোনো টেমপ্লেটে ইনলাইন কপি ফিরে আসেনি', () => {
    const offenders = VIEWS
      .filter((f) => /injectIntoForms/.test(fs.readFileSync(f, 'utf8')))
      .map((f) => path.relative(ROOT, f));
    expect(offenders).toEqual([]);
  });

  test('শেয়ার করা ফাইলটা লোড হয় — অ্যাডমিনে একটাই লেআউট থেকে', () => {
    const users = VIEWS.filter((f) => /\/js\/csrf-inject\.js/.test(fs.readFileSync(f, 'utf8')))
      .map((f) => path.relative(ROOT, f));
    // অ্যাডমিন রিডিজাইন: সব অ্যাডমিন পেজ এখন admin-layout.ejs ব্যবহার করে, তাই
    // ইনজেক্টর লেআউটে একবার — পেজে পেজে আলাদা <script> নয়।
    expect(users).toContain(path.join('views', 'admin', 'partials', 'admin-layout.ejs'));
    expect(users.filter((f) => f.startsWith(path.join('views', 'admin') + path.sep) && !f.includes('partials'))
      .every((f) => /(login|2fa-|logout-confirm)/.test(f))).toBe(true);
    // admin/chat.ejs-এ আগে ইনজেক্টরই ছিল না, ফলে accept/resolve বাটন 403 পেত — এখন লেআউট থেকে পায়
    expect(fs.readFileSync(path.join(ROOT, 'views', 'admin', 'chat.ejs'), 'utf8')).toMatch(/include\('\.\/partials\/admin-layout'/);
  });

  test('দুর্বল সংস্করণটা নয় — শক্তিশালীটাই রাখা হয়েছে', () => {
    // ১০ কপির ন'টায় same-origin যাচাই ছিল না; শুধু head.ejs-এ ছিল।
    // যেকোনো একটাকে "canonical" ধরে নিলে টোকেন ক্রস-অরিজিনে ফাঁস হত।
    const js = read('public', 'js', 'csrf-inject.js');
    expect(js).toMatch(/function isSameOrigin/);
    expect(js).toMatch(/isSameOrigin\(url\)/);
    expect(js).toMatch(/_csrfSameOrigin/);
  });

  test('শেয়ার করা ফাইলটার আচরণ অক্ষত', () => {
    const js = read('public', 'js', 'csrf-inject.js');
    // ফর্মে hidden ইনপুট
    expect(js).toMatch(/input\.name = '_csrf'/);
    // fetch ও XHR দুটোতেই হেডার
    expect(js).toMatch(/X-CSRF-Token/);
    expect(js).toMatch(/window\.fetch = function/);
    expect(js).toMatch(/XMLHttpRequest\.prototype\.send/);
    // ডাইনামিকভাবে যোগ হওয়া ফর্মও ধরা পড়ে
    expect(js).toMatch(/MutationObserver/);
    // টোকেন meta ট্যাগ থেকেই আসে — কোনো সার্ভার-সাইড ইন্টারপোলেশন নেই
    expect(js).toMatch(/meta\[name="csrf-token"\]/);
    expect(js).not.toMatch(/<%[=-]/);
  });
});

// ==================== payment/admin.ejs ====================

describe('payment/admin.ejs — ইনলাইন কোড সরানো হয়েছে', () => {
  const view = read('views', 'payment', 'admin.ejs');
  const js = read('public', 'js', 'payment-admin.js');

  test('টেমপ্লেটে কোনো ইনলাইন হ্যান্ডলার বা <script> ব্লক নেই', () => {
    expect(view).not.toMatch(HANDLER_RE);
    expect(view).not.toMatch(/<script>/);
  });

  test('কনফিগ JSON ব্লকে, স্ক্রিপ্ট বাইরের ফাইলে', () => {
    expect(view).toMatch(/<script type="application\/json" id="apay-config">/);
    expect(view).toMatch(/<script src="\/js\/payment-admin\.js(\?v=[^"]*)?"><\/script>/);
    expect(js).toContain("getElementById('apay-config')");
    expect(js).not.toMatch(/<%[=-]/);
  });

  test('কার্ডে অনুমোদন/বাতিল, বাল্ক, ফিল্টার hook আছে', () => {
    expect(view).toMatch(/data-apay-approve/);
    expect(view).toMatch(/data-apay-reject/);
    expect(count(view, /data-apay-bulk="/g)).toBe(3);
    expect(count(view, /data-apay-filter="/g)).toBe(4);
    ['[data-apay-approve]', '[data-apay-reject]', '[data-apay-bulk]', '[data-apay-filter]', '[data-apay-select]']
      .forEach((sel) => expect(js).toContain(sel));
  });

  test('রানটাইমে তৈরি কার্ড DOM API দিয়ে, ডেলিগেশনে ধরা হয় — innerHTML/ইনলাইন হ্যান্ডলার নয়', () => {
    expect(js).not.toMatch(/\son(?:click|change|submit)=\\?["']/);
    expect(js).not.toMatch(/\.innerHTML\s*=/);
    expect(js).toMatch(/doc\.addEventListener\('submit'/);
    expect(js).toMatch(/list\.addEventListener\('change'/);
  });

  test('নিশ্চিতকরণ মডালে — alert()/confirm() নয়; বাল্কে খালি-নির্বাচন গার্ড', () => {
    expect(js).not.toMatch(/(?<![.\w])(alert|confirm)\(|window\.(alert|confirm)\(/);
    expect(js).toMatch(/UI\.confirm\(/);
    expect(js).toMatch(/UI\.ask\(/);
    expect(js).toMatch(/if \(!st\.sel\.length \|\| !UI\) return;/);
  });

  test('eval / new Function নেই', () => {
    expect(js).not.toMatch(/\beval\(/);
    expect(js).not.toMatch(/new Function\(/);
  });
});
