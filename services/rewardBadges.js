// services/rewardBadges.js
// প্রমোশন/রিওয়ার্ড পেজ ও সদস্য সেন্টারের ব্যাজের জন্য: কোন পুরস্কার এখন ক্লেইম করা যায় তার সংখ্যা।
// শুধু বিদ্যমান শুধু-পড়া status ফাংশন ও SELECT ব্যবহার করে — কিছুই লেখে না, ক্লেইম-লজিক ছোঁয় না।

const { canSpin } = require('./wheel');
const { getRewardStatus } = require('./redpacket');
const { getAllFreeBets } = require('./freebet');
const { getMissions } = require('./missions');
const { getCashbackStatus } = require('./cashback');
const { getWeeklyStatus, getMonthlyStatus } = require('./periodicReward');
const { getLoyalty } = require('./loyalty');
const { getTodayReward } = require('./dailyReward');
const { getBadges } = require('./badges');
const { pool } = require('../db');
const { hasApprovedDeposit } = require('./depositGate');

async function safe(fn, fallback) {
  try { return await fn(); } catch (e) { console.error('rewardBadges item error:', e.message); return fallback; }
}

async function getRewardBadges(userId) {
  const hasDep = await safe(() => hasApprovedDeposit(userId), false);

  const [spin, daily, freeBets, missions, cashback, weekly, monthly, loyalty, sports, badges, ready] = await Promise.all([
    safe(() => canSpin(userId), null),
    safe(() => getRewardStatus(userId), null),
    safe(() => getAllFreeBets(userId), []),
    safe(() => getMissions(userId), { daily: [], weekly: [], special: [] }),
    safe(() => getCashbackStatus(userId), null),
    safe(() => getWeeklyStatus(userId), null),
    safe(() => getMonthlyStatus(userId), null),
    safe(() => getLoyalty(userId), null),
    safe(() => getTodayReward(userId), null),
    safe(() => getBadges(userId), []),
    safe(async () => (await pool.query(
      `SELECT (SELECT COUNT(*) FROM streak_bonuses WHERE user_id = $1 AND claimed_at IS NULL)::int AS streak,
              (SELECT COUNT(*) FROM vip_scratch_cards WHERE user_id = $1 AND claimed_at IS NULL)::int AS vip`, [userId])).rows[0], { streak: 0, vip: 0 })
  ]);

  const items = {
    luckyWheel: spin && spin.canSpin ? 1 : 0,
    goldenEgg: daily && !daily.goldenEgg.claimed && !daily.goldenEgg.locked ? 1 : 0,
    redPacket: daily && !daily.redPacket.claimed && !daily.redPacket.locked ? 1 : 0,
    freeBet: (freeBets || []).filter((f) => f.status === 'active').length,
    // মিশন ক্লেইমে approved ডিপোজিট লাগে — নইলে ব্যাজ ভুলভাবে জ্বলবে
    missions: hasDep
      ? ['daily', 'weekly', 'special'].reduce((n, k) => n + ((missions && missions[k]) || []).filter((m) => m.done && !m.claimed).length, 0)
      : 0,
    cashback: cashback ? Object.values(cashback.byCategory || {}).filter((c) => c.available).length : 0,
    periodic: hasDep ? ((weekly && weekly.available ? 1 : 0) + (monthly && monthly.available ? 1 : 0)) : 0,
    loyalty: loyalty && loyalty.points >= loyalty.minRedeem ? 1 : 0,
    sportsTurnover: hasDep && sports && sports.currentTier && !sports.claimed ? 1 : 0,
    badges: hasDep ? (badges || []).filter((b) => b.claimable).length : 0,
    streak: hasDep ? ready.streak : 0,
    vipCard: hasDep ? ready.vip : 0
  };
  const total = Object.values(items).reduce((a, b) => a + b, 0);
  return { items, total };
}

// ১০ সেকেন্ডের ইন-প্রসেস ক্যাশ (প্রতি ইউজার; Redis না থাকলেও কাজ করে; সর্বোচ্চ ২০০০ এন্ট্রি)
const TTL_MS = 10 * 1000;
const MAX_ENTRIES = 2000;
const memo = new Map();

async function getRewardBadgesCached(userId) {
  const now = Date.now();
  const hit = memo.get(userId);
  if (hit && hit.exp > now) return hit.data;
  const data = await getRewardBadges(userId);
  if (memo.size >= MAX_ENTRIES) {
    for (const [k, v] of memo) { if (v.exp <= now) memo.delete(k); }
    if (memo.size >= MAX_ENTRIES) memo.delete(memo.keys().next().value);
  }
  memo.set(userId, { exp: now + TTL_MS, data });
  return data;
}

/** কিছু ক্লেম হলে পুরনো সংখ্যা আর দেখানো হয় না */
const forgetRewardBadges = (userId) => { memo.delete(userId); };

module.exports = { getRewardBadges, getRewardBadgesCached, forgetRewardBadges };
