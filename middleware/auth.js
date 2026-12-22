const { pool } = require('../db');
const cache = require('../services/cache');
const cacheKeys = require('../services/cacheKeys');
const { tr } = require('../utils/i18n');

// isAuth আগে শুধু req.session.user-এর অস্তিত্ব দেখত — অর্থাৎ কাউকে ব্যান/ডিলিট করার পরও
// তার আগের সেশন দিয়ে (লগআউট না করা পর্যন্ত) পুরো সাইট ব্যবহার করা যেত। isAdmin-এ এই
// সমস্যা আগে থেকেই ঠিক করা ছিল (প্রতি রিকোয়েস্টে DB থেকে role যাচাই), কিন্তু isAuth-এ ছিল
// না — অথচ isAuth ৯০+ জায়গায় ব্যবহৃত হয়, তাই প্রতি রিকোয়েস্টে সরাসরি DB কল করা পারফরম্যান্সে
// আঘাত করত। তাই এখানে একটা সংক্ষিপ্ত-মেয়াদি (৩০ সেকেন্ড) cache-ব্যাকড active-check —
// Redis থাকলে দ্রুত, Redis না থাকলে/ডাউন থাকলে services/cache.js এমনিতেই DB fallback করে
// (getOrSet-এর ভেতরের fetchFn সবসময় নিরাপদ)। ব্যান/আনব্যান হওয়ার সাথে সাথেই effective
// হওয়া দরকার এমন জায়গায় (routes/admin.js ব্যান টগল) এই ক্যাশ invalidate করা হয়, তাই
// worst-case বিলম্ব ৩০ সেকেন্ডের বেশি না এমনকি cache invalidate মিস হলেও।
const ACTIVE_STATUS_TTL_SECONDS = 30;
// এজেন্ট-ইউজারের এজেন্ট ব্লক হলে ইউজারও ব্লক গণ্য (services/agents.js setBlocked ক্যাশ মোছে)
const ACTIVE_STATUS_SQL = `SELECT (COALESCE(u.is_banned, false) OR COALESCE(a.is_blocked, false)) AS is_banned,
                                  u.self_exclude_until, u.must_reset_password
                             FROM users u LEFT JOIN agents a ON a.id = u.agent_id
                            WHERE u.id = $1`;

function rowToStatus(row) {
  // তিনটা ফিল্ডই সবসময় স্পষ্ট boolean — undefined কখনো ফেরত যাবে না, কারণ
  // isAuth-এ `!status.exists` দিয়ে সেশন ধ্বংস হয়; ভাঙা/আংশিক অবজেক্ট এলে
  // নিরপরাধ ব্যবহারকারী লগআউট হয়ে যেত।
  if (!row) return { exists: false, banned: false, selfExcluded: false };
  const selfExcluded = !!(row.self_exclude_until && new Date(row.self_exclude_until) > new Date());
  return { exists: true, banned: !!row.is_banned, selfExcluded: !!selfExcluded, mustResetPassword: !!row.must_reset_password };
}

// ক্যাশ থেকে আসা অবজেক্ট আসলেই একটা সম্পূর্ণ স্ট্যাটাস কিনা। serialization ভাঙা,
// খালি অবজেক্ট, বা অন্য কী-এর সাথে সংঘর্ষ হলে এটা false — তখন "ইউজার নেই" ধরে
// নেওয়া যাবে না।
function isDefinitiveStatus(status) {
  return !!status
    && typeof status.exists === 'boolean'
    && typeof status.banned === 'boolean'
    && typeof status.selfExcluded === 'boolean'
    && !status.checkFailed;
}

async function isUserActive(userId) {
  const key = cacheKeys.userActiveStatus(userId);
  try {
    const cached = await cache.getOrSet(key, ACTIVE_STATUS_TTL_SECONDS, async () => {
      const result = await pool.query(ACTIVE_STATUS_SQL, [userId]);
      return rowToStatus(result.rows[0]);
    });
    if (!isDefinitiveStatus(cached)) {
      // ক্যাশ লেয়ার ব্যর্থ, অথবা ক্যাশ থেকে অসম্পূর্ণ/ভাঙা অবজেক্ট এসেছে —
      // fail-open না করে বিষাক্ত এন্ট্রি মুছে সরাসরি একবার DB চেষ্টা করা হয়,
      // যাতে ব্যানড ইউজার ভুলবশত ঢুকতে না পারে এবং সুস্থ ইউজার ভুলবশত
      // "অস্তিত্বহীন" গণ্য হয়ে লগআউট না হয়।
      if (cached) await cache.del(key).catch(() => {});
      const result = await pool.query(ACTIVE_STATUS_SQL, [userId]);
      return rowToStatus(result.rows[0]);
    }
    return cached;
  } catch (err) {
    console.error('isUserActive check error:', err.message);
    // DB ব্যর্থ হলে আগে fail-open করা হতো — `{ exists: true, banned: false }`
    // ফেরত দিয়ে রিকোয়েস্ট চালিয়ে যাওয়া হতো, যুক্তি ছিল DB hiccup-এ সবাইকে
    // লগ-আউট করা বেশি ক্ষতিকর।
    //
    // কিন্তু এটা টাকার প্ল্যাটফর্ম। fail-open মানে DB অস্থির থাকা অবস্থায়
    // ব্যানড ইউজার, self-excluded ইউজার (দায়িত্বশীল জুয়া), আর ডিলিট করা
    // অ্যাকাউন্ট — সবাই ডিপোজিট, বাজি ও উইথড্র করতে পারত। যাচাই করা যাচ্ছে
    // না মানে যাচাই পাস করেছে নয়।
    //
    // এখন fail-closed: স্ট্যাটাস অজানা থাকলে অ্যাক্সেস দেওয়া হয় না। সেশন
    // ধ্বংস করা হয় না — DB ফিরলে ইউজার রিফ্রেশ করলেই আবার ঢুকতে পারবে।
    return { exists: false, banned: false, selfExcluded: false, checkFailed: true };
  }
}

// must_reset_password থাকা ইউজারের জন্য অনুমোদিত পথ (query string বাদ দিয়ে মেলানো হয়)।
const PASSWORD_RESET_PATH = '/profile/security/login-password';
const PASSWORD_RESET_ALLOWED_PATHS = [PASSWORD_RESET_PATH, '/profile/change-password', '/logout'];
function isPasswordResetAllowedPath(url) {
  const path = String(url || '').split('?')[0].replace(/\/+$/, '') || '/';
  return PASSWORD_RESET_ALLOWED_PATHS.includes(path);
}

const isAuth = async (req, res, next) => {
  if (!(req.session && req.session.user)) return res.redirect('/login');

  const status = await isUserActive(req.session.user.id);
  // self-exclude আগে শুধু লগইন করার সময় (routes/auth.js) চেক হতো — অর্থাৎ এক্সক্লুশন সেট করার
  // মুহূর্তে যেসব সেশন ইতিমধ্যে লগইন করা ছিল (অন্য ডিভাইস/ব্রাউজার) সেগুলো দিয়ে পুরো
  // এক্সক্লুশন পিরিয়ড জুড়ে ডিপোজিট/উইথড্র/বেট করা যেত। এখন প্রতিটা isAuth-সুরক্ষিত রিকোয়েস্টেই
  // যাচাই হয়, যেমন is_banned হয়।
  // স্ট্যাটাস যাচাই করা যায়নি (DB/ক্যাশ ব্যর্থ) — সেশন ধ্বংস না করে 503।
  // ইউজারের দোষ নয়, তাই লগ-আউট করানো হয় না; কিন্তু যাচাই ছাড়া ভেতরেও ঢুকতে
  // দেওয়া হয় না।
  if (status.checkFailed) {
    if (req.path.includes('/api/')) {
      return res.status(503).json({ success: false, error: tr(req, 'auth_status_unavailable') });
    }
    return res.status(503).render('error', {
      user: req.session.user || null,
      message: tr(req, 'auth_status_unavailable')
    });
  }

  // exists === false তখনই বিশ্বাস করা হয় যখন সেটা নিশ্চিতভাবে DB/সঠিক ক্যাশ থেকে
  // এসেছে। অস্পষ্ট অবস্থায় সেশন ধ্বংস করা মানে নিরপরাধ ব্যবহারকারীকে লগআউট করা।
  const definitive = isDefinitiveStatus(status);
  if (!definitive) {
    await cache.del(cacheKeys.userActiveStatus(req.session.user.id)).catch(() => {});
    if (req.path.includes('/api/')) {
      return res.status(503).json({ success: false, error: tr(req, 'auth_status_unavailable') });
    }
    return res.status(503).render('error', {
      user: req.session.user || null,
      message: tr(req, 'auth_status_unavailable')
    });
  }

  if (!status.exists || status.banned || status.selfExcluded) {
    console.warn('[session-destroy]', {
      where: 'isAuth',
      userId: req.session?.user?.id,
      path: require('../utils/redactUrl').redactUrl(req.originalUrl),
      reason: { exists: status.exists, banned: status.banned, selfExcluded: status.selfExcluded }
    });
    req.session.destroy(() => {});
    if (req.path.includes('/api/')) {
      return res.status(401).json({ success: false, error: tr(req, 'auth_session_invalid') });
    }
    return res.redirect('/login');
  }

  // বাধ্যতামূলক পাসওয়ার্ড রিসেট: ফ্ল্যাগ থাকলে শুধু পাসওয়ার্ড বদল ও লগআউট ছাড়া কিছুই চলবে না।
  // (পুরনো সেশন বাতিলের পরেও কোনো সেশন টিকে গেলে এই গার্ড তাকে আটকায়।)
  if (status.mustResetPassword && !isPasswordResetAllowedPath(req.originalUrl || req.url)) {
    if (req.path.includes('/api/') || (req.originalUrl || '').includes('/api/')) {
      return res.status(403).json({ success: false, code: 'MUST_RESET_PASSWORD', error: tr(req, 'auth_password_reset_required'), redirect: PASSWORD_RESET_PATH });
    }
    if (req.flash) req.flash('error', tr(req, 'auth_password_reset_required'));
    return res.redirect(PASSWORD_RESET_PATH);
  }

  return next();
};

// অ্যাডমিন রুটে ঢোকার প্রতিটা রিকোয়েস্টে সেশনের পুরনো role না মেনে,
// সরাসরি ডাটাবেজ থেকে বর্তমান role যাচাই করা হয় — কাউকে ডিমোট করলে
// তার আগের সেশন দিয়ে আর অ্যাক্সেস করা যাবে না (লগআউট করা লাগবে না, সাথে সাথেই কার্যকর হবে)
// isAdmin-এর *একমাত্র* পার্থক্য কিছু route-এ হলো deny হলে কী ফেরত যাবে।
// যাচাইয়ের যুক্তিটা (session → DB role → ban/deleted) কখনোই ডুপ্লিকেট করা
// যাবে না, নইলে একটা কপি আপডেট হয়ে অন্যটা পিছিয়ে থাকবে। তাই factory:
// যুক্তি এক জায়গায়, শুধু denyResponse ইনজেক্ট করা হয়।
const makeIsAdmin = (denyResponseFor) => async (req, res, next) => {
  const denyResponse = () => denyResponseFor(req, res);

  if (!req.session || !req.session.user) return denyResponse();

  try {
    const result = await pool.query('SELECT role, is_banned, deleted_at FROM users WHERE id = $1', [req.session.user.id]);
    const row = result.rows[0];
    const currentRole = row && row.role;

    // HIGH-1: role ছাড়াও ban/deleted state প্রতিটি privileged request-এ যাচাই করতে হবে,
    // নাহলে ban করা admin-এর existing session দিয়ে /admin/* ব্যবহার করা যায়।
    if (row && (row.is_banned || row.deleted_at)) {
      console.warn('[session-destroy]', {
        where: 'isAdmin',
        userId: req.session?.user?.id,
        path: require('../utils/redactUrl').redactUrl(req.originalUrl),
        reason: { is_banned: row.is_banned, deleted_at: row.deleted_at, role: row.role }
      });
      req.session.destroy(() => {});
      return denyResponse();
    }

    if (currentRole !== 'admin') {
      console.warn('[session-destroy]', {
        where: 'isAdmin',
        userId: req.session?.user?.id,
        path: require('../utils/redactUrl').redactUrl(req.originalUrl),
        reason: { is_banned: row && row.is_banned, deleted_at: row && row.deleted_at, role: currentRole }
      });
      req.session.destroy(() => {});
      return denyResponse();
    }

    // সেশনে role স্টেল হয়ে থাকলে সিঙ্ক করে রাখা (অন্য জায়গায় ইউজ হলে যেন সঠিক থাকে)
    req.session.user.role = currentRole;
    return next();
  } catch (err) {
    // DB সাময়িক অস্থির হওয়া = অজানা অবস্থা, ডিমোশন নয়। এখানে সেশন ধ্বংস করলে
    // প্রতিটা DB hiccup-এ অ্যাডমিন লগআউট হয়ে যেত। fail-closed থাকা হয় (ভেতরে
    // ঢুকতে দেওয়া হয় না), কিন্তু সেশন অক্ষত — DB ফিরলে রিফ্রেশেই কাজ চলবে।
    console.error('isAdmin role check error:', err.message);
    if (req.path.includes('/api/')) {
      return res.status(503).json({ success: false, error: tr(req, 'auth_status_unavailable') });
    }
    return res.status(503).render('error', {
      user: (req.session && req.session.user) || null,
      message: tr(req, 'auth_status_unavailable')
    });
  }
};

const isAdmin = makeIsAdmin((req, res) => {
  if (req.path.includes('/api/')) {
    return res.status(403).json({ success: false, error: tr(req, 'auth_admin_required') });
  }
  return res.redirect('/admin/login');
});

// /api/docs-এর জন্য: deny হলে 403/302 নয়, 404। 403 বলে দেয় "জিনিসটা আছে,
// তুমি পারো না" — reconnaissance-এ ওটাই যথেষ্ট সংকেত। 404-এ endpoint-এর
// অস্তিত্বই প্রকাশ পায় না। যাচাইয়ের কড়াকড়ি isAdmin-এর সমান।
const isAdminOrNotFound = makeIsAdmin((req, res) =>
  res.status(404).json({ success: false, error: 'Not found' })
);

// Payment admin routes: deny is always 403 (JSON), never a redirect, so a
// demoted/banned/non-admin session cannot be mistaken for a login bounce.
const isAdminForbidden = makeIsAdmin((req, res) =>
  res.status(403).json({ success: false, error: tr(req, 'auth_admin_required') })
);

const requireAuth = isAuth;
const requireAdmin = isAdmin;

// সংবেদনশীল ফিচার (যেমন withdraw) ব্যবহারের আগে ইমেইল ভেরিফাইড কিনা DB থেকে যাচাই করে —
// সেশনে ক্যাশ করা মান নয়, কারণ ভেরিফাই/রিসেন্ড অন্য ট্যাবে হলে সেশন স্টেল থাকতে পারে
const requireVerifiedEmail = async (req, res, next) => {
  if (!req.session || !req.session.user) return res.redirect('/login');

  try {
    const result = await pool.query('SELECT email, email_verified FROM users WHERE id = $1', [req.session.user.id]);
    const row = result.rows[0];

    // ইমেইলই নেই এমন অ্যাকাউন্টের জন্য এই গেট প্রযোজ্য না (ফোন দিয়ে রেজিস্টার করা ইউজার)
    if (!row || !row.email || row.email_verified) {
      if (row) req.session.user.email_verified = row.email_verified;
      return next();
    }

    if (req.path.includes('/api/')) {
      return res.status(403).json({ success: false, error: tr(req, 'auth_email_verify_required') });
    }
    req.flash && req.flash('error', tr(req, 'auth_email_verify_required_detail'));
    return res.redirect('/profile');
  } catch (err) {
    console.error('requireVerifiedEmail error:', err.message);
    return res.redirect('/profile');
  }
};

// ==================== KYC গেট ====================
// উইথড্র পাথে আগে কোনো KYC যাচাই ছিলই না — ইমেইল ভেরিফাই আর PIN-ই ছিল
// একমাত্র পরিচয় গেট, অর্থাৎ কে টাকা তুলছে তা কখনো যাচাই হতো না।
// requireVerifiedEmail-এর মতোই fail-closed: যাচাই করা না গেলে পাস দেওয়া হয় না।
const requireApprovedKyc = async (req, res, next) => {
  if (!(req.session && req.session.user)) return res.redirect('/login');

  try {
    const r = await pool.query(
      `SELECT status FROM kyc_requests WHERE user_id = $1 ORDER BY created_at DESC LIMIT 1`,
      [req.session.user.id]
    );
    const status = r.rows[0] && r.rows[0].status;

    if (status === 'approved') return next();
    if (!(await require('../services/withdrawPolicy').isKycRequired())) return next();

    const key = status === 'pending' ? 'auth_kyc_pending' : 'auth_kyc_required';
    if (req.path.includes('/api/')) {
      return res.status(403).json({ success: false, error: tr(req, key) });
    }
    req.flash && req.flash('error', tr(req, key));
    return res.redirect('/extra/kyc');
  } catch (err) {
    console.error('requireApprovedKyc error:', err.message);
    if (req.path.includes('/api/')) {
      return res.status(503).json({ success: false, error: tr(req, 'auth_status_unavailable') });
    }
    req.flash && req.flash('error', tr(req, 'auth_status_unavailable'));
    return res.redirect('/profile');
  }
};

module.exports = { isAuth, isAdmin, isAdminForbidden, isAdminOrNotFound, requireAuth, requireAdmin, requireVerifiedEmail, requireApprovedKyc };
