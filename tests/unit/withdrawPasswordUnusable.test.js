// POST /payment/withdraw — শুধু-Google অ্যাকাউন্ট (password_unusable): পাসওয়ার্ড-ধাপ বাদ, PIN বাধ্যতামূলক।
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

const bcrypt = require('bcryptjs');
const { pool } = require('../../db');
const { verifyPin } = require('../../services/withdrawPin');
const { canWithdraw } = require('../../services/turnover');
const router = require('../../routes/payment');

const stack = router.stack
  .find((l) => l.route && l.route.path === '/withdraw' && l.route.methods.post)
  .route.stack.map((l) => l.handle);

const PASSWORD = 'SecurePass123';
let hash;
beforeAll(async () => { hash = await bcrypt.hash(PASSWORD, 4); });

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
    body: { method: 'bkash', account_number: '01700000000', amount: '500', ...body },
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

describe('password_unusable = true', () => {
  test('পিন আছে ও সঠিক → পাসওয়ার্ড ছাড়াই যাচাই পেরোয়', async () => {
    userRow({ password: hash, withdraw_pin_hash: 'h', password_unusable: true });
    await withdraw({ withdraw_pin: '135790' });
    expect(verifyPin).toHaveBeenCalledWith(7, '135790', '10.0.0.1');
    passedVerification();
  });

  test('পিন সেট করা নেই → payment_pin_setup_required', async () => {
    userRow({ password: hash, withdraw_pin_hash: null, password_unusable: true });
    expectRejected(await withdraw({}), 'payment_pin_setup_required');
  });

  test('পিন আছে কিন্তু পাঠানো হয়নি → payment_pin_required', async () => {
    userRow({ password: hash, withdraw_pin_hash: 'h', password_unusable: true });
    expectRejected(await withdraw({}), 'payment_pin_required');
  });

  test('ভুল পিন → প্রত্যাখ্যান', async () => {
    userRow({ password: hash, withdraw_pin_hash: 'h', password_unusable: true });
    verifyPin.mockResolvedValue({ success: false, attemptsLeft: 4 });
    expectRejected(await withdraw({ withdraw_pin: '000111' }), 'payment_pin_incorrect');
  });
});

describe('সাধারণ ইউজার (password_unusable = false) আগের মতোই', () => {
  test('ফাঁকা পাসওয়ার্ড → প্রত্যাখ্যান', async () => {
    userRow({ password: hash, withdraw_pin_hash: 'h', password_unusable: false });
    expectRejected(await withdraw({ password: '', withdraw_pin: '135790' }), 'payment_password_incorrect');
  });

  test('পাসওয়ার্ড ও পিন সঠিক → পেরোয়', async () => {
    userRow({ password: hash, withdraw_pin_hash: 'h', password_unusable: false });
    await withdraw({ password: PASSWORD, withdraw_pin: '135790' });
    passedVerification();
  });
});
