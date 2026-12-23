// ধাপ ৬(খ): অ্যাডমিন সেটিংসে তিনটি tier কমিশন ইনপুটে min="0" max="10" (সার্ভার-যাচাই অপরিবর্তিত)
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('./helpers/app');
const { pool } = require('../db');

jest.setTimeout(60000);

async function makeAdminAgent() {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername();
  await agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
    .send({ username, phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token });
  const row = (await pool.query('SELECT id FROM users WHERE username=$1', [username])).rows[0];
  await pool.query("UPDATE users SET role='admin', role_key = 'super_admin' WHERE id=$1", [row.id]);
  return agent;
}

describe('অ্যাডমিন সেটিংস: tier কমিশন ইনপুট', () => {
  test.each(['1', '2', '3'])('tier%s ইনপুটে type=number, step=0.01, min=0, max=10', async (n) => {
    const agent = await makeAdminAgent();
    const res = await agent.get('/admin/settings').set('User-Agent', REALISTIC_UA);
    expect(res.status).toBe(200);
    const tag = (res.text.match(new RegExp('<input[^>]*name="referral_commission_tier' + n + '_percent"[^>]*>')) || [])[0];
    expect(tag).toBeTruthy();
    expect(tag).toContain('type="number"');
    expect(tag).toContain('step="0.01"');
    expect(tag).toContain('min="0"');
    expect(tag).toContain('max="10"');
  });

  test('অন্য ইনপুটে (যেমন tier নয়) min/max জোর করে বসেনি: field-এর ডিফল্ট আচরণ অপরিবর্তিত', async () => {
    const agent = await makeAdminAgent();
    const res = await agent.get('/admin/settings').set('User-Agent', REALISTIC_UA);
    const tags = res.text.match(/<input[^>]*type="number"[^>]*>/g) || [];
    const withMax10 = tags.filter((t) => /max="10"/.test(t));
    expect(withMax10.length).toBe(3);
  });
});
