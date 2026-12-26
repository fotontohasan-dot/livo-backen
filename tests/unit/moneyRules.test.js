// tests/unit/moneyRules.test.js
// মালিকের ঠিক করা টাকার নিয়ম — হাতে লেখা প্রত্যাশা। কোড যে ভাষাতেই যাক, এই সংখ্যাগুলো বদলাবে না।
// একটা সংখ্যা ইচ্ছা করে বদলালে শুধু তখনই এখানে বদলান।
const M = require('../../utils/money');

test('টার্নওভার: ডিপোজিট × ২ + বোনাস × ৫, স্পোর্টসে ন্যূনতম অডস ১.৫, মেয়াদ নেই, ক্যাশ-আউট গোনা হয় না', () => {
  expect(M.RULES.turnover).toEqual({ multiplier: 5, noBonusMultiplier: 2, minOdds: 1.5, expiryHours: 0, cashoutCounts: false });
  expect(M.turnoverRequired(1000, 1000, 2, 5)).toBe(7000);
  expect(M.turnoverRequired(1000, 0, 2, 5)).toBe(2000);
});

test('ডিপোজিট বোনাস: ১ম ১০০%, শুক্রবার ৮০%, বাকি ৫০%, সর্বোচ্চ ১৫,০০০', () => {
  expect([[0, false], [0, true], [1, true], [1, false], [9, false]].map(([n, f]) => M.depositBonusPercent(n, f))).toEqual([100, 100, 80, 50, 50]);
  expect([M.depositBonus(500, 100), M.depositBonus(999, 50), M.depositBonus(1000, 80), M.depositBonus(15000, 100), M.depositBonus(50000, 50)]).toEqual([500, 499, 800, 15000, 15000]);
});

test('প্রথম ডিপোজিটের ফ্রি বেট: ৫০০ থেকে ১০,০০০ → ৩০, তার বেশি → ৫০', () => {
  expect([499, 500, 10000, 10001].map((a) => M.firstDepositFreeBet(a))).toEqual([0, 30, 30, 50]);
});

test('ক্যাশব্যাক: দৈনিক ৫% (কমপক্ষে ১০); সাপ্তাহিক ১০%, ৫০–৫০০; মাসিক সর্বোচ্চ ১,০০০; বাজির ০.৫%-এর বেশি নয়', () => {
  expect([M.RULES.cashback, M.RULES.weekly, M.RULES.monthly.max, M.RULES.turnoverCapRate]).toEqual([{ rate: 0.05, min: 10 }, { rate: 0.1, max: 500, min: 50 }, 1000, 0.005]);
  expect([M.dailyCashback(1000), M.dailyCashback(199), M.dailyCashback(-50)]).toEqual([50, 9, 0]);
  expect([M.weeklyCashback(2000, 100000), M.weeklyCashback(90000, 1000000), M.weeklyCashback(5000, 10000)]).toEqual([200, 500, 50]);
  expect([49999, 50000, 200000, 500000, 1000000].map((t) => M.monthlyReward(t))).toEqual([0, 250, 1000, 1000, 1000]);
});

test('হুইল, ডিম, লাল খাম: ঘর, ওজন ও দিনের ৫% সীমা', () => {
  expect(M.RULES.dailyReward).toEqual({ amounts: [5, 7, 10, 13, 15, 20], weights: [30, 25, 20, 13, 8, 4], bigAmounts: [50, 90], bigCooldownDays: 30, capRate: 0.05, min: 3 });
  expect(M.RULES.wheel.map((s) => [s.prize, s.weight])).toEqual([[0, 100], [5, 200], [0, 100], [7, 150], [10, 120], [0, 80], [13, 80], [50, 10], [15, 50], [0, 80], [20, 27], [90, 3]]);
  expect([M.capReward(20, 1000, 0), M.capReward(20, 300, 0), M.capReward(20, 100, 5)]).toEqual([20, 15, 3]);
});

test('টানা জয়, পয়েন্ট, শেয়ার, অ্যাপ ও মিশন', () => {
  expect([M.streakBonus(10), M.streakBonus(1000), M.streakBonus(50000), M.RULES.streak.interval]).toEqual([0.05, 0.5, 5, 3]);
  expect([M.loyaltyPoints(250), M.loyaltyCoins(100), M.RULES.loyalty.minRedeem]).toEqual([2, 10, 100]);
  expect([M.RULES.shareBonus, M.RULES.appBonus, M.RULES.dailyMissionCap]).toEqual([20, 30, 100]);
});

test('রেফারেল: ধাপ, সর্বোচ্চ ১,০০০, হারলে ডিপোজিটের ০.৮%', () => {
  const { slabs, tiers, cap, minDeposit, lossPercent, turnover, lossBalance, lossQuietMinutes, levelRates } = M.RULES.referral;
  expect([499, 500, 1000, 2000, 5000, 10000, 30000].map((a) => (M.referralSlab(a, slabs, cap) || { amount: 0 }).amount)).toEqual([0, 75, 100, 200, 300, 500, 1000]);
  expect([1, 2, 5, 6, 15, 16, 50, 51].map((n) => M.referralTier(n, tiers).amount)).toEqual([100, 200, 200, 400, 400, 800, 800, 1500]);
  expect([cap, minDeposit, lossPercent, turnover, lossBalance, lossQuietMinutes, levelRates]).toEqual([1000, 500, 0.8, { sports: 5, casino: 5 }, 1, 10, [0, 0, 0]]);
  expect(M.lossCommission(1000, 0.8)).toBe(8);
});

test('বাজি: জয়, লে লায়াবিলিটি, একাধিক বাজির বুস্ট, কমিশন', () => {
  expect([M.backPayout(100, 1.85), M.backPayout(33, 1.5), M.layLiability(100, 1.85), M.layLiability(10, 1.55)]).toEqual([185, 49, 85, 6]);
  expect([1, 2, 3, 4, 5, 12].map((n) => M.accaBoost(n))).toEqual([0, 0, 10, 20, 30, 30]);
  expect(M.accaPrice(100, [1.5, 2, 3])).toEqual({ totalOdd: 9, boost: 10, potentialWin: 990 });
  expect(M.RULES.accumulator).toEqual({ minStake: 10, maxSelections: 12 });
  expect([M.fee(1000, 0), M.fee(1000, 1.5), M.fee(333, 2.25)]).toEqual([0, 15, 7.49]);
});

test('টুর্নামেন্ট: ৫০/৩০/২০', () => {
  expect(M.RULES.tournamentSplit).toEqual([0.5, 0.3, 0.2]);
  expect(M.prizeSplit([{ user_id: 1, points: 9 }, { user_id: 2, points: 5 }, { user_id: 3, points: 1 }], 1000, [0.5, 0.3, 0.2]).awards.map((a) => a.amount)).toEqual([500, 300, 200]);
});

test('সেটিংসের ডিফল্ট সীমা', () => {
  expect(require('../../utils/numberRules').SETTING_DEFAULTS).toEqual({ min_bet: '10', max_bet: '50000', max_win: '1000000', min_deposit: '100', max_deposit: '500000', min_withdraw: '200' });
  expect([M.RULES.maxMoneyAmount, M.RULES.maxOdd, M.RULES.hiddenCommissionPer1000]).toEqual([10000000, 1000, 5]);
});
