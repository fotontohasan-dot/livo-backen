// উইথড্র-যোগ্য টেস্ট ইউজার: রেজিস্টার → ইমেইল ভেরিফাইড → KYC approved → ব্যালেন্স।
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, REALISTIC_UA } = require('./app');

const bcrypt = require('bcryptjs');

const PASSWORD = 'SecurePass123';
// উইথড্রে Withdraw PIN বাধ্যতামূলক, তাই টেস্ট ইউজারের PIN আগেই সেট করা হয়
const WITHDRAW_PIN = '284719';

async function openWithdrawWindow() {
  await pool.query(
    `INSERT INTO site_settings (key, value) VALUES ('withdrawal_window_mode', 'open')
     ON CONFLICT (key) DO UPDATE SET value = 'open'`
  );
}

/** ইউজারের সেভ করা অ্যাকাউন্টের id (উইথড্র ফর্মের wallet_id); না থাকলে বানায় */
async function walletIdOf(userId) {
  const old = await pool.query('SELECT id FROM bank_cards WHERE user_id = $1 ORDER BY id LIMIT 1', [userId]);
  if (old.rows[0]) return String(old.rows[0].id);
  return String((await pool.query(
    `INSERT INTO bank_cards (user_id, bank_name, account_number, wallet_kind) VALUES ($1, 'bKash', '01700000000', 'ewallet') RETURNING id`, [userId])).rows[0].id);
}

async function makeWithdrawUser(coins) {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('wd');
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form').send({
    username, phone: uniquePhone(), password: PASSWORD, confirmPassword: PASSWORD, _csrf: token
  });
  const id = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0].id;
  await pool.query('UPDATE users SET email_verified = true, coins = $2, withdraw_pin_hash = $3 WHERE id = $1',
    [id, coins, await bcrypt.hash(WITHDRAW_PIN, 4)]);
  await pool.query(
    `INSERT INTO kyc_requests (user_id, full_name, document_type, document_number, status)
     VALUES ($1, 'Test User', 'nid', '1234567890', 'approved')`,
    [id]
  );
  return { agent, id };
}

async function withdraw(user, amount) {
  const page = await user.agent.get('/payment/withdraw').set('User-Agent', REALISTIC_UA);
  return user.agent.post('/payment/withdraw').set('User-Agent', REALISTIC_UA).type('form').send({
    wallet_id: await walletIdOf(user.id), amount: String(amount), password: PASSWORD, withdraw_pin: WITHDRAW_PIN,
    _csrf: extractCsrfToken(page.text)
  });
}

module.exports = { walletIdOf, PASSWORD, WITHDRAW_PIN, openWithdrawWindow, makeWithdrawUser, withdraw };
