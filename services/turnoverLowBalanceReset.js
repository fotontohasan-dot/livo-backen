'use strict';
// services/turnoverLowBalanceReset.js
// ---------------------------------------------------------------------------
// ব্যালেন্স শেষ → টার্নওভার শেষ।
//
// নিয়ম (অ্যাডমিন সেটিং):
//   • ইউজারের মেইন ব্যালেন্স (users.coins) turnover_reset_balance-এর (ডিফল্ট ১০ টাকা) নিচে,
//   • কোথাও কোনো খোলা বাজি/রাউন্ড নেই, কোনো ক্যাসিনো ওয়ালেটে টাকা নেই বা ট্রান্সফার চলছে না,
//   • শেষ বাজি/লেনদেনের পর turnover_reset_quiet_minutes (ডিফল্ট ৫ মিনিট) কেটে গেছে
//   → ওই ইউজারের সব active ডিপোজিট-টার্নওভার status='forfeited' (reset_reason='low_balance')।
//     ব্যালেন্স থেকে কিছু কাটা হয় না; পরের ডিপোজিটে টার্নওভার নতুন করে শুরু হয়।
//
// খোলা বাজি থাকলে টার্নওভার থাকবে: বাজি জিতলে ব্যালেন্স ফিরে আসে, তখন টার্নওভার ছাড়া উইথড্র যেন না হয়।
// যেখানে নিশ্চিত হওয়া যায় না (প্রোভাইডারের ব্যালেন্স জানা গেল না) সেখানে রিসেট হয় না (fail-closed);
// পরের রানে আবার দেখা হয়।
//
// turnover_reset_balance = 0 → ফিচার বন্ধ।
// ---------------------------------------------------------------------------

const { pool } = require('../db');
const { getSetting } = require('./settings');

const DEFAULTS = { balance: 10, quietMinutes: 5 };
// Seamless স্পোর্টসবুক (Panda) টিকিটের খোলা/বন্ধ অবস্থা লোকালি জানা যায় না — কাটা (debit) হয়েছে কিন্তু
// জমা (credit) আসেনি এমন টিকিট এত ঘণ্টা পর্যন্ত "খোলা" ধরা হয়।
const SEAMLESS_TICKET_OPEN_HOURS = 72;
// প্রোভাইডার থেকে টানা রেকর্ড / নিজস্ব ক্র্যাশ রাউন্ড: এর বেশি পুরোনো অমীমাংসিত রেকর্ড আর আটকায় না।
const STALE_RECORD_HOURS = 72;
const CRASH_ROUND_OPEN_HOURS = 1;

function num(v, fallback) {
  const n = Number(v);
  return Number.isFinite(n) && n >= 0 ? n : fallback;
}

async function loadResetConfig() {
  const [b, q] = await Promise.all([getSetting('turnover_reset_balance'), getSetting('turnover_reset_quiet_minutes')]);
  return {
    balance: num(b, DEFAULTS.balance),
    quietMinutes: Math.max(1, num(q, DEFAULTS.quietMinutes))
  };
}

// এক কোয়েরিতে সব লোকাল শর্ত। কোনো একটা true হলে রিসেট নয়।
const BUSY_SQL = `
  SELECT
    EXISTS (SELECT 1 FROM bets WHERE user_id = $1 AND status = 'pending' AND COALESCE(is_demo, false) = false) AS pending_bets,
    EXISTS (SELECT 1 FROM accumulators WHERE user_id = $1 AND status = 'pending') AS pending_accas,
    EXISTS (SELECT 1 FROM game_rounds WHERE user_id = $1 AND settled_at IS NULL AND is_demo = false
             AND started_at > NOW() - make_interval(hours => $3)) AS open_rounds,
    EXISTS (SELECT 1 FROM dbg_bet_records WHERE user_id = $1 AND is_settled = false AND is_void = false
             AND COALESCE(bet_time, created_at) > NOW() - make_interval(hours => $4)) AS open_dbg_bets,
    EXISTS (SELECT 1 FROM live_bet_records WHERE user_id = $1 AND is_settled = false AND is_void = false
             AND COALESCE(bet_time, created_at) > NOW() - make_interval(hours => $4)) AS open_live_bets,
    EXISTS (
      SELECT 1 FROM provider_transactions d
       WHERE d.user_id = $1 AND d.provider = 'panda_sports' AND d.type = 'debit'
         AND d.round_id IS NOT NULL AND d.status = 'completed'
         AND d.created_at > NOW() - make_interval(hours => $5)
         AND NOT EXISTS (SELECT 1 FROM provider_transactions c
                          WHERE c.provider = d.provider AND c.round_id = d.round_id AND c.user_id = d.user_id
                            AND c.type = 'credit')
    ) AS open_sports_tickets,
    EXISTS (SELECT 1 FROM live_wallet_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review')) AS live_in_flight,
    EXISTS (SELECT 1 FROM dbg_transfers WHERE user_id = $1 AND status IN ('pending','unknown','manual_review')) AS dbg_in_flight,
    GREATEST(
      COALESCE((SELECT MAX(created_at) FROM bets WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM accumulators WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM coin_transactions WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM provider_transactions WHERE user_id = $1), 'epoch'::timestamptz),
      COALESCE((SELECT MAX(started_at) FROM game_rounds WHERE user_id = $1), 'epoch'::timestamp)::timestamptz,
      COALESCE((SELECT MAX(created_at) FROM turnover_events WHERE user_id = $1), 'epoch'::timestamp)::timestamptz
    ) > NOW() - make_interval(mins => $2) AS recent_activity`;

const BUSY_KEYS = ['pending_bets', 'pending_accas', 'open_rounds', 'open_dbg_bets', 'open_live_bets',
  'open_sports_tickets', 'live_in_flight', 'dbg_in_flight', 'recent_activity'];

/** লোকাল শর্তে আটকে থাকলে প্রথম কারণটা ফেরত দেয়, নইলে null। */
async function localBusyReason(db, userId, cfg) {
  const r = await db.query(BUSY_SQL, [userId, cfg.quietMinutes, CRASH_ROUND_OPEN_HOURS, STALE_RECORD_HOURS, SEAMLESS_TICKET_OPEN_HOURS]);
  const row = r.rows[0] || {};
  return BUSY_KEYS.find((k) => row[k]) || null;
}

/**
 * ট্রান্সফার-ওয়ালেট (DB Live, DB Gaming transfer মোড): মেইন ব্যালেন্স ০ মানে টাকা হয়তো গেমের ওয়ালেটে।
 * প্রোভাইডার থেকে ব্যালেন্স জিজ্ঞেস করা হয়; জানা না গেলে held (fail-closed)। HTTP কল, তাই transaction-এর বাইরে।
 * @returns {Promise<string|null>} আটকানোর কারণ, বা null
 */
async function walletHoldReason(userId, threshold, deps = {}) {
  const liveHold = deps.liveCasinoHold || require('./liveCasinoWallet').liveCasinoHold;
  const live = await liveHold(userId, threshold).catch(() => ({ held: true }));
  if (live.held) return 'live_casino_wallet';

  const accounts = (await pool.query(
    `SELECT a.* FROM dbg_accounts a
      WHERE a.user_id = $1 AND a.provider_created = true
        AND EXISTS (SELECT 1 FROM dbg_transfers t WHERE t.user_id = a.user_id AND t.provider = a.provider
                     AND t.direction = 'in' AND t.status = 'success')`,
    [userId]
  )).rows;
  if (!accounts.length) return null;
  const { readConfig } = deps.dbgConfig || require('./dbGaming/config');
  const wallet = deps.dbgWallet || require('./dbGaming/wallet');
  for (const a of accounts) {
    let cfg;
    try { cfg = readConfig(a.provider); } catch (_) { return 'dbg_wallet_unknown'; }
    if (cfg.walletMode !== 'transfer') continue; // single wallet: টাকা আমাদের কাছেই থাকে
    try {
      const raw = await wallet.providerBalance(a.provider, a, { cfg });
      if (wallet.fromProvider(raw, cfg) >= threshold) return 'dbg_wallet';
    } catch (_) {
      return 'dbg_wallet_unknown';
    }
  }
  return null;
}

/** একজন ইউজার: সব শর্ত মিললে active টার্নওভার বাতিল। ফলাফল: { outcome, entries? } */
async function resetUser(userId, cfg, deps = {}) {
  // প্রথমে সস্তা লোকাল যাচাই — খোলা বাজি থাকলে প্রোভাইডারকে জিজ্ঞেস করারই দরকার নেই
  const early = await localBusyReason(pool, userId, cfg);
  if (early) return { outcome: early };
  const hold = await walletHoldReason(userId, cfg.balance, deps);
  if (hold) return { outcome: hold };

  const client = await pool.connect();
  try {
    await client.query('BEGIN');
    const u = await client.query('SELECT coins FROM users WHERE id = $1 FOR UPDATE', [userId]);
    if (!u.rows[0] || Number(u.rows[0].coins || 0) >= cfg.balance) {
      await client.query('ROLLBACK'); return { outcome: 'has_balance' };
    }
    // লকের ভেতরে আবার: এর মধ্যে নতুন বাজি/ডিপোজিট হলে রিসেট নয়
    const busy = await localBusyReason(client, userId, cfg);
    if (busy) { await client.query('ROLLBACK'); return { outcome: busy }; }

    const upd = await client.query(
      `UPDATE deposit_turnovers
          SET status = 'forfeited', reset_reason = 'low_balance', updated_at = NOW()
        WHERE user_id = $1 AND status = 'active'
        RETURNING id, required, sports_done, casino_done`,
      [userId]
    );
    if (!upd.rows.length) { await client.query('ROLLBACK'); return { outcome: 'none_active' }; }
    const left = upd.rows.reduce((s, r) => s + Math.max(0, Number(r.required || 0) - Number(r.sports_done || 0) - Number(r.casino_done || 0)), 0);
    await client.query(
      `INSERT INTO activity_logs (user_id, action_type, details) VALUES ($1, 'turnover_low_balance_reset', $2)`,
      [userId, JSON.stringify({
        entries: upd.rows.map((r) => r.id), remaining: Math.round(left * 100) / 100,
        balance: Number(u.rows[0].coins || 0), threshold: cfg.balance
      })]
    );
    await client.query('COMMIT');
    return { outcome: 'reset', entries: upd.rows.length };
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    console.error('turnover low-balance reset error:', e.message);
    return { outcome: 'error' };
  } finally {
    client.release();
  }
}

/** শিডিউলার থেকে: active টার্নওভার আছে আর ব্যালেন্স সীমার নিচে এমন ইউজার। */
async function resetLowBalanceTurnovers({ limit = 200, deps = {} } = {}) {
  const cfg = await loadResetConfig();
  if (!(cfg.balance > 0)) return { disabled: true, scanned: 0, reset: 0, tally: {} };
  const r = await pool.query(
    `SELECT DISTINCT d.user_id FROM deposit_turnovers d JOIN users u ON u.id = d.user_id
      WHERE d.status = 'active' AND COALESCE(u.coins, 0) < $1
      ORDER BY d.user_id LIMIT $2`,
    [cfg.balance, limit]
  );
  const tally = {};
  let reset = 0;
  for (const { user_id: userId } of r.rows) {
    const o = await resetUser(userId, cfg, deps);
    tally[o.outcome] = (tally[o.outcome] || 0) + 1;
    if (o.outcome === 'reset') reset++;
  }
  return { scanned: r.rows.length, reset, tally };
}

module.exports = { resetLowBalanceTurnovers, resetUser, walletHoldReason, loadResetConfig, DEFAULTS, BUSY_KEYS };
