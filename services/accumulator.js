// services/accumulator.js
// অ্যাকুমুলেটর (পার্লে) — একসাথে একাধিক সিলেকশন, সব জিতলে অডস গুণ হয়ে বড় পেআউট।
// ৩+ সিলেকশনে Boost (বাড়তি %) অডসের সাথে যোগ হয়।

const { pool } = require('../db');
const { matchBlock, maxWinExceeded, startedSql, MATCH_COLUMNS, BETTING_CLOSED_MATCH_STATUSES } = require('./bettingGuard');
const { addTurnover } = require('./turnover');
const { t } = require('../utils/i18n');
const { getSetting } = require('./settings');
const { resolveOdd, isRunnerSuspended } = require('./oddsResolver');

const MIN_STAKE = 10;
const MAX_SELECTIONS = 12;

// সিলেকশন সংখ্যা অনুযায়ী Boost শতাংশ
function boostFor(count) {
  if (count >= 5) return 30;
  if (count === 4) return 20;
  if (count === 3) return 10;
  return 0; // ১-২ সিলেকশনে বুস্ট নেই
}

// মোট অডস, বুস্ট ও সম্ভাব্য জয় — বসানোর সময় আর লেগ বাতিলের পরে একই সূত্র
function price(stake, odds) {
  const boost = boostFor(odds.length);
  const totalOdd = parseFloat(odds.reduce((a, o) => a * Number(o), 1).toFixed(2));
  return { totalOdd, boost, potentialWin: Math.floor(Number(stake) * totalOdd * (1 + boost / 100) + 1e-6) };
}

// অ্যাকুমুলেটর বাজি স্থাপন
// selections = [{ match_id, market_id, market_name, runner, odd }, ...]
// clientRef: একই স্লিপ দুবার এলে (ডাবল ক্লিক, নেটওয়ার্ক রিট্রাই) দ্বিতীয়বার টাকা কাটে না
async function placeAccumulator(userId, stake, selections, lang = 'bn', clientRef = null, retried = false) {
  if (typeof stake === 'string' && /^\d+$/.test(stake.trim())) stake = Number(stake);
  if (!Number.isSafeInteger(stake) || stake < MIN_STAKE) {
    return { success: false, message: t(lang, 'accumulator_min_stake').replace('{value}', MIN_STAKE) };
  }
  // সর্বোচ্চ স্টেক — routes/games.js ও routes//:id/bet একই max_bet সেটিং মানে,
  // কিন্তু অ্যাকুমুলেটরে কোনো ঊর্ধ্বসীমা ছিল না, তাই এই পথে সীমা পুরোপুরি এড়ানো যেত।
  const maxBetRaw = Number(await getSetting('max_bet'));
  const maxBet = Number.isFinite(maxBetRaw) && maxBetRaw > 0 ? maxBetRaw : 50000;
  if (stake > maxBet) {
    return { success: false, message: t(lang, 'bet_max_amount').replace('{value}', maxBet) };
  }
  if (!Array.isArray(selections) || selections.length < 2) {
    return { success: false, message: t(lang, 'accumulator_min_selections') };
  }
  if (selections.length > MAX_SELECTIONS) {
    return { success: false, message: t(lang, 'accumulator_max_selections').replace('{value}', MAX_SELECTIONS) };
  }

  // ডুপ্লিকেট ম্যাচ চেক (একই ম্যাচে দুই সিলেকশন নয়)
  const matchIds = selections.map(s => Number(s && s.match_id));
  const marketIds = selections.map(s => Number(s && s.market_id));
  if (matchIds.some((n) => !Number.isSafeInteger(n) || n <= 0) ||
      marketIds.some((n) => !Number.isSafeInteger(n) || n <= 0) ||
      new Set(matchIds).size !== matchIds.length ||
      new Set(marketIds).size !== marketIds.length) {
    return { success: false, message: t(lang, 'accumulator_duplicate_match') };
  }

  const client = await pool.connect();
  try {
    await client.query('BEGIN');

    if (clientRef) {
      const dup = (await client.query(
        'SELECT id, total_odd, boost_percent, potential_win FROM accumulators WHERE user_id = $1 AND client_ref = $2', [userId, clientRef])).rows[0];
      if (dup) {
        await client.query('ROLLBACK');
        return { success: true, duplicate: true, accaId: dup.id, totalOdd: Number(dup.total_odd), boost: Number(dup.boost_percent),
          potentialWin: Number(dup.potential_win), message: t(lang, 'accumulator_bet_placed').replace('{value}', Number(dup.potential_win)) };
      }
    }

    // একক বাজির মতোই লকের ক্রম: matches → markets, id ধরে সাজানো। অ্যাডমিন/ফিড সাসপেন্ড বা সেটেল করলে সেটা
    // এই বাজির আগে নয় পরে পড়ে, মাঝখানে নয়।
    const matchRows = new Map((await client.query(
      `SELECT ${MATCH_COLUMNS} FROM matches WHERE id = ANY($1::int[]) ORDER BY id FOR SHARE`, [matchIds])).rows.map((r) => [r.id, r]));
    const marketRows = new Map((await client.query(
      `SELECT id, match_id, type, name, odds, status, depth, market_key, runner_status FROM markets
        WHERE id = ANY($1::int[]) ORDER BY id FOR SHARE`, [marketIds])).rows.map((r) => [r.id, r]));

    // প্রতিটা মার্কেট যাচাই + অডস সার্ভার থেকে নেওয়া (ক্লায়েন্টের পাঠানো অডস বিশ্বাস নয়)
    const verified = [];
    for (const sel of selections) {
      const market = marketRows.get(Number(sel.market_id));
      const match = matchRows.get(Number(sel.match_id));
      if (!market || !match || market.status !== 'open' || Number(market.match_id) !== Number(sel.match_id)) {
        await client.query('ROLLBACK');
        return { success: false, message: t(lang, 'accumulator_market_closed') };
      }
      const block = await matchBlock(match);
      if (block) {
        await client.query('ROLLBACK');
        return { success: false, code: block.code, ...(block.suspended ? { suspended: true } : {}),
          message: t(lang, block.code === 'MATCH_CLOSED' ? 'accumulator_market_closed' : block.key) };
      }
      // অডস পুরোপুরি সার্ভার থেকে। আগে market.odds-এ রানার না থাকলে ক্লায়েন্টের
      // পাঠানো sel.odd fallback হিসেবে ব্যবহৃত হতো — potential_win সেখান থেকেই
      // হিসাব হয়, তাই ইচ্ছেমতো বড় odd পাঠিয়ে পেআউট বাড়ানো যেত।
      if (isRunnerSuspended(market, sel.runner)) {
        await client.query('ROLLBACK');
        return { success: false, code: 'RUNNER_SUSPENDED', message: t(lang, 'accumulator_market_closed') };
      }
      const odd = resolveOdd(market, sel.runner);
      if (odd === null) {
        await client.query('ROLLBACK');
        return { success: false, message: t(lang, 'accumulator_invalid_odds') };
      }
      verified.push({
        match_id: market.match_id,
        market_id: market.id,
        market_name: market.name,
        runner: sel.runner || null,
        odd
      });
    }

    const { totalOdd, boost, potentialWin } = price(stake, verified.map((v) => v.odd));

    const winLimit = await maxWinExceeded(client, potentialWin);
    if (winLimit !== null) {
      await client.query('ROLLBACK');
      return { success: false, code: 'MAX_WIN', message: t(lang, 'bet_max_win').replace('{value}', winLimit) };
    }

    const dayLimit = await require('./betLimits').dailyBetLimitHit(client, userId);
    if (dayLimit !== null) {
      await client.query('ROLLBACK');
      return { success: false, code: 'DAILY_BET_LIMIT', message: t(lang, 'bet_daily_limit').replace('{value}', dayLimit) };
    }

    // ব্যালেন্স কাটা
    const upd = await client.query(
      `UPDATE users SET coins = coins - $1 WHERE id = $2 AND coins >= $1 RETURNING coins`,
      [stake, userId]
    );
    if (upd.rowCount === 0) {
      await client.query('ROLLBACK');
      return { success: false, message: t(lang, 'common_insufficient_coins') };
    }

    // acca তৈরি
    const acca = await client.query(
      `INSERT INTO accumulators (user_id, stake, total_odd, boost_percent, potential_win, selection_count, status, client_ref)
       VALUES ($1, $2, $3, $4, $5, $6, 'pending', $7) RETURNING id`,
      [userId, stake, totalOdd, boost, potentialWin, verified.length, clientRef]
    );
    const accaId = acca.rows[0].id;

    for (const v of verified) {
      await client.query(
        `INSERT INTO accumulator_selections (acca_id, match_id, market_id, market_name, runner, odd)
         VALUES ($1, $2, $3, $4, $5, $6)`,
        [accaId, v.match_id, v.market_id, v.market_name, v.runner, v.odd]
      );
    }

    await client.query(
      `INSERT INTO coin_transactions (user_id, amount, type, description)
       VALUES ($1, $2, 'accumulator', $3)`,
      [userId, -stake, `অ্যাকুমুলেটর বাজি (${verified.length} সিলেকশন)`]
    );

    // Turnover V2: acca settle হলে (resolveAcca) গোনা হয়।
    await client.query('COMMIT');

    // ক্যাশব্যাক, VIP, মিশন, পয়েন্ট — প্রতিটা ঠিক একবার (effect_log), বাতিল হলে ফেরত (services/queueHandlers.js)
    runEffects({ accaId, userId, stake });

    return {
      success: true,
      accaId,
      totalOdd,
      boost,
      potentialWin,
      message: t(lang, 'accumulator_bet_placed').replace('{value}', potentialWin)
    };
  } catch (e) {
    await client.query('ROLLBACK').catch(() => {});
    if (!(e.code === '23505' && clientRef && !retried)) {
      console.error('placeAccumulator error:', e.message);
      return { success: false, message: t(lang, 'common_server_error') };
    }
  } finally {
    client.release();
  }
  // একই স্লিপ একসাথে দুবার এসেছিল: প্রথমটা বসে গেছে, সেটাই ফেরত
  return placeAccumulator(userId, stake, selections, lang, clientRef, true);
}

// ইউজারের অ্যাকুমুলেটর তালিকা (সিলেকশন সহ)
async function getUserAccumulators(userId) {
  const accas = (await pool.query(
    `SELECT id, stake, total_odd, boost_percent, potential_win, selection_count, status, settled_at, created_at FROM accumulators WHERE user_id = $1 ORDER BY created_at DESC LIMIT 30`,
    [userId]
  )).rows;

  for (const a of accas) {
    a.selections = (await pool.query(
      `SELECT id, match_id, market_id, market_name, runner, odd, status FROM accumulator_selections WHERE acca_id = $1 ORDER BY id ASC`,
      [a.id]
    )).rows;
  }
  return accas;
}

// ওপেন ম্যাচ ও মার্কেট (অ্যাকুমুলেটর তৈরিতে দেখানোর জন্য)
async function getOpenMarkets() {
  const rows = (await pool.query(
    `SELECT mk.id AS market_id, mk.name AS market_name, mk.type, mk.odds, mk.depth, mk.runner_status,
            m.id AS match_id, m.title, m.team_a, m.team_b, m.sport
     FROM markets mk
     JOIN matches m ON mk.match_id = m.id
     WHERE mk.status = 'open' AND NOT COALESCE(${startedSql('m.')}, false)
       AND LOWER(COALESCE(m.status, '')) <> ALL($1::text[])
     ORDER BY m.start_time ASC NULLS LAST, m.id DESC
     LIMIT 60`, [[...BETTING_CLOSED_MATCH_STATUSES]]
  )).rows;

  // ম্যাচ অনুযায়ী গ্রুপ
  const matchesMap = {};
  for (const r of rows) {
    // শুধু যেগুলোতে সত্যিই বাজি নেওয়া যাবে
    const odds = Object.fromEntries(Object.entries(r.odds && typeof r.odds === 'object' ? r.odds : {})
      .filter(([k]) => !isRunnerSuspended(r, k) && resolveOdd(r, k) !== null));
    if (!Object.keys(odds).length) continue;
    if (!matchesMap[r.match_id]) {
      matchesMap[r.match_id] = {
        match_id: r.match_id,
        title: r.title || `${r.team_a || 'Team A'} vs ${r.team_b || 'Team B'}`,
        sport: r.sport,
        markets: []
      };
    }
    matchesMap[r.match_id].markets.push({
      market_id: r.market_id,
      market_name: r.market_name,
      odds
    });
  }
  return Object.values(matchesMap);
}

function runEffects(payload) {
  const queue = require('./queue');
  (async () => {
    if (await queue.hasLiveQueueWorker() && await queue.enqueue('acca_bet_effects', payload)) return;
    try {
      await require('./queueHandlers').runAccaBetEffects(payload);
    } catch (e) {
      console.error('acca effects (inline):', e.message);
      await queue.enqueue('acca_bet_effects', payload);
    }
  })().catch((e) => console.error('acca effects:', e.message));
}

const notify = async (client, userId, title, message, type) => ({
  userId,
  row: (await client.query('INSERT INTO notifications (user_id, title, message, type) VALUES ($1,$2,$3,$4) RETURNING *', [userId, title, message, type])).rows[0]
});

/**
 * লেগ বদলানোর পরে একটা অ্যাকুমুলেটর নিষ্পত্তি (খোলা লেগ বাকি থাকলে শুধু দাম হালনাগাদ)।
 *   একটা লেগ হারলেই হার; বাতিল লেগ বাদ দিয়ে বাকিগুলোর অডসে আবার হিসাব; সব লেগ বাতিল হলে পুরো স্টেক ফেরত।
 * @returns {Promise<{notif:object|null, refunded:number}>}
 */
async function resolveAcca(client, accaId) {
  const acca = (await client.query("SELECT * FROM accumulators WHERE id = $1 AND status = 'pending' FOR UPDATE", [accaId])).rows[0];
  if (!acca) return { notif: null, refunded: 0 };
  const all = (await client.query('SELECT status, odd FROM accumulator_selections WHERE acca_id = $1', [accaId])).rows;
  const live = all.filter((x) => x.status !== 'void');
  const close = (status) => client.query('UPDATE accumulators SET status = $2, settled_at = NOW() WHERE id = $1', [accaId, status]);
  const ledger = (amount, type, description) => client.query(
    'INSERT INTO coin_transactions (user_id, amount, type, description) VALUES ($1,$2,$3,$4)', [acca.user_id, amount, type, description]);
  const credit = (amount) => client.query('UPDATE users SET coins = coins + $1 WHERE id = $2', [amount, acca.user_id]);

  if (!live.length) {
    const stake = Number(acca.stake);
    await close('void');
    await credit(stake);
    await ledger(stake, 'accumulator_void', 'অ্যাকুমুলেটর বাতিল — স্টেক ফেরত');
    // গোনা হয়ে থাকলে VIP, পয়েন্ট, মিশন, ক্যাশব্যাক থেকে ফেরত; হ্যান্ডলার আসলেই বাতিল কি না দেখে নেয়
    await require('./queue').enqueue('acca_bet_reversal', { accaId }, { delaySeconds: 30 });
    return { refunded: stake, notif: await notify(client, acca.user_id, 'অ্যাকুমুলেটর বাতিল', `আপনার অ্যাকুমুলেটর বাতিল হয়েছে — ${stake} টাকা ফেরত দেওয়া হয়েছে।`, 'info') };
  }

  let totalOdd = acca.total_odd;
  let payout = acca.potential_win;
  if (live.length < all.length) {
    const p = price(acca.stake, live.map((x) => x.odd));
    totalOdd = p.totalOdd; payout = p.potentialWin;
    await client.query('UPDATE accumulators SET total_odd = $2, boost_percent = $3, potential_win = $4 WHERE id = $1', [accaId, totalOdd, p.boost, payout]);
  }
  const lost = live.some((x) => x.status === 'lost');
  if (!lost && live.some((x) => x.status === 'pending')) return { notif: null, refunded: 0 };

  // Turnover V2: জিতুক বা হারুক, যোগ্য acca-র স্টেক টার্নওভারে গোনা হয় (total odds-এ min odds যাচাই)।
  await close(lost ? 'lost' : 'won');
  await addTurnover(client, acca.user_id, 'sports', acca.stake, { ref: `acca:${accaId}`, odds: totalOdd, placedAt: acca.created_at });
  if (lost) return { refunded: 0, notif: await notify(client, acca.user_id, 'অ্যাকুমুলেটর', 'দুঃখিত, আপনার অ্যাকুমুলেটর বাজিটি হেরে গেছে।', 'error') };
  await credit(payout);
  await ledger(payout, 'accumulator_win', 'অ্যাকুমুলেটর জয়');
  return { refunded: 0, notif: await notify(client, acca.user_id, 'অ্যাকুমুলেটর জয়!', `অভিনন্দন! আপনি অ্যাকুমুলেটরে ${payout} টাকা জিতেছেন!`, 'success') };
}

async function resolveLegs(client, marketId, statusOf) {
  const sels = (await client.query(
    `SELECT id, acca_id, runner FROM accumulator_selections WHERE market_id = $1 AND status = 'pending' ORDER BY acca_id, id FOR UPDATE`, [marketId])).rows;
  for (const sel of sels) await client.query('UPDATE accumulator_selections SET status = $1 WHERE id = $2', [statusOf(sel), sel.id]);
  const notifs = []; let refunded = 0; let voided = 0;
  for (const accaId of new Set(sels.map((s) => s.acca_id))) {
    const r = await resolveAcca(client, accaId);
    if (r.notif) notifs.push(r.notif);
    if (r.refunded) { refunded += r.refunded; voided += 1; }
  }
  return { notifs, refunded, voided };
}

// মার্কেট settle হলে — ওই মার্কেটের acca সিলেকশন won/lost, তারপর প্রভাবিত acca নিষ্পত্তি
// একই DB ট্রানজ্যাকশন client দিয়ে ডাকা হয় (admin settle রুট থেকে)। ফেরত: {userId, row} নোটিফিকেশনের অ্যারে।
async function settleSelectionsForMarket(client, marketId, winningRunner) {
  return (await resolveLegs(client, marketId, (sel) => (String(sel.runner) === String(winningRunner) ? 'won' : 'lost'))).notifs;
}

/** মার্কেট/ম্যাচ বাতিল: ওই লেগ বাদ পড়ে। @returns {{notifs, refunded, voided}} */
const voidSelectionsForMarket = (client, marketId) => resolveLegs(client, marketId, () => 'void');

module.exports = { placeAccumulator, getUserAccumulators, getOpenMarkets, boostFor, MIN_STAKE, settleSelectionsForMarket, voidSelectionsForMarket };
