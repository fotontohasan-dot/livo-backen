// হুইল: সীমা (depositGate.capReward) ছুঁলেও থামা ঘরের অঙ্ক = ইউজারের পাওয়া অঙ্ক = দেখানো অঙ্ক
const { pool } = require('../db');
const wheel = require('../services/wheel');

jest.setTimeout(120000);

const created = [];
let seq = 0;
async function makeUser() {
  seq += 1;
  const tag = `${Date.now().toString(36)}${seq}`.slice(-9);
  const r = await pool.query(
    `INSERT INTO users (username, phone, password, coins) VALUES ($1, $2, 'x', 0) RETURNING id`,
    [`wc${tag}`, `019${String(Date.now()).slice(-7)}${seq}`.slice(0, 11)]
  );
  created.push(r.rows[0].id);
  return r.rows[0].id;
}
async function deposit(userId, amount) {
  await pool.query(
    `INSERT INTO payment_requests (user_id, type, method, amount, transaction_id, status)
     VALUES ($1, 'deposit', 'bkash', $2, $3, 'approved')`,
    [userId, amount, 'WC' + Date.now() + Math.random().toString(36).slice(2, 8)]
  );
}
function fixedRng(target) {
  return { weightedIndex: (w) => (w[target] > 0 ? target : w.findIndex((x) => x > 0)), randomIntInclusive: (a) => a };
}
const segs = () => wheel.getSegments();
const idxOf = (prize) => segs().indexOf(prize);

afterAll(async () => {
  for (const id of created) {
    for (const t of ['wheel_spins', 'payment_requests', 'deposit_turnovers', 'bonuses', 'coin_transactions', 'notifications']) {
      await pool.query(`DELETE FROM ${t} WHERE user_id=$1`, [id]).catch(() => {});
    }
    await pool.query('DELETE FROM users WHERE id=$1', [id]).catch(() => {});
  }
  wheel.setRandom(null);
});

describe('snapToSegment: কাছের ছোট ঘর', () => {
  const cases = [[3, 0], [4, 0], [5, 5], [6, 5], [7, 7], [8, 7], [9, 7], [10, 10], [11, 10], [12, 10], [13, 13], [14, 13], [15, 15], [16, 15], [19, 15], [20, 20]];
  test.each(cases)('কমানো অঙ্ক %i → ঘর %i', (capped, expected) => {
    const s = segs();
    const i = wheel.snapToSegment(idxOf(20), capped);
    expect(s[i]).toBe(expected);
    expect(s[i]).toBeLessThanOrEqual(capped);
  });
  test('কমানো অঙ্ক ঘরের সমান হলে মূল ঘরই থাকে', () => {
    expect(wheel.snapToSegment(idxOf(13), 13)).toBe(idxOf(13));
  });
  test('কখনো বড় ঘর (৫০/৯০) বেছে নেয় না', () => {
    for (let c = 0; c <= 20; c++) expect([50, 90]).not.toContain(segs()[wheel.snapToSegment(idxOf(20), c)]);
  });
});

describe('স্পিন: ঘর = পেআউট = ফলাফল', () => {
  const deposits = [20, 60, 80, 100, 120, 140, 180, 220, 260, 300, 340, 400, 1000];
  for (const slotPrize of [20, 13, 7]) {
    test(`ঘর ${slotPrize}-এ নির্বাচিত, বিভিন্ন ডিপোজিটে`, async () => {
      for (const dep of deposits) {
        const u = await makeUser(); await deposit(u, dep);
        wheel.setRandom(fixedRng(idxOf(slotPrize)));
        const r = await wheel.spin(u, 'bn');
        expect(r.success).toBe(true);
        const cap = Math.floor(dep * 0.05);
        expect(segs()[r.index]).toBe(r.prize);                 // থামা ঘরের অঙ্কই পেআউট
        expect(r.prize).toBeLessThanOrEqual(slotPrize);        // মূল ঘরের বেশি নয়
        if (cap >= slotPrize) expect(r.prize).toBe(slotPrize); // সীমা না ছুঁলে অপরিবর্তিত
        else expect(r.prize).toBeLessThanOrEqual(cap);         // সীমা ছুঁলে সীমার বেশি নয়
        const rec = (await pool.query('SELECT prize FROM wheel_spins WHERE user_id=$1', [u])).rows[0].prize;
        expect(Number(rec)).toBe(r.prize);
        const today = await wheel.getTodayResult(u, 'bn');
        expect(today.prize).toBe(r.prize);                     // পপআপে একই অঙ্ক
        const coins = (await pool.query('SELECT coins FROM users WHERE id=$1', [u])).rows[0].coins;
        expect(Number(coins)).toBe(r.prize);                   // ওয়ালেটে একই অঙ্ক
      }
    });
  }
  test('ডিপোজিট ৮০ (সীমা ৪) → ০ ঘর, কিছু দেওয়া হয় না', async () => {
    const u = await makeUser(); await deposit(u, 80);
    wheel.setRandom(fixedRng(idxOf(20)));
    const r = await wheel.spin(u, 'bn');
    expect(r.prize).toBe(0);
    expect(segs()[r.index]).toBe(0);
    expect(Number((await pool.query('SELECT coins FROM users WHERE id=$1', [u])).rows[0].coins)).toBe(0);
  });
  test('ডিপোজিট ১৪০ (সীমা ৭), ঘর ২০ → ৭ ঘরে থামে', async () => {
    const u = await makeUser(); await deposit(u, 140);
    wheel.setRandom(fixedRng(idxOf(20)));
    const r = await wheel.spin(u, 'bn');
    expect(r.prize).toBe(7);
    expect(segs()[r.index]).toBe(7);
  });
  test('বড় ঘর (৯০) সীমায় প্রভাবিত নয়, index অপরিবর্তিত', async () => {
    const u = await makeUser(); await deposit(u, 100);
    wheel.setRandom(fixedRng(idxOf(90)));
    const r = await wheel.spin(u, 'bn');
    expect(r.prize).toBe(90);
    expect(r.index).toBe(idxOf(90));
  });
  test('০ ঘরে নির্বাচিত হলে অপরিবর্তিত', async () => {
    const u = await makeUser(); await deposit(u, 100);
    wheel.setRandom(fixedRng(0));
    const r = await wheel.spin(u, 'bn');
    expect(r.prize).toBe(0); expect(r.index).toBe(0);
  });
});
