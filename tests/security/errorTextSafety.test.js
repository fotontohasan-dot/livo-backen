// ডায়াগনস্টিক পাতায় কাঁচা এরর নয়, আর বাইরের সংযোগে সার্টিফিকেট যাচাই চালু।
const fs = require('fs');
const path = require('path');
const { providerErrorText, PublicError } = require('../../utils/safeError');

const ROOT = path.join(__dirname, '..', '..');
const read = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8');

describe('providerErrorText', () => {
  beforeEach(() => jest.spyOn(console, 'error').mockImplementation(() => {}));
  afterEach(() => jest.restoreAllMocks());

  test('ভেতরের মেসেজ ফেরে না, শুধু কোড; আসল কারণ লগে', () => {
    const err = Object.assign(new Error('connect ECONNREFUSED 10.0.0.5:5432 user=livo'), { code: 'ECONNREFUSED' });
    expect(providerErrorText(err, 'x')).toBe('failed (ECONNREFUSED) — see server log');
    expect(console.error).toHaveBeenCalledWith('x error:', err.message);
    expect(providerErrorText(new Error('/srv/app/secret'))).not.toContain('/srv');
  });
  test('প্রোভাইডারের নিজের উত্তর ও ইচ্ছাকৃত বার্তা থাকে', () => {
    expect(providerErrorText({ providerMessage: 'merchant closed' })).toBe('merchant closed');
    expect(providerErrorText(new PublicError('ভুল নাম'))).toBe('ভুল নাম');
  });
});

test('/api/admin/db-live/health ব্যর্থ হলে ভেতরের এরর দেখায় না', async () => {
  jest.spyOn(console, 'error').mockImplementation(() => {});
  const svc = require('../../services/dbLiveService');
  jest.spyOn(svc, 'health').mockRejectedValue(new Error('password authentication failed for user "livo"'));
  const app = require('express')().use(require('../../routes/dbLiveAdmin'));
  const res = await require('supertest')(app).get('/health');
  expect(res.status).toBe(500);
  expect(res.text).not.toMatch(/password|livo/);
  jest.restoreAllMocks();
});

test('চলমান কোডে সার্টিফিকেট যাচাই বন্ধ নেই (db.js-এর staging ব্যতিক্রম ছাড়া)', () => {
  const files = ['app.js', 'worker.js', 'server.js'].filter((f) => fs.existsSync(path.join(ROOT, f)));
  for (const dir of ['routes', 'services', 'middleware', 'utils', 'queues']) {
    if (fs.existsSync(path.join(ROOT, dir))) files.push(...fs.readdirSync(path.join(ROOT, dir), { recursive: true }).filter((f) => f.endsWith('.js')).map((f) => path.join(dir, f)));
  }
  expect(files.length).toBeGreaterThan(100);
  expect(files.filter((f) => /rejectUnauthorized:\s*false|NODE_TLS_REJECT_UNAUTHORIZED/.test(read(f)))).toEqual([]);
});
