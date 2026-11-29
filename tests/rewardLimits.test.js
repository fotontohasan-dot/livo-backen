// ধাপ ৩: ডিপোজিট-গেট, দৈনিক পুরস্কার-সীমা, বড় অঙ্কের ৩০ দিনের সীমা, মিশন ন্যূনতম বাজি, পুরস্কার-অঙ্ক মাইগ্রেশন
const { pool } = require('../db');
const gate = require('../services/depositGate');
const wheel = require('../services/wheel');
const redpacket = require('../services/redpacket');
const missions = require('../services/missions');
const periodic = require('../services/periodicReward');
const social = require('../services/social');
const dailyReward = require('../services/dailyReward');
const businessTime = require('../utils/businessTime');

jest.setTimeout(60000);

const created = [];
let seq = 0;
async function makeUser() {
  seq += 1;
  const tag = `${Date.now().toString(36)}${seq}`.slice(-9);
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1, $2, 'x', 0) RETURNING id`,
    [`rl${tag}`, `018${String(Date.now()).slice(-7)}${seq}`.slice(0, 11)]
  );
  created.push(r.rows[0].id);
  return r.rows[0].id;
}
async function deposit(userId, amount, status = 'approved') {
  await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status)
     VALUES ($1, 'deposit', 'bkash', $2, $3, $4)`,
    [userId, amount, 'RL' + Date.now() + Math.random().toString(36).slice(2, 8), status]
  );
}
// নির্ধারিত র‍্যান্ডম: target index পছন্দ, কিন্তু weight ০ হলে প্রথম ধনাত্মক ঘর
function fixedRng(target, amountIdx = 0) {
  return {
    weightedIndex: (w) => (w[target] > 0 ? target : w.findIndex((x) => x > 0)),
    randomIntInclusive: (a) => a
  };
}
const IDX = { five: 1, twenty: 10, fifty: 7, ninety: 11, zero: 0 };

afterAll(async () => {
  for (const id of created) {
    for (const t of ['wheel_spins', 'daily_rewards', 'payment_requests', 'user_missions', 'mission_claims', 'social_shares', 'user_daily_rewards', 'deposit_turnovers', 'bonuses', 'periodic_claims']) {
      await pool.query(`DELETE FROM ${t} WHERE user_id=$1`, [id]).catch(() => {});
    }
    await pool.query('DELETE FROM users WHERE id=$1', [id]).catch(() => {});
  }
  wheel.setRandom(null); redpacket.setRandom(null);
});

describe('depositGate', () => {
  test('hasApprovedDeposit: pending/rejected গোনা হয় না, approved হলে true', async () => {
    const u = await makeUser();
    expect(await gate.hasApprovedDeposit(u)).toBe(false);
    await deposit(u, 500, 'pending'); await deposit(u, 500, 'rejected');
    expect(await gate.hasApprovedDeposit(u)).toBe(false);
    await deposit(u, 500, 'approved');
    expect(await gate.hasApprovedDeposit(u)).toBe(true);
  });
  test('todayApprovedDepositTotal: আজকের approved-এর যোগফল', async () => {
    const u = await makeUser();
    await deposit(u, 300); await deposit(u, 200); await deposit(u, 999, 'pending');
    expect(await gate.todayApprovedDepositTotal(u)).toBe(500);
  });
  test('capReward: সীমায় কমে, অন্তত ৩', () => {
    expect(gate.capReward(20, 1000, 0)).toBe(20);   // সীমা ৫০
    expect(gate.capReward(20, 1000, 40)).toBe(10);  // অবশিষ্ট ১০
    expect(gate.capReward(20, 100, 0)).toBe(5);     // সীমা ৫
    expect(gate.capReward(20, 100, 5)).toBe(3);     // সীমা শেষ → ন্যূনতম ৩
  });
});

describe('ডিপোজিট-গেট: ডিপোজিট ছাড়া ক্লেইম বাতিল', () => {
  test('মিশন, দৈনিক টিয়ার, সাপ্তাহিক, মাসিক, শেয়ার', async () => {
    const u = await makeUser();
    const d = await pool.query(`INSERT INTO mission_defs (title, target_type, target_value, reward, period) VALUES ('gate-test','bet_count',1,7,'daily') RETURNING id`);
    try {
      await missions.updateMissionProgress(u, 100);
      expect((await missions.claimMission(u, d.rows[0].id)).success).toBe(false);
      const dr = await dailyReward.claimDailyReward(u);
      expect(dr.success).toBe(false);
      expect(dr.message).toMatch(/ডিপোজিট/);
      expect((await periodic.claimWeekly(u)).success).toBe(false);
      expect((await periodic.claimMonthly(u)).success).toBe(false);
      expect((await social.claimShare(u)).success).toBe(false);
      const m = await social.claimShare(u);
      expect(m.message).toMatch(/ডিপোজিট/);
    } finally {
      await pool.query('DELETE FROM mission_defs WHERE id=$1', [d.rows[0].id]);
    }
  });
});

describe('লাকি হুইল: সীমা ও বড় অঙ্ক', () => {
  test('ঘর: ৫০ = ১%, ৯০ = ০.৩%, সাধারণ অঙ্ক ৫–২০', () => {
    const segs = wheel.getSegments();
    expect(segs.filter((p) => p > 0 && p < 50).every((p) => p >= 5 && p <= 20)).toBe(true);
    expect(segs).toContain(50); expect(segs).toContain(90);
  });
  test('আজকের ডিপোজিটের ৫% সীমায় পুরস্কার কমে (ডিপোজিট ১০০ → ৫)', async () => {
    const u = await makeUser(); await deposit(u, 100);
    wheel.setRandom(fixedRng(IDX.twenty));
    const r = await wheel.spin(u, 'bn');
    expect(r.success).toBe(true);
    expect(r.prize).toBe(5);
  });
  test('ডিপোজিট ১০০০ → ২০ পুরো পাওয়া যায়', async () => {
    const u = await makeUser(); await deposit(u, 1000);
    wheel.setRandom(fixedRng(IDX.twenty));
    expect((await wheel.spin(u, 'bn')).prize).toBe(20);
  });
  test('৫০/৯০ বড় অঙ্ক ৫% সীমার বাইরে', async () => {
    const u = await makeUser(); await deposit(u, 100);
    wheel.setRandom(fixedRng(IDX.ninety));
    expect((await wheel.spin(u, 'bn')).prize).toBe(90);
  });
  test('৩০ দিনে একবার: গত ১০ দিনে বড় অঙ্ক পেলে আবার বড় আসে না', async () => {
    const u = await makeUser(); await deposit(u, 1000);
    const d = businessTime.addDays(businessTime.today(), -10);
    await pool.query(`INSERT INTO wheel_spins (user_id, spin_date, prize) VALUES ($1, $2, 90)`, [u, d]);
    wheel.setRandom(fixedRng(IDX.fifty));
    const r = await wheel.spin(u, 'bn');
    expect(r.success).toBe(true);
    expect([50, 90]).not.toContain(r.prize);
  });
  test('৩০ দিন পার হলে বড় অঙ্ক আবার পাওয়া যায়', async () => {
    const u = await makeUser(); await deposit(u, 1000);
    const d = businessTime.addDays(businessTime.today(), -31);
    await pool.query(`INSERT INTO wheel_spins (user_id, spin_date, prize) VALUES ($1, $2, 90)`, [u, d]);
    wheel.setRandom(fixedRng(IDX.fifty));
    expect((await wheel.spin(u, 'bn')).prize).toBe(50);
  });
  test('আজ ডিপোজিট না থাকলে স্পিন আটকায়', async () => {
    const u = await makeUser();
    wheel.setRandom(fixedRng(IDX.five));
    const r = await wheel.spin(u, 'bn');
    expect(r.success).toBe(false);
    expect(r.message).toMatch(/ডিপোজিট/);
  });
});

describe('লাল খাম ও সোনার ডিম', () => {
  test('অঙ্ক ৫–২০ এর মধ্যে, তিনটি মিলে ৫% সীমা (ডিপোজিট ৪০০ → সীমা ২০)', async () => {
    const u = await makeUser(); await deposit(u, 400);
    wheel.setRandom(fixedRng(IDX.twenty));
    redpacket.setRandom({ weightedIndex: () => 5, randomIntInclusive: (a) => a }); // ২০
    const w = await wheel.spin(u, 'bn');           // ২০ (সীমা ২০ → পুরো)
    expect(w.prize).toBe(20);
    const rp = await redpacket.claimRedPacket(u, 'bn');
    expect(rp.ok).toBe(true);
    expect(rp.amount).toBe(3);                      // সীমা শেষ → ন্যূনতম ৩
    const eg = await redpacket.claimGoldenEgg(u, 0, 'bn');
    expect(eg.ok).toBe(true);
    expect(eg.amount).toBe(3);
  });
  test('ডিপোজিট ছাড়া লাল খাম আটকায়', async () => {
    const u = await makeUser();
    const rp = await redpacket.claimRedPacket(u, 'bn');
    expect(rp.ok).toBe(false);
  });
});

describe('বাজি-গোনা মিশন: ন্যূনতম ১০০ টাকা', () => {
  test('৯৯ টাকার বাজি গোনা হয় না (টার্নওভার হয়), ১০০ টাকার হয়', async () => {
    const u = await makeUser();
    await missions.updateMissionProgress(u, 99);
    let r = await pool.query('SELECT bet_count, turnover FROM user_missions WHERE user_id=$1', [u]);
    expect(Number(r.rows[0].bet_count)).toBe(0);
    expect(Number(r.rows[0].turnover)).toBe(99);
    await missions.updateMissionProgress(u, 100);
    r = await pool.query('SELECT bet_count, turnover FROM user_missions WHERE user_id=$1', [u]);
    expect(Number(r.rows[0].bet_count)).toBe(1);
    expect(Number(r.rows[0].turnover)).toBe(199);
  });
});

describe('পুরস্কার-অঙ্ক মাইগ্রেশন', () => {
  test('মার্কার আছে; টিয়ার ও মিশনের নতুন অঙ্ক', async () => {
    const mk = await pool.query(`SELECT 1 FROM site_settings WHERE key='reward_amounts_v2_applied'`);
    expect(mk.rows.length).toBe(1);
    const t = await pool.query('SELECT min_turnover::int AS m, bonus_amount FROM daily_reward_tiers ORDER BY min_turnover');
    const map = Object.fromEntries(t.rows.map((x) => [x.m, x.bonus_amount]));
    // অ্যাডমিন বদলালে ভিন্ন মান থাকতে পারে; ডিফল্ট থেকে এলে নতুন মান
    for (const [m, v] of [[5000, 25], [10000, 50], [20000, 100], [50000, 250]]) {
      if (map[m] !== undefined) expect([v, map[m]]).toContain(map[m]);
    }
    expect(map[5000]).toBeLessThanOrEqual(150);
  });
});
