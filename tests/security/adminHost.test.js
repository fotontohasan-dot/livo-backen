const { createAdminHost } = require('../../middleware/adminHost');

function run(mw, { host, path = '/', method = 'GET' }) {
  const req = { hostname: host, path, method, originalUrl: path, headers: { host } };
  const out = { next: false, status: null, redirect: null };
  const res = {
    status(code) { out.status = code; return this; },
    end() { return this; },
    redirect(code, url) { out.status = code; out.redirect = url; return this; },
  };
  mw(req, res, () => { out.next = true; });
  return out;
}

describe('adminHost middleware', () => {
  const mw = createAdminHost({ ADMIN_HOST: 'adminbet.tech', CANONICAL_HOST: 'bet420.net' });

  test('admin path on admin host passes', () => {
    expect(run(mw, { host: 'adminbet.tech', path: '/admin/login' }).next).toBe(true);
    expect(run(mw, { host: 'www.adminbet.tech', path: '/admin' }).next).toBe(true);
    expect(run(mw, { host: 'adminbet.tech', path: '/payment/admin/x', method: 'POST' }).next).toBe(true);
  });

  test('admin path on main host is plain 404', () => {
    for (const p of ['/admin', '/admin/login', '/payment/admin', '/chat/admin', '/api/admin/db-live']) {
      const r = run(mw, { host: 'bet420.net', path: p });
      expect(r.next).toBe(false);
      expect(r.status).toBe(404);
    }
    expect(run(mw, { host: 'livo-backen-prpv.onrender.com', path: '/admin' }).status).toBe(404);
  });

  test('admin host root goes to admin login', () => {
    const r = run(mw, { host: 'adminbet.tech', path: '/' });
    expect(r.status).toBe(302);
    expect(r.redirect).toBe('/admin/login');
  });

  test('user pages on admin host redirect to main site', () => {
    const r = run(mw, { host: 'adminbet.tech', path: '/casino' });
    expect(r.status).toBe(302);
    expect(r.redirect).toBe('https://bet420.net/casino');
  });

  test('health and static assets pass on admin host', () => {
    expect(run(mw, { host: 'adminbet.tech', path: '/health' }).next).toBe(true);
    expect(run(mw, { host: 'adminbet.tech', path: '/css/app.css' }).next).toBe(true);
  });

  test('user site unaffected', () => {
    expect(run(mw, { host: 'bet420.net', path: '/' }).next).toBe(true);
    expect(run(mw, { host: 'bet420.net', path: '/casino' }).next).toBe(true);
  });

  test('no ADMIN_HOST = fallback, everything passes (lockout safety)', () => {
    const off = createAdminHost({});
    expect(run(off, { host: 'bet420.net', path: '/admin/login' }).next).toBe(true);
    expect(run(off, { host: 'anything.example', path: '/' }).next).toBe(true);
  });
});
