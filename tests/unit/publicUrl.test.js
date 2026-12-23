// utils/publicUrl.js — পাবলিক ঠিকানা কনফিগ থেকে আসে, প্রোডাকশনে https বাধ্যতামূলক।
const KEYS = ['PUBLIC_APP_URL', 'BASE_URL', 'NODE_ENV', 'APP_ENV'];
const saved = Object.fromEntries(KEYS.map((k) => [k, process.env[k]]));
afterEach(() => { for (const k of KEYS) { if (saved[k] === undefined) delete process.env[k]; else process.env[k] = saved[k]; } });

function load(env) {
  for (const k of KEYS) delete process.env[k];
  Object.assign(process.env, env);
  let m;
  jest.isolateModules(() => { m = require('../../utils/publicUrl'); });
  return m;
}
const req = { protocol: 'https', get: () => 'other.example' };

test('কনফিগ থাকলে রিকোয়েস্টের Host ব্যবহার হয় না', () => {
  const m = load({ NODE_ENV: 'test', PUBLIC_APP_URL: 'https://site.example/' });
  expect(m.getBaseUrl(req)).toBe('https://site.example');
  expect(m.buildUrl(req, '/a')).toBe('https://site.example/a');
  expect(m.buildUrl(req, 'a')).toBe('https://site.example/a');
});
test('প্রোডাকশনে কনফিগ না থাকলে বা http হলে ত্রুটি', () => {
  expect(() => load({ NODE_ENV: 'production' }).assertConfigured()).toThrow(/PUBLIC_APP_URL/);
  expect(() => load({ NODE_ENV: 'production', PUBLIC_APP_URL: 'http://site.example' }).assertConfigured()).toThrow(/https/);
  expect(load({ NODE_ENV: 'production', PUBLIC_APP_URL: 'https://site.example' }).assertConfigured()).toEqual({ ok: true, url: 'https://site.example' });
});
test('অবৈধ ঠিকানা বা অন্য প্রোটোকল বাতিল', () => {
  expect(() => load({ NODE_ENV: 'test', PUBLIC_APP_URL: 'not a url' }).getBaseUrl()).toThrow();
  expect(() => load({ NODE_ENV: 'test', PUBLIC_APP_URL: 'ftp://site.example' }).getBaseUrl()).toThrow();
});
test('ডেভেলপমেন্টে কনফিগ ছাড়া রিকোয়েস্ট বা localhost', () => {
  const m = load({ NODE_ENV: 'test' });
  expect(m.getBaseUrl(req)).toBe('https://other.example');
  expect(m.getBaseUrl()).toBe('http://localhost:3000');
  expect(m.assertConfigured()).toEqual({ ok: true, skipped: true });
});
