# অ্যাডমিন ডিজাইন সিস্টেম

অ্যাডমিন প্যানেলের রং, ফন্ট, ফাঁকা জায়গা আর কম্পোনেন্ট এক জায়গায়। নতুন পেজ বা
পুরোনো পেজ বদলানোর সময় এখান থেকেই নিতে হবে।

## ফাইল

| ফাইল | কী আছে |
|---|---|
| `public/css/admin-tokens.css` | সব ডিজাইন টোকেন (ডার্ক ডিফল্ট + `[data-theme="light"]`), `@font-face` |
| `public/css/admin-ui.css` | কম্পোনেন্টের স্টাইল (`ui-*`) আর ছোট ইউটিলিটি (`u-*`, রঙের `u-bg-*` / `u-border-*`-সহ) — শুধু `var(--…)` |
| `public/css/admin-layout.css` | শেল (সাইডবার, টপবার, নিচের বার, প্যালেট) আর লগইন/2FA-র খোলস (`adm-auth`) |
| `public/css/admin-pages.css` | পেজের নিজস্ব স্টাইল — প্রতিটা ব্লক `[data-page="…"]` দিয়ে নিজের পেজে সীমিত |
| `public/js/admin-ui.js` | `AdminUI.confirm/ask/toast`, টেবিলের সর্ট/সার্চ, count-up, কপি, থিম |
| `public/js/admin-theme-init.js` | `<head>`-এ থিম আগে বসায় (ঝলক এড়াতে) |
| `utils/adminUi.js` | সার্ভার-সাইড সহায়ক — `app.locals.adminUi` হিসেবে সব টেমপ্লেটে |
| `views/admin/partials/ui/*.ejs` | কম্পোনেন্ট |
| `views/admin/partials/admin-layout.ejs` | একটাই লেআউট (সাইডবার, টপবার, হেডার/ট্যাব, নিচের বার) |
| `views/admin/partials/auth-shell.ejs` | লগইন / 2FA / লগআউট-নিশ্চিতকরণের খোলস |
| `public/fonts/admin/`, `public/fonts/fontawesome/` | নিজেদের সার্ভারের ফন্ট ও আইকন (woff2, `font-display: swap`) |

## নিয়ম

- পেজে সরাসরি হেক্স কোড, `style="…"`, `<style>` ব্লক বা `on…=` লেখা যাবে না; পুরোনো
  Tailwind রঙের ক্লাসও (`bg-white`, `text-slate-500` …) না। রং লাগলে টোকেন; পেজের নিজস্ব
  স্টাইল `admin-pages.css`-এ `[data-page="<pageId>"]` দিয়ে (লেআউটকে `pageId` দিন)।
  `tests/render/adminDesignAcceptance.test.js` এগুলো পাহারা দেয়।
- পেজের শিরোনাম লেআউট দেয় — মেনুর নাম আর বর্ণনা (দুই ভাষায়), ট্যাবওয়ালা পেজে নিচে ট্যাব।
  পেজে আলাদা `<h1>` লিখবেন না; বোতাম লাগলে `pageHeader.phActions`।
- টেবিল `ui-table ui-table--cards` — মোবাইলে প্রতিটা সারি কার্ড; `data-label` না থাকলে
  `admin-ui.js` thead থেকে বসায় (স্ক্রিপ্টে পরে বসানো সারিতেও)।
- মডাল: `ui-modal-overlay` + `data-ui-modal hidden`, ভেতরে `ui-modal`; খোলা/বন্ধ
  `AdminUI.open(id)` / `AdminUI.close(id)` বা `data-modal-open` / `data-modal-close`।
  নিশ্চিতকরণ/কারণ — `AdminUI.confirm` / `AdminUI.ask` (নাম আর পরিমাণসহ); নেটিভ
  `alert/confirm/prompt` নয়।
- সবুজ/হলুদ/লাল শুধু অবস্থা বোঝাতে। ব্যাজে সবসময় লেখা থাকে।
- টাকা: জমা `+` সবুজ, খরচ `−` লাল — `adminUi.moneyHtml(amount, 'in'|'out'|'auto')`।
- `--text-3` পড়ার মতো লেখায় নয় (গাঢ় পেছনে 4.5:1 হয় না) — ছোট লেখায় `--text-2`।
- লেখায় অবস্থার রং দিতে `--danger-text` / `--info-text` ইত্যাদি। ব্রিফের `--danger`
  (#F43F5E) আর `--info` (#3B82F6) গাঢ় কার্ডে, বিশেষত ১৪% ব্যাজের পেছনে, 4.5:1 ছোঁয়
  না (মাপা 4.21 ও 4.02); তাই লেখায় একই রঙের উজ্জ্বল ধাপ, পেছন/বিন্দু/সীমানায় মূল টোকেন।
  Danger বোতামের পেছন `--danger-strong` (সাদা লেখায় 4.5:1)।
- গোপন মান HTML-এ কখনো পুরোটা নয়: `adminUi.maskSecret(value)` → `••••abcd`।
- সব লেখা `t('key')` দিয়ে, `locales/bn.json` আর `locales/en.json` দুটোতেই key।
  পেজের স্ক্রিপ্টের লেখা `ajs_*` কী — লেআউট `#admin-js-i18n`-এ দেয়, স্ক্রিপ্টে
  `AdminUI.t('ajs_x', { n: 3 })`। তারিখ/সংখ্যা ইউজারের ভাষায় (`en-GB` / `bn-BD`)।

## কম্পোনেন্ট

প্রতিটা partial-এর মাথায় locals-এর বর্ণনা আছে। নাম আলাদা রাখা হয়েছে (`btn*`, `kpi*`,
`dt*` …) কারণ EJS-এ include করা ফাইল মূল পেজের locals-ও পায় — সাধারণ নাম (`title`,
`label`) হলে ভুল করে পেজের মান ঢুকে যেত।

```ejs
<%- include('partials/ui/page-header', { phTitle: t('x_title'), phSubtitle: t('x_sub'),
      phActions: [{ btnLabel: t('x_export'), btnVariant: 'primary', btnIcon: 'fa-download', btnHref: '/admin/x.csv' }] }) %>

<%- include('partials/ui/kpi-card', { kpiLabel: t('x_today'), kpiValue: 1200, kpiFormat: 'money',
      kpiDelta: adminUi.pctDelta(1200, 1000), kpiSpark: [3,4,2,6,5,7,8] }) %>

<%- include('partials/ui/data-table', { dtId: 'users', dtRows: users, dtSearch: true, dtColumns: [
      { key: 'username', label: t('x_user'), primary: true, sortable: true },
      { key: 'balance', label: t('x_balance'), type: 'money', align: 'right', sortable: true },
      { key: 'status', label: t('x_status'), type: 'badge' } ],
      dtPager: { page, total: totalPages } }) %>
```

| partial | কাজ |
|---|---|
| `page-header` | শিরোনাম, এক লাইনের বর্ণনা, ডানে মূল কাজের বোতাম |
| `tabs` | পেজের ভেতরের ট্যাব — প্রতিটার নিজের URL |
| `kpi-card` | লেবেল, বড় অঙ্ক (count-up), ↑↓ % গতকালের তুলনায়, ৭ দিনের sparkline |
| `data-table` | স্টিকি হেডার, হোভার, সর্ট, সার্চ, চিপ, পেজিনেশন; মোবাইলে সারি → কার্ড |
| `filter-bar` | সার্চ, তারিখের সীমা, স্ট্যাটাস চিপ (GET ফর্ম) |
| `badge` | বিন্দু + লেখা; টোন `adminUi.STATUS_TONE` থেকে |
| `button` | Primary (গ্রেডিয়েন্ট) / Secondary / Ghost / Danger; 40px, মোবাইলে 44px |
| `form-field` | উপরে লেবেল, টিল ফোকাস রিং, নিচে লাল ভুল; গোপন মানের চোখ |
| `empty-state`, `loading-skeleton`, `error-state` | প্রতিটা তালিকার তিন অবস্থা |
| `modal` | সার্ভারে রেন্ডার করা মডাল (`data-ui-modal-open="id"`) |
| `money`, `trx`, `sparkline`, `status-dot`, `card`, `pagination` | ছোট অংশ |

নিশ্চিতকরণ: ব্রাউজারের `alert()`/`confirm()` নয়।

```js
const ok = await AdminUI.confirm({
  title: t.approve_title, danger: false, tone: 'success',
  details: [{ label: t.user, value: 'rahim' }, { label: t.amount, value: AdminUI.money(5000, 'in'), amount: true }]
});
const reason = await AdminUI.ask({ title: t.reject_title, tone: 'danger', input: { label: t.reason } }); // null = বাতিল
```

ফর্ম/বোতামে `data-confirm="…"` দিলেও একই মডাল আসে; সাথে `data-confirm-amount`,
`data-confirm-user` দিলে পরিমাণ আর ইউজারের নাম সারাংশে দেখায়।
