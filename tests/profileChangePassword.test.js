// tests/profileChangePassword.test.js
// প্রত্যাশিত আচরণ নিচের টেস্টগুলোর নামেই লেখা।

const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('./helpers/app');
const { pool } = require('../db');
const passwordHash = require('../services/passwordHash');

async function makeLoggedInUser(password = 'OriginalPass123') {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password, confirmPassword: password, _csrf: token });
  const row = (await pool.query('SELECT id, password FROM users WHERE username=$1', [username])).rows[0];
  return { agent, token, userId: row.id, originalHash: row.password };
}

describe('POST /profile/change-password — নতুন পাসওয়ার্ডের ন্যূনতম দৈর্ঘ্য', () => {
  test('৬ ক্যারেক্টারের কম নতুন পাসওয়ার্ড প্রত্যাখ্যাত হয়, পুরনো পাসওয়ার্ড অপরিবর্তিত থাকে', async () => {
    const U = await makeLoggedInUser();

    const res = await U.agent.post('/profile/change-password').set('X-CSRF-Token', U.token)
      .type('form').send({ current_password: 'OriginalPass123', new_password: 'shrt1', confirmPassword: 'shrt1' });

    expect(res.status).toBe(302); // flash + redirect, ৫xx নয়

    const row = await pool.query('SELECT password FROM users WHERE id=$1', [U.userId]);
    expect(row.rows[0].password).toBe(U.originalHash); // বদলায়নি

    // পুরনো পাসওয়ার্ড দিয়ে এখনো লগইন করা যায় (নতুন দুর্বল পাসওয়ার্ড সেভ হয়নি প্রমাণ)
    const stillMatches = await passwordHash.verify('OriginalPass123', row.rows[0].password);
    expect(stillMatches).toBe(true);
  });

  test('৮ ক্যারেক্টার বা তার বেশি নতুন পাসওয়ার্ড স্বাভাবিকভাবে গ্রহণ হয়', async () => {
    const U = await makeLoggedInUser();

    const res = await U.agent.post('/profile/change-password').set('X-CSRF-Token', U.token)
      .type('form').send({ current_password: 'OriginalPass123', new_password: 'NewLongPass456', confirmPassword: 'NewLongPass456' });

    expect(res.status).toBe(302);

    const row = await pool.query('SELECT password FROM users WHERE id=$1', [U.userId]);
    expect(row.rows[0].password).not.toBe(U.originalHash); // বদলেছে
    const matchesNew = await passwordHash.verify('NewLongPass456', row.rows[0].password);
    expect(matchesNew).toBe(true);
  });
});
