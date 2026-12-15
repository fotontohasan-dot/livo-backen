// কিউ পার্শ্ব-প্রতিক্রিয়া ঠিক একবার: জব দুবার চললে, বা মাঝপথে ফেল করে রিট্রাই হলে,
// প্রতিটি ধাপ (টার্নওভার, ক্যাশব্যাক, VIP, কমিশন, মিশন, পয়েন্ট, ব্যাজ) একবারই চলে।
const handlers = {};
jest.mock('../../services/queue', () => ({ registerHandler: (t, fn) => { handlers[t] = fn; }, enqueue: jest.fn() }));
jest.mock('../../services/turnover', () => ({ addTurnover: jest.fn() }));
jest.mock('../../services/referral', () => ({ distributeCommission: jest.fn() }));
jest.mock('../../services/cashback', () => ({ addBet: jest.fn(), addWin: jest.fn() }));
jest.mock('../../services/vip', () => ({ addVipTurnover: jest.fn() }));
jest.mock('../../services/missions', () => ({ updateMissionProgress: jest.fn() }));
jest.mock('../../services/loyalty', () => ({ addPoints: jest.fn() }));
jest.mock('../../services/streak', () => ({ recordGameResult: jest.fn() }));
jest.mock('../../services/badges', () => ({ checkBadges: jest.fn() }));
jest.mock('../../services/dailyReward', () => ({ updateDailyTurnover: jest.fn() }));

require('../../services/queueHandlers');
const { addTurnover } = require('../../services/turnover');
const { distributeCommission } = require('../../services/referral');
const { addBet, addWin } = require('../../services/cashback');
const { addVipTurnover } = require('../../services/vip');
const { updateMissionProgress } = require('../../services/missions');
const { addPoints } = require('../../services/loyalty');
const { checkBadges } = require('../../services/badges');
const { updateDailyTurnover } = require('../../services/dailyReward');

const uniq = () => `${Date.now()}_${Math.random().toString(36).slice(2)}`;
beforeEach(() => jest.clearAllMocks());

const betFns = () => [addTurnover, addBet, addVipTurnover, distributeCommission, updateMissionProgress, addPoints];

test('provider bet: tx id ছাড়া একই জব দুবার → প্রতিটি ধাপ একবার', async () => {
  const job = { id: Number(String(Date.now()).slice(-9)) };
  const payload = { kind: 'bet', userId: 1, amount: 100, provider: 'x' };
  await handlers.provider_wallet_effects(payload, job);
  await handlers.provider_wallet_effects(payload, job);
  betFns().forEach((f) => expect(f).toHaveBeenCalledTimes(1));
  expect(addTurnover.mock.calls[0][3].ref).toBeTruthy(); // ref ছাড়া আর গোনা হয় না
});

test('provider bet: মাঝপথে ফেল → রিট্রাইয়ে আগের ধাপ আবার নয়, ফেল করা ধাপ ঠিক একবার সফল', async () => {
  const payload = { kind: 'bet', userId: 1, amount: 50, provider: 'x', providerTxId: uniq() };
  addVipTurnover.mockRejectedValueOnce(new Error('vip down'));
  await expect(handlers.provider_wallet_effects(payload, { id: 1 })).rejects.toThrow('vip down');
  await handlers.provider_wallet_effects(payload, { id: 2 });
  expect(addTurnover).toHaveBeenCalledTimes(1);
  expect(addBet).toHaveBeenCalledTimes(1);
  expect(addVipTurnover).toHaveBeenCalledTimes(2); // ১ ব্যর্থ + ১ সফল
  [distributeCommission, updateMissionProgress, addPoints].forEach((f) => expect(f).toHaveBeenCalledTimes(1));
});

test('provider win: দুবার → ক্যাশব্যাক-জয় ও ব্যাজ একবার', async () => {
  const payload = { kind: 'win', userId: 1, amount: 80, provider: 'x', providerTxId: uniq() };
  await handlers.provider_wallet_effects(payload, { id: 3 });
  await handlers.provider_wallet_effects(payload, { id: 3 });
  expect(addWin).toHaveBeenCalledTimes(1);
  expect(checkBadges).toHaveBeenCalledTimes(1);
});

test('sports bet effects: দুবার ও মাঝপথে ফেল → প্রতিটি ধাপ একবার', async () => {
  const payload = { betId: Number(String(Date.now()).slice(-8)) + Math.floor(Math.random() * 1000), userId: 2, risk: 200 };
  addPoints.mockRejectedValueOnce(new Error('points down'));
  await expect(handlers.sports_bet_effects(payload, { id: 9 })).rejects.toThrow('points down');
  await handlers.sports_bet_effects(payload, { id: 9 });
  await handlers.sports_bet_effects(payload, { id: 9 });
  [updateDailyTurnover, distributeCommission, addBet, addVipTurnover, updateMissionProgress, checkBadges]
    .forEach((f) => expect(f).toHaveBeenCalledTimes(1));
  expect(addPoints).toHaveBeenCalledTimes(2);
  expect(addBet).toHaveBeenCalledWith(2, 200, 'sports');
});
