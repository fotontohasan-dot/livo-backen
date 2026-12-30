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
  // adminUi: সব হিসাব Rust-এ (admin_ui.rs), এখানে শুধু ডাক
  const uiCall = (op, ...args) => JSON.parse(__adminUi(JSON.stringify({ op, args })));
  const adminUi = {
    toneFor: (s) => uiCall('toneFor', s), badgeClass: (s) => uiCall('badgeClass', s),
    escapeHtml: (s) => uiCall('escapeHtml', s == null ? null : String(s)),
    statusLabel: (status, t) => { const k = uiCall('statusLabelKey', status); if (k && typeof t === 'function') { const v = t(k); if (v && v !== k) return v; } return status == null || status === '' ? 'unknown' : String(status); },
    statusBadge: (s, l) => uiCall('statusBadge', s, l === undefined ? null : l),
    emptyState: (m, i, t) => uiCall('emptyState', m, i || null, t || null),
    formatNumber: (n, d) => uiCall('formatNumber', n, d === undefined ? null : d),
    formatMoney: (a, d) => uiCall('formatMoney', a, d || null),
    moneyHtml: (a, d, c) => uiCall('moneyHtml', a, d || null, c || null),
    directionFor: (t) => uiCall('directionFor', t), pctDelta: (c, p) => uiCall('pctDelta', c, p),
    sparkPaths: (p, w, h) => uiCall('sparkPaths', p, w || null, h || null),
    relTime: (date, t) => { const ms = (date instanceof Date ? date : new Date(date)).getTime(); const r = uiCall('relTime', isNaN(ms) ? null : ms, Date.now());
      if (!r || typeof r === 'string') return r || '';
      const tr = (k, fb) => (typeof t === 'function' ? (t(k) !== k ? t(k) : fb) : fb);
      if (r.kind === 'just_now') return tr('aui_time_just_now', 'just now');
      if (r.kind === 'date') return new Date(r.ms).toISOString().slice(0, 10);
      const fb = { min: '{n} min ago', hr: '{n} h ago', day: '{n} d ago' }[r.kind];
      return tr('aui_time_' + r.kind + '_ago', fb).replace('{n}', r.n); },
    isoDay: (v) => (v instanceof Date && !isNaN(v.getTime()))
      ? v.getFullYear() + '-' + String(v.getMonth() + 1).padStart(2, '0') + '-' + String(v.getDate()).padStart(2, '0')
      : uiCall('isoDay', v == null ? null : String(v)),
    isoTime: (date) => { const d = date instanceof Date ? date : new Date(date); return isNaN(d.getTime()) ? '' : d.toISOString(); },
    initials: (n) => uiCall('initials', n), maskSecret: (v) => uiCall('maskSecret', v == null ? null : String(v)),
    attrs: (o) => uiCall('attrs', o || null)
  };

  // feature registry Rust-এ (features.rs)
  // app.js: নিজেদের JS ও CSS-এর ঠিকানায় ডিপ্লয়ের চিহ্ন
  const LOCAL_ASSET = /(<(?:script|link)\b[^>]*?\b(?:src|href)=")(\/(?:js|css)\/[^"?]+\.(?:js|css))(")/g;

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
  // escapeHtml/jsonScriptSafe Rust-এ (admin_ui.rs)
  const jsonScriptSafe = (value) => uiCall('jsonScriptSafe', value === undefined ? null : value);
  const escapeHtml = (value) => uiCall('escapeHtml', value == null ? null : String(value));
  const parseNumber = (raw, { min = 0, max, decimals = 0 }) => (typeof raw !== 'string' && typeof raw !== 'number' ? null : JSON.parse(__number(JSON.stringify({ raw: String(raw), min, max, decimals }))));

  // adminNav: কাঠামো ও হিসাব Rust-এ (admin_nav.rs), অনুবাদ এখানে t দিয়ে
  const navCall = (op, ...args) => JSON.parse(__adminNav(JSON.stringify({ op, args })));
  const adminNav = {
    navFor: (boss, perms) => navCall('navFor', !!boss, perms || {}),
    hrefOf: (item) => navCall('hrefOf', item),
    resolve: (nav, path, query, active) => navCall('resolve', nav, path, query || {}, active || null),
    tabsFor: (resolved, t) => navCall('tabsFor', resolved).map((tb) => ({ href: tb.href, label: tb.labelKey ? t(tb.labelKey) : tb.label, icon: tb.icon, active: tb.active, badge: tb.badge })),
    quickActionsFor: (boss, perms) => navCall('quickActionsFor', !!boss, perms || {}),
    paletteIndex: (nav, bn, en, t) => navCall('paletteIndex', nav).map((e) => ({
      kind: e.kind, href: e.href, label: e.labelKey ? t(e.labelKey) : e.label,
      group: e.groupKey ? t(e.groupKey) : e.group, icon: e.icon,
      words: e.wordKeys.flatMap((k) => [bn(k), en(k)]).join(' ').toLowerCase()
    }))
  };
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
  globalThis.__page = function (view, json, lang, stamp, fresh) {
    globalThis.__STAMP = stamp;
    if (fresh) ejs.clearCache();
    const { t, rm } = language(lang, stamp);
    const data = { adminUi, t, rmLabels: { ...rm }, jsonScriptSafe, escapeHtml, lang, ...revive(JSON.parse(json)) };
    if (data.$admin) { Object.assign(data, adminLocals(data.$admin, lang, stamp)); delete data.$admin; }
    if (data.numberRules) data.numberRules.parseNumber = parseNumber;
    // $clean Rust-এই সারা (render.rs)
    let out; let failed;
    ejs.renderFile(`${__ROOT}/views/${view}.ejs`, data, { cache: true, views: [`${__ROOT}/views`] }, (err, html) => { failed = err; out = html; });
    if (failed) throw failed;
    out = out.replace(LOCAL_ASSET, `$1$2?v=${encodeURIComponent(data.assetVersion)}$3`);
    return out;
  };
})();
