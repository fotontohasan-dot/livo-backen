// K10 — probe (ডেডলক ভাঙা), ব্যর্থতা-গণনার নিয়ম (শুধু টাইমআউট/নেটওয়ার্ক/5xx/429; 4xx নয়), শুধু-পড়া probe।
jest.mock('../../services/autoSuspend', () => ({ recordOutcome: jest.fn() }));

const autoSuspendMock = require('../../services/autoSuspend');
const { integrationFetch } = require('../../utils/integrationHttp');

const resp = (status, ok = status >= 200 && status < 300) => ({ status, ok, headers: { get: () => null }, body: null });
let n = 0;
const uniq = () => `sports:t${Date.now()}_${n++}`; // প্রতি টেস্টে আলাদা নাম, যাতে breaker অবস্থা মেশে না

describe('ব্যর্থতা কী গোনা হয় (integrationFetch)', () => {
  const realFetch = global.fetch;
  afterEach(() => { global.fetch = realFetch; autoSuspendMock.recordOutcome.mockClear(); });

  test('5xx = ব্যর্থতা', async () => {
    global.fetch = jest.fn(async () => resp(503));
    const name = uniq();
    await integrationFetch(name, 'http://x.invalid/a');
    expect(autoSuspendMock.recordOutcome).toHaveBeenCalledWith(name, false, { rateLimited: false });
  });

  test('429 = ব্যর্থতা + rateLimited চিহ্ন', async () => {
    global.fetch = jest.fn(async () => resp(429));
    const name = uniq();
    await integrationFetch(name, 'http://x.invalid/a');
    expect(autoSuspendMock.recordOutcome).toHaveBeenCalledWith(name, false, { rateLimited: true });
  });

  test.each([400, 401, 403, 404, 422])('4xx (%i) গোনা হয় না — ব্যর্থতাও না, সফলতাও না', async (status) => {
    global.fetch = jest.fn(async () => resp(status));
    await integrationFetch(uniq(), 'http://x.invalid/a');
    expect(autoSuspendMock.recordOutcome).not.toHaveBeenCalled();
  });

  test('2xx = সফল', async () => {
    global.fetch = jest.fn(async () => resp(200));
    const name = uniq();
    await integrationFetch(name, 'http://x.invalid/a');
    expect(autoSuspendMock.recordOutcome).toHaveBeenCalledWith(name, true, { rateLimited: false });
  });

  test('নেটওয়ার্ক ত্রুটি = ব্যর্থতা', async () => {
    global.fetch = jest.fn(async () => { throw new Error('ECONNRESET'); });
    const name = uniq();
    await expect(integrationFetch(name, 'http://x.invalid/a')).rejects.toThrow();
    expect(autoSuspendMock.recordOutcome).toHaveBeenCalledWith(name, false);
  });

  test('টাইমআউট = ব্যর্থতা', async () => {
    global.fetch = jest.fn((url, opts) => new Promise((_, rej) => {
      opts.signal.addEventListener('abort', () => { const e = new Error('aborted'); e.name = 'AbortError'; rej(e); });
    }));
    const name = uniq();
    await expect(integrationFetch(name, 'http://x.invalid/a', {}, { timeoutMs: 30 })).rejects.toThrow();
    expect(autoSuspendMock.recordOutcome).toHaveBeenCalledWith(name, false);
  });
});

// ---------- probe ও নিজে-খোলা (আসল autoSuspend, মেমরি-স্টোর) ----------
describe('probe', () => {
  const actual = jest.requireActual('../../services/autoSuspend');

  function memoryStore(clock) {
    const rows = new Map();
    return {
      rows,
      async get(n) { return rows.get(n) || null; },
      async list() { return [...rows.values()]; },
      async suspend(n, { source, reason, detail }) {
        const prev = rows.get(n);
        const row = { name: n, suspended: true, source, reason, detail, suspended_at: prev && prev.suspended ? prev.suspended_at : new Date(clock.t), success_streak: 0, suspend_count: 1 };
        rows.set(n, row);
        return { transitioned: !(prev && prev.suspended), state: row };
      },
      async bumpSuccess(n) { const r = rows.get(n); if (!r || !r.suspended || r.source !== 'auto') return null; r.success_streak += 1; return { ...r }; },
      async resetStreak(n) { const r = rows.get(n); if (r && r.suspended && r.source === 'auto') r.success_streak = 0; },
      async resume(n) { const r = rows.get(n); if (!r || !r.suspended) return null; r.suspended = false; r.success_streak = 0; return { ...r }; }
    };
  }
  function setup() {
    const clock = { t: 1_000_000 };
    const store = memoryStore(clock);
    const svc = actual.createAutoSuspend({ store, now: () => clock.t, env: { AUTO_SUSPEND_CACHE_TTL_MS: '1' }, logger: { warn: () => {} }, audit: async () => {} });
    return { svc, store, clock };
  }
  const trip = async (svc, clock, name) => { for (let i = 0; i < 5; i++) { await svc.recordOutcome(name, false); clock.t += 10; } };

  test('ডিফল্ট probe ব্যবধান ২ মিনিট', () => {
    expect(actual.resolveConfig({}).probeIntervalMs).toBe(120000);
  });

  test('সাসপেন্ড অবস্থায় probe প্রতি ২ মিনিটে একবার; টানা ৩ সফল probe-এ নিজে খোলে (স্পোর্টস ও ক্যাসিনো)', async () => {
    for (const name of ['sports:cricket-feed', 'sports:football-feed', 'casino:db-games']) {
      const { svc, clock } = setup();
      const probe = jest.fn(async () => { await svc.recordOutcome(name, true); });
      svc.registerProbe(name, probe);
      await trip(svc, clock, name);
      expect(await svc.isSuspended(name)).toBe(true);

      expect(await svc.runProbes()).toBe(1);           // t0: probe #1
      clock.t += 60000;
      expect(await svc.runProbes()).toBe(0);           // ২ মিনিটের আগে নয়
      expect(probe).toHaveBeenCalledTimes(1);
      clock.t += 60000;
      expect(await svc.runProbes()).toBe(1);           // probe #2
      expect(await svc.isSuspended(name)).toBe(true);  // ২টায় নয়
      clock.t += 120000;
      expect(await svc.runProbes()).toBe(1);           // probe #3 → খোলে
      expect(await svc.isSuspended(name)).toBe(false);
    }
  });

  test('মাঝে ব্যর্থ probe ধারা শূন্য করে', async () => {
    const { svc, clock } = setup();
    const name = 'sports:cricket-feed';
    let okNext = true;
    svc.registerProbe(name, async () => { await svc.recordOutcome(name, okNext); });
    await trip(svc, clock, name);
    await svc.runProbes(); clock.t += 120000;
    await svc.runProbes(); clock.t += 120000;
    okNext = false; await svc.runProbes(); clock.t += 120000;   // ব্যর্থ → ধারা ০
    okNext = true;
    await svc.runProbes(); clock.t += 120000;
    await svc.runProbes(); clock.t += 120000;
    expect(await svc.isSuspended(name)).toBe(true);             // মাত্র ২ টানা সফল
    await svc.runProbes();
    expect(await svc.isSuspended(name)).toBe(false);            // ৩ টানা
  });

  test('হাতে সাসপেন্ডে probe চলে না', async () => {
    const { svc } = setup();
    const probe = jest.fn();
    svc.registerProbe('sports:cricket-feed', probe);
    await svc.manualSuspend('sports:cricket-feed', { by: 'admin', byId: 1 });
    expect(await svc.runProbes()).toBe(0);
    expect(probe).not.toHaveBeenCalled();
  });
});
