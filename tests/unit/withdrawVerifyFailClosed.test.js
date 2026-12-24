// POST /payment/withdraw — পিন যাচাই fail-closed। ডাটাবেস লাগে না।
jest.mock('../../db', () => ({ pool: { query: jest.fn(), connect: jest.fn() } }));
jest.mock('express-rate-limit', () => {
  const limiter = () => (req, res, next) => next();
  limiter.rateLimit = limiter;
  limiter.ipKeyGenerator = (ip) => ip;
  return limiter;
});
jest.mock('../../middleware/auth', () => {
  const pass = (req, res, next) => next();
  return { isAuth: pass, isAdminForbidden: pass, requireVerifiedEmail: pass, requireApprovedKyc: pass };
});
jest.mock('../../middleware/featureGate', () => ({ requireFeature: () => (req, res, next) => next() }));
jest.mock('../../middleware/withdrawalWindow', () => ({
  requireWithdrawalWindow: () => (req, res, next) => next(),
  attachWithdrawalWindow: () => (req, res, next) => next()
}));
jest.mock('../../services/withdrawPin', () => ({ verifyPin: jest.fn(), getPinStatus: jest.fn() }));
// রিসেট-পরবর্তী হোল্ড আলাদা টেস্টে (tests/integration/postResetHold.test.js); এখানে হোল্ড নেই ধরা
jest.mock('../../services/withdrawPolicy', () => ({
  ...jest.requireActual('../../services/withdrawPolicy'),
  resetHold: async () => ({ blocked: false, minutesLeft: 0 }),
  blockDuringHold: () => (req, res, next) => next()
}));
jest.mock('../../services/turnover', () => ({
  canWithdraw: jest.fn(), createBonus: jest.fn(), createDepositTurnover: jest.fn()
}));

const { pool } = require('../../db');
const { verifyPin } = require('../../services/withdrawPin');
const { canWithdraw } = require('../../services/turnover');
const router = require('../../routes/payment');

const stack = router.stack
  .find((l) => l.route && l.route.path === '/withdraw' && l.route.methods.post)
  .route.stack.map((l) => l.handle);

const PASSWORD = 'SecurePass123';

beforeEach(() => {
  jest.resetAllMocks();
  jest.spyOn(console, 'error').mockImplementation(() => {});
  // যাচাই পেরোলে টার্নওভার ধাপে থামানো হয় — টাকার পথে যাওয়ার দরকার নেই
  canWithdraw.mockResolvedValue({ allowed: false, pending: [] });
  verifyPin.mockResolvedValue({ success: true });
  // যাচাই পেরোলে উইথড্র transaction শুরু হয় — সেখানে সীমা না পেয়ে থামে, টাকার পথে যায় না
  pool.connect.mockResolvedValue({ query: jest.fn().mockResolvedValue({ rows: [] }), release: jest.fn() });
});

// যাচাই পেরিয়ে উইথড্র transaction-এ পৌঁছেছে কিনা
const passedVerification = () => expect(pool.connect).toHaveBeenCalled();
afterEach(() => { console.error.mockRestore(); });

const userRow = (row) => pool.query.mockResolvedValue({ rows: row ? [row] : [] });

async function withdraw(body) {
  const flashes = [];
  const req = {
    body: { wallet_id: '1', amount: '500', ...body },
    session: { user: { id: 7, username: 'u' } },
    ip: '10.0.0.1',
    t: (k) => k,
    flash: (type, msg) => flashes.push([type, msg])
  };
  const res = { redirect: jest.fn() };
  for (const handle of stack) {
    let advanced = false;
    await handle(req, res, () => { advanced = true; });
    if (!advanced) break;
  }
  return { flashes, res };
}

function expectRejected(out, key) {
  expect(out.flashes).toEqual([['error', key]]);
  expect(out.res.redirect).toHaveBeenCalledWith('/payment/withdraw');
  expect(canWithdraw).not.toHaveBeenCalled();
  expect(pool.connect).not.toHaveBeenCalled();
  expect(pool.query.mock.calls.some(([sql]) => /UPDATE users SET coins/.test(sql))).toBe(false);
}

test('লগইন পাসওয়ার্ড লাগে না: না পাঠালে বা ভুল পাঠালেও শুধু PIN ধরে সিদ্ধান্ত', async () => {
  userRow({ withdraw_pin_hash: 'h' });
  for (const body of [{}, { password: 'wrong' }]) {
    pool.connect.mockClear();
    await withdraw({ withdraw_pin: '135790', ...body });
    passedVerification();
  }
  verifyPin.mockResolvedValue({ success: false, attemptsLeft: 4 });
  pool.connect.mockClear(); canWithdraw.mockClear();
  expectRejected(await withdraw({ password: PASSWORD, withdraw_pin: '000111' }), 'payment_pin_incorrect');
});

describe('এরর হলে প্রত্যাখ্যান', () => {
  test('DB এরর', async () => {
    pool.query.mockRejectedValue(new Error('db down'));
    expectRejected(await withdraw({ password: PASSWORD }), 'payment_generic_error');
  });

  test('ইউজার সারি নেই', async () => {
    userRow(null);
    expectRejected(await withdraw({ password: PASSWORD }), 'payment_generic_error');
  });

  test('verifyPin এরর', async () => {
    userRow({ withdraw_pin_hash: 'h' });
    verifyPin.mockRejectedValue(new Error('boom'));
    expectRejected(await withdraw({ password: PASSWORD, withdraw_pin: '135790' }), 'payment_generic_error');
  });
});

describe('পিন', () => {
  beforeEach(() => userRow({ withdraw_pin_hash: 'h' }));

  test('পিন ছাড়া', async () => {
    expectRejected(await withdraw({ password: PASSWORD }), 'payment_pin_required');
  });

  test('ভুল পিন', async () => {
    verifyPin.mockResolvedValue({ success: false, attemptsLeft: 4 });
    expectRejected(await withdraw({ password: PASSWORD, withdraw_pin: '000111' }), 'payment_pin_incorrect');
  });

  test('লক হওয়া পিন', async () => {
    verifyPin.mockResolvedValue({ success: false, locked: true, remainingMs: 60000 });
    expectRejected(await withdraw({ password: PASSWORD, withdraw_pin: '135790' }), 'payment_pin_locked');
  });
});

test('পাসওয়ার্ড সঠিক হলেও PIN সেট না থাকলে payment_pin_setup_required (PIN বাধ্যতামূলক)', async () => {
  userRow({ withdraw_pin_hash: null });
  expectRejected(await withdraw({ password: PASSWORD }), 'payment_pin_setup_required');
});

test('পাসওয়ার্ড ও পিন কোনোটাই না থাকলে payment_pin_setup_required', async () => {
  userRow({ withdraw_pin_hash: null });
  expectRejected(await withdraw({}), 'payment_pin_setup_required');
});

describe('সঠিক তথ্যে যাচাই পেরোয়', () => {

  test('পাসওয়ার্ড ও পিন', async () => {
    userRow({ withdraw_pin_hash: 'h' });
    await withdraw({ password: PASSWORD, withdraw_pin: '135790' });
    expect(verifyPin).toHaveBeenCalledWith(7, '135790', '10.0.0.1');
    passedVerification();
  });
});
