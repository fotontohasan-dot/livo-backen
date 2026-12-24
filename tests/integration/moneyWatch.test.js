// ব্যালেন্স বনাম লেজার, বারবার ভুল লগইন, বড় উইথড্র: কখন জানায়, কখন জানায় না।
jest.mock('../../services/telegramNotifications', () => ({
  ...jest.requireActual('../../services/telegramNotifications'), notifySecurityEvent: jest.fn().mockResolvedValue({ sent: true })
}));
const { pool } = require('../../db');
const { uniqueUsername, uniquePhone } = require('../helpers/app');
const { notifySecurityEvent } = require('../../services/telegramNotifications');
const watch = require('../../services/moneyWatch');

const makeUser = async () => (await pool.query(`INSERT INTO users (username, phone, password, coins) VALUES ($1,$2,'x',0) RETURNING id`, [uniqueUsername('mw'), uniquePhone()])).rows[0].id;
const move = (id, amount, ledger = amount) => pool.query('UPDATE users SET coins = coins + $2 WHERE id = $1', [id, amount])
  .then(() => ledger && pool.query(`INSERT INTO coin_transactions (user_id, amount, type) VALUES ($1,$2,'test')`, [id, ledger]));

beforeEach(async () => { notifySecurityEvent.mockClear(); await pool.query("DELETE FROM rate_limits WHERE key LIKE 'alert:%'"); });
afterAll(() => pool.query('DELETE FROM balance_checks'));

test('ভিত্তির পর লেজারসহ বদলে চুপ; লেজারের বাইরের বদল একবারই জানায়, ব্যালেন্স বদলায় না', async () => {
  await pool.query('DELETE FROM balance_checks');
  const [a, b] = [await makeUser(), await makeUser()];
  await move(a, 300, 0); // আগের অমিল ভিত্তিতে থাকে
  expect(await watch.checkBalances()).toEqual({ baseline: true, mismatches: 0 });
  await move(a, 50); await move(b, 500); await move(b, -120.5);
  expect(await watch.checkBalances()).toEqual({ baseline: false, mismatches: 0 });
  expect(notifySecurityEvent).not.toHaveBeenCalled();

  await move(b, 1000, 0);
  expect(await watch.checkBalances()).toEqual({ baseline: false, mismatches: 1 });
  expect(notifySecurityEvent).toHaveBeenCalledTimes(1);
  expect(JSON.stringify(notifySecurityEvent.mock.calls[0][0].fields)).toContain(`"ইউজার #${b}","+1000 টাকা"`);
  expect((await pool.query(`SELECT 1 FROM audit_logs WHERE action = 'BALANCE_LEDGER_MISMATCH' AND details::text LIKE $1`, [`%${b}%`])).rowCount).toBe(1);
  expect((await watch.checkBalances()).mismatches).toBe(0);
  expect(await watch.checkBalancesDaily()).toBeNull(); // দিনে একবার
  await pool.query(`UPDATE balance_checks SET checked_at = NOW() - INTERVAL '25 hours' WHERE user_id = 0`);
  expect(await watch.checkBalancesDaily()).toEqual({ baseline: false, mismatches: 0 });
  expect(Number((await pool.query('SELECT coins FROM users WHERE id = $1', [b])).rows[0].coins)).toBe(1379.5);
});

test('ভুল লগইন: সীমার নিচে চুপ, এক অ্যাকাউন্টে ১০ বা অ্যাডমিনে ৫ হলে জানায়', async () => {
  await pool.query('DELETE FROM failed_login_attempts');
  await pool.query(`UPDATE audit_logs SET created_at = NOW() - INTERVAL '1 day' WHERE action LIKE 'ADMIN_%FAILED'`);
  const u = await makeUser();
  const fail = (n) => pool.query(`INSERT INTO failed_login_attempts (identifier, user_id, ip) SELECT 'x', $1, '192.0.2.1' FROM generate_series(1, $2)`, [u, n]);
  await fail(9);
  expect((await watch.checkLogins()).alert).toBe(false);
  await fail(1);
  expect(await watch.checkLogins()).toMatchObject({ accounts: 1, alert: true });
  await pool.query('DELETE FROM failed_login_attempts');
  await pool.query(`INSERT INTO audit_logs (action, category, status) SELECT 'ADMIN_2FA_FAILED', 'auth', 'failure' FROM generate_series(1, 5)`);
  expect(await watch.checkLogins()).toMatchObject({ admin: 5, alert: true });
  expect(notifySecurityEvent).toHaveBeenCalledTimes(2);
});

test('এক IP থেকে বহু অ্যাকাউন্ট আর এক অ্যাকাউন্টে বহু IP দুটোই ধরে; একই খবর আবার যায় না', async () => {
  await pool.query('DELETE FROM failed_login_attempts');
  await pool.query("UPDATE audit_logs SET created_at = NOW() - INTERVAL '1 day' WHERE action LIKE 'ADMIN_%FAILED'");
  await pool.query("INSERT INTO failed_login_attempts (identifier, ip) SELECT 'guess' || i, '192.0.2.50' FROM generate_series(1, 9) i");
  expect(await watch.checkLogins()).toMatchObject({ ips: 0, alert: false });
  await pool.query("INSERT INTO failed_login_attempts (identifier, ip) VALUES ('guess10', '192.0.2.50')");
  expect(await watch.checkLogins()).toMatchObject({ ips: 1, spread: 0, alert: true });
  expect(await watch.checkLogins()).toMatchObject({ ips: 1, alert: false }); // একই খবর
  const u = await makeUser();
  await pool.query("INSERT INTO failed_login_attempts (identifier, user_id, ip) SELECT 'x', $1, '198.51.100.' || i FROM generate_series(1, 5) i", [u]);
  expect(await watch.checkLogins()).toMatchObject({ spread: 1, alert: true });
  expect(notifySecurityEvent).toHaveBeenCalledTimes(2);
  expect((await pool.query('SELECT is_banned FROM users WHERE id = $1', [u])).rows[0].is_banned).not.toBe(true); // শুধু জানায়
  await pool.query('DELETE FROM failed_login_attempts');
});

test('হঠাৎ অনেক রেজিস্ট্রেশন বা উইথড্র একবার জানায়; স্বাভাবিক ভিড়ে চুপ', async () => {
  await pool.query("UPDATE users SET created_at = NOW() - INTERVAL '3 days'");
  await pool.query("UPDATE payment_requests SET created_at = NOW() - INTERVAL '3 days'");
  await pool.query("UPDATE audit_logs SET created_at = NOW() - INTERVAL '3 days' WHERE action = 'PASSWORD_RESET_COMPLETED'");
  await pool.query("UPDATE firewall_bans SET updated_at = NOW() - INTERVAL '3 days'");
  const ask = (n, ago) => pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, status, created_at)
    SELECT $1, 'withdraw', 'bkash', 500, 'rejected', NOW() - make_interval(mins => $3 + i % 60) FROM generate_series(1, $2) i`, [u, n, ago]);
  const u = await makeUser();
  await pool.query('UPDATE users SET created_at = NOW() - INTERVAL \'3 days\' WHERE id = $1', [u]);
  expect(await watch.checkActivity()).toEqual({ seen: [], alerted: [] });
  await pool.query(`INSERT INTO payment_requests (user_id, type, method, amount, status) SELECT $1, 'withdraw', 'bkash', 500, 'rejected' FROM generate_series(1, 25)`, [u]);
  expect(await watch.checkActivity()).toEqual({ seen: ['withdraw'], alerted: ['withdraw'] });
  expect(await watch.checkActivity()).toEqual({ seen: ['withdraw'], alerted: [] });
  await ask(1000, 60); // ব্যস্ত দিন: ১০ মিনিটে গড়ে ৭টা, ২৫টা তখন স্বাভাবিক
  expect((await watch.checkActivity()).seen).toEqual([]);
  expect(notifySecurityEvent).toHaveBeenCalledTimes(1);
  await pool.query('DELETE FROM payment_requests WHERE user_id = $1', [u]);
});

test('বড় উইথড্রর সীমা', () => {
  expect(watch.alertLargeWithdraw({ requestId: 1, userId: 2, amount: 19999 })).toBe(false);
  expect(watch.alertLargeWithdraw({ requestId: 1, userId: 2, amount: 20000 })).toBe(true);
  process.env.LARGE_WITHDRAW_ALERT = '500';
  expect(watch.alertLargeWithdraw({ requestId: 1, userId: 2, amount: 600 })).toBe(true);
  delete process.env.LARGE_WITHDRAW_ALERT;
  expect(notifySecurityEvent).toHaveBeenCalledTimes(2);
});
