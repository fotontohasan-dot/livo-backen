// লগে অকারণ সতর্কতা নেই: ইচ্ছা করে বন্ধ রাখা জিনিস চুপ, ভুল সেটিং আগের মতোই জানায়, আর শাটডাউনে চলমান কাজ শেষ হয়।
jest.mock('../../db', () => {
  const query = jest.fn(async (sql) => ({ rows: /pg_try_advisory_lock/.test(sql) ? [{ locked: true }] : [], rowCount: 0 }));
  return { pool: { query, connect: jest.fn(async () => ({ query, release: jest.fn() })) } };
});
const { pool } = require('../../db');
const wallet = require('../../services/walletCallback');
const scheduler = require('../../services/scheduler');

describe('ওয়ালেট callback-এর বুট সতর্কতা', () => {
  const warned = (env) => { const logger = { warn: jest.fn() }; wallet.logBootWarnings(logger, env); return logger.warn.mock.calls.flat().join('\n'); };
  test('কিছুই বসানো নেই: চুপ, callback তবু বন্ধ', () => {
    expect(warned({})).toBe('');
    expect(wallet.bootWarnings({})).toHaveLength(4);
  });
  test('একটা ওয়ালেট আধা বসানো: শুধু সেটার সতর্কতা', () => {
    const text = warned({ WALLET_CALLBACK_NAGAD_DOC_CONFIRMED: 'true' });
    expect(text).toMatch(/nagad: WALLET_CALLBACK_NAGAD_PUBLIC_KEY/);
    expect(text).not.toMatch(/bkash|rocket|upay/);
  });
});

describe('শাটডাউনে scheduler', () => {
  const key = 'daily_cleanup';
  const original = scheduler.JOB_DEFINITIONS[key].handler;
  let err;
  beforeEach(() => { err = jest.spyOn(console, 'error').mockImplementation(() => {}); jest.spyOn(console, 'log').mockImplementation(() => {}); pool.query.mockClear(); });
  afterEach(() => { scheduler.JOB_DEFINITIONS[key].handler = original; scheduler.stop(); jest.restoreAllMocks(); });

  test('চলমান কাজ শেষ হওয়া পর্যন্ত অপেক্ষা করে, নতুন কাজ নেয় না', async () => {
    await scheduler.start();
    let finish;
    scheduler.JOB_DEFINITIONS[key].handler = () => new Promise((r) => { finish = r; });
    const run = scheduler.runJob(key);
    await new Promise((r) => setImmediate(r));
    scheduler.stop();
    let drained = false;
    const d = scheduler.drain().then((v) => { drained = true; return v; });
    await new Promise((r) => setImmediate(r));
    expect(drained).toBe(false);
    expect(await scheduler.runJob('gateway_deposit_reconcile')).toMatchObject({ skipped: true });
    finish('ok');
    expect(await d).toBe(true);
    expect((await run).status).toBe('success');
  });

  test('সময় পেরোলে আটকে থাকে না; মাঝপথে থামা কাজ error, রিট্রাই বা ব্যর্থতার লগ নয়', async () => {
    await scheduler.start();
    let fail;
    const handler = jest.fn(() => new Promise((_, r) => { fail = r; }));
    scheduler.JOB_DEFINITIONS[key].handler = handler;
    const run = scheduler.runJob(key);
    await new Promise((r) => setImmediate(r));
    scheduler.stop();
    expect(await scheduler.drain(20)).toBe(false);
    pool.query.mockClear();
    fail(new Error('Cannot use a pool after calling end on the pool'));
    expect((await run).status).toBe('interrupted');
    expect(handler).toHaveBeenCalledTimes(1);
    expect(err).not.toHaveBeenCalled();
    expect(pool.query.mock.calls.flat().join()).not.toMatch(/INSERT INTO cron_job_logs/);
  });

  test('স্বাভাবিক সময়ে আসল ব্যর্থতা আগের মতোই error হিসেবে লগ হয়', async () => {
    await scheduler.start();
    const max = scheduler.JOB_DEFINITIONS[key].maxRetries;
    scheduler.JOB_DEFINITIONS[key].maxRetries = 0;
    scheduler.JOB_DEFINITIONS[key].handler = async () => { throw new Error('আসল সমস্যা'); };
    try { expect((await scheduler.runJob(key)).status).toBe('error'); } finally { scheduler.JOB_DEFINITIONS[key].maxRetries = max; }
    expect(err).toHaveBeenCalled();
  });
});
