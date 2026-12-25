// services/smsDeposit/health.js
// অ্যাডমিন পাতার "ফোনের অবস্থা": নতুন কোড কোথায় আটকে, ফোনে কোন অনুমতি বা সেটিং বাকি, অটো কেন চলছে না, আর কোন ডিপোজিট কেন অটো হয়নি।
// শুধু পড়ে; লেখাগুলো locales-এর smsh_* (ধাপ) ও smsr_* (ডিপোজিটের কারণ)।
const { pool } = require('../../db');
const { PROVIDERS, BY_KEY } = require('./parser');
const config = require('./config');
const appRelease = require('./appRelease');
const match = require('./match');

const SILENT_MS = 15 * 60 * 1000;
const LOW_BATTERY = 15;

/** একটা ফোনের ধাপ। state: ok | bad (এটা ঠিক না হলে অটো চলবে না) | warn (চলবে, তবে থেমে যেতে পারে) | look (কোড থেকে পড়া যায় না) */
function phoneSteps(d, latest, now = Date.now()) {
  const steps = [];
  const add = (key, state, vars) => steps.push({ key, state, vars: vars || {} });
  const flag = (key, value, badState) => { if (typeof value === 'boolean') add(key, value ? 'ok' : badState); };
  add('paired', 'ok');
  if (!d.last_seen_at) add('contact_never', 'bad');
  else add('contact', now - new Date(d.last_seen_at).getTime() > SILENT_MS ? 'bad' : 'ok');
  const c = d.checks;
  if (c) {
    flag('sms', c.sms, 'bad');
    flag('phone', c.phone, 'bad');
    flag('notes', c.notes, 'warn');
    flag('power', c.battery, 'warn');
    flag('unused', c.unused, 'warn');
    flag('updates', c.updates, 'warn');
    if (c.autostart === true) add('autostart', 'look');
  } else if (typeof d.permissions_ok === 'boolean') add(d.permissions_ok ? 'perms' : 'perms_old', d.permissions_ok ? 'ok' : 'bad');
  if (d.last_seen_at && !(c && c.phone === false)) add('sim', (d.sims || []).length ? 'ok' : 'bad');
  if (d.queue_count > 0) add('queue', 'warn', { n: d.queue_count });
  if (d.battery !== null && d.battery <= LOW_BATTERY && d.charging === false) add('charge', 'warn', { n: d.battery });
  const version = Number(String(d.app_version || '').split('.').pop());
  if (latest && Number.isInteger(version) && version < latest.version) add('version', 'warn', { now: d.app_version, latest: `1.0.${latest.version}` });
  return steps;
}

/** ফোনে জোড়া একটা নাম্বারের ধাপ। unconfirmed: টাকা আসার যে ফরম্যাটগুলো এসেছে কিন্তু নিশ্চিত করা হয়নি */
function numberSteps(a, unconfirmed) {
  const steps = [];
  const add = (key, state, vars) => steps.push({ key, state, vars: vars || {} });
  add('method', a.method_ok ? 'ok' : 'bad');
  add('num_sim', a.sim_ok ? 'ok' : 'bad');
  if (!a.last_sms_at) add('first_sms', 'warn');
  add('balance', a.balance === null ? 'bad' : 'ok');
  if (a.hold) add(a.hold_reason === 'gap' ? 'gap' : 'conflict', a.hold_reason === 'gap' ? 'warn' : 'bad');
  if (unconfirmed.length) add('format', 'bad', { n: unconfirmed.length });
  add(a.mode === 'on' ? 'mode_on' : `mode_${a.mode}`, a.mode === 'on' ? 'ok' : 'bad');
  return steps;
}

const has = (steps, state) => steps.some((s) => s.state === state);

/** এখনো ব্যবহার না হওয়া কোড: কেউ দিয়েছে কি না, ভুল না মেয়াদ শেষ */
function codeState(c, now = Date.now()) {
  if (c.last_try === 'locked') return 'locked';
  if (new Date(c.expires_at).getTime() <= now) return c.last_try === 'expired' ? 'late' : (c.attempts > 0 ? 'wrong_over' : 'over');
  return c.attempts > 0 ? 'wrong' : 'waiting';
}

/** শেষ ৩ দিনের যেসব ডিপোজিট নিজে থেকে অ্যাপ্রুভ হয়নি, কারণসহ */
async function missedDeposits() {
  const rows = (await pool.query(
    `SELECT p.id, p.user_id, u.username, p.amount, p.method, p.type, p.status, p.created_at::timestamptz AS at,
        EXISTS (SELECT 1 FROM sms_accounts w WHERE w.provider = p.method AND w.mode <> 'off' AND w.removed_at IS NULL) AS watched
       FROM payment_requests p JOIN users u ON u.id = p.user_id
      WHERE p.type = 'deposit' AND p.gateway IS NULL AND p.method = ANY($1::text[]) AND p.status IN ('pending','approved') AND p.created_at > NOW() - INTERVAL '3 days'
        AND NOT EXISTS (SELECT 1 FROM sms_records r WHERE r.matched_request_id = p.id AND r.auto_approved_at IS NOT NULL)
      ORDER BY p.id DESC LIMIT 20`, [PROVIDERS])).rows;
  if (!rows.length) return [];
  const now = await match.explain(rows);
  const logged = new Map((await pool.query(
    `SELECT DISTINCT ON (details->>'requestId') details FROM audit_logs
      WHERE action = 'PAYMENT_AUTO_CHECKED' AND created_at > NOW() - INTERVAL '4 days' AND details->>'requestId' = ANY($1::text[])
      ORDER BY details->>'requestId', id DESC`, [rows.map((r) => String(r.id))])).rows.map((x) => [Number(x.details.requestId), x.details]));
  return rows.map((r) => {
    const live = now.get(r.id);
    const old = logged.get(r.id);
    let reasons = live ? live.checks.filter((c) => !c.ok).map((c) => c.key) : (old && Array.isArray(old.failed) ? old.failed.filter((k) => match.REASON_TEXT[k] || k === 'returned') : []);
    const mode = live ? live.mode : (old ? old.mode : 'none');
    if (mode === 'off' || mode === 'watch') reasons = [`mode_${mode}`, ...reasons];
    if (!r.watched && mode === 'none') reasons = ['not_on'];
    if (!reasons.length) reasons = [r.status === 'approved' ? 'by_hand' : 'soon'];
    return { id: r.id, username: r.username, amount: r.amount, method: r.method, status: r.status, at: r.at, reasons };
  });
}

async function overview() {
  const q = async (sql, args) => (await pool.query(sql, args)).rows;
  const devices = await q(`SELECT id, name, created_at, last_seen_at, battery, charging, app_version, queue_count, permissions_ok, sims, checks
    FROM sms_devices WHERE status = 'active' ORDER BY id DESC LIMIT 20`);
  const accounts = await q(`SELECT a.*, (pm.deleted_at IS NULL AND pm.account_number = a.account_number AND pm.account_type = a.account_type AND pm.method = a.provider) AS method_ok,
      ARRAY(SELECT DISTINCT r.format_key FROM sms_records r WHERE r.account_id = a.id AND r.kind = 'in' AND r.format_key IS NOT NULL) AS seen_formats
    FROM sms_accounts a JOIN payment_methods pm ON pm.id = a.payment_method_id WHERE a.removed_at IS NULL ORDER BY a.id`);
  const confirmed = await config.confirmedFormats();
  const latest = await appRelease.latest();
  const codes = (await q(`SELECT id, device_name, attempts, last_try, last_try_at, expires_at, created_at FROM sms_pair_codes
    WHERE used_at IS NULL AND created_at > NOW() - INTERVAL '1 day' ORDER BY id DESC LIMIT 3`));
  const unknownAt = (await q('SELECT unknown_code_at FROM sms_settings WHERE id = 1'))[0].unknown_code_at;
  const newest = codes[0];
  // নতুন ফোন জোড়া লেগে গেলে আগের কোডের খবর আর লাগে না
  const lastPaired = devices.length ? new Date(devices[0].created_at) : 0;
  return {
    codes: codes.filter((c) => new Date(c.created_at) > lastPaired).map((c) => ({ id: c.id, name: c.device_name, state: codeState(c), attempts: c.attempts, tryAt: c.last_try_at, expiresAt: c.expires_at })),
    unknownCodeAt: newest && unknownAt && new Date(unknownAt) > new Date(newest.created_at) && new Date(newest.created_at) > lastPaired ? unknownAt : null,
    phones: devices.map((d) => {
      const steps = phoneSteps(d, latest);
      const numbers = accounts.filter((a) => a.device_id === d.id).map((a) => {
        const s = numberSteps(a, a.seen_formats.filter((k) => BY_KEY.has(k) && !confirmed.has(k)));
        return { id: a.id, provider: a.provider, number: a.account_number, type: a.account_type, steps: s, ready: !has(s, 'bad') };
      });
      if (!numbers.length) steps.push({ key: 'no_number', state: 'bad', vars: {} });
      const all = [...steps, ...numbers.flatMap((n) => n.steps)];
      return { id: d.id, name: d.name, model: d.checks && d.checks.model, android: d.checks && d.checks.android, version: d.app_version, seen: d.last_seen_at,
        steps, numbers, ready: !has(steps, 'bad') && numbers.some((n) => n.ready), left: all.filter((s) => s.state === 'bad').length };
    }),
    missed: devices.length || accounts.length ? await missedDeposits() : []
  };
}

module.exports = { overview, phoneSteps, numberSteps, codeState };
