// EJS পাতা বানানো, Express-এর res.render-এর মতো। ডাটাবেস, নেটওয়ার্ক বা ফাইল লেখার কোনো পথ এখানে নেই।
(function () {
  const parts = (p) => { const out = []; for (const s of p.split('/')) { if (s === '..') out.pop(); else if (s && s !== '.') out.push(s); } return out; };
  const path = {
    resolve: (...a) => { let p = ''; for (const s of a) p = s.startsWith('/') ? s : `${p}/${s}`; return `/${parts(p).join('/')}`; },
    dirname: (p) => p.slice(0, p.lastIndexOf('/')) || '/',
    extname: (p) => { const b = p.slice(p.lastIndexOf('/') + 1); const i = b.lastIndexOf('.'); return i > 0 ? b.slice(i) : ''; },
    basename: (p, ext) => { const b = p.slice(p.lastIndexOf('/') + 1); return ext && b.endsWith(ext) ? b.slice(0, -ext.length) : b; }
  };
  path.join = (...a) => path.resolve('/', ...a);
  const MODULES = { fs: { existsSync: __exists, readFileSync: __read }, path };
  function load(source, id) {
    const module = { exports: {} };
    new Function('module', 'exports', 'require', source)(module, module.exports, (name) => {
      if (!(name in MODULES)) throw new Error(`${id}: ${name} নেই`);
      return MODULES[name];
    });
    return module.exports;
  }
  MODULES['./utils.js'] = load(__EJS_UTILS, 'ejs-utils');
  const loaded = load(__EJS, 'ejs'); const ejs = loaded.default || loaded;
  const adminUi = load(__read(`${__ROOT}/views/_lib/adminUi.js`), 'adminUi');

  const flagsOf = load(__read(`${__ROOT}/views/_lib/featureRegistry.js`), 'featureRegistry'); const registry = flagsOf.FEATURES;
  // services/featureFlags.js getEnabledMap
  const features = (flags) => Object.fromEntries(registry.map((f) => [f.key, f.key in flags ? flags[f.key] : f.defaultEnabled !== false]));

  // services/featureFlags.js getManagementView
  function flagGroups(rows) {
    const flags = rows.map((row) => {
      const meta = flagsOf.get(row.key);
      return {
        ...row, icon: meta ? meta.icon : 'fa-flag', sortOrder: meta ? meta.order : 900, managed: !!meta, labelKey: meta ? meta.labelKey : null, descriptionKey: meta ? meta.descriptionKey : null,
        categoryLabel: flagsOf.categoryLabel(row.category), categoryLabelKey: flagsOf.categoryLabelKey(row.category)
      };
    });
    flags.sort((a, b) => {
      const c = flagsOf.categoryOrder(a.category) - flagsOf.categoryOrder(b.category) || a.sortOrder - b.sortOrder;
      if (c === 0 && a !== b) throw new Error('একই জায়গার দুই ফ্ল্যাগ: নামের ভাষাভিত্তিক ক্রম Node ঠিক করে');
      return c;
    });
    const groups = [];
    for (const flag of flags) {
      let g = groups.find((x) => x.category === flag.category);
      if (!g) groups.push(g = { category: flag.category, label: flagsOf.categoryLabel(flag.category), labelKey: flagsOf.categoryLabelKey(flag.category), flags: [] });
      g.flags.push(flag);
    }
    return { flags, groups };
  }

  // app.js: নিজেদের JS ও CSS-এর ঠিকানায় ডিপ্লয়ের চিহ্ন
  const LOCAL_ASSET = /(<(?:script|link)\b[^>]*?\b(?:src|href)=")(\/(?:js|css)\/[^"?]+\.(?:js|css))(")/g;
  const { stripHtmlComments } = load(__read(`${__ROOT}/views/_lib/stripHtmlComments.js`), 'stripHtmlComments');

  // তারিখ {"$d": ms} হিসেবে আসে
  function revive(v) {
    if (v === null || typeof v !== 'object') return v;
    if (Array.isArray(v)) { for (let i = 0; i < v.length; i++) v[i] = revive(v[i]); return v; }
    if ('$d' in v) return new Date(v.$d);
    for (const k of Object.keys(v)) v[k] = revive(v[k]);
    return v;
  }
  // QuickJS-এ নেই; টেমপ্লেটে যতটুকু লাগে
  const formEncode = (v) => encodeURIComponent(String(v)).replace(/%20/g, '+').replace(/[!'()~]/g, (c) => `%${c.charCodeAt(0).toString(16).toUpperCase()}`);
  globalThis.URLSearchParams = class {
    constructor(init) {
      if (typeof init === 'string') throw new Error('URLSearchParams: লেখা থেকে বানানো এখানে নেই');
      this.list = Array.isArray(init) ? init.map(([k, v]) => [String(k), String(v)]) : Object.entries(init || {}).map(([k, v]) => [k, String(v)]);
    }
    append(k, v) { this.list.push([String(k), String(v)]); }
    set(k, v) { const i = this.list.findIndex((p) => p[0] === String(k)); if (i < 0) { this.append(k, v); return; } this.list[i][1] = String(v); this.list = this.list.filter((p, j) => j <= i || p[0] !== String(k)); }
    delete(k) { this.list = this.list.filter((p) => p[0] !== String(k)); }
    has(k) { return this.list.some((p) => p[0] === String(k)); }
    get(k) { const p = this.list.find((x) => x[0] === String(k)); return p ? p[1] : null; }
    forEach(f) { this.list.forEach(([k, v]) => f(v, k, this)); }
    toString() { return this.list.map(([k, v]) => `${formEncode(k)}=${formEncode(v)}`).join('&'); }
  };
  const languages = {};
  function language(lang, stamp) {
    const had = languages[lang];
    if (had && had.stamp === stamp) return had;
    const table = JSON.parse(__read(`${__ROOT}/locales/${lang}.json`));
    const rm = {}; for (const k of Object.keys(table)) if (k.startsWith('rm_')) rm[k] = table[k];
    const ajs = {}; for (const k of Object.keys(table)) if (k.startsWith('ajs_')) ajs[k] = table[k];
    return (languages[lang] = { stamp, rm, ajs, t: new Proxy((key) => table[key] || key, { get: (_, prop) => table[prop] || prop }) });
  }
  // app.js-এর res.locals.jsonScriptSafe ও escapeHtml
  const jsonScriptSafe = (value) => JSON.stringify(value === undefined ? null : value)
    .replace(/</g, '\\u003c').replace(/>/g, '\\u003e').replace(/&/g, '\\u0026').replace(/'/g, '\\u0027').replace(/\u2028/g, '\\u2028').replace(/\u2029/g, '\\u2029');
  const escapeHtml = (value) => String(value == null ? '' : value).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');

  // utils/numberRules.js
  const MONEY_MAX = 10000000;
  const SETTING_RULES = Object.freeze({
    min_bet: { min: 1, max: MONEY_MAX, decimals: 2 },
    max_bet: { min: 1, max: MONEY_MAX, decimals: 2 },
    max_win: { min: 1, max: 1000000000, decimals: 0 }, // এক বাজিতে সর্বোচ্চ ফেরত
    min_deposit: { min: 1, max: MONEY_MAX, decimals: 2 },
    max_deposit: { min: 100, max: MONEY_MAX, decimals: 0 },
    min_withdraw: { min: 1, max: MONEY_MAX, decimals: 2 },
    max_daily_bets: { min: 0, max: 100000, decimals: 0 },
    deposit_commission_percent: { min: 0, max: 100, decimals: 2 },
    withdraw_commission_percent: { min: 0, max: 100, decimals: 2 },
    max_login_attempts: { min: 1, max: 100, decimals: 0 }
  });
  const SETTING_DEFAULTS = Object.freeze({ min_bet: '10', max_bet: '50000', max_win: '1000000', min_deposit: '100', max_deposit: '500000', min_withdraw: '200' });
  const numberRules = {
    parseNumber: (raw, { min = 0, max, decimals = 0 }) => (typeof raw !== 'string' && typeof raw !== 'number' ? null : JSON.parse(__number(JSON.stringify({ raw: String(raw), min, max, decimals })))),
    SETTING_RULES, SETTING_DEFAULTS
  };

  const adminNav = load(__read(`${__ROOT}/views/_lib/adminNav.js`), 'adminNav');
  const { redactText, redactDetails } = load(__read(`${__ROOT}/views/_lib/redactSecrets.js`), 'redactSecrets');
  // middleware/adminNavLocals.js buildLocals
  function adminLocals({ boss, permissions, path, query }, lang, stamp) {
    const { t } = language(lang, stamp); const bn = language('bn', stamp).t; const en = language('en', stamp).t;
    const nav = adminNav.navFor(boss, permissions); const can = (key) => !!boss || permissions[key] === true;
    return {
      adminJsLabels: language(lang, stamp).ajs, adminNav: nav, adminFullPath: path.replace(/\/+$/, '') || '/', adminIsSuperAdmin: !!boss, adminCan: can,
      adminResolve: (active) => {
        const cur = adminNav.resolve(nav, path.replace(/\/+$/, '') || '/', query, active); const crumbs = [];
        if (cur) {
          crumbs.push({ label: t(cur.group.labelKey) });
          if (cur.group.items.length > 1 || cur.tab) crumbs.push({ label: t(cur.item.labelKey), href: cur.item.href || adminNav.hrefOf(cur.item) });
          if (cur.tab) crumbs.push({ label: t(cur.tab.labelKey) });
        }
        return { current: cur, tabs: adminNav.tabsFor(cur, t), breadcrumb: crumbs, title: cur ? t(cur.item.labelKey) : null, desc: cur && cur.item.descKey ? t(cur.item.descKey) : null };
      },
      adminPalette: () => ({
        items: adminNav.paletteIndex(nav, bn, en, t),
        actions: adminNav.quickActionsFor(boss, permissions).map((a) => ({ id: a.id, type: a.type, href: a.href, icon: a.icon, danger: !!a.danger, label: t(a.labelKey), words: (bn(a.labelKey) + ' ' + en(a.labelKey)).toLowerCase(), confirm: a.confirmKey ? t(a.confirmKey) : null })),
        canSearchUsers: can('users_view'), canSearchTx: !!boss || !!(permissions.payments_view || permissions.reports_view)
      })
    };
  }
  // routes/admin.js adminRunners ও services/marketLayout.js labelFor
  const RUNNERS = { over: 'Over', under: 'Under', odd: 'Odd', even: 'Even', yes: 'Yes', no: 'No', draw: 'Draw' };
  function runners(m, match) {
    if (typeof m.odds === 'number' || typeof m.odds === 'string') return [{ key: '', label: m.name, odd: m.odds }];
    const a = match.team_a || 'Team A'; const b = match.team_b || 'Team B'; const type = m.type;
    let keys = m.odds && typeof m.odds === 'object' && !Array.isArray(m.odds) ? Object.keys(m.odds) : []; if (!keys.length && type === 'bookmaker') keys = ['0', '1'];
    const label = (key) => {
      if ((type === 'bookmaker' || type === 'match_odds') && (key === '0' || key === '1')) return key === '0' ? a : b;
      if (type === 'double_chance') { const d = { '1x': `${a} or Draw`, 12: `${a} or ${b}`, x2: `Draw or ${b}` }[key]; if (d) return d; }
      if (type === 'player_h2h' && /^\d+$/.test(key)) return `Player ${Number(key) + 1}`;
      return RUNNERS[key] || key;
    };
    return keys.map((key) => ({ key, label: label(key), odd: (m.odds || {})[key] }));
  }

  globalThis.__page = function (view, json, lang, stamp, fresh) {
    if (fresh) ejs.clearCache();
    const { t, rm } = language(lang, stamp);
    const data = { adminUi, t, rmLabels: { ...rm }, jsonScriptSafe, escapeHtml, lang, ...revive(JSON.parse(json)) };
    if (data.$features) { data.features = features(data.$features); delete data.$features; }
    if (data.$admin) { Object.assign(data, adminLocals(data.$admin, lang, stamp)); delete data.$admin; }
    if (data.$flags) { Object.assign(data, flagGroups(data.$flags)); delete data.$flags; }
    if (data.$rules) { data.numberRules = numberRules; delete data.$rules; }
    if (data.$runners) { data.markets = data.markets.map((m) => ({ ...m, runners: runners(m, data.match) })); delete data.$runners; }
    // { তালিকা: ঘর }: গোপন মান ঢাকা
    if (data.$clean) { for (const [list, key] of Object.entries(data.$clean)) data[list] = data[list].map((r) => ({ ...r, [key]: typeof r[key] === 'string' ? redactText(r[key]) : redactDetails(r[key]) })); delete data.$clean; }
    let out; let failed;
    ejs.renderFile(`${__ROOT}/views/${view}.ejs`, data, { cache: true, views: [`${__ROOT}/views`] }, (err, html) => { failed = err; out = html; });
    if (failed) throw failed;
    out = out.replace(LOCAL_ASSET, `$1$2?v=${encodeURIComponent(data.assetVersion)}$3`);
    return __STRIP ? stripHtmlComments(out) : out;
  };
})();
