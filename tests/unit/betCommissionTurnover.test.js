'use strict';
// বাজির ওপর রেফারেল কমিশন (referral_bet_commission_enabled='true') এখন কমিশনের ওপর ৫x টার্নওভার বানায়।
// কমিশনের হিসাব/শতাংশ/গেট অপরিবর্তিত। আসল Postgres।
const { pool } = require('../../db');
const settings = require('../../services/settings');
const referral = require('../../services/referral');

const KEYS = ['referral_commission_tier1_percent', 'referral_commission_tier2_percent', 'referral_commission_tier3_percent', 'referral_bet_commission_enabled'];
let seq = 0;
const mk = async (tag) => {
  const r = await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',1000) RETURNING id`, [`bct${Date.now()}${++seq}${tag}`]);
  return r.rows[0].id;
};
const setRaw = async (k, v) => {
  await pool.query(`INSERT INTO site_settings (key, value) VALUES ($1,$2) ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value`, [k, v]);
  await settings.invalidateSettingsCache();
};
const trows = async (id) => (await pool.query(
  `SELECT source, deposit_amount, bonus_amount, multiplier, required, status FROM deposit_turnovers WHERE user_id=$1 ORDER BY id`, [id])).rows;

let saved;
beforeAll(async () => { saved = (await pool.query('SELECT key, value FROM site_settings WHERE key = ANY($1)', [KEYS])).rows; });
afterAll(async () => {
  await pool.query('DELETE FROM site_settings WHERE key = ANY($1)', [KEYS]);
  for (const r of saved) await pool.query('INSERT INTO site_settings (key, value) VALUES ($1,$2)', [r.key, r.value]);
  await settings.invalidateSettingsCache();
});

describe('বাজির কমিশন — টার্নওভার', () => {
  let a, b, c, d;
  beforeEach(async () => {
    a = await mk('a'); b = await mk('b'); c = await mk('c'); d = await mk('d');
    await pool.query('INSERT INTO referrals (referrer_id, referred_id) VALUES ($1,$2),($2,$3),($3,$4)', [a, b, c, d]);
  });

  test('চালু + হার দেওয়া: প্রতি রেফারারের কমিশনে বোনাস-অনলি ৫x সারি (referral_commission)', async () => {
    await setRaw('referral_bet_commission_enabled', 'true');
    await setRaw('referral_commission_tier1_percent', '10');
    await setRaw('referral_commission_tier2_percent', '5');
    await setRaw('referral_commission_tier3_percent', '1');
    await referral.distributeCommission(d, 1000); // c: ১০০, b: ৫০, a: ১০
    for (const [id, amt] of [[c, 100], [b, 50], [a, 10]]) {
      const r = await trows(id);
      expect(r).toHaveLength(1);
      expect(r[0].source).toBe('referral_commission');
      expect(Number(r[0].deposit_amount)).toBe(0);
      expect(Number(r[0].bonus_amount)).toBe(amt);
      expect(Number(r[0].required)).toBe(amt * 5);
      expect(r[0].status).toBe('active');
    }
  });

  test('মাস্টার সুইচ বন্ধ (ডিফল্ট): কমিশনও নেই, টার্নওভারও নেই', async () => {
    await setRaw('referral_bet_commission_enabled', 'false');
    await setRaw('referral_commission_tier1_percent', '10');
    await referral.distributeCommission(d, 1000);
    expect(await trows(c)).toHaveLength(0);
    expect(Number((await pool.query('SELECT coins FROM users WHERE id=$1', [c])).rows[0].coins)).toBe(1000);
  });

  test('হার ০ হলে: কমিশন ০, টার্নওভার সারি নেই', async () => {
    await setRaw('referral_bet_commission_enabled', 'true');
    await setRaw('referral_commission_tier1_percent', '0');
    await setRaw('referral_commission_tier2_percent', '0');
    await setRaw('referral_commission_tier3_percent', '0');
    await referral.distributeCommission(d, 1000);
    expect(await trows(c)).toHaveLength(0);
  });
});
