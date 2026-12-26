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
  const adminUi = load(__read(`${__ROOT}/utils/adminUi.js`), 'adminUi');

  const registry = load(__read(`${__ROOT}/services/featureRegistry.js`), 'featureRegistry').FEATURES;
  // services/featureFlags.js getEnabledMap
  const features = (flags) => Object.fromEntries(registry.map((f) => [f.key, f.key in flags ? flags[f.key] : f.defaultEnabled !== false]));

  // app.js: নিজেদের JS ও CSS-এর ঠিকানায় ডিপ্লয়ের চিহ্ন
  const LOCAL_ASSET = /(<(?:script|link)\b[^>]*?\b(?:src|href)=")(\/(?:js|css)\/[^"?]+\.(?:js|css))(")/g;
  const { stripHtmlComments } = load(__read(`${__ROOT}/utils/stripHtmlComments.js`), 'stripHtmlComments');

  // তারিখ {"$d": ms} হিসেবে আসে
  function revive(v) {
    if (v === null || typeof v !== 'object') return v;
    if (Array.isArray(v)) { for (let i = 0; i < v.length; i++) v[i] = revive(v[i]); return v; }
    if ('$d' in v) return new Date(v.$d);
    for (const k of Object.keys(v)) v[k] = revive(v[k]);
    return v;
  }
  const languages = {};
  function language(lang, stamp) {
    const had = languages[lang];
    if (had && had.stamp === stamp) return had;
    const table = JSON.parse(__read(`${__ROOT}/locales/${lang}.json`));
    const rm = {}; for (const k of Object.keys(table)) if (k.startsWith('rm_')) rm[k] = table[k];
    return (languages[lang] = { stamp, rm, t: new Proxy((key) => table[key] || key, { get: (_, prop) => table[prop] || prop }) });
  }
  // app.js-এর res.locals.jsonScriptSafe ও escapeHtml
  const jsonScriptSafe = (value) => JSON.stringify(value === undefined ? null : value)
    .replace(/</g, '\\u003c').replace(/>/g, '\\u003e').replace(/&/g, '\\u0026').replace(/'/g, '\\u0027').replace(/\u2028/g, '\\u2028').replace(/\u2029/g, '\\u2029');
  const escapeHtml = (value) => String(value == null ? '' : value).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;');

  globalThis.__page = function (view, json, lang, stamp, fresh) {
    if (fresh) ejs.clearCache();
    const { t, rm } = language(lang, stamp);
    const data = { adminUi, t, rmLabels: { ...rm }, jsonScriptSafe, escapeHtml, lang, ...revive(JSON.parse(json)), settings: { views: `${__ROOT}/views`, 'view cache': true } };
    if (data.$features) { data.features = features(data.$features); delete data.$features; }
    let out; let failed;
    ejs.renderFile(`${__ROOT}/views/${view}.ejs`, data, (err, html) => { failed = err; out = html; });
    if (failed) throw failed;
    out = out.replace(LOCAL_ASSET, `$1$2?v=${encodeURIComponent(data.assetVersion)}$3`);
    return __STRIP ? stripHtmlComments(out) : out;
  };
})();
