// utils/money.js
// টাকার সব হিসাবের একমাত্র দরজা। সূত্র Rust-এ (native/src/money.rs), সংখ্যা native/data/money.json-এ।
// অ্যাডমিন প্যানেলে বসানো মান (site_settings) আগের মতোই ডাটাবেস থেকে এসে আর্গুমেন্ট হিসেবে ঢোকে।
const { call, numeric } = require('./rustCore');

const deepFreeze = (o) => { Object.values(o).forEach((v) => v && typeof v === 'object' && deepFreeze(v)); return Object.freeze(o); };
const streak = numeric('money_streak_bonus');
const bonusPercent = numeric('money_deposit_bonus_percent');
const fin = (v) => { const n = Number(v); return Number.isFinite(n) ? n : null; };

module.exports = {
  RULES: deepFreeze(call('money_constants')),

  round2: numeric('money_round2'),
  ceil2: numeric('money_ceil2'),
  floor2: numeric('money_floor2'),

  turnoverPart: numeric('money_turnover_part'),
  turnoverRequired: numeric('money_turnover_required'),
  turnoverMultiplier: numeric('money_turnover_multiplier'),
  turnoverPercent: numeric('money_turnover_percent'),
  deductible: numeric('money_deductible'),
  expiryShares: (bonuses, deducted) => call('money_expiry_shares', { bonuses: bonuses.map(fin), deducted: fin(deducted) }),

  /** @param before আগের অনুমোদিত ডিপোজিটের সংখ্যা */
  depositBonusPercent: (before, isFriday) => bonusPercent(before === 0 ? 0 : 1, isFriday ? 1 : 0),
  depositBonus: numeric('money_deposit_bonus'),
  fee: numeric('money_fee'),
  firstDepositFreeBet: numeric('money_first_deposit_free_bet'),

  dailyCashback: numeric('money_daily_cashback'),
  weeklyCashback: numeric('money_weekly_cashback'),
  monthlyReward: numeric('money_monthly_reward'),
  capReward: numeric('money_cap_reward'),
  streakBonus: (bet) => streak(bet || 0),
  loyaltyPoints: numeric('money_loyalty_points'),
  loyaltyCoins: numeric('money_loyalty_coins'),

  hiddenCommission: numeric('money_hidden_commission'),

  lossCommission: numeric('money_loss_commission'),
  levelCommission: numeric('money_level_commission'),
  referralSlab: (amount, slabs, cap) => call('money_referral_slab', { amount: fin(amount), slabs, cap }),
  referralTier: (ordinal, tiers) => call('money_referral_tier', { ordinal: fin(ordinal), tiers }),

  backPayout: numeric('money_back_payout'),
  validOdd: numeric('money_valid_odd'), // বৈধ না হলে NaN
  layLiability: numeric('money_lay_liability'),
  accaBoost: numeric('money_acca_boost'),
  accaPrice: (stake, odds) => call('money_acca_price', { stake: fin(stake), odds: odds.map(fin) }),

  prizeSplit: (participants, prizePool, distribution) => call('money_prize_split', {
    players: (participants || []).map((p) => [fin(p.user_id), fin(p.points)]), pool: fin(prizePool), distribution
  })
};
