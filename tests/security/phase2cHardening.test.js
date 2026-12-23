const { redactUrl } = require('../../utils/redactUrl');
const { backUrl } = require('../../utils/redirectBack');
const { sessionUser } = require('../../utils/sessionUser');
describe('phase2c hardening helpers', () => {
  test('redactUrl strips query and token segments', () => {
    expect(redactUrl('/reset-password/abc123?x=1')).toBe('/reset-password/[redacted]');
    expect(redactUrl('/verify-email/deadbeef?u=a@b.c')).toBe('/verify-email/[redacted]');
    expect(redactUrl('/admin/users?q=0171')).toBe('/admin/users');
  });
  test('backUrl rejects backslash protocol-relative', () => {
    const req = (r) => ({ get: (h) => h.toLowerCase() === 'host' ? 'example.com' : r });
    expect(backUrl(req('/\\evil.example'), '/safe')).toBe('/safe');
    expect(backUrl(req('//evil.example'), '/safe')).toBe('/safe');
    expect(backUrl(req('/profile'), '/safe')).toBe('/profile');
  });
  test('sessionUser allowlist drops credential fields', () => {
    const u = sessionUser({ id: 1, username: 'a', password: 'x', totp_secret: 'y', withdraw_pin_hash: 'z', transaction_password: 'w', coins: 5 });
    expect(u).toEqual({ id: 1, username: 'a', coins: 5 });
  });
});
