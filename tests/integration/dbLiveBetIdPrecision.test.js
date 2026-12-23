// DB Live-এর ১৯ অঙ্কের বাজির আইডি হুবহু থাকে, আর আগে গোল হয়ে জমা রেকর্ড দুবার হয় না।
const { pool } = require('../../db');
const api = require('../../services/liveCasinoService');
const sync = require('../../workers/dbLiveBetSync');

const login = 'prec' + Date.now().toString(36);
const A = '1343700479103775104'; const B = '1343700479103775105';
const rec = (id, point) => `{"id":${id},"loginName":"${login}","betStatus":1,"betAmount":20.5,"netAmount":-20.5,"roundNo":"R1","betPointName":"${point}","createdAt":1798029959000}`;
const count = async () => (await pool.query('SELECT bet_id, bet_point, effects_applied_at FROM live_bet_records WHERE login_name = $1 ORDER BY bet_id', [login])).rows;
const clean = () => pool.query('DELETE FROM live_bet_records WHERE login_name = $1', [login]);
beforeEach(clean); afterAll(clean);

test('বড় আইডি হুবহু, বাকি সংখ্যা number', () => {
  const r = api.parseProviderJson(rec(A, 'x'));
  expect(r.id).toBe(A);
  expect(r.betAmount).toBe(20.5);
  expect(r.createdAt).toBe(1798029959000);
  expect(String(JSON.parse(rec(A, 'x')).id)).not.toBe(A); // আগের আচরণ
});

test('কাছাকাছি আইডির দুটো বাজি = দুটো সারি', async () => {
  for (const [id, p] of [[A, 'Player'], [B, 'Banker']]) await sync.upsertBetRecord(sync.normalizeBetRecord(api.parseProviderJson(rec(id, p))));
  expect((await count()).map((r) => r.bet_id)).toEqual([A, B]);
});

test('আগে গোল আইডিতে জমা বাজি আসল আইডিতে আসে, হিসাবের চিহ্ন থাকে, দুবার নয়', async () => {
  await sync.upsertBetRecord(sync.normalizeBetRecord(JSON.parse(rec(A, 'Player'))));
  await pool.query('UPDATE live_bet_records SET effects_applied_at = NOW() WHERE login_name = $1', [login]);
  for (const [id, p] of [[B, 'Banker'], [A, 'Player'], [A, 'Player']]) await sync.upsertBetRecord(sync.normalizeBetRecord(api.parseProviderJson(rec(id, p))));
  const rows = await count();
  expect(rows.map((r) => r.bet_id)).toEqual([A, B]);
  expect(rows[0].effects_applied_at).not.toBeNull();
  expect(rows[1].effects_applied_at).toBeNull();
});
