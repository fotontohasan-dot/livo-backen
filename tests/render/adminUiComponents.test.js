// tests/render/adminUiComponents.test.js
// ---------------------------------------------------------------------------
// views/admin/partials/ui/*.ejs — অ্যাডমিন কম্পোনেন্ট লাইব্রেরির রেন্ডার টেস্ট।
//
// প্রতিটা কম্পোনেন্ট সরাসরি EJS দিয়ে রেন্ডার করে দেখা হয়:
//   • কোনো inline style="…" বা on*= হ্যান্ডলার নেই (CSP)
//   • কোনো হেক্স কোড নেই (সব রং টোকেন থেকে)
//   • DB থেকে আসা মান escape হয় (XSS)
//   • ব্রিফের আচরণ: ব্যাজে বিন্দু+লেখা, টাকায় +/− চিহ্ন, KPI-তে ↑↓ %, টেবিলে
//     সর্ট/সার্চ/মোবাইল কার্ড, ফর্মে লাল ভুলের লেখা ও গোপন মানের চোখ …
//   • প্রতিটা t('aui_*') key দুই locale-এই আছে
// ---------------------------------------------------------------------------

const fs = require('fs');
const path = require('path');
const ejs = require('ejs');
const adminUi = require('../../utils/adminUi');
const bn = require('../../locales/bn.json');
const en = require('../../locales/en.json');

const ROOT = path.join(__dirname, '..', '..');
const UI_DIR = path.join(ROOT, 'views/admin/partials/ui');

function makeT(dict) {
  return (k) => (dict[k] !== undefined ? dict[k] : k);
}
function render(name, data, lang) {
  const t = makeT(lang === 'en' ? en : bn);
  return ejs.renderFile(path.join(UI_DIR, name + '.ejs'), Object.assign({ t, adminUi, currentPath: '/admin/x' }, data));
}
function assertClean(html) {
  expect(html).not.toMatch(/\sstyle\s*=/i);
  expect(html).not.toMatch(/\son[a-z]+\s*=/i);
  expect(html).not.toMatch(/#[0-9a-fA-F]{6}\b/);
}

const PARTIALS = fs.readdirSync(UI_DIR).filter((f) => f.endsWith('.ejs'));

describe('কম্পোনেন্ট ফাইলগুলো', () => {
  test('ব্রিফের সব কম্পোনেন্ট আছে', () => {
    for (const n of ['kpi-card', 'data-table', 'badge', 'button', 'form-field', 'empty-state',
      'loading-skeleton', 'error-state', 'modal', 'page-header', 'tabs', 'filter-bar', 'pagination']) {
      expect(PARTIALS).toContain(n + '.ejs');
    }
  });

  test.each(PARTIALS)('%s — সোর্সে inline style / হেক্স / হার্ডকোড অনুবাদ নেই', (f) => {
    const src = fs.readFileSync(path.join(UI_DIR, f), 'utf8');
    expect(src).not.toMatch(/\sstyle\s*=/i);
    expect(src).not.toMatch(/\son[a-z]+\s*=\s*"/i);
    expect(src).not.toMatch(/#[0-9a-fA-F]{6}\b/);
    for (const m of src.matchAll(/t\('([a-z0-9_]+)'\)/g)) {
      expect(bn[m[1]]).toBeTruthy();
      expect(en[m[1]]).toBeTruthy();
    }
  });
});

describe('বোতাম', () => {
  test.each(['primary', 'secondary', 'ghost', 'danger'])('%s ভ্যারিয়েন্ট', async (v) => {
    const html = await render('button', { btnLabel: 'Save', btnVariant: v, btnIcon: 'fa-check' });
    expect(html).toContain('class="ui-btn ui-btn--' + v + '"');
    expect(html).toContain('<span>Save</span>');
    expect(html).toContain('type="button"');
    assertClean(html);
  });
  test('href দিলে লিংক; শুধু-আইকনে aria-label', async () => {
    const html = await render('button', { btnHref: '/admin/x', btnIcon: 'fa-trash', btnAria: 'Delete', btnVariant: 'ghost' });
    expect(html).toMatch(/^<a href="\/admin\/x" class="ui-btn ui-btn--ghost ui-btn--icon" aria-label="Delete">/);
  });
  test('অ্যাট্রিবিউট escape হয়, on*/style বাদ পড়ে', async () => {
    const html = await render('button', { btnLabel: 'x', btnAttrs: { 'data-id': '"><script>', onclick: 'evil()', style: 'color:red' } });
    expect(html).toContain('data-id="&quot;&gt;&lt;script&gt;"');
    expect(html).not.toContain('onclick');
    expect(html).not.toContain('style=');
  });
});

describe('স্ট্যাটাস ব্যাজ', () => {
  test('বিন্দু + অনুবাদিত লেখা; টোন স্ট্যাটাস থেকে', async () => {
    const html = await render('badge', { badgeStatus: 'pending' });
    expect(html).toContain('ui-badge--warning');
    expect(html).toContain('ui-badge__dot');
    expect(html).toContain(bn.aui_status_pending);
    const htmlEn = await render('badge', { badgeStatus: 'approved' }, 'en');
    expect(htmlEn).toContain('ui-badge--success');
    expect(htmlEn).toContain('>Approved<');
    const rej = await render('badge', { badgeStatus: 'rejected' });
    expect(rej).toContain('ui-badge--danger');
  });
  test('অজানা স্ট্যাটাস neutral, লেখা escape', async () => {
    const html = await render('badge', { badgeStatus: '<img src=x>' });
    expect(html).toContain('ui-badge--neutral');
    expect(html).toContain('&lt;img src=x&gt;');
  });
});

describe('টাকা', () => {
  test('জমা সবুজ +, খরচ লাল −', async () => {
    const inn = await render('money', { moneyAmount: 1500, moneyDir: 'in' });
    expect(inn).toContain('ui-money--in');
    expect(inn).toContain('+৳1,500');
    const out = await render('money', { moneyAmount: 250.5, moneyDir: 'out' });
    expect(out).toContain('ui-money--out');
    expect(out).toContain('−৳250.50');
  });
  test('auto — অঙ্কের চিহ্ন থেকে', () => {
    expect(adminUi.moneyHtml(-20, 'auto')).toContain('ui-money--out');
    expect(adminUi.moneyHtml(20, 'auto')).toContain('+৳20');
    expect(adminUi.formatMoney(0, 'auto')).toBe('৳0');
  });
  test('ধরন থেকে দিক', () => {
    expect(adminUi.directionFor('deposit')).toBe('in');
    expect(adminUi.directionFor('withdraw')).toBe('out');
    expect(adminUi.directionFor('bet')).toBe('out');
    expect(adminUi.directionFor('win')).toBe('in');
  });
});

describe('KPI কার্ড', () => {
  test('লেবেল, বড় অঙ্ক (count-up), ↑ %, sparkline', async () => {
    const html = await render('kpi-card', {
      kpiLabel: 'আজকের ডিপোজিট', kpiValue: 125000, kpiFormat: 'money', kpiDelta: 12.34,
      kpiSpark: [1, 3, 2, 5, 4, 6, 8], kpiIcon: 'fa-arrow-down'
    });
    expect(html).toContain('data-countup="125000"');
    expect(html).toContain('data-countup-format="money"');
    expect(html).toContain('৳125,000');
    expect(html).toContain('ui-kpi__delta--up');
    expect(html).toContain('↑');
    expect(html).toContain('12.3%');
    expect(html).toContain(bn.aui_vs_yesterday);
    expect(html).toMatch(/<svg class="ui-spark"[^>]*role="img"/);
    expect(html).toMatch(/<path class="ui-spark__line" d="M0 /);
    assertClean(html);
  });
  test('কমা ↓ লাল; উল্টো KPI-তে (উত্তোলন) বাড়াটাই লাল', async () => {
    const down = await render('kpi-card', { kpiLabel: 'x', kpiValue: 1, kpiDelta: -5 });
    expect(down).toContain('ui-kpi__delta--down');
    expect(down).toContain('↓');
    const inv = await render('kpi-card', { kpiLabel: 'x', kpiValue: 1, kpiDelta: 5, kpiDeltaInvert: true });
    expect(inv).toContain('ui-kpi__delta--down');
    expect(inv).toContain('↑');
  });
  test('তুলনা না থাকলে delta দেখায় না; hero কার্ডে গ্রেডিয়েন্ট সীমানা', async () => {
    const html = await render('kpi-card', { kpiLabel: 'x', kpiValue: 1, kpiDelta: null, kpiHero: true });
    expect(html).not.toContain('ui-kpi__delta');
    expect(html).toContain('ui-card--hero');
  });
  test('pctDelta — আগের মান ০ হলে null', () => {
    expect(adminUi.pctDelta(110, 100)).toBeCloseTo(10);
    expect(adminUi.pctDelta(5, 0)).toBeNull();
  });
});

describe('ডেটা টেবিল', () => {
  const cols = [
    { key: 'username', label: 'User', primary: true, sortable: true },
    { key: 'amount', label: 'Amount', type: 'money', dir: 'in', align: 'right', sortable: true },
    { key: 'trx', label: 'TrxID', type: 'trx' },
    { key: 'status', label: 'Status', type: 'badge' },
    { key: 'created_at', label: 'Time', type: 'date', sortable: true },
    { key: 'id', label: 'Actions', actions: true, type: 'html', render: (r) => '<a class="ui-btn ui-btn--sm" href="/x/' + r.id + '">Go</a>' }
  ];
  const rows = [
    { id: 1, username: 'alice<b>', amount: 500, trx: 'ABC123', status: 'pending', created_at: new Date(Date.now() - 180000) },
    { id: 2, username: 'bob', amount: 1200, trx: null, status: 'approved', created_at: new Date() }
  ];

  test('স্টিকি হেডার, সর্ট, সার্চ, চিপ, মোবাইল কার্ড', async () => {
    const html = await render('data-table', {
      dtId: 'tbl1', dtColumns: cols, dtRows: rows, dtSearch: true, dtSticky: true,
      dtChips: [{ label: 'Pending', value: 'pending' }], dtChipKey: 'status',
      dtPager: { page: 2, total: 5, base: '/admin/x', query: { q: 'a' } }
    });
    expect(html).toContain('data-ui-table="tbl1"');
    expect(html).toContain('ui-table ui-table--cards');
    expect(html).toContain('ui-table-scroll--sticky');
    expect(html).toContain('data-ui-table-search');
    expect(html).toContain('data-ui-table-chip="pending"');
    expect(html).toContain('data-chip="pending"');
    expect(html).toContain('aria-sort="none"');
    expect((html.match(/data-ui-sort/g) || []).length).toBe(3);
    // মোবাইলে লেবেল
    expect(html).toContain('data-label="Amount"');
    expect(html).toContain('class="is-primary"');
    // escape
    expect(html).toContain('alice&lt;b&gt;');
    expect(html).not.toContain('alice<b>');
    // টাকা, TrxID, ব্যাজ, সময়
    expect(html).toContain('+৳500');
    expect(html).toContain('data-copy="ABC123"');
    expect(html).toContain('ui-badge--warning');
    expect(html).toMatch(/<time datetime="[^"]+" data-reltime>/);
    expect(html).toContain('data-sort-value="1200"');
    // পেজিনেশন — অন্য query রেখে
    expect(html).toContain('href="/admin/x?q=a&amp;page=3"');
    expect(html).toContain('aria-current="page"');
    // সারি থাকলে empty লুকানো
    expect(html).toMatch(/class="ui-table-empty" data-ui-table-empty/);
    assertClean(html);
  });

  test('সারি না থাকলে empty state দেখায়', async () => {
    const html = await render('data-table', { dtId: 't2', dtColumns: cols, dtRows: [], dtEmpty: { icon: 'fa-receipt', title: 'No tx' } });
    expect(html).toContain('ui-table-empty is-shown');
    expect(html).toContain('No tx');
    expect(html).toContain('fa-receipt');
  });
});

describe('ফর্ম', () => {
  test('উপরে লেবেল, ভুলে লাল লেখা নিচে, aria-invalid', async () => {
    const html = await render('form-field', { ffName: 'amount', ffLabel: 'Amount', ffType: 'number', ffError: 'Too big', ffRequired: true, ffHelp: 'max 50k' });
    expect(html).toMatch(/<label class="ui-label" for="ff-amount">Amount/);
    expect(html).toContain('ui-field is-invalid');
    expect(html).toContain('aria-invalid="true"');
    expect(html).toContain('aria-describedby="ff-amount-help ff-amount-err"');
    expect(html).toContain('class="ui-error-text"');
    expect(html).toMatch(/ required/);
    assertClean(html);
  });
  test('গোপন মান — চোখের বোতাম, password টাইপ, autocomplete বন্ধ', async () => {
    const html = await render('form-field', { ffName: 'api_key', ffLabel: 'Key', ffSecret: true, ffValue: adminUi.maskSecret('sk_live_123456789') });
    expect(html).toContain('type="password"');
    expect(html).toContain('data-secret-toggle="ff-api_key"');
    expect(html).toContain('value="••••6789"');
    expect(html).not.toContain('sk_live_123456789');
  });
  test('select', async () => {
    const html = await render('form-field', { ffName: 's', ffLabel: 'S', ffType: 'select', ffValue: 'b', ffOptions: [{ value: 'a', label: 'A' }, { value: 'b', label: 'B' }] });
    expect(html).toContain('<option value="b" selected>B</option>');
  });
  test('maskSecret — শুধু শেষ ৪ অক্ষর', () => {
    expect(adminUi.maskSecret('abcdefgh')).toBe('••••efgh');
    expect(adminUi.maskSecret('abc')).toBe('••••');
    expect(adminUi.maskSecret('')).toBe('');
  });
});

describe('অবস্থা: খালি / লোডিং / ত্রুটি', () => {
  test('empty-state', async () => {
    const html = await render('empty-state', { emptyTitle: 'All done', emptyTone: 'success', emptyIcon: 'fa-check' });
    expect(html).toContain('ui-empty ui-empty--success');
    expect(html).toContain('All done');
  });
  test('loading-skeleton — aria-busy ও স্ক্রিন-রিডার লেখা', async () => {
    const html = await render('loading-skeleton', { skelRows: 3 });
    expect(html).toContain('aria-busy="true"');
    expect((html.match(/class="ui-skel-row"/g) || []).length).toBe(3);
    expect(html).toContain(bn.aui_loading);
  });
  test('error-state — role=alert, আবার চেষ্টার বোতাম', async () => {
    const html = await render('error-state', { errRetry: true });
    expect(html).toContain('role="alert"');
    expect(html).toContain('data-ui-reload');
    expect(html).toContain(bn.aui_error_title);
  });
});

describe('পেজ কাঠামো: হেডার, ট্যাব, ফিল্টার, পেজিনেশন, মডাল', () => {
  test('page-header — শিরোনাম, বর্ণনা, ডানে বোতাম', async () => {
    const html = await render('page-header', { phTitle: 'Users', phSubtitle: 'All users', phActions: [{ btnLabel: 'Export', btnVariant: 'primary', btnHref: '/x.csv', btnIcon: 'fa-download' }] });
    expect(html).toContain('<h1 class="ui-page-head__title">Users</h1>');
    expect(html).toContain('ui-page-head__sub');
    expect(html).toContain('ui-btn ui-btn--primary');
  });
  test('tabs — প্রতিটা ট্যাবের নিজের URL, সক্রিয়টায় aria-current; এক ট্যাব হলে কিছুই না', async () => {
    const html = await render('tabs', { tabsList: [{ href: '/a', label: 'A', active: true }, { href: '/b', label: 'B' }] });
    expect(html).toContain('<a class="ui-tab is-active" href="/a" aria-current="page">');
    expect(html).toContain('href="/b"');
    const one = await render('tabs', { tabsList: [{ href: '/a', label: 'A', active: true }] });
    expect(one.trim()).toBe('');
  });
  test('filter-bar — সার্চ, তারিখ, চিপ (GET ফর্ম)', async () => {
    const html = await render('filter-bar', {
      fbSearch: { name: 'q', value: '"x"' }, fbDates: { fromValue: '2026-01-01', toValue: '' },
      fbChips: [{ label: 'Pending', href: '?s=p', active: true, count: 4 }], fbHidden: { tab: 'deposit' }
    });
    expect(html).toContain('method="GET"');
    expect(html).toContain('value="&#34;x&#34;"');
    expect(html).toContain('type="date"');
    expect(html).toContain('<input type="hidden" name="tab" value="deposit">');
    expect(html).toContain('ui-chip is-active');
    expect(html).toContain('ui-chip__count');
  });
  test('modal — role=dialog, বন্ধের বোতাম', async () => {
    const html = await render('modal', { modalId: 'm1', modalTitle: 'Edit', modalBody: '<p>x</p>' });
    expect(html).toContain('role="dialog"');
    expect(html).toContain('aria-labelledby="m1-title"');
    expect(html).toContain('data-ui-modal-close');
    expect(html).toContain(' hidden>');
  });
});

describe('সহায়ক ফাংশন', () => {
  test('relTime — অনুবাদিত', () => {
    const t = makeT(bn);
    expect(adminUi.relTime(new Date(Date.now() - 3 * 60000), t)).toBe(bn.aui_time_min_ago.replace('{n}', 3));
    expect(adminUi.relTime(new Date(), t)).toBe(bn.aui_time_just_now);
  });
  test('sparkPaths — ২টার কম বিন্দুতে null', () => {
    expect(adminUi.sparkPaths([1])).toBeNull();
    expect(adminUi.sparkPaths([1, 2]).trend).toBe('up');
  });
  test('initials — বাংলা নামেও কাজ করে', () => {
    expect(adminUi.initials('Hasan Ali')).toBe('HA');
    expect(adminUi.initials('')).toBe('?');
  });
});
