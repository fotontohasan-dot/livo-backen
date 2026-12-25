// services/queueHandlers.js
// প্রতিটা জব টাইপের জন্য প্রকৃত কাজ করার হ্যান্ডলার এখানে রেজিস্টার করা হয়।
// app.js বুট হওয়ার সময় একবার require('./services/queueHandlers') করলেই সব হ্যান্ডলার রেজিস্টার হয়ে যায়।

const { pool } = require('../db');
const queue = require('./queue');
const emailService = require('./email');
const { notifyTelegram } = require('./telegramNotify');

// ==================== EMAIL (OTP, ভেরিফিকেশন, পাসওয়ার্ড রিসেট — সব একই 'email' টাইপে, payload.kind দিয়ে আলাদা) ====================
queue.registerHandler('email', async (payload) => {
  const { kind, to } = payload;
  if (!to) throw new Error('email job payload-এ "to" নেই');

  switch (kind) {
    case 'otp':
      await emailService.sendOTP(to, payload.otp);
      break;
    case 'password_reset':
      await emailService.sendPasswordReset(to, payload.resetUrl, payload.ttlMinutes);
      break;
    case 'verification':
      await emailService.sendVerificationEmail(to, payload.verifyUrl);
      break;
    case 'new_device':
      await emailService.sendNewDeviceAlert(to, {
        username: payload.username,
        deviceName: payload.deviceName,
        ip: payload.ip,
        location: payload.location,
        time: payload.time
      });
      break;
    default:
      throw new Error(`অজানা email job kind: "${kind}"`);
  }
});

// ==================== NOTIFICATION (in-app notifications টেবিলে ইনসার্ট + Telegram) ====================
// আগে userIds-এর জন্য একটা লুপে আলাদা আলাদা INSERT চলত। জব ব্যর্থ হলে (queue.js পুরো জবটাই
// রিট্রাই করে, সর্বোচ্চ ৩ বার) লুপের মাঝপথে-ব্যর্থ হওয়া অংশ retry-তে আবার ইনসার্ট হতো —
// আগেই সফলভাবে insert হওয়া userId-গুলোর জন্য ডুপ্লিকেট নোটিফিকেশন রো তৈরি হতো। এখন একটাই
// atomic multi-row INSERT (UNNEST), তাই আংশিক-সম্পন্ন অবস্থা সম্ভবই না — হয় সবগুলো insert
// হয়, নাহলে একটাও না। Telegram পাঠানো ব্যর্থ হলেও (ইনসার্ট ইতিমধ্যে সফল হয়ে থাকলে) পুরো জব
// রিট্রাই করা হয় না — শুধু লগ হয়, নাহলে retry-তে আগের ইনসার্টগুলো আবার ডুপ্লিকেট হতো।
queue.registerHandler('notification', async (payload) => {
  const { userIds, title, message, telegramText, telegramCategory } = payload;
  if (Array.isArray(userIds) && userIds.length) {
    await pool.query(
      `INSERT INTO notifications (user_id, title, message, type)
       SELECT uid, $2, $3, 'info' FROM UNNEST($1::int[]) AS uid`,
      [userIds, title, message]
    );
  }
  if (telegramText) {
    await notifyTelegram(telegramText, { category: telegramCategory }).catch(e => console.error('notification job telegram error:', e.message));
  }
});

// ==================== AUDIT LOG (admin_logs টেবিলে ইনসার্ট) ====================
queue.registerHandler('audit_log', async (payload) => {
  const { adminId, adminUsername, actionType, details, ip } = payload;
  await pool.query(
    `INSERT INTO admin_logs (admin_id, admin_username, action_type, details, ip_address) VALUES ($1,$2,$3,$4,$5)`,
    [adminId || null, adminUsername || 'SYSTEM', actionType, details, ip || null]
  );
});

// ==================== API LOG (api_usage_logs টেবিলে ইনসার্ট) ====================
queue.registerHandler('api_log', async (payload) => {
  const { apiKeyId, userId, ip, endpoint, method, statusCode, responseTimeMs, userAgent } = payload;
  await pool.query(
    `INSERT INTO api_usage_logs
     (api_key_id, user_id, ip, endpoint, method, status_code, response_time_ms, user_agent)
     VALUES ($1, $2, $3, $4, $5, $6, $7, $8)`,
    [apiKeyId || null, userId || null, ip || null, (endpoint || '').slice(0, 500), method || 'GET', statusCode || 200, responseTimeMs || 0, userAgent || null]
  );
});

// ==================== FRAUD SCAN (রেজিস্ট্রেশন/লগইন/ট্রানজ্যাকশন-এর ফ্রড ইভালুয়েশন ব্যাকগ্রাউন্ডে চালায়) ====================
queue.registerHandler('fraud_scan', async (payload) => {
  const fraudDetection = require('./fraudDetection'); // circular-require এড়াতে lazy require
  const { kind } = payload;
  switch (kind) {
    case 'registration':
      await fraudDetection.evaluateRegistration(payload.userId, payload.args);
      break;
    case 'login':
      await fraudDetection.evaluateLogin(payload.userId, payload.args);
      break;
    case 'failed_login':
      await fraudDetection.evaluateFailedLogin(payload.identifier, payload.userId, payload.ip, payload.userAgent);
      break;
    case 'transaction':
      await fraudDetection.evaluateTransaction(payload.userId, payload.txType, payload.args);
      break;
    default:
      throw new Error(`অজানা fraud_scan job kind: "${kind}"`);
  }
});

// ==================== PROVIDER WALLET EFFECTS ====================
// PHASE 2: প্রোভাইডার ওয়ালেট কলব্যাকের (bet/win) পার্শ্ব-প্রতিক্রিয়া।
//
// আগে এই কলগুলো routes/games.js-এ ইনলাইনে ছিল — `.catch(console.error)` দিয়ে
// fire-and-forget। প্রোভাইডার ওয়ালেটে সেটা চলে না: এন্ডপয়েন্টগুলোকে ২০০ms-এর
// নিচে থাকতে হয়, আর fire-and-forget কাজ ব্যর্থ হলে নীরবে হারিয়ে যেত (কোনো
// রিট্রাই নেই, কোনো দৃশ্যমানতা নেই)। কিউতে আনায় দুটোই ঠিক হলো — রেসপন্স আর
// ব্লক হয় না, আর ব্যর্থ হলে queue নিজেই রিট্রাই করে ও DLQ-তে দেখা যায়।
//
// এখানে users.coins বদলানো হয় না (ব্যালেন্সের একমাত্র পথ services/wallet/index.js, যা আগেই commit)।
// কিন্তু ক্যাশব্যাক, কমিশন, পয়েন্ট ইত্যাদি পরে টাকায় রূপ নেয়, আর টার্নওভার উইথড্র লক খোলে —
// তাই দুবার গুনলে টাকার হিসাবে প্রভাব পড়ে। প্রতিটি ধাপ effect_log দিয়ে ঠিক একবার
// (services/effectOnce.js); ref = প্রোভাইডার tx id, না থাকলে job id (রিট্রাইয়ে একই থাকে)।
queue.registerHandler('provider_wallet_effects', (payload, job) => runProviderWalletEffects(payload, job));

// ক্যাসিনো বাজির হিসাব দেরিতে (যেমন Scorpio: বাজির ২ মিনিট পর): এর মধ্যে বাজি বাতিল/রোলব্যাক হলে কিছুই
// গোনা হয় না — বাতিল বাজি টার্নওভার, VIP, ক্যাশব্যাক, কমিশন, মিশন বা পয়েন্টে যায় না।
const PT_PROVIDER = { scorpio: 'scorpio' };
queue.registerHandler('casino_bet_effects', async (payload, job) => {
  const prov = PT_PROVIDER[payload.provider];
  if (!prov || !payload.providerTxId) return;
  const r = await pool.query('SELECT status FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [prov, payload.providerTxId]);
  const row = r.rows[0];
  if (!row || ['cancelled', 'rolled_back', 'void'].includes(row.status)) return;
  return runProviderWalletEffects({ ...payload, kind: 'bet' }, job);
});

// ক্যাশব্যাকের ক্যাটাগরি (casino বনাম live): games টেবিলের category থেকে (গোনা আর ফেরত — দুই জায়গায় একই)
async function cashbackCategory({ category: given, gameId }) {
  let category = given === 'live' ? 'live' : 'casino';
  if (gameId && category !== 'live') {
    try {
      const g = await pool.query('SELECT category FROM games WHERE provider_game_id = $1 LIMIT 1', [gameId]);
      if (g.rows[0] && /live/i.test(g.rows[0].category || '')) category = 'live';
    } catch (e) { /* কলাম/সারি না থাকলে ডিফল্ট casino — নন-ব্লকিং */ }
  }
  return category;
}

// বাজির হিসাব গোনার পরে বাজি বাতিল হলে ফেরত: টার্নওভার (পূরণ হওয়া লক আবার চালু), VIP মোট টার্নওভার (লেভেল নামে না),
// সেদিনের ক্যাশব্যাকের হিসাব, মিশনের অগ্রগতি ও পয়েন্ট। আগেই নেওয়া পুরস্কার আর কমিশন ফেরত হয় না।
// হিসাব আদৌ না হয়ে থাকলে কিছুই করা হয় না। প্রতিটা ধাপ ঠিক একবার।
queue.registerHandler('casino_bet_reversal', (payload) => runCasinoBetReversal(payload));
async function runCasinoBetReversal(payload) {
  const { userId, provider, providerTxId } = payload;
  if (!provider || !userId || !providerTxId) return;
  let amt = Number(payload.amount);
  if (PT_PROVIDER[provider]) {
    const bet = (await pool.query('SELECT amount FROM provider_transactions WHERE provider = $1 AND provider_tx_id = $2', [PT_PROVIDER[provider], providerTxId])).rows[0];
    amt = Number(bet && bet.amount);
  }
  const category = await cashbackCategory(payload);
  await reverseBetEffects({ betRef: `pwe:bet:${provider}:${providerTxId}`, ref: `pwr:${provider}:${providerTxId}`, lastStep: 'points',
    userId, amt, category, turnoverRef: `casino:${provider}:${providerTxId}`, winRef: `pwe:win:${provider}:${providerTxId}`, returned: Number(payload.returned) });
}

/** বাতিল হওয়া স্পোর্টস বাজি (টার্নওভার ফল হলে গোনা হয়, তাই এখানে লাগে না) */
queue.registerHandler('sports_bet_reversal', async ({ betId }) => {
  const b = (await pool.query("SELECT user_id, CASE WHEN bet_type = 'lay' THEN liability ELSE stake END AS risk FROM bets WHERE id = $1 AND status = 'void'", [betId])).rows[0];
  if (b) await reverseBetEffects({ betRef: `bet:${betId}`, ref: `betr:${betId}`, lastStep: 'badges', userId: b.user_id, amt: Number(b.risk), category: 'sports' });
});

async function reverseBetEffects({ betRef, ref, lastStep, userId, amt, category, turnoverRef, winRef, returned }) {
  const stepsOf = async (r) => new Map((await pool.query('SELECT step, created_at FROM effect_log WHERE ref = $1', [r])).rows.map((x) => [x.step, x.created_at]));
  const steps = await stepsOf(betRef);
  if (!steps.size || !(amt > 0)) return; // গোনা হয়নি
  if (!steps.has(lastStep)) throw new Error('bet reversal: bet effects still running — retry'); // শেষ ধাপ এখনো হয়নি
  const { once } = require('./effectOnce');
  const day = (at) => require('../utils/businessTime').businessDay(new Date(at));
  const undo = async (step, fn) => { if (steps.has(step)) await once(ref, step, () => fn(day(steps.get(step)))); };
  if (turnoverRef) await undo('turnover', () => require('./turnover').reverseTurnover(userId, turnoverRef));
  await undo('daily_turnover', (d) => require('./dailyReward').reverseDailyTurnover(userId, amt, d));
  await undo('vip', () => require('./vip').reverseVipTurnover(userId, amt));
  await undo('cashback', (d) => require('./cashback').reverseBet(userId, amt, category, d));
  await undo('mission', (d) => require('./missions').reverseMissionProgress(userId, amt, d));
  await undo('points', () => require('./loyalty').reversePoints(userId, amt));
  if (winRef && returned > 0) {
    const at = (await stepsOf(winRef)).get('cashback_win');
    if (at) await once(ref, 'cashback_win', () => require('./cashback').reverseWin(userId, returned, category, day(at)));
  }
}

/** Scorpio-তে বাজি আর জয় আলাদা খবর: একটা রাউন্ডে মোট কত বাজি, কত ফেরত। রাউন্ড না থাকলে null */
async function roundResult(provider, providerTxId) {
  if (!PT_PROVIDER[provider] || !providerTxId) return null;
  const r = (await pool.query(
    `SELECT t.round_id, SUM(x.amount) FILTER (WHERE x.type = 'debit') AS staked, SUM(x.amount) FILTER (WHERE x.type = 'credit') AS won
       FROM provider_transactions t JOIN provider_transactions x
         ON x.provider = t.provider AND x.user_id = t.user_id AND x.round_id = t.round_id AND x.status = 'completed'
      WHERE t.provider = $1 AND t.provider_tx_id = $2 AND t.round_id IS NOT NULL GROUP BY t.round_id`, [PT_PROVIDER[provider], providerTxId])).rows[0];
  return r ? { id: r.round_id, won: Number(r.won) > Number(r.staked) } : null;
}

async function runProviderWalletEffects(payload, job) {
  const { kind, userId, gameId, amount, provider, providerTxId } = payload;
  if (!userId || !Number.isFinite(Number(amount))) return;
  // এজেন্ট-ইউজারের খেলা টার্নওভার, ক্যাশব্যাক, VIP, কমিশন, মিশন, পয়েন্ট, স্ট্রিক, ব্যাজ — কোথাও গোনা হয় না
  if (await require('./agents').isAgentUser(userId)) return;
  const amt = Number(amount);
  const ref = providerTxId ? `pwe:${kind}:${provider || 'p'}:${providerTxId}` : `job:${job && job.id}`;
  if (!providerTxId && !(job && job.id)) throw new Error('provider_wallet_effects: ref বানানো গেল না (tx id ও job id নেই)');
  const { once } = require('./effectOnce');

  // cashback-এর ক্যাটাগরি (casino বনাম live) আগে একটা হার্ডকোড স্লাগ-তালিকা
  // থেকে ঠিক হতো। এখন games টেবিলের category-ই একমাত্র উৎস — যেটা প্রোভাইডার
  // sync থেকে আসে, তাই নতুন লাইভ-ডিলার গেম এলে কোড বদলাতে হয় না।
  // Live Client Dock API bets (workers/dbLiveBetSync.js) are always live-dealer.
  const category = await cashbackCategory(payload);

  const { addTurnover } = require('./turnover');
  const { distributeCommission } = require('./referral');
  const { addBet, addWin } = require('./cashback');
  const { addVipTurnover } = require('./vip');
  const { updateMissionProgress } = require('./missions');
  const { addPoints } = require('./loyalty');
  const { recordGameResult } = require('./streak');
  const { checkBadges } = require('./badges');

  if (kind === 'bet') {
    // Turnover V2: Casino বেট জিতুক-হারুক গোনা হয়; addTurnover-এর নিজস্ব ref-গার্ডও থাকল।
    const turnoverRef = providerTxId ? `casino:${provider || 'p'}:${providerTxId}` : `casino:${ref}`;
    await once(ref, 'turnover', () => addTurnover(userId, 'casino', amt, { ref: turnoverRef }));
    await once(ref, 'cashback', () => addBet(userId, amt, category));
    await once(ref, 'vip', () => addVipTurnover(userId, amt));
    // DB Live (provider 'live'): referrals are paid ONLY by the 0.8% deposit-loss rule
    // (services/referralRewards.js), never per bet.
    if (provider !== 'live') await once(ref, 'commission', () => distributeCommission(userId, amt));
    await once(ref, 'mission', () => updateMissionProgress(userId, amt));
    // হারলে Scorpio আলাদা কোনো খবর দেয় না: হিসাবের সময় রাউন্ডে লাভ না থাকলে টানা জয় ভাঙে (রাউন্ডে একবার)
    const round = await roundResult(provider, providerTxId);
    if (round && !round.won) await once(`round:${provider}:${userId}:${round.id}`, 'loss', () => recordGameResult(userId, false, 0));
    await once(ref, 'points', () => addPoints(userId, amt));
  } else if (kind === 'win') {
    if (amt > 0) await once(ref, 'cashback_win', () => addWin(userId, amt, category));
    // জয় = লাভ হয়েছে। বাজির চেয়ে কম ফেরত (১০০ বাজিতে ৬০) জয় নয়
    const round = await roundResult(provider, providerTxId);
    if (!round) await once(ref, 'streak', () => recordGameResult(userId, payload.won === undefined ? amt > 0 : payload.won === true, amt));
    else if (round.won) await once(`round:${provider}:${userId}:${round.id}`, 'win', () => recordGameResult(userId, true, amt));
    await once(ref, 'badges', () => checkBadges(userId));
  } else {
    throw new Error(`অজানা provider_wallet_effects kind: "${kind}"`);
  }
}

// ==================== SPORTS BET EFFECTS ====================
// স্পোর্টস বেট COMMIT-এর পরের গৌণ হিসাব। আগে fire-and-forget ছিল — প্রসেস মরলে হারাত।
// এখন কিউতে, ref = bet:<id>, প্রতিটি ধাপ ঠিক একবার। হার/অঙ্ক অপরিবর্তিত।
async function runSportsBetEffects(payload) {
  const { betId, userId, risk } = payload;
  if (!betId || !userId || !Number.isFinite(Number(risk))) throw new Error('sports_bet_effects: betId/userId/risk নেই');
  // এজেন্ট-ইউজারের বাজি দৈনিক টার্নওভার, কমিশন, ক্যাশব্যাক, VIP, মিশন, পয়েন্ট, ব্যাজে গোনা হয় না
  if (await require('./agents').isAgentUser(userId)) return;
  if ((await pool.query("SELECT 1 FROM bets WHERE id = $1 AND status = 'void'", [betId])).rows[0]) return; // গোনার আগেই বাতিল
  const amt = Number(risk);
  const ref = `bet:${betId}`;
  const { once } = require('./effectOnce');
  const { updateDailyTurnover } = require('./dailyReward');
  const { distributeCommission } = require('./referral');
  const { addBet } = require('./cashback');
  const { addVipTurnover } = require('./vip');
  const { updateMissionProgress } = require('./missions');
  const { addPoints } = require('./loyalty');
  const { checkBadges } = require('./badges');
  await once(ref, 'daily_turnover', () => updateDailyTurnover(userId, amt));
  await once(ref, 'commission', () => distributeCommission(userId, amt));
  await once(ref, 'cashback', () => addBet(userId, amt, 'sports'));
  await once(ref, 'vip', () => addVipTurnover(userId, amt));
  await once(ref, 'mission', () => updateMissionProgress(userId, amt));
  await once(ref, 'points', () => addPoints(userId, amt));
  await once(ref, 'badges', () => checkBadges(userId));
}
queue.registerHandler('sports_bet_effects', (payload) => runSportsBetEffects(payload));

/** অ্যাকুমুলেটর বাজির গৌণ হিসাব — একক বাজির মতোই, প্রতিটা ধাপ একবার */
async function runAccaBetEffects({ accaId, userId, stake }) {
  if (!accaId || !userId || !(Number(stake) > 0)) throw new Error('acca_bet_effects: accaId/userId/stake নেই');
  if (await require('./agents').isAgentUser(userId)) return;
  if ((await pool.query("SELECT 1 FROM accumulators WHERE id = $1 AND status = 'void'", [accaId])).rows[0]) return;
  const amt = Number(stake);
  const ref = `acca:${accaId}`;
  const { once } = require('./effectOnce');
  await once(ref, 'daily_turnover', () => require('./dailyReward').updateDailyTurnover(userId, amt));
  await once(ref, 'commission', () => require('./referral').distributeCommission(userId, amt));
  await once(ref, 'cashback', () => require('./cashback').addBet(userId, amt, 'sports'));
  await once(ref, 'vip', () => require('./vip').addVipTurnover(userId, amt));
  await once(ref, 'mission', () => require('./missions').updateMissionProgress(userId, amt));
  await once(ref, 'points', () => require('./loyalty').addPoints(userId, amt));
}
queue.registerHandler('acca_bet_effects', (payload) => runAccaBetEffects(payload));

queue.registerHandler('acca_bet_reversal', async ({ accaId }) => {
  const a = (await pool.query("SELECT user_id, stake FROM accumulators WHERE id = $1 AND status = 'void'", [accaId])).rows[0];
  if (a) await reverseBetEffects({ betRef: `acca:${accaId}`, ref: `accar:${accaId}`, lastStep: 'points', userId: a.user_id, amt: Number(a.stake), category: 'sports' });
});

// ==================== TICKET ISSUE (PHASE 4) ====================
// পেমেন্ট সফল হওয়ার পর টিকেট তৈরি, QR জেনারেশন ও media store আপলোড।
// চেকআউট রেসপন্স এর জন্য অপেক্ষা করে না — QR তৈরি ও আপলোড ধীর কাজ।
//
// issueTickets() নিজে idempotent: ইতিমধ্যে ইস্যু হওয়া টিকেট আবার তৈরি করে
// না। জব রিট্রাই হলে ডুপ্লিকেট টিকেট মানেই ইনভেন্টরির চেয়ে বেশি টিকেট
// ছাড়া হয়ে যাওয়া — তাই গার্ডটা সার্ভিস লেয়ারেই, জবের উপর ভরসা করে নয়।
queue.registerHandler('ticket_issue', async (payload) => {
  const tickets = require('./tickets');
  const { orderId } = payload;
  if (!orderId) throw new Error('ticket_issue job payload-এ orderId নেই');

  const issued = await tickets.issueTickets(orderId);

  // ডেলিভারি — ইন-অ্যাপ নোটিফিকেশন। ব্যর্থ হলেও জব ব্যর্থ ধরা হয় না,
  // নাহলে রিট্রাইয়ে issueTickets আবার চলত (idempotent হলেও অপ্রয়োজনীয়)।
  try {
    const o = await pool.query(
      `SELECT o.user_id, o.order_ref, e.title FROM ticket_orders o
         JOIN ticket_events e ON e.id = o.event_id WHERE o.id = $1`, [orderId]
    );
    if (o.rows.length) {
      await pool.query(
        `INSERT INTO notifications (user_id, title, message, type) VALUES ($1,$2,$3,'info')`,
        [o.rows[0].user_id, 'টিকেট ইস্যু হয়েছে',
         `${o.rows[0].title} — অর্ডার ${o.rows[0].order_ref} (${issued.length}টি টিকেট)`]
      );
    }
  } catch (e) {
    console.error('ticket_issue notification error:', e.message);
  }
});

// require করলেই উপরের registerHandler কলগুলো চলে। runSportsBetEffects: কিউ worker না থাকলে ইনলাইনে চালাতে।
module.exports = { runSportsBetEffects, runAccaBetEffects, runProviderWalletEffects };
