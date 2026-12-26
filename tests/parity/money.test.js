// tests/parity/money.test.js
// টাকার প্রতিটা হিসাব Rust-এ নেওয়ার আগের JavaScript-এর (legacy/money.js) সাথে হুবহু মেলে কি না — শেষ বিট পর্যন্ত।
const M = require('../../utils/money');
const old = require('./legacy/money');

const ROUNDS = (Number(process.env.PARITY_ROUNDS) || 3000) * 20;
let seed = 715517;
const rnd = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) & 0x7fffffff; return (seed >>> 8) % n; };
const pick = (a) => a[rnd(a.length)];
const EDGE = [0, 1, 0.01, 0.005, 0.1, 2.5, 9.99, 10, 99.995, 100, 200, 499.99, 500, 999.99, 1000, 1999, 2000, 4999.99, 5000, 9999.99, 10000, 10000.01, 29999, 30000, 50000, 99999.99, 199999, 200000, 500000, 1000000, 10000000,
  -1, -0.5, -500, NaN, Infinity, -Infinity, null, undefined, '', '100', '1250.75', ' 7 ', 'x', true, 1e15, 1e-9, 0.1 + 0.2, 1.005, 2.675];
const money = () => pick([() => pick(EDGE), () => rnd(20001), () => rnd(5000000) / 100, () => rnd(1000000), () => String(rnd(5000000) / 100)])();
const odd = () => pick([() => 1 + rnd(99900) / 100, () => 1 + rnd(400) / 100, () => String(1 + rnd(3000) / 100), () => pick(EDGE), () => 1 + rnd(1e6) / 1e6])();
const pct = () => pick([0, 0.8, 1, 1.5, 2.25, 5, 10, 50, 80, 100, rnd(10001) / 100, rnd(10001) / 100]);

function same(label, input, a, b) {
  const eq = a === b || (Number.isNaN(a) && Number.isNaN(b));
  if (!eq) throw new Error(`${label}(${input.map(String).join(', ')}): Rust ${a} ≠ JS ${b}`);
}
const sameJson = (label, input, a, b) => { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error(`${label} ${JSON.stringify(input)}\nRust ${JSON.stringify(a)}\nJS   ${JSON.stringify(b)}`); };

const PAIRS = [
  ['round2', M.round2, old.r2, [money]], ['ceil2', M.ceil2, old.ceil2, [money]], ['floor2', M.floor2, old.floor2, [money]],
  ['deductible', M.deductible, old.deductible, [money, money]],
  ['turnoverPercent', M.turnoverPercent, old.percentDone, [money, money]],
  ['depositBonusPercent', M.depositBonusPercent, old.bonusPercentFor, [() => rnd(4), () => pick([true, false])]],
  ['depositBonus', M.depositBonus, old.depositBonus, [money, () => pick([50, 80, 100])]],
  ['fee', M.fee, old.feeOf, [money, pct]],
  ['firstDepositFreeBet', M.firstDepositFreeBet, old.firstDepositFreeBetAmount, [money]],
  ['dailyCashback', M.dailyCashback, old.dailyCashback, [money]],
  ['weeklyCashback', M.weeklyCashback, old.weeklyCashback, [money, money]],
  ['monthlyReward', M.monthlyReward, old.monthlyReward, [() => pick([money, () => rnd(3000000)])()]],
  ['capReward', M.capReward, old.capReward, [() => pick([5, 7, 10, 13, 15, 20, 50, 90]), money, () => rnd(80)]],
  ['streakBonus', M.streakBonus, old.calcStreakBonus, [money]],
  ['loyaltyPoints', M.loyaltyPoints, old.loyaltyPoints, [money]], ['loyaltyCoins', M.loyaltyCoins, old.loyaltyCoins, [() => rnd(100000)]],
  ['lossCommission', M.lossCommission, old.lossCommission, [money, pct]], ['levelCommission', M.levelCommission, old.levelCommission, [money, () => pct() / 100]],
  ['backPayout', M.backPayout, (s, o) => old.calcPotentialPayout('back', s, o), [money, odd]],
  ['layLiability', M.layLiability, old.calcLiability, [money, odd]],
  ['accaBoost', M.accaBoost, old.boostFor, [() => rnd(14)]]
];

test.each(PAIRS)('%s', (name, rust, js, gens) => {
  for (let i = 0; i < ROUNDS; i++) { const a = gens.map((g) => g()); same(name, a, rust(...a), js(...a)); }
  for (const x of EDGE) for (const y of gens.length > 1 ? EDGE : [0]) { const a = gens.length > 1 ? [x, y, 0].slice(0, gens.length) : [x]; same(name, a, rust(...a), js(...a)); }
});

test('ডিপোজিট এন্ট্রির টার্নওভার', () => {
  for (let i = 0; i < ROUNDS; i++) {
    const a = [money(), money(), pick([2, 1, 1.5, 3, 0.1]), pick([5, 2, 7.5, 10, 0.3])];
    const [d, b] = [M.turnoverPart(a[0]), M.turnoverPart(a[1])]; const o = old.turnoverEntry(...a);
    if (!o) { if (d + b > 0) throw new Error(`entry ${a}`); continue; }
    const required = M.turnoverRequired(d, b, a[2], a[3]);
    same('deposit', a, d, o.deposit); same('bonus', a, b, o.bonus); same('required', a, required, o.required);
    same('multiplier', a, M.turnoverMultiplier(required, d + b), o.multiplier);
  }
});

test('মেয়াদ শেষে কাটার ভাগ: প্রতি সারি মেলে, যোগফল ঠিক', () => {
  for (let i = 0; i < ROUNDS / 4; i++) {
    const b = Array.from({ length: 1 + rnd(6) }, () => pick([rnd(2000), rnd(200000) / 100, String(rnd(500)), null, 0]));
    const sum = b.reduce((s, x) => s + (Number(x) || 0), 0); const d = Math.floor(sum * rnd(101)) / 100;
    const r = M.expiryShares(b, d); sameJson('shares', [b, d], r, old.expiryShares(b, d));
    if (Math.round(r.reduce((s, x) => s + x * 100, 0)) !== Math.round(Math.min(d, sum) * 100)) throw new Error(`যোগফল ${JSON.stringify([b, d, r])}`);
  }
});

test('একাধিক বাজির দাম', () => {
  for (let i = 0; i < ROUNDS; i++) {
    const s = 10 + rnd(50000); const o = Array.from({ length: 1 + rnd(12) }, () => pick([1 + rnd(900) / 100, 1 + rnd(300) / 100, String(1 + rnd(5000) / 100), 1.125, 1.5, 1000]));
    sameJson('acca', [s, o], M.accaPrice(s, o), old.price(s, o));
  }
});

test('রেফারেল ধাপ ও টিয়ার', () => {
  const { slabs, tiers, cap } = M.RULES.referral; const custom = [{ min: 100, amount: 10.5 }, { min: 250.5, amount: 3000 }];
  for (let i = 0; i < ROUNDS / 4; i++) {
    const a = money(); const [s, c] = pick([[slabs, cap], [custom, 500], [slabs, 250]]);
    if (a !== Infinity) sameJson('slab', a, M.referralSlab(a, s, c), old.slabFor(a, s, c));
    const n = pick([rnd(80), 0, -3, 1.9, null, 'x', '7']); sameJson('tier', n, M.referralTier(n, tiers), old.tierFor(n, tiers));
  }
});

test('টুর্নামেন্টের পুরস্কার', () => {
  for (let i = 0; i < ROUNDS / 8; i++) {
    const p = Array.from({ length: rnd(9) }, (_, k) => ({ user_id: pick([k + 1, String(k + 1), k + 1, 'x']), points: pick([rnd(6), rnd(6) * 10, String(rnd(50)), 0, -2, null, 1.5]) }));
    const pool = pick([0, 1, 7, 100, 999, 10000, '2500', 33.9, null, rnd(100000)]); const d = pick([[0.5, 0.3, 0.2], [1], [0.4, 0.3, 0.2, 0.1]]);
    sameJson('prize', [p, pool, d], M.prizeSplit(p, pool, d), old.computePrizeSplit(p, pool, d));
  }
});
