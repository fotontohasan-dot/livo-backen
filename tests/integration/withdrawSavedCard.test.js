// উইথড্র শুধু নিজের সেভ করা অ্যাকাউন্টে: নম্বর ও মেথড bank_cards থেকে আসে, ফর্মের লেখা মানা হয় না।
// নতুন অ্যাকাউন্ট যোগ হলে নোটিশ যায়, আর সাথে সাথেই সেটা দিয়ে উইথড্র চলে।
const { pool } = require('../../db');
const { extractCsrfToken, REALISTIC_UA } = require('../helpers/app');
const { PASSWORD, WITHDRAW_PIN, openWithdrawWindow, makeWithdrawUser } = require('../helpers/withdrawUser');

const addCard = async (id, name, number, kind = 'ewallet') => String((await pool.query(
  'INSERT INTO bank_cards (user_id, bank_name, account_number, wallet_kind) VALUES ($1, $2, $3, $4) RETURNING id', [id, name, number, kind])).rows[0].id);
const requests = async (id) => (await pool.query(
  `SELECT method, account_number, amount::int FROM payment_requests WHERE user_id = $1 AND type = 'withdraw' ORDER BY id`, [id])).rows;
const coins = async (id) => Number((await pool.query('SELECT coins FROM users WHERE id = $1', [id])).rows[0].coins);
async function send(u, url, body) {
  const page = await u.agent.get('/payment/withdraw').set('User-Agent', REALISTIC_UA);
  return u.agent.post(url).set('User-Agent', REALISTIC_UA).type('form').send({ ...body, _csrf: extractCsrfToken(page.text) });
}
const withdraw = (u, body) => send(u, '/payment/withdraw', { amount: '500', password: PASSWORD, withdraw_pin: WITHDRAW_PIN, ...body });

let u; let other;
beforeAll(async () => {
  await openWithdrawWindow();
  u = await makeWithdrawUser(5000); other = await makeWithdrawUser(0);
});

test('নম্বর ও মেথড সেভ করা অ্যাকাউন্ট থেকে আসে, ফর্মে অন্য কিছু থাকলেও', async () => {
  const card = await addCard(u.id, 'Nagad', '01811110001');
  await withdraw(u, { wallet_id: card, method: 'bkash', account_number: '01999999999' });
  const crypto = await addCard(u.id, 'USDT (TRC20)', 'TAddr0001', 'crypto');
  await withdraw(u, { wallet_id: crypto });
  const bank = await addCard(u.id, 'Local Bank', '1234567890');
  await withdraw(u, { wallet_id: bank });
  expect(await requests(u.id)).toEqual([
    { method: 'nagad', account_number: '01811110001', amount: 500 },
    { method: 'crypto', account_number: 'TAddr0001', amount: 500 },
    { method: 'bank', account_number: '1234567890', amount: 500 }]);
  expect(await coins(u.id)).toBe(3500);
});

test('অন্যের, মোছা বা ভুল id এবং শুধু নম্বর দিয়ে উইথড্র হয় না, টাকা কাটে না', async () => {
  const before = [await requests(u.id), await coins(u.id)];
  const theirs = await addCard(other.id, 'bKash', '01711110002');
  const gone = await addCard(u.id, 'bKash', '01711110003');
  await pool.query('DELETE FROM bank_cards WHERE id = $1', [gone]);
  for (const body of [{ wallet_id: theirs }, { wallet_id: gone }, { wallet_id: '1 OR 1=1' }, { wallet_id: ['1', '2'] }, { wallet_id: '99999999999999' },
    { method: 'bkash', account_number: '01711110002' }]) {
    expect((await withdraw(u, body)).headers.location).toBe('/payment/withdraw');
  }
  expect([await requests(u.id), await coins(u.id)]).toEqual(before);
});

test.each(['/profile/add-bank-card', '/profile/cards/add'])('%s: নতুন অ্যাকাউন্টের নোটিশ যায়, পুরো নম্বর নয়; অপেক্ষা ছাড়াই ব্যবহার করা যায়', async (url) => {
  const number = url.includes('cards') ? '01611114321' : '01611118765';
  const notes = async () => (await pool.query('SELECT title, message FROM notifications WHERE user_id = $1 ORDER BY id DESC', [u.id])).rows;
  await send(u, url, { bank_name: 'bKash', account_number: number, wallet_kind: 'ewallet' });
  const [n] = (await notes()).filter((x) => x.title === require('../../locales/bn.json').card_added_title);
  expect(n.message).toContain(number.slice(-4));
  expect(n.message).not.toContain(number);
  const id = String((await pool.query('SELECT id FROM bank_cards WHERE user_id = $1 AND account_number = $2', [u.id, number])).rows[0].id);
  await withdraw(u, { wallet_id: id });
  expect((await requests(u.id)).pop()).toEqual({ method: 'bkash', account_number: number, amount: 500 });
  const count = (await notes()).length;
  await send(u, url, { bank_name: 'bKash', account_number: number, wallet_kind: 'ewallet' }); // ডুপ্লিকেট: যোগ হয় না, নোটিশও নয়
  expect((await notes()).length).toBe(count);
});
