// আমন্ত্রণ পাতায় কোডের সাথে লিংক; লিংকে এসে রেজিস্ট্রেশনে ভুল হলেও রেফারেল থাকে।
const { JSDOM } = require('jsdom');
const fs = require('fs');
const path = require('path');
const { pool } = require('../../db');
const { getCsrfAgent, uniqueUsername, uniquePhone, extractCsrfToken, REALISTIC_UA } = require('../helpers/app');

const signup = (agent, token, extra) => agent.post('/register').set('User-Agent', REALISTIC_UA).type('form')
  .send({ phone: uniquePhone(), password: 'SecurePass123', confirmPassword: 'SecurePass123', _csrf: token, ...extra });
const row = async (username) => (await pool.query('SELECT id, referral_code, referred_by_id FROM users WHERE username = $1', [username])).rows[0];

let host; let code;
beforeAll(async () => {
  const { agent, token } = await getCsrfAgent('/register');
  const username = uniqueUsername('rfl');
  await signup(agent, token, { username });
  host = { agent, ...(await row(username)) };
  code = host.referral_code;
});

test('কপি চাপলে কোড ও লিংক একসাথে যায়; পাতায় দুটোই দেখা যায়', async () => {
  const html = (await host.agent.get('/extra/invitation')).text;
  const dom = new JSDOM(html, { runScripts: 'outside-only', url: 'https://example.test/extra/invitation' });
  const link = dom.window.document.querySelector('[data-ref-link]').textContent.trim();
  expect(link).toMatch(new RegExp(`^https?://.+/register\\?ref=${code}$`));
  const copied = [];
  Object.defineProperty(dom.window.navigator, 'clipboard', { value: { writeText: async (s) => { copied.push(s); } } });
  dom.window.alert = () => {};
  dom.window.eval(fs.readFileSync(path.join(__dirname, '../../public/js/views/extra-invitation.js'), 'utf8'));
  dom.window.document.dispatchEvent(new dom.window.Event('DOMContentLoaded'));
  dom.window.document.querySelector('[data-copy-ref]').click();
  expect(copied).toHaveLength(1);
  expect(copied[0]).toContain(code);
  expect(copied[0]).toContain(link);
});

test('লিংকে আসা ইউজারের পাতায় কোড দেখা যায়; ভুল করে আবার চেষ্টা করলেও রেফারেল বসে', async () => {
  const { agent } = await getCsrfAgent('/register');
  const page = await agent.get(`/register?ref=${code}`).set('User-Agent', REALISTIC_UA);
  expect(page.text).toMatch(new RegExp(`data-ref-code>[^\\n]*<b>${code}</b>`));
  const username = uniqueUsername('rfn');
  const bad = await signup(agent, extractCsrfToken(page.text), { username, confirmPassword: 'Different123' });
  expect(bad.headers.location).toBe('/register');
  const again = await agent.get('/register').set('User-Agent', REALISTIC_UA);
  expect(again.text).toContain(`name="referralCode" value="${code}"`);
  await signup(agent, extractCsrfToken(again.text), { username, referralCode: code });
  expect((await row(username)).referred_by_id).toBe(host.id);
});

test('লিংকের কোড HTML হিসেবে ঢোকে না', async () => {
  const { agent } = await getCsrfAgent('/register');
  const page = await agent.get('/register').query({ ref: '"><script>x</script>' }).set('User-Agent', REALISTIC_UA);
  expect(page.text).not.toContain('<script>x</script>');
});
