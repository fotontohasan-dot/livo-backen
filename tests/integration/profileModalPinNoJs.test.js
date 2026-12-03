// সিকিউরিটি পেজের Withdraw PIN ইনলাইন ফর্ম JS ছাড়া: আসল অ্যাপ + আসল Postgres; পেজ JSDOM-এ স্ক্রিপ্ট-ছাড়া পার্স হয়।
// (আসল ব্রাউজারে CSS-ক্যাসকেড/noscript E2E স্পেকে যাচাই হয়; jsdom ক্যাসকেডে স্পেসিফিসিটি মানে না, তাই এখানে কাঠামো যাচাই।)
const { JSDOM } = require('jsdom');
const { getCsrfAgent, uniqueUsername, uniquePhone, REALISTIC_UA } = require('../helpers/app');
const { pool } = require('../../db');

async function loggedInAgent() {
  const email = `${uniqueUsername('np')}@example.test`; const pw = 'SecurePass123';
  const username = uniqueUsername('np');
  const reg = await getCsrfAgent('/register');
  const r = await reg.agent.post('/register').type('form').send({ username, email, phone: uniquePhone(), password: pw, confirmPassword: pw, _csrf: reg.token });
  expect(r.status).toBe(302);
  const { agent, token } = await getCsrfAgent('/login');
  const l = await agent.post('/login').set('User-Agent', REALISTIC_UA).type('form').send({ identifier: email, password: pw, _csrf: token });
  expect(l.status).toBe(302);
  return { agent, username };
}
const page = async (agent) => {
  const res = await agent.get('/profile/security/security');
  expect(res.status).toBe(200);
  return { res, doc: new JSDOM(res.text).window.document };
};
const nsCss = (doc) => Array.from(doc.querySelectorAll('noscript style')).map((s) => s.textContent).join(' ');

describe('PIN ইনলাইন ফর্ম — JS বন্ধের ফলব্যাক (আসল পেজ)', () => {
  let agent; let username;
  beforeAll(async () => { ({ agent, username } = await loggedInAgent()); });

  test('PIN নেই: noscript-এ শুধু তৈরি-ফর্ম দৃশ্যমান, টগল-বাটন লুকানো; nonce আছে; মডাল-ইনলাইন হুক আছে', async () => {
    const { doc } = await page(agent);
    const st = doc.querySelector('noscript style');
    expect(st).not.toBeNull();
    expect(st.getAttribute('nonce')).toBeTruthy();
    const css = nsCss(doc);
    expect(css).toMatch(/#pinFormcreate\s*\{\s*display:\s*flex/);
    expect(css).not.toContain('#pinFormchange');
    ['create', 'change', 'reset'].forEach((k) => expect(css).toContain('#pinToggleBtn-' + k));
    expect(css).toMatch(/#pinToggleBtn-reset\s*\{\s*display:\s*none/);
    const btn = doc.getElementById('pinToggleBtn-create');
    expect(btn.getAttribute('data-pm')).toBe('security-pin-create');
    expect(btn.getAttribute('data-pm-inline')).toBe('pinFormcreate');
  });

  test('ইনলাইন ফর্মে সার্ভার-রেন্ডার _csrf; JS ছাড়া সেই ফর্মই জমা দিলে PIN তৈরি হয়', async () => {
    const { doc } = await page(agent);
    const f = doc.getElementById('pinFormcreate');
    expect(f.getAttribute('action')).toBe('/profile/withdraw-pin/create');
    expect(f.getAttribute('method')).toBe('POST');
    const csrf = f.querySelector('input[name="_csrf"]');
    expect(csrf && csrf.value.length).toBeGreaterThan(10);
    expect(f.querySelectorAll('input[name="_csrf"]').length).toBe(1);
    ['pin', 'confirmPin'].forEach((n) => expect(f.querySelector('input[name="' + n + '"]').getAttribute('type')).toBe('password'));
    expect(f.querySelector('button[type="submit"]')).not.toBeNull();
    // ব্রাউজার যা পাঠাত, তাই: ফর্মের লুকানো ফিল্ড + ইউজারের টাইপ করা PIN; কোনো X-Requested-With/JS নেই
    const r = await agent.post(f.getAttribute('action')).type('form').send({ _csrf: csrf.value, pin: '482917', confirmPin: '482917' });
    expect(r.status).toBe(302);
    expect(r.headers.location).toBe('/profile/security/security');
    const u = await pool.query('SELECT withdraw_pin_hash IS NOT NULL AS s FROM users WHERE username = $1', [username]);
    expect(u.rows[0].s).toBe(true);
  });

  test('PIN আছে: noscript-এ পরিবর্তন+রিসেট দৃশ্যমান, তৈরি নয়; দুই ফর্মেই _csrf', async () => {
    const { doc } = await page(agent);
    const css = nsCss(doc);
    expect(css).toMatch(/#pinFormchange,\s*#pinFormreset\s*\{\s*display:\s*flex/);
    expect(css).not.toMatch(/#pinFormcreate\s*\{\s*display:\s*flex/);
    ['change', 'reset'].forEach((k) => {
      const f = doc.getElementById('pinForm' + k);
      expect(f.getAttribute('action')).toBe('/profile/withdraw-pin/' + k);
      expect(f.querySelector('input[name="_csrf"]').value.length).toBeGreaterThan(10);
    });
  });
});
