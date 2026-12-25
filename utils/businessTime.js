// utils/businessTime.js
// ব্যবসায়িক দিনের একমাত্র সংজ্ঞা।
//
// কোডবেসে "আজ" তিনভাবে হিসাব হতো:
//   • `new Date().toISOString().slice(0,10)` — UTC দিন
//   • `SQL CURRENT_DATE` — ডাটাবেস সার্ভারের টাইমজোন (Render-এ UTC)
//   • `new Date(now + 6*3600*1000)` — হাতে করা UTC+6 অফসেট (redpacket)
//
// ফলে একই ইউজারের কাছে "আজ" ফিচারভেদে আলাদা সময়ে পাল্টাত। রাত ১২টা থেকে
// ভোর ৬টার মধ্যে ডেইলি রিওয়ার্ড একবার রিসেট হতো, মিশন আরেক সময়ে, ডিপোজিট
// লিমিট তৃতীয় সময়ে — ইউজার একই রাতে দুবার ডেইলি বোনাস দাবি করতে পারত।
//
// হাতে করা `+6 ঘণ্টা` অফসেটের আরেকটা সমস্যা: এটা টাইমজোন নয়, শুধু যোগ।
// বাংলাদেশ ভবিষ্যতে ডে-লাইট সেভিং চালু করলে (২০০৯-এ একবার করেছিল) হিসাব
// নিঃশব্দে ভুল হয়ে যেত। `Intl` ব্যবহার করলে সেই ঝুঁকি নেই।

const BUSINESS_TZ = process.env.BUSINESS_TIMEZONE || 'Asia/Dhaka';

const dayFormatter = new Intl.DateTimeFormat('en-CA', {
  timeZone: BUSINESS_TZ,
  year: 'numeric',
  month: '2-digit',
  day: '2-digit'
});

/** ব্যবসায়িক টাইমজোনে দিনের তারিখ, 'YYYY-MM-DD'। */
function businessDay(date = new Date()) {
  return dayFormatter.format(date);
}

/** আজকের ব্যবসায়িক দিন। */
function today() {
  return businessDay();
}

/** 'YYYY-MM-DD' + দিন যোগ/বিয়োগ, একই ফরম্যাটে। */
function addDays(dayStr, days) {
  const d = new Date(`${dayStr}T12:00:00Z`); // দুপুর — অফসেট যাই হোক দিন বদলাবে না
  d.setUTCDate(d.getUTCDate() + days);
  return businessDay(d);
}

/** ব্যবসায়িক দিনের শুরু, UTC Date হিসেবে — SQL রেঞ্জ কোয়েরির জন্য। */
function startOfDay(dayStr = today()) {
  const [y, m, d] = dayStr.split('-').map(Number);
  // টাইমজোন অফসেট বের করে UTC মুহূর্তে রূপান্তর
  const guess = new Date(Date.UTC(y, m - 1, d, 12, 0, 0));
  const offsetMinutes = tzOffsetMinutes(guess);
  return new Date(Date.UTC(y, m - 1, d, 0, 0, 0) - offsetMinutes * 60 * 1000);
}

/** ব্যবসায়িক দিনের শেষ (পরের দিনের শুরু), UTC Date। */
function endOfDay(dayStr = today()) {
  return startOfDay(addDays(dayStr, 1));
}

/** datetime-local ফর্মের মান ('YYYY-MM-DDTHH:MM', ব্যবসায়িক সময়) → UTC Date; ভুল হলে null। */
function parseLocalDateTime(input) {
  const m = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})(?::\d{2})?$/.exec(String(input || '').trim());
  if (!m) return null;
  const [y, mo, d, h, mi] = m.slice(1).map(Number);
  const wall = new Date(Date.UTC(y, mo - 1, d, h, mi));
  if (wall.getUTCMonth() !== mo - 1 || wall.getUTCDate() !== d || h > 23 || mi > 59) return null;
  return new Date(wall.getTime() - tzOffsetMinutes(wall) * 60000);
}

/** নির্দিষ্ট মুহূর্তে ব্যবসায়িক টাইমজোনের UTC অফসেট (মিনিটে)। */
function tzOffsetMinutes(at = new Date()) {
  const parts = new Intl.DateTimeFormat('en-US', {
    timeZone: BUSINESS_TZ,
    hour12: false,
    year: 'numeric', month: '2-digit', day: '2-digit',
    hour: '2-digit', minute: '2-digit', second: '2-digit'
  }).formatToParts(at).reduce((acc, p) => {
    if (p.type !== 'literal') acc[p.type] = Number(p.value);
    return acc;
  }, {});
  const asUtc = Date.UTC(parts.year, parts.month - 1, parts.day, parts.hour % 24, parts.minute, parts.second);
  return Math.round((asUtc - at.getTime()) / 60000);
}

/**
 * ব্যবহারকারীর লেখা তারিখকে কড়া 'YYYY-MM-DD'-এ আনে (স্বয়ংক্রিয় সংশোধন)।
 * গ্রহণযোগ্য: বছর-আগে + '-' '/' '.' বা স্পেস বিভাজক, মাস/দিন ১–২ অঙ্ক (2026-3-5, 2026/03/05),
 * বাংলা অঙ্কও (২০২৬-০৩-০৫)। বাস্তব ক্যালেন্ডার-তারিখ না হলে (2026-02-30) বা চেনা না গেলে null।
 */
function normalizeDay(input) {
  if (input === undefined || input === null) return null;
  let s = String(input).trim();
  if (!s) return null;
  s = s.replace(/[\u09E6-\u09EF]/g, (c) => String(c.charCodeAt(0) - 0x09E6));
  const m = /^(\d{4})[-/.\s]+(\d{1,2})[-/.\s]+(\d{1,2})$/.exec(s);
  if (!m) return null;
  const y = Number(m[1]); const mo = Number(m[2]); const d = Number(m[3]);
  const dt = new Date(Date.UTC(y, mo - 1, d, 12));
  if (dt.getUTCFullYear() !== y || dt.getUTCMonth() !== mo - 1 || dt.getUTCDate() !== d) return null;
  return `${String(y).padStart(4, '0')}-${String(mo).padStart(2, '0')}-${String(d).padStart(2, '0')}`;
}

/**
 * SQL-এ ব্যবহারের জন্য টাইমজোন নাম। `DATE(created_at AT TIME ZONE $tz)`
 * লেখার সময় হার্ডকোড না করে এখান থেকে নিলে সব জায়গায় একই সংজ্ঞা থাকে।
 */
/**
 * ব্যবসায়িক টাইমজোনে সপ্তাহের দিন (0=রবি ... 5=শুক্র ... 6=শনি)।
 *
 * `new Date().getDay()` সার্ভারের টাইমজোন ব্যবহার করে (Render-এ UTC), যার ফলে
 * শুক্রবারের ৮০% রিলোড উইন্ডো বাংলাদেশ সময়ে ৬ ঘণ্টা সরে যেত — বৃহস্পতিবার
 * রাতের ডিপোজিট বোনাস পেত না, শনিবার ভোরেরটা অনুচিতভাবে পেত।
 */
function businessWeekday(date = new Date()) {
  return new Date(`${businessDay(date)}T12:00:00Z`).getUTCDay();
}

function sqlTimezone() {
  return BUSINESS_TZ;
}

/**
 * ব্যবসায়িক টাইমজোনে মাসের কী 'YYYY-MM'; monthsBack মাস আগের মাসও চাওয়া যায়।
 * `new Date().setMonth(...)` ৩১ তারিখে মাস গড়িয়ে যেত (৩১ মার্চ − ১ মাস = ৩ মার্চ),
 * তাই এখানে শুধু বছর/মাস পূর্ণসংখ্যায় হিসাব।
 */
function businessMonthKey(date = new Date(), monthsBack = 0) {
  const [y, m] = businessDay(date).split('-').map(Number);
  const idx = y * 12 + (m - 1) - monthsBack;
  const yy = Math.floor(idx / 12);
  const mm = (idx % 12) + 1;
  return `${yy}-${String(mm).padStart(2, '0')}`;
}

/** 'YYYY-MM' মাসের নাম, বাংলায় (ব্যবসায়িক টাইমজোনে)। */
function monthLabelBn(monthKey) {
  const d = new Date(`${monthKey}-15T12:00:00Z`);
  return d.toLocaleDateString('bn-BD', { month: 'long', year: 'numeric', timeZone: BUSINESS_TZ });
}

/**
 * "today / yesterday / 7days / 7d / 30d / 90d / year" দ্রুত-ফিল্টারের তারিখ-রেঞ্জ,
 * ব্যবসায়িক দিনে ('YYYY-MM-DD')। অচেনা মান হলে null।
 */
function quickRange(quick, now = new Date()) {
  const t = businessDay(now);
  switch (quick) {
    case 'today': return { dateFrom: t, dateTo: t };
    case 'yesterday': { const y = addDays(t, -1); return { dateFrom: y, dateTo: y }; }
    case '7days': case '7d': return { dateFrom: addDays(t, -7), dateTo: t };
    case '30d': return { dateFrom: addDays(t, -30), dateTo: t };
    case '90d': return { dateFrom: addDays(t, -90), dateTo: t };
    case 'year': return { dateFrom: `${t.slice(0, 4)}-01-01`, dateTo: t };
    default: return null;
  }
}

/**
 * `TIMESTAMP` (tz ছাড়া, সেশন-টাইমজোনের স্থানীয় সময় হিসেবে লেখা) কলামের ব্যবসায়িক তারিখ,
 * SQL এক্সপ্রেশন হিসেবে। tzParam হলো টাইমজোন-নামের প্যারামিটার-প্লেসহোল্ডার, যেমন '$3'।
 * `col::date` ডাটাবেস সার্ভারের টাইমজোনে (Render-এ UTC) কাটত।
 */
function sqlBusinessDate(col, tzParam) {
  return `((${col} AT TIME ZONE current_setting('TimeZone')) AT TIME ZONE ${tzParam}::text)::date`;
}

module.exports = { parseLocalDateTime, normalizeDay, today, businessDay, businessWeekday, businessMonthKey, monthLabelBn, quickRange, sqlBusinessDate, addDays, startOfDay, endOfDay, sqlTimezone, tzOffsetMinutes, BUSINESS_TZ };
