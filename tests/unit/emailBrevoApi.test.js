// services/email.js — BREVO_API_KEY থাকলে SMTP নয়, Brevo HTTPS API দিয়ে মেইল যায়
jest.mock('nodemailer', () => ({ createTransport: () => ({ sendMail: jest.fn(async () => ({ transport: 'smtp' })) }) }));
jest.mock('../../utils/integrationHttp', () => ({ integrationCall: (_name, fn) => fn() }));

function load(env) {
  for (const k of ['BREVO_API_KEY', 'SMTP_PASS', 'SMTP_USER', 'EMAIL_USER', 'EMAIL_PASS', 'MAIL_FROM', 'MAIL_FROM_NAME']) delete process.env[k];
  Object.assign(process.env, env);
  let mod;
  jest.isolateModules(() => { mod = require('../../services/email'); });
  return mod;
}

afterEach(() => { delete global.fetch; });

test('BREVO_API_KEY থাকলে Brevo API-তে সঠিক অনুরোধ যায়', async () => {
  const email = load({ BREVO_API_KEY: 'xkeysib-test', MAIL_FROM: 'no-reply@bet420.net' });
  global.fetch = jest.fn(async () => ({ ok: true, status: 201, text: async () => '{"messageId":"<m1@brevo>"}' }));

  expect(email.emailTransport()).toBe('brevo-api');
  await email.sendPasswordReset('user@example.com', 'https://bet420.net/reset-password/abc', 15);

  expect(global.fetch).toHaveBeenCalledTimes(1);
  const [url, opts] = global.fetch.mock.calls[0];
  expect(url).toBe('https://api.brevo.com/v3/smtp/email');
  expect(opts.headers['api-key']).toBe('xkeysib-test');
  const body = JSON.parse(opts.body);
  expect(body.sender).toEqual({ name: 'BET420', email: 'no-reply@bet420.net' });
  expect(body.to).toEqual([{ email: 'user@example.com' }]);
  expect(body.htmlContent).toContain('https://bet420.net/reset-password/abc');
  expect(body.htmlContent).toContain('১৫ মিনিট');
});

test('Brevo-র error বার্তা ধরা পড়ে (key লগে যায় না)', async () => {
  const email = load({ BREVO_API_KEY: 'xkeysib-secret', MAIL_FROM: 'x@bet420.net' });
  global.fetch = jest.fn(async () => ({ ok: false, status: 400, text: async () => '{"code":"invalid_parameter","message":"sender is not valid"}' }));
  const spy = jest.spyOn(console, 'error').mockImplementation(() => {});
  await expect(email.sendOTP('u@example.com', '123456')).rejects.toThrow(/Brevo API 400: invalid_parameter sender is not valid/);
  expect(spy.mock.calls.flat().join(' ')).not.toContain('xkeysib-secret');
  spy.mockRestore();
});

test('API key SMTP_PASS-এ বসানো থাকলেও API ব্যবহার হয়; SMTP key হলে SMTP থাকে', () => {
  expect(load({ SMTP_PASS: 'xkeysib-abc' }).emailTransport()).toBe('brevo-api');
  expect(load({ SMTP_PASS: 'xsmtpsib-abc' }).emailTransport()).toBe('smtp');
  expect(load({ EMAIL_USER: 'a@gmail.com', EMAIL_PASS: 'p' }).emailTransport()).toBe('smtp');
});

test('parseFrom', () => {
  const { parseFrom } = load({})._internals;
  expect(parseFrom('"BET420" <no-reply@bet420.net>')).toEqual({ name: 'BET420', email: 'no-reply@bet420.net' });
  expect(parseFrom('a@b.com')).toEqual({ email: 'a@b.com' });
});
