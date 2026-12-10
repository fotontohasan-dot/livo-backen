// utils/adminUi.js
// ---------------------------------------------------------------------------
// অ্যাডমিন ডিজাইন সিস্টেমের সার্ভার-সাইড সহায়ক।
//
// views/admin/partials/ui/*.ejs কম্পোনেন্ট আর পুরোনো টেমপ্লেট-স্ট্রিং পেজ
// (যারা `${...}` দিয়ে HTML বানায়) — দুই জায়গা থেকেই এগুলো ব্যবহার হয়।
// app.locals.adminUi হিসেবে সব টেমপ্লেটে পাওয়া যায়।
//
// নিয়ম (ব্রিফ — ডিজাইন সিস্টেম):
//   • সবুজ/হলুদ/লাল শুধু অবস্থা বোঝাতে। স্ট্যাটাস → টোন ম্যাপ এখানে একবার।
//   • ব্যাজে সবসময় লেখা থাকে, শুধু রং নয়।
//   • টাকা: জমা সবুজ, খরচ লাল, সাথে সবসময় + বা − চিহ্ন।
//   • গোপন মান HTML-এ কখনো পুরোটা নয় — শুধু শেষ ৪ অক্ষর।
// ---------------------------------------------------------------------------

// টোন → ব্যাজ ক্লাস (public/css/admin-ui.css)
const TONES = {
  success: 'ui-badge ui-badge--success',
  danger:  'ui-badge ui-badge--danger',
  warning: 'ui-badge ui-badge--warning',
  info:    'ui-badge ui-badge--info',
  neutral: 'ui-badge ui-badge--neutral'
};

// স্ট্যাটাস → সেমান্টিক টোন। কোডবেসে সত্যিই ব্যবহৃত স্ট্যাটাস স্ট্রিংগুলো
// (payment_requests, kyc_requests, matches, cron, backup, health) থেকে নেওয়া।
const STATUS_TONE = {
  // সফল / সক্রিয়
  approved: 'success', completed: 'success', active: 'success', success: 'success',
  healthy: 'success', settled: 'success', won: 'success', win: 'success', verified: 'success',
  enabled: 'success', running: 'success', connected: 'success', ok: 'success', resolved: 'success', paid: 'success',
  // ব্যর্থ / ঝুঁকি
  rejected: 'danger', failed: 'danger', failure: 'danger', error: 'danger',
  banned: 'danger', blocked: 'danger', critical: 'danger', lost: 'danger', lose: 'danger', loss: 'danger',
  cancelled: 'danger', canceled: 'danger', disabled: 'danger', stopped: 'danger', down: 'danger', high: 'danger', suspended: 'danger',
  // অপেক্ষমাণ / সতর্কতা
  pending: 'warning', processing: 'warning', warning: 'warning', review: 'warning', pending_review: 'warning',
  degraded: 'warning', medium: 'warning', setup_required: 'warning', waiting: 'warning',
  // তথ্য
  info: 'info', open: 'info', new: 'info', queued: 'info', in_progress: 'info', low: 'info',
  // নিরপেক্ষ
  dismissed: 'neutral', closed: 'neutral', unknown: 'neutral', inactive: 'neutral', void: 'neutral', refunded: 'neutral'
};

// স্ট্যাটাস → অনুবাদ key (aui_status_*)। অজানা স্ট্যাটাস হুবহু দেখানো হয়।
const STATUS_LABEL_KEY = {
  pending: 'aui_status_pending', approved: 'aui_status_approved', rejected: 'aui_status_rejected',
  completed: 'aui_status_completed', active: 'aui_status_active', inactive: 'aui_status_inactive',
  failed: 'aui_status_failed', processing: 'aui_status_processing', cancelled: 'aui_status_cancelled',
  won: 'aui_status_won', lost: 'aui_status_lost', open: 'aui_status_open', closed: 'aui_status_closed',
  resolved: 'aui_status_resolved', banned: 'aui_status_banned', verified: 'aui_status_verified',
  enabled: 'aui_status_enabled', disabled: 'aui_status_disabled', healthy: 'aui_status_healthy',
  error: 'aui_status_error', running: 'aui_status_running', settled: 'aui_status_settled'
};

function toneFor(status) {
  if (!status) return 'neutral';
  return STATUS_TONE[String(status).toLowerCase().trim()] || 'neutral';
}

/** স্ট্যাটাসের জন্য শুধু ক্লাস স্ট্রিং। */
function badgeClass(status) {
  return TONES[toneFor(status)];
}

function escapeHtml(str) {
  return String(str == null ? '' : str)
    .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
}

/** অনুবাদিত স্ট্যাটাস লেবেল; t না থাকলে বা key না থাকলে মূল স্ট্যাটাস। */
function statusLabel(status, t) {
  const key = STATUS_LABEL_KEY[String(status || '').toLowerCase().trim()];
  if (key && typeof t === 'function') {
    const v = t(key);
    if (v && v !== key) return v;
  }
  return status == null || status === '' ? 'unknown' : String(status);
}

/**
 * সম্পূর্ণ ব্যাজ HTML (বিন্দু + লেখা)। label না দিলে status-ই দেখানো হয়।
 * escape এখানেই হয় — status DB থেকে আসে।
 */
function statusBadge(status, label) {
  const text = label != null ? label : (status || 'unknown');
  return '<span class="' + badgeClass(status) + '"><span class="ui-badge__dot" aria-hidden="true"></span>' +
    '<span>' + escapeHtml(text) + '</span></span>';
}

/** খালি অবস্থার একটা সামঞ্জস্যপূর্ণ ব্লক। */
function emptyState(message, icon, title) {
  return '<div class="ui-empty">' +
    '<span class="ui-empty__icon" aria-hidden="true"><i class="fas ' + escapeHtml(icon || 'fa-inbox') + '"></i></span>' +
    (title ? '<p class="ui-empty__title">' + escapeHtml(title) + '</p>' : '') +
    '<p class="ui-empty__text">' + escapeHtml(message) + '</p></div>';
}

// ------------------------------- টাকা ও অঙ্ক -------------------------------
const MINUS = '−'; // আসল মাইনাস চিহ্ন (−), হাইফেন নয়

function formatNumber(n, digits) {
  const v = Number(n);
  if (!isFinite(v)) return '0';
  const d = digits == null ? (Math.round(v) === v ? 0 : 2) : digits;
  return v.toLocaleString('en-US', { minimumFractionDigits: d, maximumFractionDigits: d });
}

/**
 * ৳ পরিমাণ। direction: 'in' (জমা, +), 'out' (খরচ, −), 'auto' (চিহ্ন অঙ্ক থেকে),
 * বা না দিলে কোনো চিহ্ন নয় (নিরপেক্ষ মোট)।
 */
function formatMoney(amount, direction) {
  const v = Number(amount) || 0;
  const abs = formatNumber(Math.abs(v), Math.round(Math.abs(v)) === Math.abs(v) ? 0 : 2);
  let sign = '';
  if (direction === 'in') sign = '+';
  else if (direction === 'out') sign = MINUS;
  else if (direction === 'auto') sign = v > 0 ? '+' : (v < 0 ? MINUS : '');
  else if (v < 0) sign = MINUS;
  return sign + '৳' + abs;
}

/** টাকার HTML — রং + চিহ্ন দুটোই। */
function moneyHtml(amount, direction, extraClass) {
  const v = Number(amount) || 0;
  let dir = direction;
  if (dir === 'auto') dir = v > 0 ? 'in' : (v < 0 ? 'out' : null);
  const cls = 'ui-money' + (dir === 'in' ? ' ui-money--in' : dir === 'out' ? ' ui-money--out' : '') + (extraClass ? ' ' + extraClass : '');
  return '<span class="' + cls + '">' + escapeHtml(formatMoney(v, direction)) + '</span>';
}

/** লেনদেনের ধরন থেকে দিক: ডিপোজিট/জিত = জমা, উত্তোলন/বেট = খরচ। */
function directionFor(type) {
  const s = String(type || '').toLowerCase();
  if (/^(deposit|win|won|bonus|credit|refund|cashback|commission|referral)/.test(s)) return 'in';
  if (/^(withdraw|bet|debit|loss|lost|fee|charge)/.test(s)) return 'out';
  return null;
}

/** গতকালের তুলনায় শতাংশ পরিবর্তন। আগের মান ০ হলে null (তুলনা অর্থহীন)। */
function pctDelta(current, previous) {
  const c = Number(current) || 0;
  const p = Number(previous) || 0;
  if (!p) return null;
  return ((c - p) / Math.abs(p)) * 100;
}

// ------------------------------- sparkline -------------------------------
/**
 * ছোট sparkline-এর SVG পাথ (polyline + area)। সার্ভারেই আঁকা হয় — কোনো
 * চার্ট লাইব্রেরি লাগে না, আর ইনলাইন style ছাড়াই SVG অ্যাট্রিবিউটে বসে।
 */
function sparkPaths(points, width, height) {
  const w = width || 120;
  const h = height || 36;
  const vals = (Array.isArray(points) ? points : []).map(Number).filter(isFinite);
  if (vals.length < 2) return null;
  const min = Math.min.apply(null, vals);
  const max = Math.max.apply(null, vals);
  const span = max - min || 1;
  const pad = 2;
  const step = w / (vals.length - 1);
  const coords = vals.map((v, i) => {
    const x = +(i * step).toFixed(2);
    const y = +(pad + (h - pad * 2) * (1 - (v - min) / span)).toFixed(2);
    return [x, y];
  });
  const line = coords.map((c, i) => (i ? 'L' : 'M') + c[0] + ' ' + c[1]).join(' ');
  const area = line + ' L' + w + ' ' + h + ' L0 ' + h + ' Z';
  const trend = vals[vals.length - 1] >= vals[0] ? 'up' : 'down';
  return { line, area, width: w, height: h, trend };
}

// ------------------------------- সময় -------------------------------
/** "৩ মিনিট আগে" / "3 min ago" — t দিয়ে অনুবাদিত। */
function relTime(date, t) {
  const d = date instanceof Date ? date : new Date(date);
  if (isNaN(d.getTime())) return '';
  const tr = (k, fb) => (typeof t === 'function' ? (t(k) !== k ? t(k) : fb) : fb);
  const sec = Math.max(0, Math.round((Date.now() - d.getTime()) / 1000));
  if (sec < 45) return tr('aui_time_just_now', 'just now');
  const min = Math.round(sec / 60);
  if (min < 60) return tr('aui_time_min_ago', '{n} min ago').replace('{n}', min);
  const hr = Math.round(min / 60);
  if (hr < 24) return tr('aui_time_hr_ago', '{n} h ago').replace('{n}', hr);
  const day = Math.round(hr / 24);
  if (day < 30) return tr('aui_time_day_ago', '{n} d ago').replace('{n}', day);
  return d.toISOString().slice(0, 10);
}

/** Postgres `date` (JS Date, স্থানীয় মধ্যরাত) বা 'YYYY-MM-DD…' → 'YYYY-MM-DD'। */
function isoDay(v) {
  if (v instanceof Date && !isNaN(v.getTime())) {
    return v.getFullYear() + '-' + String(v.getMonth() + 1).padStart(2, '0') + '-' + String(v.getDate()).padStart(2, '0');
  }
  const m = /^(\d{4}-\d{2}-\d{2})/.exec(String(v || ''));
  return m ? m[1] : '';
}

function isoTime(date) {
  const d = date instanceof Date ? date : new Date(date);
  return isNaN(d.getTime()) ? '' : d.toISOString();
}

// ------------------------------- অন্যান্য -------------------------------
function initials(name) {
  const s = String(name || '').trim();
  if (!s) return '?';
  const parts = s.split(/\s+/).filter(Boolean);
  const first = Array.from(parts[0])[0] || '?';
  const second = parts.length > 1 ? (Array.from(parts[parts.length - 1])[0] || '') : '';
  return (first + second).toUpperCase();
}

/** গোপন মান — শুধু শেষ ৪ অক্ষর দেখানো হয়, বাকিটা • দিয়ে। */
function maskSecret(value) {
  const s = String(value == null ? '' : value);
  if (!s) return '';
  const tail = s.length > 4 ? s.slice(-4) : '';
  return '••••' + tail;
}

/** HTML অ্যাট্রিবিউট অবজেক্ট → স্ট্রিং (মান escape করা)। false/null বাদ। */
function attrs(obj) {
  if (!obj) return '';
  return Object.keys(obj).reduce((s, k) => {
    const v = obj[k];
    if (v === false || v == null) return s;
    if (!/^[a-zA-Z_:][-a-zA-Z0-9_:.]*$/.test(k)) return s; // অবৈধ নাম বাদ
    if (/^on/i.test(k) || k.toLowerCase() === 'style') return s; // CSP: ইনলাইন হ্যান্ডলার/স্টাইল নিষেধ
    return s + ' ' + k + (v === true ? '' : '="' + escapeHtml(v) + '"');
  }, '');
}

module.exports = {
  TONES, STATUS_TONE, STATUS_LABEL_KEY, toneFor, badgeClass, statusBadge, statusLabel, emptyState, escapeHtml,
  MINUS, formatNumber, formatMoney, moneyHtml, directionFor, pctDelta,
  sparkPaths, relTime, isoTime, isoDay, initials, maskSecret, attrs
};
