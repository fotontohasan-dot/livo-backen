// services/securityShield.js
// ---------------------------------------------------------------------------
// সাইট-জুড়ে আক্রমণ ধরা → IP ব্লক → Telegram অ্যালার্ট। এক জায়গায়, সব রুট ব্যবহার করে।
//
// যেকোনো জায়গা থেকে:  shield.report(req, { reason, severity, detail })
//   severity  low (১ স্ট্রাইক) · medium (৩) · high (৫) · critical (সাথে সাথে ব্লক)
//   ১০ মিনিটে ১০ স্ট্রাইক হলে ব্লক।
//
// ব্লকের মেয়াদ বাড়তে থাকে (একই IP আবার ধরা পড়লে): ৩০ মিনিট → ৬ ঘণ্টা → ২৪ ঘণ্টা → ৭ দিন।
// critical হলে প্রথমবারেই ২৪ ঘণ্টা। অ্যাডমিন প্যানেলের IP block (ip_rules) স্থায়ী ব্লক।
//
// ব্লক Postgres-এ (firewall_bans) থাকে, তাই সার্ভার রিস্টার্টে মুছে যায় না। প্রতি মিনিটে একটা
// ছোট query দিয়ে মেমরিতে তোলা হয় — প্রতিটা রিকোয়েস্টে ডাটাবেস ছোঁয়া হয় না, সার্ভারে চাপ নেই।
//
// কখনো ব্লক হয় না: FIREWALL_TRUSTED_IPS (কমা দিয়ে, CIDR চলে), অ্যাডমিন প্যানেলের whitelist IP,
// আর টাকা/প্রোভাইডারের কলব্যাক পাথ (middleware/edgeFirewall.js-এর NEVER_BAN_RE)।
// প্রতিটা ব্লকে Telegram 'security' অ্যালার্ট (একই IP-র জন্য ১০ মিনিটে একবারের বেশি না)।
//
// FIREWALL_ENABLED=false → সব বন্ধ। টেস্টে ব্লক ডিফল্ট বন্ধ (FIREWALL_BAN_ENABLED=true দিলে চালু)।
// ---------------------------------------------------------------------------

const { parseIpList, isIpAllowed } = require('../utils/ipList');

const WEIGHT = { low: 1, medium: 3, high: 5, critical: Infinity };
const STRIKE_LIMIT = Number(process.env.FIREWALL_STRIKE_LIMIT) || 10;
const STRIKE_WINDOW_MS = 10 * 60 * 1000;
const STEPS_SEC = [30 * 60, 6 * 3600, 24 * 3600, 7 * 24 * 3600];
const ALERT_GAP_MS = 10 * 60 * 1000;
const REFRESH_MS = 60 * 1000;

const strikes = new Map(); // ip → { count, resetAt }
const bans = new Map(); // ip → { until, reason, offenses }
const lastAlert = new Map(); // ip → ms
let permanent = new Set(); // ip_rules type=block
let whitelist = new Set(); // ip_rules type=whitelist
let loadedAt = 0;
let loading = null;

const enabled = () => process.env.FIREWALL_ENABLED !== 'false';
const banEnabled = () => (process.env.FIREWALL_BAN_ENABLED
  ? process.env.FIREWALL_BAN_ENABLED === 'true'
  : process.env.NODE_ENV !== 'test');

function ipOf(req) {
  return String((req && (req.ip || (req.socket && req.socket.remoteAddress))) || '').trim();
}

let trustedCache = { raw: null, rules: [] };
function isTrusted(ip) {
  if (!ip) return true;
  if (whitelist.has(ip)) return true;
  const raw = String(process.env.FIREWALL_TRUSTED_IPS || '');
  if (raw !== trustedCache.raw) trustedCache = { raw, rules: raw.trim() ? parseIpList(raw).rules : [] };
  return trustedCache.rules.length > 0 && isIpAllowed(ip, trustedCache.rules);
}

// ---------- Postgres (ছোট টেবিল, প্রতি মিনিটে একবার পড়া) ----------
let tableReady = false;
async function db() {
  const { pool } = require('../db');
  if (!tableReady) {
    await require('../utils/ensureTable').ensureTable(pool, 'firewall_bans', `CREATE TABLE IF NOT EXISTS firewall_bans (
      ip TEXT PRIMARY KEY,
      until TIMESTAMPTZ NOT NULL,
      reason TEXT,
      offenses INT NOT NULL DEFAULT 1,
      updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
    )`);
    tableReady = true;
  }
  return pool;
}

async function refresh(force = false) {
  if (!force && Date.now() - loadedAt < REFRESH_MS) return;
  if (loading) return loading;
  loading = (async () => {
    try {
      const pool = await db();
      const r = await pool.query('SELECT ip, until, reason, offenses FROM firewall_bans WHERE updated_at > NOW() - INTERVAL \'30 days\'');
      for (const row of r.rows) {
        const until = new Date(row.until).getTime();
        const cur = bans.get(row.ip);
        if (!cur || cur.until < until || cur.offenses < row.offenses) bans.set(row.ip, { until, reason: row.reason, offenses: row.offenses });
      }
      try {
        const rules = await pool.query('SELECT ip, type FROM ip_rules');
        permanent = new Set(rules.rows.filter((x) => x.type === 'block').map((x) => x.ip));
        whitelist = new Set(rules.rows.filter((x) => x.type === 'whitelist').map((x) => x.ip));
      } catch (_) { /* ip_rules এখনো তৈরি হয়নি */ }
    } catch (e) {
      console.warn('[shield] refresh failed:', e.message);
    } finally {
      loadedAt = Date.now();
      loading = null;
    }
  })();
  return loading;
}

/** এই IP এখন ব্লক কিনা (মেমরি থেকে, তাৎক্ষণিক)। */
function isBlocked(ip) {
  if (!enabled() || !banEnabled() || !ip || isTrusted(ip)) return false;
  if (Date.now() - loadedAt >= REFRESH_MS) refresh().catch(() => {});
  if (permanent.has(ip)) return true;
  const b = bans.get(ip);
  return !!(b && b.until > Date.now());
}

/** এখন ব্লক থাকা সব IP — সামনের Rust সার্ভার নিজে আটকানোর জন্য (middleware/gatewayBans.js) */
async function blockedIps() {
  if (!enabled() || !banEnabled()) return [];
  await refresh();
  const now = Date.now();
  return [...new Set([...permanent, ...[...bans].filter(([, b]) => b.until > now).map(([ip]) => ip)])].filter((ip) => !isTrusted(ip));
}

function durationFor(offenses, severity) {
  const start = severity === 'critical' ? 2 : 0;
  return STEPS_SEC[Math.min(start + offenses - 1, STEPS_SEC.length - 1)];
}

async function alert(ip, { reason, severity, detail, path, banSec, offenses }) {
  const now = Date.now();
  if (now - (lastAlert.get(ip) || 0) < ALERT_GAP_MS) return;
  lastAlert.set(ip, now);
  if (lastAlert.size > 5000) for (const [k, v] of lastAlert) if (now - v > ALERT_GAP_MS) lastAlert.delete(k);
  try {
    const { notifyTelegram } = require('./telegramNotify');
    const { escapeHtml } = require('./telegramApi');
    const span = banSec >= 86400 ? `${Math.round(banSec / 86400)} দিন` : banSec >= 3600 ? `${Math.round(banSec / 3600)} ঘণ্টা` : `${Math.round(banSec / 60)} মিনিট`;
    await notifyTelegram(
      `🚨 <b>হ্যাকিং চেষ্টা ধরা পড়েছে — IP ব্লক</b>\n` +
      `IP: <code>${escapeHtml(ip)}</code>\n` +
      `কারণ: ${escapeHtml(reason)}${severity === 'critical' ? ' (গুরুতর)' : ''}\n` +
      (detail ? `বিস্তারিত: <code>${escapeHtml(String(detail).slice(0, 150))}</code>\n` : '') +
      (path ? `পাথ: <code>${escapeHtml(String(path).slice(0, 150))}</code>\n` : '') +
      `ব্লকের মেয়াদ: ${span}${offenses > 1 ? ` (এই IP ${offenses} বার ধরা পড়েছে)` : ''}\n` +
      `স্থায়ী ব্লক/আনব্লক: অ্যাডমিন প্যানেল → IP Rules`,
      { category: 'security', disablePreview: true }
    );
  } catch (_) { /* Telegram না থাকলেও ব্লক চলবে */ }
}

/** IP ব্লক করে, ডাটাবেসে রাখে, অডিট লগ + Telegram। */
async function ban(req, { reason, severity = 'high', detail } = {}) {
  const ip = ipOf(req);
  if (!ip || isTrusted(ip) || !banEnabled()) return { banned: false };
  const prev = bans.get(ip);
  const offenses = (prev ? prev.offenses : 0) + 1;
  const banSec = durationFor(offenses, severity);
  const until = Date.now() + banSec * 1000;
  bans.set(ip, { until, reason, offenses });
  strikes.delete(ip);
  const path = req && require('../utils/redactUrl').redactUrl(req.originalUrl);
  console.warn(JSON.stringify({ svc: 'shield', banned: ip, reason, severity, banSec, offenses, path }));
  try {
    const pool = await db();
    await pool.query(
      `INSERT INTO firewall_bans (ip, until, reason, offenses, updated_at) VALUES ($1, $2, $3, $4, NOW())
       ON CONFLICT (ip) DO UPDATE SET until = GREATEST(firewall_bans.until, EXCLUDED.until), reason = EXCLUDED.reason,
         offenses = GREATEST(firewall_bans.offenses + 1, EXCLUDED.offenses), updated_at = NOW()`,
      [ip, new Date(until), String(reason).slice(0, 200), offenses]
    );
  } catch (e) { console.warn('[shield] save ban failed:', e.message); }
  try {
    const { logEvent } = require('./auditLog');
    await logEvent({
      req, actorType: 'system', actorUsername: 'firewall', action: 'FIREWALL_IP_BANNED',
      category: 'security', status: 'success', riskLevel: severity === 'critical' ? 'critical' : 'high',
      details: { ip, reason, severity, detail: detail ? String(detail).slice(0, 300) : undefined, path, banSeconds: banSec, offenses }
    });
  } catch (_) { /* অডিট ঐচ্ছিক */ }
  await alert(ip, { reason, severity, detail, path, banSec, offenses });
  return { banned: true, banSec };
}

/**
 * আক্রমণের চিহ্ন জানাও। critical → সাথে সাথে ব্লক; বাকিগুলো স্ট্রাইক জমিয়ে ব্লক।
 * @returns {Promise<{banned: boolean}>}
 */
async function report(req, { reason, severity = 'low', detail } = {}) {
  if (!enabled()) return { banned: false };
  const ip = ipOf(req);
  if (!ip || isTrusted(ip)) return { banned: false };
  const w = WEIGHT[severity] || 1;
  if (w === Infinity) return ban(req, { reason, severity, detail });
  const now = Date.now();
  let s = strikes.get(ip);
  if (!s || s.resetAt <= now) { s = { count: 0, resetAt: now + STRIKE_WINDOW_MS }; strikes.set(ip, s); }
  s.count += w;
  if (strikes.size > 20000) for (const [k, v] of strikes) if (v.resetAt <= now) strikes.delete(k);
  if (s.count >= STRIKE_LIMIT) return ban(req, { reason, severity, detail });
  return { banned: false };
}

// ---------- URL / query / body-তে আক্রমণের নকশা ----------
const CRITICAL_RE = [
  [/\$\{\s*(jndi|env|sys|java|lower|upper)\s*:/i, 'log4shell'],
  [/(^|[^a-z])(etc\/(passwd|shadow|hosts)|proc\/self\/(environ|cmdline)|win\.ini|boot\.ini)/i, 'system_file'],
  [/<\?php|<\?=/i, 'php_code'],
  [/\bxp_cmdshell\b|\binformation_schema\b|\bpg_sleep\s*\(|\bunion\b[\s/*+]+(all[\s/*+]+)?select\b/i, 'sql_injection'],
  [/\b(require|process)\s*\(\s*['"]child_process|process\.mainModule|constructor\s*\[\s*['"]constructor/i, 'code_injection']
];
const HIGH_RE = [
  [/<\s*script\b|<\s*iframe\b|<\s*svg[^>]*\bon\w+\s*=|javascript\s*:\s*\S|\bon(error|load|mouseover|focus)\s*=\s*\S/i, 'xss'],
  [/'\s*(or|and)\s*'?\d+'?\s*=\s*'?\d+|\bor\s+1\s*=\s*1\b|\bsleep\s*\(\s*\d+\s*\)|\bbenchmark\s*\(|\bwaitfor\s+delay\b|;\s*(drop|truncate|alter)\s+table\b/i, 'sql_injection'],
  [/(;|\|\||&&|\||`|\$\()\s*(wget|curl|bash|sh|nc|ncat|python3?|perl|chmod|rm\s+-rf|powershell|cmd)\b/i, 'command_injection'],
  [/\{\{\s*[^}]*(constructor|__proto__|config|self|request|cycler|joiner)[^}]*\}\}|\$\{\s*7\s*\*\s*7\s*\}|#\{\s*7\s*\*\s*7\s*\}/i, 'template_injection'],
  [/__proto__|constructor\.prototype/i, 'prototype_pollution']
];

function decodeAll(s) {
  let out = String(s || '');
  for (let i = 0; i < 2; i++) {
    try { const d = decodeURIComponent(out.replace(/\+/g, ' ')); if (d === out) break; out = d; } catch (_) { break; }
  }
  return out;
}

/** লেখায় আক্রমণের নকশা আছে কিনা → { severity, reason } | null */
function classifyText(text) {
  const s = String(text || '');
  if (!s) return null;
  for (const [re, reason] of CRITICAL_RE) if (re.test(s)) return { severity: 'critical', reason };
  for (const [re, reason] of HIGH_RE) if (re.test(s)) return { severity: 'high', reason };
  return null;
}

/** রিকোয়েস্টের URL (পাথ + query) দেখে। */
function classifyUrl(req) {
  const raw = String(req.originalUrl || req.url || '');
  if (raw.length > 8192) return { severity: 'high', reason: 'oversized_url' };
  return classifyText(decodeAll(raw));
}

/** body-র স্ট্রিংগুলো (প্রথম ২০KB) দেখে — শুধু গুরুতর নকশা, যাতে সাধারণ লেখা ভুলে ব্লক না হয়। */
function classifyBody(body) {
  if (!body || typeof body !== 'object' || Buffer.isBuffer(body)) return null;
  let budget = 20000;
  const keys = [];
  const parts = [];
  const walk = (v, depth) => {
    if (budget <= 0 || depth > 6 || v === null || v === undefined) return;
    if (typeof v === 'string') { const t = v.slice(0, budget); budget -= t.length; parts.push(t); return; }
    if (Array.isArray(v)) { for (const x of v.slice(0, 200)) walk(x, depth + 1); return; }
    if (typeof v === 'object') for (const k of Object.keys(v).slice(0, 200)) { keys.push(k); walk(v[k], depth + 1); }
  };
  walk(body, 0);
  if (keys.some((k) => k === '__proto__' || k === 'constructor' || k === 'prototype')) return { severity: 'critical', reason: 'prototype_pollution' };
  const s = parts.join('\n');
  for (const [re, reason] of CRITICAL_RE) if (re.test(s)) return { severity: 'critical', reason };
  return null;
}

// ---------- আপলোড করা ফাইলের ভেতরে লুকানো কোড ----------
// ছবির হেডার ঠিক রেখে ভেতরে PHP/JS/HTML লুকানো (polyglot) — সাধারণ ছবিতে এগুলো থাকে না।
const UPLOAD_MARKERS = ['<?php', '<?=', '<script', '<%@', '<%=', '<iframe', '<html', 'javascript:', 'eval(', 'base64_decode(', 'system(', 'shell_exec', 'passthru(', '#!/bin/', '<svg'];
const EXEC_HEADERS = [
  [Buffer.from('MZ'), 'windows_exe'], [Buffer.from([0x7f, 0x45, 0x4c, 0x46]), 'linux_elf'],
  [Buffer.from('#!'), 'script'], [Buffer.from([0xca, 0xfe, 0xba, 0xbe]), 'java_class'], [Buffer.from('%PDF'), 'pdf']
];

/** ছবি/ভিডিওর বাইট দেখে → ক্ষতিকর হলে কারণ, নইলে null। শুধু ছবির ভেতরে টেক্সট-মার্কার খোঁজা হয়। */
function scanUpload(buf, { image = true } = {}) {
  if (!Buffer.isBuffer(buf) || !buf.length) return null;
  for (const [h, name] of EXEC_HEADERS) if (buf.length >= h.length && buf.subarray(0, h.length).equals(h)) return `executable_${name}`;
  if (!image) return null;
  const text = buf.toString('latin1').toLowerCase();
  for (const m of UPLOAD_MARKERS) if (text.includes(m)) return `hidden_code:${m}`;
  return null;
}

/** আপলোড পরীক্ষা + ক্ষতিকর হলে সাথে সাথে ব্লক ও অ্যালার্ট। true = ফাইল বিপজ্জনক (বাতিল করো)। */
async function rejectMaliciousUpload(req, buf, opts = {}) {
  const hit = scanUpload(buf, opts);
  if (!hit) return false;
  const name = req && req.file && req.file.originalname ? ` file=${String(req.file.originalname).slice(0, 80)}` : '';
  await report(req, { reason: 'ক্ষতিকর ফাইল আপলোডের চেষ্টা', severity: 'critical', detail: `${hit}${name}` });
  return true;
}

function _reset() { strikes.clear(); bans.clear(); lastAlert.clear(); permanent = new Set(); whitelist = new Set(); loadedAt = Date.now(); }

module.exports = {
  report, ban, isBlocked, blockedIps, isTrusted, refresh, ipOf,
  classifyText, classifyUrl, classifyBody, scanUpload, rejectMaliciousUpload,
  _reset, _state: { strikes, bans }
};
