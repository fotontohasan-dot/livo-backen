// Provider games open in an iframe on another https domain; CSP frame-src must allow it.
const helpers = require('./../helpers/app');

test('CSP frame-src allows https provider game frames, nothing else loosened', async () => {
  const res = await helpers.freshRequest().get('/');
  const csp = String(res.headers['content-security-policy'] || '');
  expect(csp).toMatch(/frame-src 'self' https:/);
  expect(csp).toMatch(/object-src 'none'/);
  expect(csp).toMatch(/frame-ancestors 'self'/);
});
