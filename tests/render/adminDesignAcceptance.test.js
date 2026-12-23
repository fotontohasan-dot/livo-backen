// tests/render/adminDesignAcceptance.test.js
// ---------------------------------------------------------------------------
// অ্যাডমিন রিডিজাইন ধাপ ৫ — ব্রিফের গ্রহণযোগ্যতার শর্ত, স্থায়ী পাহারা হিসেবে:
//   • কোনো অ্যাডমিন পেজে hex রং বা ইনলাইন style নেই (style="" / <style> ব্লক)
//   • পুরোনো Tailwind রঙের ক্লাস (bg-white, text-slate-500 …) নেই — রং শুধু টোকেন থেকে
//   • অ্যাডমিনের CSS/JS-এও hex নেই; রং admin-tokens.css-এ
//   • পুরোনো সামঞ্জস্য-স্তর (admin-legacy.css) আর নেই
//   • দুই ভাষা: পেজ/স্ক্রিপ্টের নতুন কী (ap5_*, ajs_*) bn ও en দুটোতেই আছে, আর
//     রেন্ডার করা পেজে কাঁচা কী-নাম দেখা যায় না
// সোর্স-স্ক্যান + আসল রেন্ডার (মেনু আর ট্যাবের প্রতিটা গন্তব্য)।
// ---------------------------------------------------------------------------
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const read = (...p) => fs.readFileSync(path.join(ROOT, ...p), 'utf8');

function walk(dir, ext) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...walk(full, ext));
    else if (e.name.endsWith(ext)) out.push(full);
  }
  return out;
}

// অ্যাডমিনের সব ভিউ — views/admin (partials-সহ) + /payment/admin-এর অ্যাডমিন ভিউগুলো
const ADMIN_VIEWS = [
  ...walk(path.join(ROOT, 'views', 'admin'), '.ejs'),
  ...['admin.ejs', 'admin-payment-methods.ejs', 'deposits.ejs', 'summary.ejs'].map((f) => path.join(ROOT, 'views', 'payment', f))
];
const rel = (f) => path.relative(ROOT, f);

// অ্যাডমিন পেজের স্ক্রিপ্ট
const ADMIN_JS = [
  ...fs.readdirSync(path.join(ROOT, 'public', 'js')).filter((f) => /^admin.*\.js$/.test(f)).map((f) => path.join(ROOT, 'public', 'js', f)),
  ...fs.readdirSync(path.join(ROOT, 'public', 'js', 'views')).filter((f) => /^admin-.*\.js$/.test(f)).map((f) => path.join(ROOT, 'public', 'js', 'views', f)),
  path.join(ROOT, 'public', 'js', 'payment-admin.js')
];

const stripComments = (src) => src
  .replace(/<%#[\s\S]*?%>/g, '')
  .replace(/<!--[\s\S]*?-->/g, '')
  .replace(/\/\*[\s\S]*?\*\//g, '')
  .replace(/(^|[^:'"\\])\/\/[^\n]*/g, '$1');

// &#39; ইত্যাদি HTML entity hex নয়; #1, #ID-এর মতো সংখ্যাও নয় (অক্ষর a-f থাকতে হবে বা ৩/৬ অঙ্ক)
const HEX = /(?<![&\w])#(?:[0-9a-fA-F]{8}|[0-9a-fA-F]{6}|[0-9a-fA-F]{3,4})(?![\w-])/g;
const hexIn = (src) => (src.match(HEX) || []).filter((h) => /[a-fA-F]/.test(h) || h.length === 4 || h.length === 7);
const TW_COLOR = /(?<![\w-])(?:[a-z]+:)*(?:bg|text|border|from|to|via|divide|ring|placeholder)-(?:white|black|slate|gray|zinc|neutral|stone|blue|indigo|sky|cyan|teal|emerald|green|lime|red|rose|pink|amber|yellow|orange|purple|violet|fuchsia)(?:-\d{2,3})?(?:\/\d+)?(?![\w-])/g;

describe('সোর্স: অ্যাডমিন ভিউতে hex / ইনলাইন style / Tailwind রঙ নেই', () => {
  test('ভিউ পাওয়া গেছে', () => {
    expect(ADMIN_VIEWS.length).toBeGreaterThan(60);
  });

  test.each(ADMIN_VIEWS.map((f) => [rel(f), f]))('%s', (_name, file) => {
    const src = stripComments(fs.readFileSync(file, 'utf8'));
    expect(hexIn(src)).toEqual([]);
    expect(src.match(/\sstyle\s*=\s*["'\\]/g) || []).toEqual([]);
    expect(src.match(/<style\b/g) || []).toEqual([]);
    expect(src.match(TW_COLOR) || []).toEqual([]);
  });
});

describe('সোর্স: অ্যাডমিন স্ক্রিপ্টে hex / style="" / Tailwind রঙ নেই', () => {
  test.each(ADMIN_JS.map((f) => [rel(f), f]))('%s', (_name, file) => {
    const src = stripComments(fs.readFileSync(file, 'utf8'));
    expect(hexIn(src)).toEqual([]);
    expect(src.match(/style=\\?["']/g) || []).toEqual([]);
    expect(src.match(TW_COLOR) || []).toEqual([]);
  });
});

describe('সোর্স: অ্যাডমিন CSS — রং শুধু টোকেন থেকে', () => {
  test.each(['admin-ui.css', 'admin-layout.css', 'admin-pages.css'])('public/css/%s-এ hex নেই', (f) => {
    expect(hexIn(stripComments(read('public', 'css', f)))).toEqual([]);
  });

  test('পুরোনো সামঞ্জস্য-স্তর মুছে ফেলা হয়েছে, লেআউট আর সেটা টানে না', () => {
    expect(fs.existsSync(path.join(ROOT, 'public', 'css', 'admin-legacy.css'))).toBe(false);
    const layout = read('views', 'admin', 'partials', 'admin-layout.ejs');
    expect(layout).not.toMatch(/admin-legacy/);
    expect(layout).not.toMatch(/adm-legacy-(light|dark)/);
  });
});

describe('দুই ভাষা: নতুন কী দুই লোকেলেই', () => {
  const bn = JSON.parse(read('locales', 'bn.json'));
  const en = JSON.parse(read('locales', 'en.json'));

  test('ভিউতে ব্যবহৃত ap5_* কী bn ও en-এ আছে', () => {
    const used = new Set();
    for (const f of ADMIN_VIEWS) for (const m of fs.readFileSync(f, 'utf8').matchAll(/t\('(ap5_[a-z0-9_]+)'\)/g)) used.add(m[1]);
    expect(used.size).toBeGreaterThan(100);
    const missing = [...used].filter((k) => !bn[k] || !en[k]);
    expect(missing).toEqual([]);
  });

  test('স্ক্রিপ্টে ব্যবহৃত ajs_* কী bn ও en-এ আছে', () => {
    const used = new Set();
    for (const f of ADMIN_JS) for (const m of fs.readFileSync(f, 'utf8').matchAll(/T\('(ajs_[a-z0-9_]+)'/g)) used.add(m[1]);
    expect(used.size).toBeGreaterThan(40);
    const missing = [...used].filter((k) => !bn[k] || !en[k]);
    expect(missing).toEqual([]);
  });

  test('en.json-এর নতুন কী-তে বাংলা অক্ষর নেই', () => {
    // ৳ (U+09F3) মুদ্রার চিহ্ন — দুই ভাষাতেই একই
    const bad = Object.keys(en).filter((k) => /^(ap5_|ajs_)/.test(k) && /[\u0980-\u09F2\u09F4-\u09FF]/.test(en[k]));
    expect(bad).toEqual([]);
  });
});

// ------------------------------ আসল রেন্ডার ------------------------------
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');
const { cleanupUsers } = require('../helpers/cleanup');
const adminNav = require('../../utils/adminNav');

describe('রেন্ডার: মেনু আর ট্যাবের প্রতিটা গন্তব্য', () => {
  jest.setTimeout(180000);
  const ids = [];
  const agents = {};
  afterAll(async () => { await cleanupUsers(ids); });

  async function admin(lang) {
    const { agent, token } = await getCsrfAgent('/register');
    const username = uniqueUsername('acc');
    await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
      .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
    await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE username=$1", [username]);
    const r = await pool.query('SELECT id FROM users WHERE username=$1', [username]);
    ids.push(r.rows[0].id);
    await agent.get('/lang/' + lang);
    return agent;
  }

  beforeAll(async () => {
    agents.bn = await admin('bn');
    agents.en = await admin('en');
  });

  const mainOf = (html) => (html.split('id="adm-content"')[1] || '').split('</main>')[0];
  // রং-ইনপুটের মান (পপআপ ডিজাইনারে ইউজারের বাছাই করা রং) ডেটা, স্টাইল নয়
  const withoutColorValues = (html) => html.replace(/value="#[0-9a-fA-F]{3,8}"/g, '');

  test.each(['bn', 'en'])('%s — প্রতিটা পেজ 200, hex/ইনলাইন style নেই, কাঁচা কী নেই, একটাই <h1>', async (lang) => {
    const problems = [];
    for (const href of adminNav.allDestinations()) {
      const res = await agents[lang].get(href);
      if (res.status === 301 || res.status === 302) continue;
      if (res.status !== 200) { problems.push(`${href}: ${res.status}`); continue; }
      if (!/text\/html/.test(res.headers['content-type'] || '')) continue;
      const main = mainOf(res.text);
      // রেন্ডারে "#252" ইত্যাদি সাধারণত আইডি (ইউজার #252) — তাই এখানে a-f অক্ষরসহ রং-ই ধরা হয়
      const hex = hexIn(withoutColorValues(main.replace(/<script[\s\S]*?<\/script>/g, ''))).filter((h) => /[a-fA-F]/.test(h));
      if (hex.length) problems.push(`${href}: hex ${hex.slice(0, 3).join(',')}`);
      if (/\sstyle="/.test(main)) problems.push(`${href}: style=""`);
      if (/<style\b/.test(res.text)) problems.push(`${href}: <style>`);
      const raw = main.replace(/<script[\s\S]*?<\/script>/g, '').match(/\b(ap5|ajs)_[a-z0-9_]+/g);
      // ভাষা-ব্যবস্থাপনার পাতা নিজেই সব কী-র তালিকা দেখায় — সেখানে কী-নাম ডেটা
      if (raw && !href.startsWith('/admin/localization')) problems.push(`${href}: raw key ${raw[0]}`);
      const h1 = (main.match(/<h1\b/g) || []).length;
      if (h1 > 1) problems.push(`${href}: ${h1} h1`);
    }
    expect(problems).toEqual([]);
  });
});
