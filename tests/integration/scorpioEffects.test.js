// Scorpio-র খেলা থেকে বাকি হিসাব (টার্নওভার, VIP, ক্যাশব্যাক, মিশন, কমিশন, পয়েন্ট): বাজির ২ মিনিট পর
// (বাতিল হলে কিছুই নয়), জয় সাথে সাথে — সব ঠিক একবার।
const crypto = require('crypto');
const { pool } = require('../../db');
const queue = require('../../services/queue');
// হ্যান্ডলার ধরে রাখা: টেস্ট-ডিবির অন্য পুরনো জব এড়িয়ে শুধু এই ইউজারের জব চালাতে
const handlers = {};
const origRegister = queue.registerHandler;
queue.registerHandler = (t, fn) => { handlers[t] = fn; return origRegister(t, fn); };
require('../../services/queueHandlers');
queue.registerHandler = origRegister;
const wallet = require('../../services/scorpio/wallet');

const TOKEN = 'test-scorpio-token-effects';
let userId; let pid;
const env = { ...process.env };

beforeAll(async () => {
  process.env.SCORPIO_API_URL = 'https://scorpio.example';
  process.env.SCORPIO_API_TOKEN = TOKEN;
  process.env.SCORPIO_CURRENCY = 'BDT';
  userId = (await pool.query(`INSERT INTO users (username, password, coins) VALUES ($1,'x',1000) RETURNING id`, [`sce_${Date.now()}`])).rows[0].id;
  pid = `b420u${userId}`;
});
afterAll(() => { process.env = env; });

const call = (command, body) => wallet.handle({ command, playerId: pid, currency: 'BDT', providerId: 1, gameCode: 'vs20test', roundId: body.roundId || 'r1', ...body }, { signatureOk: true });
const jobs = (type) => pool.query(`SELECT payload, available_at FROM job_queue WHERE type = $1 AND payload->>'userId' = $2 ORDER BY id`, [type, String(userId)]).then((r) => r.rows);
const turnoverEvents = () => pool.query(`SELECT COUNT(*)::int AS n FROM turnover_events WHERE user_id = $1`, [userId]).then((r) => r.rows[0].n);
const vipTurnover = () => pool.query('SELECT COALESCE(total_turnover,0)::numeric AS t FROM users WHERE id = $1', [userId]).then((r) => Number(r.rows[0].t));

async function runDue() {
  // সময় এগিয়ে নেওয়া: এই ইউজারের অপেক্ষমাণ জব এখনই চালানো (কিউ-ওয়ার্কারের মতো, একবার করে)
  const r = await pool.query(`UPDATE job_queue SET status = 'completed' WHERE status = 'pending' AND payload->>'userId' = $1 RETURNING id, type, payload`, [String(userId)]);
  for (const j of r.rows) await handlers[j.type](j.payload, { id: j.id });
}

test('বাজি: সাথে সাথে নয়, ২ মিনিট পরের জব; তারপর টার্নওভার/VIP ঠিক একবার', async () => {
  const tx = 'bet-' + crypto.randomBytes(4).toString('hex');
  const r = await call('bet', { transactionId: tx, amount: 100 });
  expect(r.response.statusCode || r.response.status).toBeDefined();
  const j = await jobs('casino_bet_effects');
  expect(j).toHaveLength(1);
  expect(new Date(j[0].available_at).getTime()).toBeGreaterThan(Date.now() + 60 * 1000);
  await call('bet', { transactionId: tx, amount: 100 }); // একই বাজির পুনরাবৃত্তি — নতুন জব নয়
  expect(await jobs('casino_bet_effects')).toHaveLength(1);
  await runDue();
  expect(await vipTurnover()).toBe(100);
  await runDue();
  expect(await vipTurnover()).toBe(100);
});

test('বাতিল বাজি টার্নওভার/VIP-এ গোনা হয় না', async () => {
  const before = await vipTurnover();
  const tx = 'bet-' + crypto.randomBytes(4).toString('hex');
  await call('bet', { transactionId: tx, amount: 50, roundId: 'r2' });
  await call('cancel', { transactionId: 'c-' + tx, referenceId: tx, amount: 50, roundId: 'r2' });
  await runDue();
  expect(await vipTurnover()).toBe(before);
});

test('জয়ের হিসাব (স্ট্রিক/অ্যাচিভমেন্ট/ক্যাশব্যাক-জয়) সাথে সাথে কিউতে', async () => {
  const tx = 'win-' + crypto.randomBytes(4).toString('hex');
  await call('win', { transactionId: tx, amount: 30, roundId: 'r1' });
  const j = await jobs('provider_wallet_effects');
  expect(j.some((x) => x.payload.kind === 'win' && Number(x.payload.amount) === 30 && x.payload.provider === 'scorpio')).toBe(true);
  expect(await turnoverEvents()).toBeGreaterThanOrEqual(0);
});
