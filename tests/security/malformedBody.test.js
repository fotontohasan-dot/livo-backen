// ভাঙা বা অসম্পূর্ণ বডি: সার্ভার এরর নয়, সাধারণ ব্যর্থতা।
const { getCsrfAgent, REALISTIC_UA } = require('../helpers/app');

const BODIES = {
  'পাসওয়ার্ড ছাড়া': { identifier: 'nobody_here', username: 'nobody_here' },
  'পাসওয়ার্ড তালিকা': { identifier: 'nobody_here', username: 'nobody_here', password: ['a', 'b'] },
  'শূন্য-অক্ষর': { identifier: 'no\0body', username: 'no\0body', password: 'x\0y' }
};
const ROUTES = ['/login', '/admin/login', '/payment/sslcommerz/success', '/payment/sslcommerz/fail', '/payment/sslcommerz/cancel', '/payment/sslcommerz/ipn'];

test.each(ROUTES)('%s', async (route) => {
  const errors = jest.spyOn(console, 'error').mockImplementation(() => {});
  for (const body of Object.values(BODIES)) {
    const { agent, token } = await getCsrfAgent('/login');
    const res = await agent.post(route).set('User-Agent', REALISTIC_UA).type('form').send({ ...body, tran_id: 'a\0b', val_id: 'c\0', _csrf: token });
    expect(res.status).toBeLessThan(500);
  }
  const text = errors.mock.calls.flat().map(String).join('\n');
  errors.mockRestore();
  expect(text).not.toMatch(/invalid byte sequence|Illegal arguments/);
});

test('ভেতরের ঘরেও শূন্য-অক্ষর বাদ, বাকি মান অক্ষত', () => {
  const { bodyNormalize } = require('../../middleware/queryNormalize');
  const req = { body: { a: 'x\0y', b: ['1\0', { c: '\0z' }], n: 5, ok: true, z: null } };
  bodyNormalize(req, {}, () => {});
  expect(req.body).toEqual({ a: 'xy', b: ['1', { c: 'z' }], n: 5, ok: true, z: null });
});
