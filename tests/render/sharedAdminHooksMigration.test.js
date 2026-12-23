const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8');
const count = (src, re) => (src.match(re) || []).length;
const HANDLER_RE = /\son(?:click|change|submit|input|load|error|focus|blur|keyup|keydown|mouseover)=/g;

const sharedJs = read('public', 'js', 'ui-hooks.js');
const layout = read('views', 'admin', 'partials', 'admin-layout.ejs');
const withdrawView = read('views', 'payment', 'withdraw.ejs');
const withdrawJs = read('public', 'js', 'payment-withdraw.js');
const userDetail = read('views', 'admin', 'user-detail.ejs');

function walk(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, e.name);
    if (e.isDirectory()) walk(full, out);
    else if (e.name.endsWith('.js')) out.push(full);
  }
  return out;
}

// ==================== শেয়ার করা অ্যাডমিন hook ====================
// একই চারটে প্যাটার্ন (মডাল খোলা/বন্ধ, auto-submit, confirm) পেজে পেজে
// বারবার লেখা হচ্ছিল। CSRF ইনজেক্টরের অভিজ্ঞতা বলছে কপিগুলো সময়ের সাথে
// আলাদা হয়ে যায়, তাই একটাই বাস্তবায়ন — admin-layout থেকে লোড।

describe('শেয়ার করা অ্যাডমিন UI hook', () => {
  test('admin-layout থেকে লোড হয়', () => {
    expect(layout).toMatch(/<script src="\/js\/ui-hooks\.js"><\/script>/);
  });

  test('চারটে সাধারণ hook-ই সামলায়', () => {
    ['[data-modal-open]', '[data-modal-close]', '[data-auto-submit]', 'form[data-confirm]']
      .forEach((sel) => expect(sharedJs).toContain(sel));
  });

  test('দুই মডাল কনভেনশনই সামলায় (hidden ও show)', () => {
    // কোডবেসে দুটোই আছে: কিছু মডাল `hidden` ক্লাসে লুকায়, কিছু `show`-তে দেখায়।
    expect(sharedJs).toMatch(/classList\.remove\('hidden'\)/);
    expect(sharedJs).toMatch(/classList\.add\('show'\)/);
    expect(sharedJs).toMatch(/classList\.add\('hidden'\)/);
    expect(sharedJs).toMatch(/classList\.remove\('show'\)/);
  });

  test('confirm ডেলিগেশনে — রানটাইমে বানানো সারির ফর্মও ধরা পড়ে', () => {
    expect(sharedJs).toMatch(/document\.addEventListener\('submit'/);
  });

  test('কোনো পেজ-স্ক্রিপ্ট এই চারটে আবার বাঁধে না (দ্বৈত হ্যান্ডলার নয়)', () => {
    // দুবার বাঁধলে confirm দুবার দেখাত এবং ফর্ম দুবার সাবমিট হত।
    const offenders = walk(path.join(ROOT, 'public', 'js'))
      .filter((f) => path.basename(f) !== 'ui-hooks.js')
      .filter((f) => {
        const src = fs.readFileSync(f, 'utf8').replace(/\/\/[^\n]*/g, '');
        return /querySelectorAll\('\[data-modal-(open|close)\]'\)/.test(src)
          || /querySelectorAll\('\[data-auto-submit\]'\)/.test(src)
          || /querySelectorAll\('form\[data-confirm\]'\)/.test(src);
      })
      .map((f) => path.relative(ROOT, f));

    // এখন public/js/ui-hooks.js দুটো লেআউট (partials/head.ejs ও
    // admin-layout.ejs) থেকেই লোড হয়, তাই কার্যত প্রতিটা পেজ এগুলো পায়।
    // ফলে কোনো পেজ-স্ক্রিপ্টেরই আর নিজে বাঁধার দরকার নেই — বাঁধলে
    // হ্যান্ডলার দুবার চলত।
    expect(offenders).toEqual([]);
  });

  test('দুই লেআউটই শেয়ার করা ফাইলটা লোড করে', () => {
    expect(layout).toMatch(/<script src="\/js\/ui-hooks\.js"><\/script>/);
    const head = read('views', 'partials', 'head.ejs');
    expect(head).toMatch(/<script src="\/js\/ui-hooks\.js" defer><\/script>/);
  });

  test('প্রতিটা data-confirm ব্যবহারকারী টেমপ্লেট ui-hooks.js পায়', () => {
    // লেআউট না পেলে confirm চুপচাপ কাজ করত না — ধ্বংসাত্মক ফর্ম
    // নিশ্চিতকরণ ছাড়াই সাবমিট হয়ে যেত। তাই এটাই আসল গার্ড।
    const views = [];
    (function walkViews(dir) {
      for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
        const full = path.join(dir, e.name);
        if (e.isDirectory()) walkViews(full);
        else if (e.name.endsWith('.ejs')) views.push(full);
      }
    })(path.join(ROOT, 'views'));

    // আগে এটা স্ট্রিং-সন্ধান ছিল (/partials\/head/, /partials\/admin-layout/)।
    // দুটো সমস্যা ছিল: (১) /partials\/head/ প্যাটার্নটা
    // include('./partials/header')-এর সাথেও মিলে যেত, তাই লেআউট-ছাড়া ১০টা
    // অ্যাডমিন পেজ ভুল করে "ঢাকা" গণ্য হত আর তাদের নীরবে অকার্যকর data-confirm
    // ধরা পড়ত না; (২) ui-hooks.js কোনো গভীরের পার্শিয়াল (যেমন
    // admin/partials/pwa-head.ejs) থেকে এলে সেটা দেখতেই পেত না।
    // তাই এখন include-গুলো সত্যিকারে রিজলভ করা হয়।
    const readSrc = (f) => fs.readFileSync(f, 'utf8');
    const resolveInclude = (fromFile, spec) => {
      const cands = [
        path.resolve(path.dirname(fromFile), spec),
        path.resolve(path.join(ROOT, 'views'), spec)
      ];
      for (const c of cands) {
        if (fs.existsSync(c) && fs.statSync(c).isFile()) return c;
        if (fs.existsSync(c + '.ejs')) return c + '.ejs';
      }
      return null;
    };
    // ফাইলটা নিজে, অথবা সে যা ইনক্লুড করে তার কোনোটা, ui-hooks.js আনে কি না।
    const providesHooks = (file, seen) => {
      seen = seen || new Set();
      const real = path.resolve(file);
      if (seen.has(real)) return false;
      seen.add(real);
      const src = readSrc(real);
      if (/\/js\/ui-hooks\.js/.test(src)) return true;
      const re = /include\(\s*['"]([^'"]+)['"]/g;
      let m;
      while ((m = re.exec(src)) !== null) {
        const target = resolveInclude(real, m[1]);
        if (target && providesHooks(target, seen)) return true;
      }
      return false;
    };

    // একটা পার্শিয়াল (যেমন partials/navbar.ejs) নিজে কোনো লেআউট ইনক্লুড করে না —
    // সে যে পেজগুলোর ভেতরে বসে, সেগুলোই ui-hooks.js আনে। তাই পার্শিয়ালের ক্ষেত্রে
    // প্রতিটা includer যাচাই করা হয়: একটাও হুক-ছাড়া পেজে বসলে পার্শিয়ালটা
    // orphan হিসেবেই ধরা পড়বে, অর্থাৎ গার্ডটা দুর্বল হয় না।
    // partial-কে কভার করা ধরা হয় যদি যে যে টেমপ্লেট তাকে include করে তারা সবাই
    // (সরাসরি বা আবার কোনো partial-এর মাধ্যমে) hook পায় — যেমন অ্যাডমিনের
    // account-menu → sidebar/topbar → admin-layout (যেটা ui-hooks.js লোড করে)।
    const partialCovered = (full, seen) => {
      seen = seen || new Set();
      if (seen.has(full)) return false;
      seen.add(full);
      const rel = path.relative(path.join(ROOT, 'views'), full).replace(/\\/g, '/');
      if (!/(^|\/)partials\//.test(rel)) return false;
      const name = path.basename(full, '.ejs');
      const re = new RegExp("include\\(\\s*['\"][^'\"]*[/'\"]" + name + "['\"]");
      const includers = views.filter((v) => v !== full && re.test(readSrc(v)));
      return includers.length > 0 && includers.every((v) => providesHooks(v) || partialCovered(v, seen));
    };

    const orphans = views
      .filter((f) => /data-confirm=/.test(readSrc(f)))
      .filter((f) => {
        const src = readSrc(f);
        return !providesHooks(f)
          // ProfileModal-এর ফ্র্যাগমেন্ট (pm-frag) নিজে পুরো পেজ নয়; ওগুলো এমন পেজে
          // ঢোকানো হয় যেটা partials/head (→ ui-hooks.js) আগেই লোড করেছে।
          && !/class="pm-frag"|class="pm-frag /.test(src)
          && !partialCovered(f);
      })
      .map((f) => path.relative(ROOT, f));

    expect(orphans).toEqual([]);
  });

});

// ==================== payment/withdraw.ejs ====================

describe('payment/withdraw.ejs — ইনলাইন কোড সরানো হয়েছে', () => {
  test('টেমপ্লেটে কোনো ইনলাইন হ্যান্ডলার বা <script> ব্লক নেই', () => {
    expect(withdrawView).not.toMatch(HANDLER_RE);
    expect(withdrawView).not.toMatch(/<script>/);
    expect(withdrawView).toMatch(/<script src="\/js\/payment-withdraw\.js"><\/script>/);
  });

  test('দুটো reveal টগলই লক্ষ্য এলিমেন্ট data-* থেকে নেয়', () => {
    expect(withdrawView).toContain('data-reveal-field="secPassword"');
    expect(withdrawView).toContain('data-reveal-icon="eyeIcon"');
    expect(withdrawView).toContain('data-reveal-field="withdrawPinField"');
    expect(withdrawView).toContain('data-reveal-icon="withdrawPinEye"');
    expect(count(withdrawView, /data-reveal-field=/g)).toBe(2);
    expect(withdrawJs).toContain('[data-reveal-field]');
  });

  test('ওয়ালেট সিঙ্ক hidden ফিল্ড দুটোই ভরে', () => {
    expect(withdrawView).toMatch(/data-sync-wallet/);
    expect(withdrawJs).toMatch(/getElementById\('methodField'\)/);
    expect(withdrawJs).toMatch(/getElementById\('accountNumberField'\)/);
  });

  test('সাবমিটে লোডিং স্টেট ও নিশ্চিতকরণ টিকে আছে', () => {
    expect(withdrawView).toContain('data-loading-target="withdrawSubmitBtn"');
    expect(withdrawView).toMatch(/data-loading-label="[^"]+"/);
    expect(withdrawView).toMatch(/data-confirm="[^"]+"/);
    // লোডিং স্টেট ও confirm দুটোই শেয়ার করা ui-hooks.js সামলায়
    expect(sharedJs).toContain('form[data-loading-target]');
    expect(sharedJs).toContain('form[data-confirm]');
    expect(withdrawJs).not.toContain('form[data-loading-target]');
    expect(withdrawJs).not.toContain('form[data-confirm]');
  });

  test('Bet420Toast না থাকলেও সাবমিট ভাঙে না', () => {
    // আগে `onsubmit="Bet420Toast.setLoading(...)"` — Bet420Toast না থাকলে
    // TypeError হয়ে সাবমিট আটকে যেত।
    expect(sharedJs).toMatch(/if \(btn && window\.Bet420Toast\)/);
  });
});

// ==================== admin/user-detail.ejs ====================

describe('admin/user-detail.ejs — ইনলাইন কোড সরানো হয়েছে', () => {
  test('কোনো ইনলাইন হ্যান্ডলার নেই', () => {
    expect(userDetail).not.toMatch(HANDLER_RE);
    expect(userDetail).not.toMatch(/document\.getElementById/);
  });

  test('ধ্বংসাত্মক ও টাকার অ্যাকশনে নিশ্চিতকরণ টিকে আছে — ইউজারের নাম/পরিমাণসহ', () => {
    // ব্লক, Withdraw PIN রিসেট, ইউজার ডিলিট (অপরিবর্তনীয়/ব্যয়বহুল) আর রিডিজাইনের পর
    // ব্যালেন্স যোগ/কাটা ও ফ্রি বেট — সবগুলোতে data-confirm।
    expect(count(userDetail, /data-confirm=/g)).toBe(7); // সপ্তমটা: রিসেট-হোল্ড তুলে নেওয়া
    expect(userDetail).toMatch(/action="<%= base %>\/clear-reset-hold"[^>]* data-confirm=/);
    expect(userDetail).toMatch(/action="<%= base %>\/ban" data-confirm="<%= banned \? t\('aud_unban_confirm'\) : t\('aud_ban_confirm'\) %>"/);
    expect(userDetail).toMatch(/action="<%= base %>\/withdraw-pin\/reset" data-confirm="<%= t\('aud_pin_reset_confirm'\) %>"/);
    expect(userDetail).toMatch(/action="<%= base %>\/delete" data-confirm="<%= t\('aud_delete_confirm'\) %>"/);
    // মডালে ইউজারের নাম যায় (ব্রিফ: টাকা/ব্লক/মুছে ফেলার আগে পরিমাণ আর নাম)
    expect(count(userDetail, /data-confirm-user=/g)).toBe(7);

    const bn = require('../../locales/bn.json');
    const en = require('../../locales/en.json');
    for (const key of ['aud_ban_confirm', 'aud_unban_confirm', 'aud_pin_reset_confirm', 'aud_delete_confirm', 'aud_add_confirm', 'aud_remove_confirm', 'aud_freebet_confirm']) {
      expect(String(bn[key] || '').trim().length).toBeGreaterThan(0);
      expect(String(en[key] || '').trim().length).toBeGreaterThan(0);
    }
  });

  test('মডাল — ডিজাইন সিস্টেমের ui/modal আর data-ui-modal-open hook', () => {
    expect(count(userDetail, /data-ui-modal-open="aud-/g)).toBe(4);
    expect(count(userDetail, /include\('partials\/ui\/modal'/g)).toBe(4);
    expect(userDetail).toMatch(/partials\/admin-layout/);
    // ছোট স্ক্রিপ্টটা শুধু লেখা পরিমাণ নিশ্চিতকরণে তোলে — কোনো ইনলাইন কোড নয়
    const js = fs.readFileSync(path.join(ROOT, 'public/js/views/admin-user-detail.js'), 'utf8');
    expect(js).toMatch(/data-confirm-amount/);
    expect(js).not.toMatch(/innerHTML/);
  });
});
