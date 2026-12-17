// Scorpio: বাজির ২ মিনিট পর হিসাব গোনা হয়। তার পরে বাজি বাতিল হলে গোনাটা ফেরত:
//   • টার্নওভার কমে; ওই বাজির কারণে পূরণ হওয়া লক আবার চালু (উইথড্র আবার বন্ধ, শর্ত পূরণ না হওয়া পর্যন্ত)
//   • VIP মোট টার্নওভার কমে (লেভেল নামে না)
//   • ক্যাশব্যাকের সেদিনের মোট বাজি কমে
//   • ঠিক একবার; বাজির আগে পূরণ হওয়া লক ছোঁয়া হয় না; হিসাব না হয়ে থাকলে কিছুই করা হয় না
const crypto = require('crypto');
const { pool } = require('../../db');
const queue = require('../../services/queue');
const handlers = {};
const origRegister = queue.registerHandler;
queue.registerHandler = (t, fn) => { handlers[t] = fn; return origRegister(t, fn); };
require('../../services/queueHandlers');
queue.registerHandler = origRegister;
const wallet = require('../../services/scorpio/wallet');
const turnover = require('../../services/turnover');
const businessTime = require('../../utils/businessTime');

let userId; let pid;
const env = { ...process.env };

beforeAll(async () => {
  process.env.SCORPIO_API_URL = 'https://scorpio.example';
  process.env.SCORPIO_API_TOKEN = 'test-scorpio-token-rev';
  process.env.SCORPIO_CURRENCY = 'BDT';
  userId = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',5000) RETURNING id`, [`scr_${Date.now()}`])).rows[0].id;
  pid = `b420u${userId}`;
});
afterAll(async () => {
  process.env = env;
  await pool.query('DELETE FROM deposit_turnovers WHERE user_id = $1', [userId]);
});

const call = (command, body) => wallet.handle({ command, playerId: pid, currency: 'BDT', providerId: 1, gameCode: 'vs20rev', roundId: body.roundId || 'r1', ...body }, { signatureOk: true });
async function runDue() {
  const r = await pool.query(`UPDATE job_queue SET status = 'completed' WHERE status = 'pending' AND payload->>'userId' = $1 RETURNING id, type, payload`, [String(userId)]);
  for (const j of r.rows) await handlers[j.type](j.payload, { id: j.id });
  return r.rows.map((j) => j.type);
}
const lock = (id) => pool.query('SELECT status, casino_done::numeric AS done, completed_at FROM deposit_turnovers WHERE id = $1', [id]).then((r) => ({ ...r.rows[0], done: Number(r.rows[0].done) }));
const vip = () => pool.query('SELECT COALESCE(total_turnover,0)::numeric AS t FROM users WHERE id = $1', [userId]).then((r) => Number(r.rows[0].t));
const dayBet = () => pool.query(`SELECT COALESCE(SUM(total_bet),0)::numeric AS b FROM daily_losses WHERE user_id = $1 AND loss_date = $2`, [userId, businessTime.today()]).then((r) => Number(r.rows[0].b));
const newLock = async (required) => {
  const id = (await pool.query(
    `INSERT INTO deposit_turnovers (user_id, source, deposit_amount, bonus_amount, multiplier, required, status)
     VALUES ($1,'deposit',$2,0,1,$2,'active') RETURNING id`, [userId, required])).rows[0].id;
  return id;
};

test('গোনার পরে বাতিল: টার্নওভার ফেরত, পূরণ হওয়া লক আবার চালু, VIP ও ক্যাশব্যাক কমে — ঠিক একবার', async () => {
  const lockId = await newLock(100);
  const vip0 = await vip(); const bet0 = await dayBet();
  const tx = 'bet-' + crypto.randomBytes(4).toString('hex');
  await call('bet', { transactionId: tx, amount: 100, roundId: 'rv1' });
  await runDue(); // ২ মিনিট পরের হিসাব
  expect(await lock(lockId)).toMatchObject({ status: 'completed', done: 100 });
  expect((await turnover.canWithdraw(userId)).allowed).toBe(true);
  expect(await vip()).toBe(vip0 + 100);
  expect(await dayBet()).toBe(bet0 + 100);

  await call('cancel', { transactionId: 'c-' + tx, referenceId: tx, amount: 100, roundId: 'rv1' });
  await runDue();
  expect(await lock(lockId)).toMatchObject({ status: 'active', done: 0, completed_at: null });
  expect((await turnover.canWithdraw(userId)).allowed).toBe(false);
  expect(await vip()).toBe(vip0);
  expect(await dayBet()).toBe(bet0);

  // একই বাতিল আবার এলে বা জব আবার চললে দ্বিতীয়বার কমে না
  await call('cancel', { transactionId: 'c-' + tx, referenceId: tx, amount: 100, roundId: 'rv1' });
  const again = await pool.query(`SELECT payload FROM job_queue WHERE type = 'casino_bet_reversal' AND payload->>'userId' = $1`, [String(userId)]);
  for (const j of again.rows) await handlers.casino_bet_reversal(j.payload, { id: 1 });
  expect(await lock(lockId)).toMatchObject({ status: 'active', done: 0 });
  expect(await vip()).toBe(vip0);
  await pool.query('DELETE FROM deposit_turnovers WHERE id = $1', [lockId]);
});

test('হিসাব হওয়ার আগে বাতিল: কিছুই গোনা হয় না, কিছুই কমে না', async () => {
  const lockId = await newLock(80);
  const vip0 = await vip();
  const tx = 'bet-' + crypto.randomBytes(4).toString('hex');
  await call('bet', { transactionId: tx, amount: 40, roundId: 'rv2' });
  await call('cancel', { transactionId: 'c-' + tx, referenceId: tx, amount: 40, roundId: 'rv2' });
  await runDue();
  expect(await lock(lockId)).toMatchObject({ status: 'active', done: 0 });
  expect(await vip()).toBe(vip0);
  await pool.query('DELETE FROM deposit_turnovers WHERE id = $1', [lockId]);
});

test('বাজির আগেই পূরণ হওয়া লক ছোঁয়া হয় না; শুধু এই বাজির অংশ কমে', async () => {
  const old = await newLock(30);
  await pool.query(`UPDATE deposit_turnovers SET casino_done = 30, status = 'completed', completed_at = NOW() - INTERVAL '1 hour', created_at = NOW() - INTERVAL '2 hours' WHERE id = $1`, [old]);
  const cur = await newLock(500);
  const tx = 'bet-' + crypto.randomBytes(4).toString('hex');
  await call('bet', { transactionId: tx, amount: 60, roundId: 'rv3' });
  await runDue();
  expect(await lock(cur)).toMatchObject({ status: 'active', done: 60 });
  await call('cancel', { transactionId: 'c-' + tx, referenceId: tx, amount: 60, roundId: 'rv3' });
  await runDue();
  expect(await lock(cur)).toMatchObject({ status: 'active', done: 0 });
  expect(await lock(old)).toMatchObject({ status: 'completed', done: 30 });
  await pool.query('DELETE FROM deposit_turnovers WHERE id = ANY($1)', [[old, cur]]);
});
