// services/gameAlerts.js — Telegram-এ গেম সমস্যার সতর্কবার্তা
const ga = require('../../services/gameAlerts');

beforeEach(() => ga._reset());
const flush = () => new Promise((r) => setImmediate(r));

test('প্রথমবার পাঠায়, category games', async () => {
  const notify = jest.fn().mockResolvedValue({ sent: true });
  expect(ga.alert('launch_failed', 'db-esports', { error: '403 ip not allowed' }, { notify, now: 1e9 })).toBe(true);
  await flush();
  expect(notify).toHaveBeenCalledTimes(1);
  const [text, opts] = notify.mock.calls[0];
  expect(opts).toMatchObject({ category: 'games' });
  expect(text).toContain('গেম চালু হয়নি');
  expect(text).toContain('db-esports');
  expect(text).toContain('403 ip not allowed');
});

test('একই সমস্যা throttle হয়, পরের বার্তায় "আরও N বার"', async () => {
  const notify = jest.fn().mockResolvedValue({ sent: true });
  const t0 = 1e9;
  expect(ga.alert('sync_failed', 'db-slots', {}, { notify, now: t0 })).toBe(true);
  expect(ga.alert('sync_failed', 'db-slots', {}, { notify, now: t0 + 1000 })).toBe(false);
  expect(ga.alert('sync_failed', 'db-slots', {}, { notify, now: t0 + 2000 })).toBe(false);
  // অন্য প্রোভাইডার আলাদা
  expect(ga.alert('sync_failed', 'db-live', {}, { notify, now: t0 + 2000 })).toBe(true);
  expect(ga.alert('sync_failed', 'db-slots', {}, { notify, now: t0 + ga.THROTTLE_MS + 1 })).toBe(true);
  await flush();
  expect(notify).toHaveBeenCalledTimes(3);
  expect(notify.mock.calls[2][0]).toContain('আরও 2 বার');
});

test('HTML escape — প্রোভাইডারের error টেক্সট মেসেজ ভাঙে না', () => {
  const text = ga.format('callback_error', 'p<x>', { error: '<b>&bad</b>' }, 0, 1e9);
  expect(text).toContain('p&lt;x&gt;');
  expect(text).toContain('&lt;b&gt;&amp;bad&lt;/b&gt;');
});

test('callbackResult: শুধু signature / সার্ভার error-এ পাঠায়, ব্যবসায়িক "না"-তে নয়', async () => {
  const notify = jest.fn().mockResolvedValue({ sent: true });
  const o = { signCodes: [101], errorCodes: [500, 403], ip: '1.2.3.4' };
  expect(ga.callbackResult('db-esports', 'transfer', 600, o, { notify, now: 1e9 })).toBe(false); // balance কম
  expect(ga.callbackResult('db-esports', 'transfer', 601, o, { notify, now: 1e9 })).toBe(false); // ইউজার নেই
  expect(ga.callbackResult('db-esports', 'transfer', 101, o, { notify, now: 1e9 })).toBe(true);
  expect(ga.callbackResult('db-esports', 'balance', '500', o, { notify, now: 1e9 })).toBe(true);
  await flush();
  expect(notify.mock.calls[0][0]).toContain('signature মিলছে না');
  expect(notify.mock.calls[1][0]).toContain('কলব্যাকে সার্ভার error');
});

test('notify ব্যর্থ হলেও throw করে না', async () => {
  const notify = jest.fn().mockRejectedValue(new Error('telegram down'));
  const spy = jest.spyOn(console, 'error').mockImplementation(() => {});
  expect(() => ga.alert('job_failed', null, { job: 'x' }, { notify, now: 1e9 })).not.toThrow();
  await flush(); await flush();
  spy.mockRestore();
});

test('টেস্ট env-এ notify ছাড়া কিছু পাঠায় না', () => {
  expect(ga.alert('launch_failed', 'db-slots', {})).toBe(false);
});

test('mask', () => {
  expect(ga.mask('slt00000012')).toBe('sl***12');
  expect(ga.mask('abc')).toBe('abc');
});
