// middleware/adminNavLocals.js
// ---------------------------------------------------------------------------
// অ্যাডমিন শেলের (views/admin/partials/admin-layout.ejs) জন্য res.locals তৈরি করে:
//
//   adminNav          permission অনুযায়ী ফিল্টার করা মেনু (utils/adminNav.js)
//   adminCurrent      বর্তমান URL কোন গ্রুপ/আইটেম/ট্যাবের
//   adminTabs         পেজের ভেতরের ট্যাব (অনুমোদিতগুলো, সক্রিয়টা চিহ্নিত)
//   adminBreadcrumb   টপবারের ব্রেডক্রাম্ব — যেমন "পেমেন্ট / অনুমোদন বাকি"
//   adminPalette      কমান্ড প্যালেটের সূচি (বাংলা+ইংরেজি নাম) আর দ্রুত কাজ
//   adminIsSuperAdmin, adminCan(key)
//
// admin-layout শুধু /admin/* রুটেই নয় — /payment/admin/* আর /chat/admin-ও একই
// লেআউট রেন্ডার করে, তাই এটা একটা শেয়ার্ড মিডলওয়্যার।
//
// fail-safe: permission পড়তে ব্যর্থ হলে পূর্ণ মেনু দেখানো হয়। লিংক দেখানো নিজে
// কোনো অনুমতি দেয় না — প্রতিটা রুটের requirePermission()-ই আসল সিদ্ধান্ত নেয়।
// ---------------------------------------------------------------------------

const adminNav = require('../utils/adminNav');
const rbac = require('../services/rbac');
const bnDict = require('../locales/bn.json');
const enDict = require('../locales/en.json');

const tBn = (k) => bnDict[k] || k;
const tEn = (k) => enDict[k] || k;

// পেজের স্ক্রিপ্টের লেখা (টোস্ট, নিশ্চিতকরণ, লোডিং…) — `ajs_` কী-গুলো লেআউটের
// <script type="application/json" id="admin-js-i18n">-এ যায়, স্ক্রিপ্ট পড়ে AdminUI.t('ajs_…') দিয়ে।
const pickJs = (dict) => Object.keys(dict).reduce((acc, k) => { if (k.indexOf('ajs_') === 0) acc[k] = dict[k]; return acc; }, {});
const JS_LABELS = { bn: pickJs(bnDict), en: pickJs(enDict) };

function buildLocals(req, res, isSuperAdmin, permissions) {
  const t = typeof res.locals.t === 'function' ? res.locals.t : (k) => k;
  const nav = isSuperAdmin === null ? adminNav.NAV : adminNav.navFor(isSuperAdmin, permissions);
  const fullPath = ((req.baseUrl || '') + (req.path || '')).replace(/\/+$/, '') || '/';
  // active key রেন্ডারের সময় পেজ থেকে আসে; তাই resolve() আগে URL দিয়ে, পরে লেআউট
  // দরকার হলে active key দিয়ে আবার চেষ্টা করে (adminResolve)।
  const resolveFor = (activeKey) => adminNav.resolve(nav, fullPath, req.query || {}, activeKey);

  res.locals.adminJsLabels = JS_LABELS[res.locals.lang === 'en' ? 'en' : 'bn'];
  res.locals.adminNav = nav;
  res.locals.adminFullPath = fullPath;
  res.locals.adminIsSuperAdmin = !!isSuperAdmin;
  res.locals.adminCan = (key) => !!isSuperAdmin || !!(permissions && permissions[key] === true);
  res.locals.adminResolve = (activeKey) => {
    const cur = resolveFor(activeKey);
    const crumbs = [];
    if (cur) {
      crumbs.push({ label: t(cur.group.labelKey) });
      if (cur.group.items.length > 1 || cur.tab) crumbs.push({ label: t(cur.item.labelKey), href: cur.item.href || adminNav.hrefOf(cur.item) });
      if (cur.tab) crumbs.push({ label: t(cur.tab.labelKey) });
    }
    return {
      current: cur,
      tabs: adminNav.tabsFor(cur, t),
      breadcrumb: crumbs,
      title: cur ? t(cur.item.labelKey) : null,
      desc: cur && cur.item.descKey ? t(cur.item.descKey) : null
    };
  };
  res.locals.adminPalette = () => ({
    items: adminNav.paletteIndex(nav, tBn, tEn, t),
    actions: adminNav.quickActionsFor(isSuperAdmin === null ? true : isSuperAdmin, permissions).map((a) => ({
      id: a.id, type: a.type, href: a.href, icon: a.icon, danger: !!a.danger,
      label: t(a.labelKey),
      words: (tBn(a.labelKey) + ' ' + tEn(a.labelKey)).toLowerCase(),
      confirm: a.confirmKey ? t(a.confirmKey) : null
    })),
    canSearchUsers: isSuperAdmin === null || !!isSuperAdmin || !!(permissions && permissions.users_view),
    canSearchTx: isSuperAdmin === null || !!isSuperAdmin || !!(permissions && (permissions.payments_view || permissions.reports_view))
  });
}

async function adminNavLocals(req, res, next) {
  if (!req.session || !req.session.user) return next();
  try {
    const { isSuperAdmin, permissions } = await rbac.getUserPermissions(req.session.user.id);
    buildLocals(req, res, isSuperAdmin, permissions || {});
  } catch (e) {
    console.error('adminNav build error (showing full nav):', e.message);
    buildLocals(req, res, null, {});
    res.locals.adminIsSuperAdmin = false;
  }
  next();
}

module.exports = { adminNavLocals };
