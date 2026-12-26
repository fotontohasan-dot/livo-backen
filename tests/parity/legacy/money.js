// tests/parity/legacy/money.js — Rust-এ নেওয়ার আগের টাকার সূত্র, সোর্স থেকে হুবহু কপি। বদলাবেন না।

function deductible(bonus, coins) {
  const paisa = (v) => Math.floor((Number(v) || 0) * 100 + 1e-6);
  return Math.max(0, Math.min(paisa(bonus), paisa(coins))) / 100;
}

function bonusPercentFor(depositCountBefore, isFriday) {
  if (depositCountBefore === 0) return 100;   // প্রথম ডিপোজিট
  if (isFriday) return 80;                      // শুক্রবার রিলোড
  return 50;                                    // ২য় ও পরের সব ডিপোজিট
}

const MAX_BONUS = 15000;

const CASHBACK_RATE = 0.05;

const WEEKLY_RATE = 0.10;

const WEEKLY_MAX = 500;

const MONTHLY_MAX = 1000;

const TURNOVER_CAP_RATE = 0.005;

const MONTHLY_TIERS = [
  { min: 50000, bonus: 500 },
  { min: 200000, bonus: 2500 },
  { min: 500000, bonus: 7000 },
  { min: 1000000, bonus: 15000 }
];

const DAILY_CAP_RATE = 0.05;

const MIN_REWARD = 3;

function capReward(prize, depositTotal, usedToday) {
  const remaining = Math.floor(Number(depositTotal) * DAILY_CAP_RATE) - Number(usedToday);
  return Math.max(MIN_REWARD, Math.min(prize, remaining));
}

const FIRST_DEPOSIT_MIN_AMOUNT = 500;

const FIRST_DEPOSIT_TIER_LIMIT = 10000;

const FIRST_DEPOSIT_SMALL = 30;

const FIRST_DEPOSIT_LARGE = 50;

function firstDepositFreeBetAmount(depositAmount) {
  const a = Number(depositAmount);
  if (!Number.isFinite(a) || a < FIRST_DEPOSIT_MIN_AMOUNT) return 0;
  return a <= FIRST_DEPOSIT_TIER_LIMIT ? FIRST_DEPOSIT_SMALL : FIRST_DEPOSIT_LARGE;
}

const STREAK_MIN_BONUS = 0.05;

const STREAK_MAX_BONUS = 5;

const STREAK_PERCENT = 0.0005;

function calcStreakBonus(betAmount) {
  const raw = Number(betAmount || 0) * STREAK_PERCENT;
  const bounded = Math.min(STREAK_MAX_BONUS, Math.max(STREAK_MIN_BONUS, raw));
  return Math.round(bounded * 100) / 100; // ২ দশমিক ঘর পর্যন্ত (coins NUMERIC(14,2))
}

function feeOf(amount, percent) {
  return Math.floor(Math.round(Number(amount) * 100) * Math.round(percent * 100) / 10000) / 100;
}

function calcLiability(stake, layOdd) {
  const raw = Math.round(Number(stake) * (Number(layOdd) - 1) * 100) / 100;
  return Math.ceil(raw);
}

function calcRisk(betType, stake, odd) {
  return betType === 'lay' ? calcLiability(stake, odd) : Number(stake);
}

function calcPotentialPayout(betType, stake, odd) {
  if (betType === 'lay') return Number(stake) + calcLiability(stake, odd);
  return Math.floor(Number(stake) * Number(odd));
}

function settlementCredit(bet, won) {
  if (!won) return 0;
  if (bet.bet_type === 'lay') {
    const liability = bet.liability != null ? Number(bet.liability) : calcLiability(bet.stake, bet.odd);
    return Number(bet.stake) + liability;
  }
  return Math.floor(Number(bet.stake) * Number(bet.odd));
}

function boostFor(count) {
  if (count >= 5) return 30;
  if (count === 4) return 20;
  if (count === 3) return 10;
  return 0; // ১-২ সিলেকশনে বুস্ট নেই
}

function price(stake, odds) {
  const boost = boostFor(odds.length);
  const totalOdd = parseFloat(odds.reduce((a, o) => a * Number(o), 1).toFixed(2));
  return { totalOdd, boost, potentialWin: Math.floor(Number(stake) * totalOdd * (1 + boost / 100) + 1e-6) };
}

const DEFAULT_SLABS = [
  { min: 500, amount: 75 },
  { min: 1000, amount: 100 },
  { min: 2000, amount: 200 },
  { min: 5000, amount: 300 },
  { min: 10000, amount: 500 },
  { min: 30000, amount: 1000 }
];

const DEFAULT_TIERS = [
  { max: 1, amount: 100 },
  { max: 5, amount: 200 },
  { max: 15, amount: 400 },
  { max: 50, amount: 800 },
  { max: null, amount: 1500 }
];

const DEFAULT_BONUS_CAP = 1000;

function slabFor(depositAmount, slabs = DEFAULT_SLABS, cap = DEFAULT_BONUS_CAP) {
  const a = Number(depositAmount);
  if (!Number.isFinite(a)) return null;
  let idx = -1;
  for (let i = 0; i < slabs.length; i++) { if (a >= slabs[i].min) idx = i; else break; }
  if (idx < 0) return null;
  return { slab: idx + 1, amount: Math.min(slabs[idx].amount, cap) };
}

function tierFor(ordinal, tiers = DEFAULT_TIERS) {
  const n = Math.max(1, Math.floor(Number(ordinal) || 1));
  for (let i = 0; i < tiers.length; i++) {
    if (tiers[i].max === null || n <= tiers[i].max) return { tier: i + 1, amount: tiers[i].amount };
  }
  const last = tiers[tiers.length - 1];
  return { tier: tiers.length, amount: last.amount };
}

const DEFAULT_DISTRIBUTION = [0.5, 0.3, 0.2];

function computePrizeSplit(participants, prizePool, distribution = DEFAULT_DISTRIBUTION) {
  const total = Math.max(0, Math.floor(Number(prizePool) || 0));

  const eligible = (participants || [])
    .map(p => ({ userId: Number(p.user_id), points: Number(p.points) || 0 }))
    .filter(p => Number.isInteger(p.userId) && p.points > 0)
    .sort((a, b) => (b.points - a.points) || (a.userId - b.userId));

  if (eligible.length === 0 || total === 0) {
    return { awards: [], distributed: 0, undistributed: total, eligibleCount: eligible.length };
  }

  const slots = Math.min(eligible.length, distribution.length);
  const normSum = distribution.slice(0, slots).reduce((a, b) => a + b, 0);
  const shares = distribution.slice(0, slots).map(x => x / normSum);

  // competition ranking + টাই গ্রুপে শেয়ার সমান ভাগ
  const raw = new Array(eligible.length).fill(0);
  const ranks = new Array(eligible.length).fill(0);
  let i = 0;
  while (i < eligible.length) {
    let j = i;
    while (j + 1 < eligible.length && eligible[j + 1].points === eligible[i].points) j++;
    let groupShare = 0;
    for (let k = i; k <= j; k++) if (k < slots) groupShare += shares[k];
    const per = groupShare / (j - i + 1);
    for (let k = i; k <= j; k++) { raw[k] = per * total; ranks[k] = i + 1; }
    i = j + 1;
  }

  const amounts = raw.map(x => Math.floor(x));
  let remainder = total - amounts.reduce((a, b) => a + b, 0);
  const byFraction = raw
    .map((x, idx) => ({ idx, frac: x - Math.floor(x), raw: x }))
    .filter(e => e.raw > 0)
    .sort((a, b) => (b.frac - a.frac) || (a.idx - b.idx));
  let n = 0;
  while (remainder > 0 && byFraction.length > 0) {
    amounts[byFraction[n % byFraction.length].idx] += 1;
    remainder--; n++;
  }

  const awards = eligible.map((p, idx) => ({
    userId: p.userId, points: p.points, rank: ranks[idx], amount: amounts[idx]
  }));
  const distributed = amounts.reduce((a, b) => a + b, 0);
  return { awards, distributed, undistributed: total - distributed, eligibleCount: eligible.length };
}

const r2 = (n) => Math.round(Number(n) * 100) / 100;

const ceil2 = (n) => Math.ceil(Number(n) * 100 - 1e-9) / 100;

const floor2 = (n) => Math.floor(Number(n) * 100 + 1e-9) / 100;

// createDepositTurnover-এর হিসাব
function turnoverEntry(depositAmount, bonusAmount, noBonusMultiplier, bonusMult) {
  const deposit = Math.max(0, Math.round(Number(depositAmount) || 0));
  const bonus = Math.max(0, Math.round(Number(bonusAmount) || 0));
  if (deposit + bonus <= 0) return null;
  const required = deposit * noBonusMultiplier + bonus * bonusMult;
  const multiplier = Math.round((required / (deposit + bonus)) * 100) / 100;
  return { deposit, bonus, required, multiplier };
}
// expireDue-এর ভাগ
function expiryShares(bonuses, deducted) {
  const toC = (v) => Math.round((Number(v) || 0) * 100);
  const bonusC = bonuses.map((r) => toC(r));
  const totalC = bonusC.reduce((s, c) => s + c, 0);
  const dedC = Math.min(toC(deducted), totalC);
  let shareC;
  if (dedC >= totalC) {
    shareC = bonusC.slice();
  } else {
    shareC = bonusC.map((c) => Math.floor((dedC * c) / totalC));
    const last = shareC.length - 1;
    shareC[last] = dedC - shareC.slice(0, last).reduce((s, c) => s + c, 0);
    let excess = Math.max(0, shareC[last] - bonusC[last]);
    shareC[last] -= excess;
    for (let i = 0; i < last && excess > 0; i++) {
      const add = Math.min(excess, bonusC[i] - shareC[i]);
      shareC[i] += add; excess -= add;
    }
  }
  return shareC.map((c) => c / 100);
}
const percentDone = (completed, required) => (required > 0 ? Math.min(100, Math.floor((completed / required) * 100)) : 100);
const dailyCashback = (netLoss) => (netLoss > 0 ? Math.floor(netLoss * CASHBACK_RATE) : 0);
function weeklyCashback(netLoss, totalBet) {
  let amount = netLoss > 0 ? Math.floor(netLoss * WEEKLY_RATE) : 0;
  const turnoverCap = Math.floor(totalBet * TURNOVER_CAP_RATE);
  if (amount > turnoverCap) amount = turnoverCap;
  if (amount > WEEKLY_MAX) amount = WEEKLY_MAX;
  return amount;
}
function monthlyReward(turnover) {
  let bonus = 0;
  for (const t of MONTHLY_TIERS) {
    if (turnover >= t.min) bonus = t.bonus;
  }
  const monthlyTurnoverCap = Math.floor(turnover * TURNOVER_CAP_RATE);
  if (bonus > monthlyTurnoverCap) bonus = monthlyTurnoverCap;
  if (bonus > MONTHLY_MAX) bonus = MONTHLY_MAX;
  return bonus;
}
const depositBonus = (amount, pct) => Math.min(MAX_BONUS, Math.floor(amount * pct / 100));
const loyaltyPoints = (stake) => Math.floor(stake / 100) * 1;
const loyaltyCoins = (pts) => Math.floor(pts * 0.1);
const lossCommission = (deposited, percent) => Math.round(Number(deposited) * percent) / 100;
const levelCommission = (stake, rate) => Math.floor(stake * rate);
module.exports = { deductible, bonusPercentFor, capReward, firstDepositFreeBetAmount, calcStreakBonus, feeOf, calcLiability, calcRisk, calcPotentialPayout, settlementCredit, boostFor, price,
  slabFor, tierFor, computePrizeSplit, r2, ceil2, floor2, turnoverEntry, expiryShares, percentDone, dailyCashback, weeklyCashback, monthlyReward, depositBonus, loyaltyPoints, loyaltyCoins, lossCommission, levelCommission };
