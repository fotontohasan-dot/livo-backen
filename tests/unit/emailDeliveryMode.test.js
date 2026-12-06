// services/email.js sendQueuedEmail — কিউ worker না থাকলে মেইল সরাসরি যায়
jest.mock('nodemailer', () => ({ createTransport: () => ({ sendMail: jest.fn(async () => ({})) }) }));
jest.mock('../../utils/integrationHttp', () => ({ integrationCall: (_n, fn) => fn() }));

const queueMock = { enqueue: jest.fn(async () => 42), hasLiveQueueWorker: jest.fn(async () => false) };
jest.mock('../../services/queue', () => queueMock);

function load(env) {
  for (const k of ['EMAIL_DELIVERY', 'BREVO_API_KEY', 'MAIL_FROM']) delete process.env[k];
  Object.assign(process.env, { BREVO_API_KEY: 'xkeysib-t', MAIL_FROM: 'no-reply@bet420.net' }, env);
  let mod;
  jest.isolateModules(() => { mod = require('../../services/email'); });
  return mod;
}

beforeEach(() => {
  queueMock.enqueue.mockClear();
  queueMock.hasLiveQueueWorker.mockReset().mockResolvedValue(false);
  global.fetch = jest.fn(async () => ({ ok: true, status: 201, text: async () => '{"messageId":"m"}' }));
  jest.spyOn(console, 'log').mockImplementation(() => {});
  jest.spyOn(console, 'error').mockImplementation(() => {});
});
afterEach(() => { delete global.fetch; jest.restoreAllMocks(); });

const reset = { resetUrl: 'https://bet420.net/reset-password/t', ttlMinutes: 15 };

test('auto + কোনো worker নেই → সরাসরি Brevo-তে যায়, কিউতে নয়', async () => {
  const email = load({});
  await expect(email.sendQueuedEmail('password_reset', 'u@example.com', reset)).resolves.toBe('inline');
  expect(global.fetch).toHaveBeenCalledTimes(1);
  expect(queueMock.enqueue).not.toHaveBeenCalled();
});

test('auto + worker জীবিত → কিউতে যায়', async () => {
  queueMock.hasLiveQueueWorker.mockResolvedValue(true);
  const email = load({});
  await email.sendQueuedEmail('password_reset', 'u@example.com', reset);
  expect(global.fetch).not.toHaveBeenCalled();
  expect(queueMock.enqueue).toHaveBeenCalledWith('email', expect.objectContaining({ kind: 'password_reset', to: 'u@example.com' }));
});

test('সরাসরি পাঠানো ব্যর্থ হলে কিউতে রেখে দেয়', async () => {
  global.fetch = jest.fn(async () => ({ ok: false, status: 401, text: async () => '{"code":"unauthorized","message":"Key not found"}' }));
  const email = load({});
  await expect(email.sendQueuedEmail('otp', 'u@example.com', { otp: '123456' })).resolves.toBe(42);
  expect(queueMock.enqueue).toHaveBeenCalledTimes(1);
});

test('EMAIL_DELIVERY=queue → সবসময় কিউ; inline → সবসময় সরাসরি', async () => {
  queueMock.hasLiveQueueWorker.mockResolvedValue(false);
  await load({ EMAIL_DELIVERY: 'queue' }).sendQueuedEmail('otp', 'u@example.com', { otp: '1' });
  expect(global.fetch).not.toHaveBeenCalled();
  queueMock.hasLiveQueueWorker.mockResolvedValue(true);
  await load({ EMAIL_DELIVERY: 'inline' }).sendQueuedEmail('otp', 'u@example.com', { otp: '1' });
  expect(global.fetch).toHaveBeenCalledTimes(1);
});
