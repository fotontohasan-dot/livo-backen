// utils/imageHosts.js
// CSP img-src-এর বাইরের ডোমেইন: শুধু যেগুলো সাইটে সত্যিই ব্যবহার হয়।
//   * স্থির: অবতার বাছাইয়ের তালিকা ও Google Sign-In-এর প্রোফাইল ছবি
//   * ডাটাবেস থেকে: গেম, খবর, প্রমোশন ও টিকিটের ছবির ডোমেইন — শুধু প্রোভাইডার sync ও অ্যাডমিন লেখে,
//     সাধারণ ইউজারের লেখা কোনো কলাম এখানে নেই
// নতুন প্রোভাইডার বা অ্যাডমিনের নতুন ছবির ডোমেইন REFRESH_MS-এর মধ্যে নিজে থেকে যোগ হয়।
const STATIC_HOSTS = ['i.pravatar.cc', 'lh3.googleusercontent.com'];
const REFRESH_MS = 60 * 1000;
const MAX_HOSTS = 60; // হেডার যেন অস্বাভাবিক বড় না হয়

// ডোমেইন নাম ও ঐচ্ছিক পোর্ট; wildcard, ফাঁকা স্থান, ';' বা ',' কখনো নয় (হেডারে সরাসরি বসে)
const HOST_RE = /^(?=.{4,253}$)(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+(?:[a-z][a-z0-9-]*[a-z0-9])(?::\d{1,5})?$/;

const IPV4_RE = /^\d{1,3}(?:\.\d{1,3}){3}(?::\d{1,5})?$/;

function hostOf(raw) {
  if (typeof raw !== 'string') return null;
  const m = raw.trim().match(/^(?:https?:)?\/\/([^/?#\\]+)/i);
  if (!m) return null;
  const h = m[1].toLowerCase();
  return HOST_RE.test(h) || IPV4_RE.test(h) ? h : null;
}

// অ্যাডমিনের ছবি আগে, তারপর বেশি গেমের ডোমেইন — সীমা ছাড়ালে সবচেয়ে কম ব্যবহৃতটা বাদ যায়
const SQL = `
  SELECT origin, MIN(pri) AS pri, SUM(n) AS n FROM (
    SELECT 0 AS pri, substring(btrim(image_url) from '^(?:[hH][tT][tT][pP][sS]?:)?//[^/?#]+') AS origin, COUNT(*) AS n FROM news GROUP BY 2
    UNION ALL
    SELECT 0, substring(btrim(image_url) from '^(?:[hH][tT][tT][pP][sS]?:)?//[^/?#]+'), COUNT(*) FROM promotions GROUP BY 2
    UNION ALL
    SELECT 0, substring(btrim(banner_url) from '^(?:[hH][tT][tT][pP][sS]?:)?//[^/?#]+'), COUNT(*) FROM ticket_events GROUP BY 2
    UNION ALL
    SELECT 1, substring(btrim(thumbnail_url) from '^(?:[hH][tT][tT][pP][sS]?:)?//[^/?#]+'), COUNT(*) FROM games GROUP BY 2
  ) x WHERE origin IS NOT NULL GROUP BY origin ORDER BY pri, n DESC, origin`;

const toDirective = (hosts) => hosts.map((h) => `https://${h}`).join(' ');
let current = toDirective(STATIC_HOSTS);
let timer = null;

/** img-src-এ বসানোর মান (স্পেস দিয়ে আলাদা https origin) */
function imgSrcHosts() { return current; }

/** ডাটাবেস থেকে তালিকা নতুন করে; ব্যর্থ হলে আগের তালিকাই থাকে */
async function refresh() {
  try {
    const { rows } = await require('../db').pool.query(SQL);
    const hosts = [...new Set([...STATIC_HOSTS, ...rows.map((r) => hostOf(r.origin)).filter(Boolean)])];
    if (hosts.length > MAX_HOSTS) console.warn(`[csp] ছবির ডোমেইন ${hosts.length}টা, সীমা ${MAX_HOSTS} — বাকিগুলো বাদ`);
    current = toDirective(hosts.slice(0, MAX_HOSTS));
  } catch (e) {
    console.warn('[csp] ছবির ডোমেইন তালিকা পড়া যায়নি:', e.message);
  }
  return current;
}

async function start() {
  await refresh();
  if (!timer) { timer = setInterval(refresh, REFRESH_MS); timer.unref(); }
}

module.exports = { imgSrcHosts, refresh, start, hostOf, STATIC_HOSTS, MAX_HOSTS };
